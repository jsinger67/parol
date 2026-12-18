use crate::parol_ls_grammar_trait::{
    SimpleToken, SimpleTokenOpt, TokenExpression, TokenExpressionOpt, TokenWithStates,
    TokenWithStatesOpt,
};

use super::super::fmt_options::FmtOptions;
use super::helpers::render_slot_left;
use super::traits::Fmt;

impl Fmt for SimpleToken {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let token_expression = self.token_expression.txt(options, prev_ends_nl);
        let simple_token_opt = if let Some(opt) = self.simple_token_opt.as_ref() {
            opt.txt(options, false)
        } else {
            String::default()
        };
        format!("{token_expression}{simple_token_opt}")
    }
}

impl Fmt for SimpleTokenOpt {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        self.a_s_t_control.txt(options, prev_ends_nl)
    }
}

impl Fmt for TokenExpression {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let token_literal = self.token_literal.txt(options, prev_ends_nl);
        let token_expression_opt = if let Some(opt) = self.token_expression_opt.as_ref() {
            opt.txt(options, false)
        } else {
            String::default()
        };
        format!("{token_literal}{token_expression_opt}")
    }
}

impl Fmt for TokenExpressionOpt {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        self.look_ahead.txt(options, false).to_string()
    }
}

impl Fmt for TokenWithStates {
    /// `<INITIAL, Esc>"xxx"` — the former formatter trimmed the joined state
    /// list. Slots render with left padding: empty slots keep the old
    /// bracket-hugging layout (`<INITIAL, Esc>`), an actual comment gets its
    /// separating space (no golden coverage yet).
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let mut state_list = self.identifier_list.txt(options, prev_ends_nl);
        state_list.truncate(state_list.trim_end().len());
        let slot_before_list = render_slot_left(&self.comments, options);
        let slot_after_list = render_slot_left(&self.comments0, options);
        let token_literal = self.token_expression.txt(options, false);
        let token_with_states_opt = if let Some(opt) = self.token_with_states_opt.as_ref() {
            opt.txt(options, false)
        } else {
            String::default()
        };
        let mut out = self.l_angle.to_string();
        out.push_str(&slot_before_list);
        out.push_str(&state_list);
        out.push_str(&slot_after_list);
        out.push_str(&self.r_angle.to_string());
        out.push_str(&token_literal);
        out.push_str(&token_with_states_opt);
        out
    }
}

impl Fmt for TokenWithStatesOpt {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        self.a_s_t_control.txt(options, prev_ends_nl)
    }
}