use izel_parser::ast;

/// Generates documentation from the Izel AST.
pub struct DocGenerator {
    pub output: String,
}

impl Default for DocGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl DocGenerator {
    pub fn new() -> Self {
        Self {
            output: String::new(),
        }
    }

    pub fn generate(&mut self, module: &ast::Module) -> String {
        self.output.clear();
        self.output.push_str("# Module Documentation\n\n");
        for item in &module.items {
            self.generate_item(item);
        }
        self.output.clone()
    }

    fn generate_item(&mut self, item: &ast::Item) {
        match item {
            ast::Item::Forge(f) => {
                self.output.push_str(&format!("## Forge: {}\n", f.name));
                for attr in &f.attributes {
                    if let Some(doc) = self.extract_doc(attr) {
                        self.output.push_str(&format!("{}\n", doc));
                    }
                }
                self.output.push('\n');
            }
            ast::Item::Shape(s) => {
                self.output.push_str(&format!("## Shape: {}\n", s.name));
                for attr in &s.attributes {
                    if let Some(doc) = self.extract_doc(attr) {
                        self.output.push_str(&format!("{}\n", doc));
                    }
                }
                for field in &s.fields {
                    self.output.push_str(&format!("- `{}`\n", field.name));
                }
                self.output.push('\n');
            }
            ast::Item::Scroll(sc) => {
                self.output.push_str(&format!("## Scroll: {}\n", sc.name));
                for v in &sc.variants {
                    self.output.push_str(&format!("- `{}`\n", v.name));
                }
                self.output.push('\n');
            }
            ast::Item::Weave(w) => {
                self.output.push_str(&format!("## Weave: {}\n\n", w.name));
            }
            ast::Item::Dual(d) => {
                self.output.push_str(&format!("## Dual: {}\n", d.name));
                for sub in &d.items {
                    self.generate_item(sub);
                }
            }
            ast::Item::Ward(w) => {
                self.output.push_str(&format!("## Ward: {}\n", w.name));
                for sub in &w.items {
                    self.generate_item(sub);
                }
            }
            _ => {}
        }
    }

    fn extract_doc(&self, attr: &ast::Attribute) -> Option<String> {
        if attr.name == "doc" {
            if let Some(ast::Expr::Literal(ast::Literal::Str(s))) = attr.args.first() {
                return Some(s.clone());
            }
        }
        None
    }
}
