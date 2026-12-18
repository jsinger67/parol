use lsp_types::{Range, TextEdit};

use crate::{parol_ls_grammar_trait::ParolLs, rng::Rng};

use super::traits::{Fmt, Format};

impl Format for &ParolLs {
    fn format(&self, options: &lsp_types::FormattingOptions) -> Vec<TextEdit> {
        let range = Rng::new(Range::default()).extend_to_end().0;
        let fmt_options = options.into();
        let new_text = self.txt(&fmt_options, false);
        vec![TextEdit { range, new_text }]
    }
}