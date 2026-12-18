use crate::parol_ls_grammar_trait::{Comments, Declaration};

use super::super::fmt_options::FmtOptions;
use super::helpers::{render_slot_left, render_slot_or_space};
use super::scanner_fmt::format_scanner_directive;
use super::traits::Fmt;

/// Formats a prolog-level declaration. `prev_ends_nl` tells whether the
/// content emitted before this declaration ends with a newline; declarations
/// then start on their own line unless they already do (golden: consecutive
/// `%comment`/`%line_comment` directives without empty lines between them).
///
/// Slot rendering follows the formatter-wide policy: slots between keyword
/// and value use [`render_slot_or_space`] (an empty slot reproduces the old
/// single separator space), trailing slots after a value use
/// [`render_slot_left`] so a same-line comment keeps its separating space.
pub(super) fn format_declaration(
    declaration: &Declaration,
    options: &FmtOptions,
    prev_ends_nl: bool,
) -> String {
    let delim = if prev_ends_nl { "" } else { "\n" };
    // Appends a trailing comment slot (left-padded, empty => "").
    let with_trailing = |text: String, node: &Comments| format!("{text}{}", render_slot_left(node, options));

    match declaration {
        Declaration::TitleDecl(w) => {
            let d = &w.title_decl;
            let value = with_trailing(d.string.txt(options, false), &d.comments0);
            format!(
                "{delim}{}{}{}",
                d.title_keyword,
                render_slot_or_space(&d.comments, options),
                value,
            )
        }
        Declaration::CommentDecl(w) => {
            let d = &w.comment_decl;
            let value = with_trailing(d.string.txt(options, false), &d.comments0);
            format!(
                "{delim}{}{}{}",
                d.comment_keyword,
                render_slot_or_space(&d.comments, options),
                value,
            )
        }
        Declaration::UserTypeDecl(w) => {
            let d = &w.user_type_decl;
            let alias_and_type = format!(
                "{}{} = {}",
                d.identifier.txt(options, false),
                render_slot_left(&d.comments0, options),
                d.user_type_name.txt(options, false),
            );
            let value = with_trailing(alias_and_type, &d.comments1);
            format!(
                "{delim}{}{}{}",
                d.user_type_keyword,
                render_slot_or_space(&d.comments, options),
                value,
            )
        }
        Declaration::NtTypeDecl(w) => {
            let d = &w.nt_type_decl;
            let alias_and_type = format!(
                "{}{} = {}",
                d.nt_name.txt(options, false),
                render_slot_left(&d.comments0, options),
                d.nt_type.txt(options, false),
            );
            let value = with_trailing(alias_and_type, &d.comments1);
            format!(
                "{delim}{}{}{}",
                d.nt_type_keyword,
                render_slot_or_space(&d.comments, options),
                value,
            )
        }
        Declaration::TTypeDecl(w) => {
            let d = &w.t_type_decl;
            let value = with_trailing(d.t_type.txt(options, false), &d.comments0);
            format!(
                "{delim}{}{}{}",
                d.t_type_keyword,
                render_slot_or_space(&d.comments, options),
                value,
            )
        }
        Declaration::GrammarTypeDecl(w) => {
            let d = &w.grammar_type_decl;
            let value = with_trailing(d.literal_string.txt(options, false), &d.comments0);
            format!(
                "{delim}{}{}{}",
                d.grammar_type_keyword,
                render_slot_or_space(&d.comments, options),
                value,
            )
        }
        Declaration::ScannerDirectives(w) => {
            format!("{delim}{}", format_scanner_directive(&w.scanner_directives, options))
        }
    }
}

impl Fmt for Declaration {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        format_declaration(self, options, prev_ends_nl)
    }
}