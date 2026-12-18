pub(crate) mod format;
pub(crate) use format::Format;

mod indent;

mod fmt_options;
pub(crate) use fmt_options::FmtOptions;

mod settings;
pub(crate) use settings::FormattingSettings;

mod line;
pub(crate) use line::Line;

// Syntactic comment handling: comments are part of the AST (`Comments` slots
// in the grammar), so formatting renders them in place instead of threading a
// trivia queue. See .claude plan (WP2/WP3).
mod comment_placement;