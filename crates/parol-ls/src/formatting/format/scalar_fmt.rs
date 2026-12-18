use crate::parol_ls_grammar_trait::{
    DoubleColon, Identifier, LiteralString, LookAheadGroup, Regex, TokenLiteral, UserTypeNameList,
};

use super::super::fmt_options::FmtOptions;
use super::traits::Fmt;

impl Fmt for DoubleColon {
    fn txt(&self, _options: &FmtOptions, _prev_ends_nl: bool) -> String {
        self.double_colon.text().to_string()
    }
}

impl Fmt for Identifier {
    fn txt(&self, _options: &FmtOptions, _prev_ends_nl: bool) -> String {
        self.identifier.text().to_string()
    }
}

impl Fmt for LiteralString {
    fn txt(&self, _options: &FmtOptions, _prev_ends_nl: bool) -> String {
        self.literal_string.text().to_string()
    }
}

impl Fmt for LookAheadGroup {
    fn txt(&self, _options: &FmtOptions, _prev_ends_nl: bool) -> String {
        match self {
            LookAheadGroup::PositiveLookahead(look_ahead_group_positive_lookahead) => {
                look_ahead_group_positive_lookahead
                    .positive_lookahead
                    .positive_lookahead
                    .text()
            }
            LookAheadGroup::NegativeLookahead(look_ahead_group_negative_lookahead) => {
                look_ahead_group_negative_lookahead
                    .negative_lookahead
                    .negative_lookahead
                    .text()
            }
        }
        .to_string()
    }
}

impl Fmt for Regex {
    fn txt(&self, _options: &FmtOptions, _prev_ends_nl: bool) -> String {
        self.regex.text().to_string()
    }
}

impl Fmt for TokenLiteral {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        match self {
            TokenLiteral::String(s) => s.string.txt(options, prev_ends_nl),
            TokenLiteral::LiteralString(l) => l.literal_string.txt(options, prev_ends_nl),
            TokenLiteral::Regex(r) => r.regex.txt(options, prev_ends_nl),
        }
    }
}

impl Fmt for UserTypeNameList {
    fn txt(&self, _options: &FmtOptions, _prev_ends_nl: bool) -> String {
        format!(
            "{}{}",
            self.double_colon.double_colon.text(),
            self.identifier.txt(_options, _prev_ends_nl),
        )
    }
}