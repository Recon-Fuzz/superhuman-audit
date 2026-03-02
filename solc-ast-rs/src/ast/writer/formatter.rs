/// Source code formatter interface.
/// Mirrors the TypeScript `SourceFormatter` interface.
pub trait SourceFormatter {
    fn increase_nesting(&mut self);
    fn decrease_nesting(&mut self);
    fn render_indent(&self) -> String;
    fn render_wrap(&self) -> String;
}

/// Spaceless formatter - no whitespace at all.
/// Used for compact/minified output.
pub struct SpacelessFormatter;

impl SourceFormatter for SpacelessFormatter {
    fn increase_nesting(&mut self) {}
    fn decrease_nesting(&mut self) {}
    fn render_indent(&self) -> String {
        String::new()
    }
    fn render_wrap(&self) -> String {
        " ".to_string()
    }
}

/// Pretty formatter with configurable indentation.
pub struct PrettyFormatter {
    indent_size: usize,
    nesting: usize,
}

impl PrettyFormatter {
    pub fn new(indent_size: usize) -> Self {
        Self {
            indent_size,
            nesting: 0,
        }
    }
}

impl Default for PrettyFormatter {
    fn default() -> Self {
        Self::new(4)
    }
}

impl SourceFormatter for PrettyFormatter {
    fn increase_nesting(&mut self) {
        self.nesting += 1;
    }

    fn decrease_nesting(&mut self) {
        if self.nesting > 0 {
            self.nesting -= 1;
        }
    }

    fn render_indent(&self) -> String {
        " ".repeat(self.indent_size * self.nesting)
    }

    fn render_wrap(&self) -> String {
        "\n".to_string()
    }
}
