use crate::formatting::Line;
use crate::parol_ls_grammar_trait::{Prolog, PrologElement, PrologList};

use super::super::fmt_options::FmtOptions;
use super::traits::Fmt;

impl Fmt for Prolog {
    /// The prolog is the document root region: declarations and scanner states
    /// each occupy their own lines. Layout rules (ported from the former
    /// trivia-based formatter, see golden tests):
    /// - a declaration starts on a new line unless the preceding content does
    ///   already (delivered via `prev_ends_nl`),
    /// - exactly one empty line separates the declaration list from the first
    ///   scanner state,
    /// - consecutive scanner states are separated by a single newline.
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        let mut out = self.start_declaration.txt(options, false);
        let mut seen_scanner_state = false;
        for p in &self.prolog_list {
            if matches!(p.prolog_element, PrologElement::ScannerState(_)) {
                if !seen_scanner_state {
                    // One empty line before the first scanner state; a single
                    // newline suffices when the preceding content already ends
                    // with one (e.g. a trailing line comment).
                    out.push_str(if Line::ends_with_nl(&out) { "\n" } else { "\n\n" });
                } else if !Line::ends_with_nl(&out) {
                    out.push('\n');
                }
                seen_scanner_state = true;
            }
            let prev_ends_nl = Line::ends_with_nl(&out);
            out.push_str(&p.txt(options, prev_ends_nl));
        }
        // Without scanner states the prolog may end with a declaration value
        // that carries no newline (e.g. a string); close that line here so the
        // grammar definition's separator yields exactly one empty line.
        let trailing_nl = if seen_scanner_state || Line::ends_with_nl(&out) { "" } else { "\n" };
        format!("{out}{trailing_nl}")
    }
}

impl Fmt for PrologList {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        self.prolog_element.txt(options, prev_ends_nl)
    }
}

impl Fmt for PrologElement {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        match self {
            PrologElement::Declaration(declaration) => declaration.declaration.txt(options, prev_ends_nl),
            PrologElement::ScannerState(scanner_state) => scanner_state.scanner_state.txt(options, prev_ends_nl),
        }
    }
}