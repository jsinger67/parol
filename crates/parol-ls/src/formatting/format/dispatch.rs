use crate::parol_ls_grammar_trait::{Symbol, SymbolKind};

use super::super::fmt_options::FmtOptions;
use super::traits::Fmt;

pub(super) fn handle_symbol(symbol: &Symbol, options: &FmtOptions) -> String {
    match &symbol.symbol_kind {
        SymbolKind::NonTerminal(non_terminal) => non_terminal.non_terminal.txt(options, false),
        SymbolKind::SimpleToken(simple_token) => simple_token.simple_token.txt(options, false),
        SymbolKind::TokenWithStates(token_with_states) => token_with_states.token_with_states.txt(options, false),
    }
}