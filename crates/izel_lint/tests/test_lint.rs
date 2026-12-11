use izel_diagnostics::warning;
use izel_lint::{Lint, LintContext, LintManager, NoOpLint};

struct PositiveLint;

impl Lint<i32> for PositiveLint {
    fn name(&self) -> &str {
        "positive_lint"
    }

    fn check(&self, ast: &i32, context: &mut LintContext) {
        if *ast > 0 {
            context.report(warning("value is positive"));
        }
    }
}

#[test]
fn lint_manager_runs_registered_lints() {
    let mut manager = LintManager::<i32>::new();
    manager.add(PositiveLint);

    let diagnostics = manager.run(&7);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].message, "value is positive");
}

#[test]
fn noop_lint_reports_no_diagnostics() {
    let mut manager = LintManager::<i32>::new();
    manager.add(NoOpLint);

    let diagnostics = manager.run(&7);
    assert!(diagnostics.is_empty());
}

#[test]
fn lint_defaults_and_noop_name_are_covered() {
    let mut context = LintContext::default();
    assert!(context.diagnostics.is_empty());
    context.report(warning("x"));
    assert_eq!(context.diagnostics.len(), 1);

    let mut manager = LintManager::<i32>::default();
    manager.add(NoOpLint);
    assert_eq!(<NoOpLint as Lint<i32>>::name(&NoOpLint), "no_op");
    assert!(manager.run(&0).is_empty());
}

#[test]
fn default_lint_manager_checks_snake_case_and_empty_bodies() {
    use izel_lint::default_lint_manager;
    use izel_parser::ast;
    use izel_span::Span;

    let manager = default_lint_manager();
    assert_eq!(manager.lints[0].name(), "snake_case_forge");
    assert_eq!(manager.lints[1].name(), "empty_forge_body");

    let module = ast::Module {
        items: vec![ast::Item::Forge(ast::Forge {
            name: "BadName".to_string(),
            name_span: Span::dummy(),
            visibility: ast::Visibility::Open,
            is_flow: false,
            generic_params: vec![],
            params: vec![],
            ret_type: ast::Type::Prim("void".to_string()),
            effects: vec![],
            attributes: vec![],
            requires: vec![],
            ensures: vec![],
            body: Some(ast::Block {
                stmts: vec![],
                expr: None,
                span: Span::dummy(),
            }),
            span: Span::dummy(),
        })],
    };

    let mut module = module;
    module.items.push(ast::Item::Forge(ast::Forge {
        name: "good_name".to_string(),
        name_span: Span::dummy(),
        visibility: ast::Visibility::Open,
        is_flow: false,
        generic_params: vec![],
        params: vec![],
        ret_type: ast::Type::Prim("void".to_string()),
        effects: vec![],
        attributes: vec![],
        requires: vec![],
        ensures: vec![],
        body: Some(ast::Block {
            stmts: vec![],
            expr: Some(Box::new(ast::Expr::Literal(ast::Literal::Int(1)))),
            span: Span::dummy(),
        }),
        span: Span::dummy(),
    }));
    module.items.push(ast::Item::Forge(ast::Forge {
        name: "decl_only".to_string(),
        name_span: Span::dummy(),
        visibility: ast::Visibility::Open,
        is_flow: false,
        generic_params: vec![],
        params: vec![],
        ret_type: ast::Type::Prim("void".to_string()),
        effects: vec![],
        attributes: vec![],
        requires: vec![],
        ensures: vec![],
        body: None,
        span: Span::dummy(),
    }));
    module.items.push(ast::Item::Shape(ast::Shape {
        name: "Point".to_string(),
        visibility: ast::Visibility::Open,
        generic_params: vec![],
        fields: vec![],
        attributes: vec![],
        invariants: vec![],
        span: Span::dummy(),
    }));

    let diags = manager.run(&module);
    assert_eq!(diags.len(), 2);
    assert!(diags[0].message.contains("snake_case"));
    assert!(diags[1].message.contains("empty body"));
}
