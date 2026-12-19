//! Syntactic comment handling for formatting (WP2/WP3).
//!
//! Since the LS grammar embeds comments as syntax (`Comments` nodes next to
//! every token that may be commented), each comment has exactly one syntactic
//! slot. [`render_slot`] renders such a node in place, replacing the old
//! trivia-queue plumbing: line comments keep their trailing newline, and the
//! old `handle_comments` normalization is preserved — a rendered block that
//! ends with a line comment always finishes with exactly one newline unless
//! `LineEnd::ForceRemove` is set.

use crate::parol_ls_grammar::OwnedToken;
use crate::parol_ls_grammar_trait::{Comment, Comments};
use super::fmt_options::{FmtOptions, LineEnd};

/// Where a comment sits relative to surrounding code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(dead_code)] // WP2 primitive; consumed by later formatting work.
pub(crate) enum CommentPlacement {
    /// The comment starts on the same line as the preceding token or comment
    /// and therefore stays attached to it (nachgestellt).
    #[default]
    Inline,
    /// The comment starts on its own line (or there is no preceding content
    /// on that line) and keeps a line of its own (vorangestellt).
    OwnLine,
}

impl CommentPlacement {
    /// Classifies `comment` given the end line of whatever content precedes
    /// it (a token, an earlier comment, or nothing at all — e.g. file start).
    #[allow(dead_code)] // WP2 primitive; consumed by later formatting work.
    pub(crate) fn from_token(prev_end_line: Option<u32>, comment: &OwnedToken) -> Self {
        match prev_end_line {
            Some(prev_end) if comment.location.start_line == prev_end => CommentPlacement::Inline,
            _ => CommentPlacement::OwnLine,
        }
    }
}

/// Extracts all comment tokens of an AST `Comments` node in document order.
pub(crate) fn slot_tokens(node: &Comments) -> Vec<OwnedToken> {
    let mut tokens = vec![];
    for entry in &node.comments_list {
        match &entry.comment {
            Comment::LineComment(line_comment) => {
                tokens.push(line_comment.line_comment.line_comment.clone());
            }
            Comment::BlockComment(block_comment) => {
                tokens.push(block_comment.block_comment.block_comment.clone());
            }
        }
    }
    tokens
}

/// Renders an AST `Comments` slot at its syntactic position.
///
/// Comment texts are joined verbatim as before, except that consecutive
/// comments within the same slot now get a single separating space unless the
/// previous one already closed its line (a line comment carries its own
/// trailing newline) — this replaces the old unreadable `/* a *//* b */`
/// adjacency without splitting trailing slots onto indeterminate lines
/// (WP5 decision). If the block ends with a line comment, exactly one
/// trailing newline is enforced (unless `LineEnd::ForceRemove`), so inline
/// comments stay attached and own-line comments keep their separation.
pub(crate) fn render_slot(node: &Comments, options: &FmtOptions) -> String {
    let tokens = slot_tokens(node);
    if tokens.is_empty() {
        return String::new();
    }
    let mut text = String::new();
    let mut prev_ends_with_newline = false;
    for token in &tokens {
        if !text.is_empty() && !prev_ends_with_newline {
            // Separator between comments within the slot.
            text.push(' ');
        }
        text.push_str(token.text());
        prev_ends_with_newline = token.is_line_comment();
    }
    let last_is_line_comment = matches!(tokens.last(), Some(t) if t.is_line_comment());
    let options = if last_is_line_comment && options.line_end != LineEnd::ForceRemove {
        options.clone().with_line_end(LineEnd::ForceSingleNewline)
    } else {
        options.clone()
    };
    options.apply_formatting(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formatting::format::test::parse_grammar;

    #[test]
    fn classify_inline_vs_own_line() {
        // `// note` sits in StartDeclaration.comments0 (after the identifier).
        let grammar = parse_grammar("%start Test // note\n%%\nTest: \"a\";\n");
        let tokens = slot_tokens(&grammar.grammar.as_ref().unwrap().prolog.start_declaration.comments0);
        assert_eq!(tokens.len(), 1);

        let line_comment = &tokens[0];
        assert!(line_comment.is_line_comment());

        // Same start line as the preceding content => inline (trailing).
        assert_eq!(
            CommentPlacement::from_token(
                Some(line_comment.location.start_line),
                line_comment,
            ),
            CommentPlacement::Inline
        );

        // No preceding content at all (file start) => own line.
        assert_eq!(CommentPlacement::from_token(None, line_comment), CommentPlacement::OwnLine);

        // Preceding content ends on an earlier line => own line.
        assert_eq!(
            CommentPlacement::from_token(
                Some(line_comment.location.start_line.saturating_sub(1)),
                line_comment,
            ),
            CommentPlacement::OwnLine
        );
    }

    #[test]
    fn render_slot_normalizes_line_comments() {
        // `// note` sits in GrammarDefinition.comments (right after %%).
        let grammar = parse_grammar("%start Test\n%%\n// note\nTest: \"a\";\n");
        let rendered = render_slot(
            &grammar.grammar.as_ref().unwrap().grammar_definition.comments,
            &FmtOptions::default(),
        );
        assert_eq!(rendered, "// note\n");

        // Empty slots render to an empty string (no formatting side effects).
        let grammar2 = parse_grammar("%start Test\n%%\nTest: \"a\";\n");
        let rendered2 = render_slot(
            &grammar2.grammar.as_ref().unwrap().grammar_definition.comments,
            &FmtOptions::default(),
        );
        assert_eq!(rendered2, "");
    }
}