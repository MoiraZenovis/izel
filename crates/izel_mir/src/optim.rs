use crate::*;
use std::collections::HashSet;

pub struct ConstFold;

impl ConstFold {
    pub fn run(body: &mut MirBody) {
        for block in body.blocks.node_weights_mut() {
            for instr in &mut block.instructions {
                if let Instruction::Assign(_, rv) = instr {
                    match rv {
                        Rvalue::Binary(
                            op,
                            Operand::Constant(Constant::Int(a)),
                            Operand::Constant(Constant::Int(b)),
                        ) => {
                            let folded = match op {
                                BinOp::Add => Some(Constant::Int(a.wrapping_add(*b))),
                                BinOp::Sub => Some(Constant::Int(a.wrapping_sub(*b))),
                                BinOp::Mul => Some(Constant::Int(a.wrapping_mul(*b))),
                                BinOp::Div if *b != 0 => Some(Constant::Int(a.wrapping_div(*b))),
                                BinOp::Eq => Some(Constant::Bool(a == b)),
                                BinOp::Ne => Some(Constant::Bool(a != b)),
                                BinOp::Lt => Some(Constant::Bool(a < b)),
                                BinOp::Le => Some(Constant::Bool(a <= b)),
                                BinOp::Gt => Some(Constant::Bool(a > b)),
                                BinOp::Ge => Some(Constant::Bool(a >= b)),
                                _ => None,
                            };
                            if let Some(c) = folded {
                                *rv = Rvalue::Use(Operand::Constant(c));
                            }
                        }
                        Rvalue::Unary(UnOp::Neg, Operand::Constant(Constant::Int(a))) => {
                            *rv = Rvalue::Use(Operand::Constant(Constant::Int(a.wrapping_neg())));
                        }
                        Rvalue::Unary(UnOp::Not, Operand::Constant(Constant::Bool(b))) => {
                            *rv = Rvalue::Use(Operand::Constant(Constant::Bool(!*b)));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

pub struct Dce;

impl Dce {
    pub fn run(body: &mut MirBody) {
        let mut changed = true;
        while changed {
            changed = false;

            // 1. Identify used locals
            let mut used_locals = HashSet::new();
            for block in body.blocks.node_weights() {
                for instr in &block.instructions {
                    self::collect_used_locals_instr(instr, &mut used_locals);
                }
                if let Some(term) = &block.terminator {
                    self::collect_used_locals_term(term, &mut used_locals);
                }
            }

            // 2. Sweep unused assignments
            for block in body.blocks.node_weights_mut() {
                let mut i = 0;
                while i < block.instructions.len() {
                    let mut remove = false;
                    if let Instruction::Assign(local, _) = &block.instructions[i] {
                        if !used_locals.contains(local) {
                            remove = true;
                        }
                    } else if let Instruction::Phi(local, _) = &block.instructions[i] {
                        if !used_locals.contains(local) {
                            remove = true;
                        }
                    }

                    if remove {
                        block.instructions.remove(i);
                        changed = true;
                    } else {
                        i += 1;
                    }
                }
            }
        }

        // 3. Remove unreachable blocks
        let mut reachable = HashSet::new();
        let mut stack = vec![body.entry];
        while let Some(node) = stack.pop() {
            if reachable.insert(node) {
                for succ in body.blocks.neighbors(node) {
                    stack.push(succ);
                }
            }
        }

        for idx in body.blocks.node_indices().collect::<Vec<_>>() {
            if !reachable.contains(&idx) {
                body.blocks[idx].instructions.clear();
                body.blocks[idx].terminator = None;
            }
        }
    }
}

pub struct PipelineFusion;

impl PipelineFusion {
    pub fn run(body: &mut MirBody) {
        fn is_combinator(name: &str) -> bool {
            matches!(name, "map" | "filter" | "map_filter")
        }
        fn is_sink_or_combinator(name: &str) -> bool {
            matches!(name, "map" | "filter" | "collect")
        }

        let mut changed = true;
        while changed {
            changed = false;
            for block in body.blocks.node_weights_mut() {
                let mut i = 0;
                while i + 1 < block.instructions.len() {
                    let fused = match (&block.instructions[i], &block.instructions[i + 1]) {
                        (
                            Instruction::Call(Some(tmp), first_fn, first_args),
                            Instruction::Call(dest, second_fn, second_args),
                        ) if is_combinator(first_fn)
                            && is_sink_or_combinator(second_fn)
                            && matches!(
                                second_args.first(),
                                Some(Operand::Copy(l) | Operand::Move(l)) if l == tmp
                            ) =>
                        {
                            let mut merged_args = first_args.clone();
                            merged_args.extend(second_args.iter().skip(1).cloned());
                            Some(Instruction::Call(
                                *dest,
                                format!("{}_{}", first_fn, second_fn),
                                merged_args,
                            ))
                        }
                        _ => None,
                    };

                    if let Some(fused_instr) = fused {
                        block.instructions[i] = fused_instr;
                        block.instructions.remove(i + 1);
                        changed = true;
                    } else {
                        i += 1;
                    }
                }
            }
        }
    }
}

pub struct Licm;

impl Licm {
    pub fn run(body: &mut MirBody) {
        let mut back_edges = Vec::new();
        for edge_idx in body.blocks.edge_indices() {
            let (src, dst) = body
                .blocks
                .edge_endpoints(edge_idx)
                .expect("edge index must have endpoints");
            if dst.index() <= src.index() {
                back_edges.push((src, dst));
            }
        }

        for (tail, header) in back_edges {
            let mut preheader = None;
            for pred in body
                .blocks
                .neighbors_directed(header, petgraph::Direction::Incoming)
            {
                if pred.index() < header.index()
                    && matches!(
                        body.blocks[pred].terminator,
                        Some(Terminator::Goto(t)) if t == header
                    )
                {
                    preheader = Some(pred);
                    break;
                }
            }
            let Some(preheader_id) = preheader else {
                continue;
            };

            let mut loop_nodes = HashSet::new();
            loop_nodes.insert(header);
            let mut work = vec![tail];
            while let Some(node) = work.pop() {
                if loop_nodes.insert(node) {
                    for pred in body
                        .blocks
                        .neighbors_directed(node, petgraph::Direction::Incoming)
                    {
                        if pred != header && pred.index() >= header.index() {
                            work.push(pred);
                        }
                    }
                }
            }

            let mut loop_defs = HashSet::new();
            for &node in &loop_nodes {
                for instr in &body.blocks[node].instructions {
                    match instr {
                        Instruction::Assign(l, _)
                        | Instruction::Phi(l, _)
                        | Instruction::Call(Some(l), _, _) => {
                            loop_defs.insert(*l);
                        }
                        _ => {}
                    }
                }
            }

            let mut sorted_nodes: Vec<BlockId> = loop_nodes.iter().copied().collect();
            sorted_nodes.sort_by_key(|n| n.index());

            for node in sorted_nodes {
                let mut hoisted = Vec::new();
                let mut kept = Vec::new();
                for instr in body.blocks[node].instructions.drain(..) {
                    let is_invariant = match &instr {
                        Instruction::Assign(_, rv) if !matches!(rv, Rvalue::Ref(_, _)) => {
                            let mut used = HashSet::new();
                            collect_used_locals_rvalue(rv, &mut used);
                            used.iter().all(|l| !loop_defs.contains(l))
                        }
                        _ => false,
                    };
                    if is_invariant {
                        hoisted.push(instr);
                    } else {
                        kept.push(instr);
                    }
                }
                body.blocks[node].instructions = kept;
                body.blocks[preheader_id].instructions.extend(hoisted);
            }
        }
    }
}

fn collect_used_locals_instr(instr: &Instruction, used: &mut HashSet<Local>) {
    match instr {
        Instruction::Assign(_, rv) => collect_used_locals_rvalue(rv, used),
        Instruction::Phi(_, operands) => {
            for (_, local) in operands {
                used.insert(*local);
            }
        }
        Instruction::Call(_, _, ops) => {
            for op in ops {
                collect_used_locals_operand(op, used);
            }
        }
        Instruction::Assert(op, _) => collect_used_locals_operand(op, used),
        _ => {}
    }
}

fn collect_used_locals_term(term: &Terminator, used: &mut HashSet<Local>) {
    match term {
        Terminator::Return(op) => {
            if let Some(o) = op {
                collect_used_locals_operand(o, used);
            }
        }
        Terminator::Goto(_) => {}
        Terminator::SwitchInt(op, _, _) => collect_used_locals_operand(op, used),
        Terminator::Abort => {}
    }
}

fn collect_used_locals_rvalue(rv: &Rvalue, used: &mut HashSet<Local>) {
    match rv {
        Rvalue::Use(op) => collect_used_locals_operand(op, used),
        Rvalue::Binary(_, l, r) => {
            collect_used_locals_operand(l, used);
            collect_used_locals_operand(r, used);
        }
        Rvalue::Unary(_, inner) => collect_used_locals_operand(inner, used),
        Rvalue::Ref(local, _) => {
            used.insert(*local);
        }
    }
}

fn collect_used_locals_operand(op: &Operand, used: &mut HashSet<Local>) {
    match op {
        Operand::Copy(l) | Operand::Move(l) => {
            used.insert(*l);
        }
        _ => {}
    }
}
