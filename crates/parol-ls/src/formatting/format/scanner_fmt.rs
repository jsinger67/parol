use crate::parol_ls_grammar_trait::{Comments, ScannerDirectives, ScannerStateDirectives};

use super::super::fmt_options::FmtOptions;
use super::helpers::{render_slot_left, render_slot_or_space};
use super::traits::Fmt;

/// Formats a single scanner directive (a prolog-level `%line_comment` etc. or
/// a scanner state body entry) without surrounding line layout — the caller
/// provides separators and indentation. Slots follow the formatter-wide
/// policy: keyword→value slots use [`render_slot_or_space`] (empty slot =>
/// the old single separator space), trailing slots after values use
/// [`render_slot_left`] so a same-line comment keeps its separating space
/// (golden: `%auto_newline_off // LC8`).
pub(super) fn format_scanner_directive(
    scanner_directives: &ScannerDirectives,
    options: &FmtOptions,
) -> String {
    match scanner_directives {
        ScannerDirectives::LineCommentDecl(w) => {
            let d = &w.line_comment_decl;
            format!(
                "{}{}{}",
                d.line_comment_keyword,
                render_slot_or_space(&d.comments, options),
                with_trailing(d.token_literal.txt(options, false), &d.comments0, options),
            )
        }
        ScannerDirectives::BlockCommentDecl(w) => {
            let d = &w.block_comment_decl;
            format!(
                "{}{}{}{}",
                d.block_comment_keyword,
                render_slot_or_space(&d.comments, options),
                d.token_literal.txt(options, false),
                with_trailing(
                    format!(
                        "{}{}",
                        render_slot_or_space(&d.comments0, options),
                        d.token_literal0.txt(options, false),
                    ),
                    &d.comments1,
                    options,
                ),
            )
        }
        ScannerDirectives::AutoNewlineOffDecl(w) => {
            let d = &w.auto_newline_off_decl;
            format!(
                "{}{}",
                d.auto_newline_off_keyword,
                render_slot_left(&d.comments, options),
            )
        }
        ScannerDirectives::AutoWsOffDecl(w) => {
            let d = &w.auto_ws_off_decl;
            format!(
                "{}{}",
                d.auto_ws_off_keyword,
                render_slot_left(&d.comments, options),
            )
        }
        ScannerDirectives::SkipDecl(w) => {
            let d = &w.skip_decl;
            format!(
                "{}{}{}",
                d.skip_keyword,
                render_slot_or_space(&d.comments, options),
                with_trailing(d.identifier_list.txt(options, false), &d.comments0, options),
            )
        }
        ScannerDirectives::OnDecl(w) => {
            let d = &w.on_decl;
            let state_directive = match &d.scanner_state_directives {
                ScannerStateDirectives::EnterDecl(w2) => {
                    let e = &w2.enter_decl;
                    format!(
                        "{}{}{}",
                        e.enter_keyword,
                        render_slot_or_space(&e.comments, options),
                        with_trailing(e.identifier.txt(options, false), &e.comments0, options),
                    )
                }
                ScannerStateDirectives::PushDecl(w2) => {
                    let p = &w2.push_decl;
                    format!(
                        "{}{}{}",
                        p.push_keyword,
                        render_slot_or_space(&p.comments, options),
                        with_trailing(p.identifier.txt(options, false), &p.comments0, options),
                    )
                }
                ScannerStateDirectives::PopDecl(w2) => {
                    let pop = &w2.pop_decl;
                    format!(
                        "{}{}",
                        pop.pop_keyword,
                        render_slot_left(&pop.comments, options),
                    )
                }
            };
            let mut out = d.on_keyword.to_string();
            out.push_str(&render_slot_or_space(&d.comments, options));
            out.push_str(&d.identifier_list.txt(options, false));
            out.push_str(&render_slot_or_space(&d.comments0, options));
            out.push_str(&state_directive);
            out
        }
        ScannerDirectives::AllowUnmatchedDecl(w) => {
            let d = &w.allow_unmatched_decl;
            format!(
                "{}{}",
                d.allow_unmatched_keyword,
                render_slot_left(&d.comments, options),
            )
        }
    }
}

/// Appends a trailing comment slot to `text` (left-padded, empty => "").
fn with_trailing(text: String, node: &Comments, options: &FmtOptions) -> String {
    format!("{text}{}", render_slot_left(node, options))
}