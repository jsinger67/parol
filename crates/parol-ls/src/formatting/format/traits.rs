use lsp_types::{FormattingOptions, TextEdit};

use super::super::FmtOptions;

pub(crate) trait Format {
    fn format(&self, options: &FormattingOptions) -> Vec<TextEdit>;
}

pub(crate) trait Fmt {
    /// Formats this node including all comments in its syntactic slots.
    /// `prev_ends_nl` tells whether the content emitted immediately before
    /// this node already closed its line — either by a newline or by an
    /// own-line comment block that ends with one. Layout code uses it to
    /// decide leading separators (declaration delimiters, production LHS
    /// newlines) without threading state through a trivia queue.
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String;
}