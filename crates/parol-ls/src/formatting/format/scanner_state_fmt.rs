use crate::formatting::Line;
use crate::parol_ls_grammar_trait::{ScannerState, ScannerStateList};

use super::super::fmt_options::FmtOptions;
use super::super::indent::Indent;
use super::helpers::{render_slot_left, render_slot_or_space};
use super::scanner_fmt::format_scanner_directive;
use super::traits::Fmt;

impl Fmt for ScannerState {
    /// Layout (ported from the former trivia-based formatter, golden tests):
    /// ```text
    /// %scanner Name {
    ///     directive
    ///     // trailing comment stays on its own directive line
    /// }
    /// ```
    /// The separator in front of a scanner state is provided by the prolog
    /// fold. Each body entry starts on a new indented line unless the previous
    /// content already ended with one (a trailing line comment, or a slot right
    /// after `{`). An empty body keeps `{}`; otherwise the closing brace goes
    /// on its own line when the body does not end with a newline.
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        let inner_options = options.clone().next_depth();
        let base_indent = Indent::make_indent(inner_options.nesting_depth);

        // Slot right after `{`; a line comment there forces a newline and thus
        // suppresses the extra line break before the first directive.
        let after_brace = render_slot_left(&self.comments1, options);

        let mut body = String::new();
        let mut prev_ends_nl = Line::ends_with_nl(&after_brace);
        for entry in &self.scanner_state_list {
            if !prev_ends_nl {
                body.push('\n');
            }
            body.push_str(&base_indent);
            let text = entry.txt(&inner_options, false);
            body.push_str(&text);
            prev_ends_nl = Line::ends_with_nl(&text);
        }

        let mut out = self.scanner_state_keyword.to_string();
        out.push_str(&render_slot_or_space(&self.comments, options));
        out.push_str(&self.identifier.txt(options, false));
        // Slot between name and `{`: left-padded; the caller's space below
        // keeps the empty-slot case identical to the old layout. A line
        // comment in this slot already closes its line, so pushing a space
        // would orphan the brace behind a stray leading space — skip it and
        // let the comment's own newline put `{` at column 0 of the next line.
        let name_to_brace_slot = render_slot_left(&self.comments0, options);
        out.push_str(&name_to_brace_slot);
        if !Line::ends_with_nl(&name_to_brace_slot) {
            out.push(' ');
        }
        out.push_str(&self.l_brace.to_string());
        out.push_str(&after_brace);
        out.push_str(&body);
        if !body.is_empty() && !Line::ends_with_nl(&body) {
            out.push('\n');
        }
        out.push_str(&self.r_brace.to_string());
        // Trailing slot after `}` (left-padded so a same-line comment keeps
        // its separating space).
        out.push_str(&render_slot_left(&self.comments2, options));
        out
    }
}

impl Fmt for ScannerStateList {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        format_scanner_directive(&self.scanner_state_element.scanner_directives, options)
    }
}