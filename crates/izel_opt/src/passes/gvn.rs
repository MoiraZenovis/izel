use crate::pass::Pass;
use izel_mir::optim::Gvn;
use izel_mir::MirBody;

pub struct GvnPass;

impl Pass<MirBody> for GvnPass {
    fn name(&self) -> &str {
        "gvn"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        Gvn::run_changed(ir)
    }
}
