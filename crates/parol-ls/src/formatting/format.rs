mod declaration_fmt;
mod dispatch;
mod entry_user_fmt;
mod format_impl;
mod grammar_core_fmt;
mod helpers;

mod production_fmt;
mod prolog_fmt;
mod scalar_fmt;
mod scanner_fmt;
mod scanner_state_fmt;
mod token_expr_fmt;
mod traits;

pub(crate) use traits::Format;
#[cfg(test)]
pub(crate) mod test;
#[cfg(test)]
mod test_options;
