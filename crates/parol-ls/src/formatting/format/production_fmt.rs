use crate::formatting::Line;
use crate::parol_ls_grammar_trait::{Production, ProductionLHS};

use super::super::comment_placement::{slot_tokens, CommentPlacement};
use super::super::fmt_options::FmtOptions;
use super::helpers::{comment_opts_attached, render_slot_left, render_slot_unclosed};
use super::traits::Fmt;

/// Position-based rendering mode for the comment slot after a production's
/// semicolon (user decision 2026-12-18): if the first comment starts on the
/// same line as the semicolon it is attached to that line; if it starts on a
/// later line it is formatted like the leading comment of the *next*
/// production — its own line, separated by an empty line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TrailingCommentMode {
    /// No comments in the slot.
    None,
    /// Same line as the semicolon: rendered attached (`; /* c */`).
    Attached,
    /// Own line: rendered as a leading-comment block of the next production.
    OwnLine,
}

pub(super) fn trailing_comment_mode(production: &Production) -> TrailingCommentMode {
    let tokens = slot_tokens(&production.comments);
    let Some(first_comment) = tokens.first() else {
        return TrailingCommentMode::None;
    };
    let placement = CommentPlacement::from_token(
        Some(production.semicolon.semicolon.location.end_line),
        first_comment,
    );
    match placement {
        CommentPlacement::Inline => TrailingCommentMode::Attached,
        CommentPlacement::OwnLine => TrailingCommentMode::OwnLine,
    }
}

impl Fmt for Production {
    /// Layout (golden tests): the LHS starts on its own line with a column-0
    /// identifier, alternatives are indented by 4 spaces, and the semicolon
    /// goes on a new indented line when `prod_semicolon_on_nl` is set or the
    /// RHS ends with a line comment. An empty line after each production is
    /// controlled by `empty_line_after_prod`.
    ///
    /// The trailing comment slot follows [`TrailingCommentMode`]: an attached
    /// comment stays on the semicolon line (the normal separators close it);
    /// an own-line comment block closes its line itself, so this production's
    /// `empty_line_after_prod` newline is skipped and the *next* production
    /// receives `prev_ends_nl = true` to suppress its leading separator.
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let lhs = self.production_l_h_s.txt(options, prev_ends_nl);
        let mut alternations_str = self.alternations.txt(options, false);
        // Comments before the semicolon live in the alternatives' trailing
        // slots and are already part of `alternations_str`.
        let ends_with_nl = Line::ends_with_nl(&alternations_str);
        alternations_str.truncate(alternations_str.trim_end().len());
        let semi_nl_opt = if options.prod_semicolon_on_nl || ends_with_nl { "\n    " } else { "" };

        let prod_nl_opt = match trailing_comment_mode(self) {
            // The own-line block below closes its line, so the standard
            // separator would add an extra empty line.
            TrailingCommentMode::OwnLine => "",
            _ if options.empty_line_after_prod => "\n",
            _ => "",
        };

        let trailing_comments = match trailing_comment_mode(self) {
            TrailingCommentMode::None | TrailingCommentMode::Attached => {
                // Left-padded (separating space to the semicolon), but without
                // a trailing newline: the structural separators below close
                // the line.
                render_slot_unclosed(&self.comments, &comment_opts_attached(options))
            }
            TrailingCommentMode::OwnLine => {
                // Leading comment of the next production: its own line(s). The
                // empty-line separation mirrors `empty_line_after_prod` (the
                // golden layout had one); the block closes itself with a
                // trailing newline, so this production's separator is skipped
                // and the next LHS suppresses its leading newline.
                let core = render_slot_unclosed(&self.comments, options);
                let lead = if options.empty_line_after_prod { "\n\n" } else { "\n" };
                format!("{lead}{core}\n")
            }
        };

        // The colon slot may hold a line comment, which already closes its
        // line; the separator space in front of the alternatives must then
        // become just the standard 4-space continuation indent — otherwise
        // they start at column 1 on the line after the comment. (No extra
        // newline here: the slot's own trailing newline already broke it.)
        let alternations_separator = if Line::ends_with_nl(&lhs) { "    " } else { " " };

        format!(
            "{lhs}{alternations_separator}{alternations_str}{semi_nl_opt}{}{trailing_comments}{prod_nl_opt}",
            self.semicolon,
        )
    }
}

impl Fmt for ProductionLHS {
    /// The identifier is emitted at column 0 preceded by a newline; short
    /// identifiers are padded to a width of 4 so the colon aligns (golden:
    /// `G   :`, `List:`). A comment between identifier and colon stays on the
    /// identifier's line (golden list-exp: `ListOpt /* Option */`). The slot
    /// after the colon is left-padded; the caller (`Production`) supplies the
    /// separator space in front of the alternatives.
    ///
    /// `prev_ends_nl` suppresses the leading newline when the preceding
    /// production ended with an own-line trailing comment block that already
    /// closes its line (golden list-exp: comment directly above the LHS).
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let identifier = self.identifier.txt(options, false);
        let comments_before_colon = render_slot_left(&self.comments, options);
        let comments_after_colon = render_slot_left(&self.comments0, options);
        let lead = if prev_ends_nl { "" } else { "\n" };

        if identifier.len() + comments_before_colon.len() < 5 {
            let padding = " ".repeat(4 - identifier.len());
            format!(
                "{lead}{identifier}{padding}{comments_before_colon}:{comments_after_colon}",
            )
        } else {
            format!("{lead}{identifier}{comments_before_colon}\n    :{comments_after_colon}")
        }
    }
}