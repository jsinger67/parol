use super::super::comment_placement::render_slot;
use super::super::fmt_options::{FmtOptions, LineEnd, Padding};

/// Renders a comment slot with left padding: an inline comment keeps its
/// separating space to the content before it, mirroring the former
/// `comment_opts_left` behavior. Empty slots render to an empty string (no
/// formatting side effects). Used both for trailing slots at rule ends and
/// for slots whose caller keeps a literal separator space in front of the
/// following token.
pub(super) fn render_slot_left(node: &crate::parol_ls_grammar_trait::Comments, options: &FmtOptions) -> String {
    render_slot(node, &comment_opts_left(options))
}

/// Like [`render_slot_left`], but yields a single separating space when the
/// slot is empty. Callers can then write `"{a}{slot}{b}"` and reproduce the
/// old fixed-space layout for comment-free cases while an actual comment gets
/// its own surrounding spaces (trailing space is added unless the rendered
/// comment already ends with whitespace).
pub(super) fn render_slot_or_space(node: &crate::parol_ls_grammar_trait::Comments, options: &FmtOptions) -> String {
    let rendered = render_slot_left(node, options);
    if rendered.is_empty() {
        " ".to_string()
    } else if rendered.ends_with(['\n', '\r', ' ']) {
        rendered
    } else {
        format!("{rendered} ")
    }
}

/// Options for a slot rendered at a structural boundary (file start, right
/// after `%%`): line comments — and any content — are forced onto their own
/// line, matching the former `comment_opts_force_single_newline` behavior.
pub(super) fn slot_options_force_single_newline(options: &FmtOptions) -> FmtOptions {
    options.clone().with_line_end(LineEnd::ForceSingleNewline)
}

pub(super) fn comment_opts_left(options: &FmtOptions) -> FmtOptions {
    options.clone().with_padding(Padding::Left)
}

/// Slot content without any trailing newline, ready for the caller to close
/// the line with its own structural separator. Trailing newlines carried by
/// line-comment tokens are stripped so they cannot double up with that
/// separator (e.g. an attached `; // c` stays on one output line).
pub(super) fn render_slot_unclosed(
    node: &crate::parol_ls_grammar_trait::Comments,
    options: &FmtOptions,
) -> String {
    render_slot(node, &options.clone().with_line_end(LineEnd::ForceRemove))
}

/// Options for a comment slot rendered attached to preceding content: left
/// padding keeps the separating space in front of the comment, and forced
/// removal strips its trailing newline so the caller's structural separator
/// closes the line exactly once.
pub(super) fn comment_opts_attached(options: &FmtOptions) -> FmtOptions {
    comment_opts_left(options).with_line_end(LineEnd::ForceRemove)
}

/// True when the slot carries at least one comment token.
pub(super) fn slot_is_empty(node: &crate::parol_ls_grammar_trait::Comments) -> bool {
    super::super::comment_placement::slot_tokens(node).is_empty()
}