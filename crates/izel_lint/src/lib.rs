use izel_diagnostics::Diagnostic;

/// A static analysis lint pass.
pub trait Lint<AST> {
    fn name(&self) -> &str;
    fn check(&self, ast: &AST, context: &mut LintContext);
}

/// Context for reporting lint diagnostics.
pub struct LintContext {
    pub diagnostics: Vec<Diagnostic>,
}

impl Default for LintContext {
    fn default() -> Self {
        Self::new()
    }
}

impl LintContext {
    pub fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
        }
    }

    pub fn report(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }
}

/// Manages the execution of multiple lints.
pub struct LintManager<AST> {
    pub lints: Vec<Box<dyn Lint<AST>>>,
}

impl<AST> Default for LintManager<AST> {
    fn default() -> Self {
        Self::new()
    }
}

impl<AST> LintManager<AST> {
    pub fn new() -> Self {
        Self { lints: Vec::new() }
    }

    pub fn add<L: 'static + Lint<AST>>(&mut self, lint: L) {
        self.lints.push(Box::new(lint));
    }

    pub fn run(&self, ast: &AST) -> Vec<Diagnostic> {
        let mut context = LintContext::new();
        for lint in &self.lints {
            lint.check(ast, &mut context);
        }
        context.diagnostics
    }
}

/// An example lint that does nothing (can be expanded).
pub struct NoOpLint;

impl<AST> Lint<AST> for NoOpLint {
    fn name(&self) -> &str {
        "no_op"
    }

    fn check(&self, _ast: &AST, _context: &mut LintContext) {}
}

/// Reports non-snake_case `forge` names in an AST module.
pub struct SnakeCaseForgeLint;

impl Lint<izel_parser::ast::Module> for SnakeCaseForgeLint {
    fn name(&self) -> &str {
        "snake_case_forge"
    }

    fn check(&self, module: &izel_parser::ast::Module, context: &mut LintContext) {
        for item in &module.items {
            if let izel_parser::ast::Item::Forge(f) = item {
                if f.name.chars().any(|c| c.is_ascii_uppercase()) {
                    context.report(izel_diagnostics::warning(format!(
                        "forge '{}' should use snake_case naming",
                        f.name
                    )));
                }
            }
        }
    }
}

/// Reports `forge` definitions with an empty body block.
pub struct EmptyForgeBodyLint;

impl Lint<izel_parser::ast::Module> for EmptyForgeBodyLint {
    fn name(&self) -> &str {
        "empty_forge_body"
    }

    fn check(&self, module: &izel_parser::ast::Module, context: &mut LintContext) {
        for item in &module.items {
            if let izel_parser::ast::Item::Forge(f) = item {
                if let Some(body) = &f.body {
                    if body.stmts.is_empty() && body.expr.is_none() {
                        context.report(izel_diagnostics::warning(format!(
                            "forge '{}' has an empty body",
                            f.name
                        )));
                    }
                }
            }
        }
    }
}

/// Builds the default AST lint manager.
pub fn default_lint_manager() -> LintManager<izel_parser::ast::Module> {
    let mut manager = LintManager::new();
    manager.add(SnakeCaseForgeLint);
    manager.add(EmptyForgeBodyLint);
    manager
}
