use crate::{
    parol_ls_grammar_trait::{
        ASTControl, Alternation, AlternationList, Alternations, AlternationsList, Factor,
        GrammarDefinition, Group, LookAhead, NonTerminal, NonTerminalOpt, Optional, ParolLs,
        Repeat, Symbol,
    },
    utils::RX_NEW_LINE,
};

use super::super::fmt_options::FmtOptions;
use super::super::{line::Line, comment_placement::render_slot};
use super::dispatch::handle_symbol;
use super::helpers::{
    render_slot_left, render_slot_or_space, render_slot_unclosed, slot_is_empty,
    slot_options_force_single_newline,
};
use super::production_fmt::{trailing_comment_mode, TrailingCommentMode};
use super::traits::Fmt;

const START_LINE_OFFSET: usize = 6;

fn normalize_to_single_line(text: &str) -> String {
    text.replace("\n    | ", " | ")
        .replace("\n      ", " ")
        .replace('\n', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn rhs_exceeds_max_line_length(options: &FmtOptions, rhs: &str) -> bool {
    START_LINE_OFFSET + rhs.len() > options.max_line_length
}

impl Fmt for ASTControl {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        match self {
            ASTControl::CutOperator(_) => "^".to_string(),
            ASTControl::UserTypeDeclaration(user_type_declaration) => {
                user_type_declaration.user_type_declaration.txt(options, prev_ends_nl)
            }
            ASTControl::MemberNameASTControlOpt(member_with_user_type_opt) => {
                let member_name = member_with_user_type_opt.member_name.identifier.txt(options, false);
                let ast_control_opt = if let Some(ast_control_opt) = &member_with_user_type_opt.a_s_t_control_opt {
                    ast_control_opt.user_type_declaration.txt(options, false)
                } else {
                    String::default()
                };
                format!("@{member_name}{ast_control_opt}")
            }
        }
    }
}

impl Fmt for Alternation {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        let split_top_level_alternatives = options.nesting_depth <= 1;
        let next_option = options.clone().next_depth();
        let mut alternation_str = String::new();
        for e in &self.alternation_list {
            let next_part = e.txt(&next_option, false);
            if split_top_level_alternatives && !alternation_str.is_empty() {
                let lines: Vec<&str> = RX_NEW_LINE.split(&alternation_str).collect();
                if lines.len() > 1 && lines.last().unwrap().is_empty() {
                    // A line comment ended the previous line — continuation
                    // gets the 6-space indent.
                    alternation_str.push_str("      ");
                } else if lines.len() > 1 {
                    if lines.last().unwrap().len() + next_part.len() > options.max_line_length {
                        alternation_str.push_str("\n      ");
                    }
                } else if START_LINE_OFFSET + alternation_str.len() + next_part.len()
                    > options.max_line_length
                {
                    alternation_str.push_str("\n      ");
                }
            }

            if !alternation_str.is_empty()
                && !Line::ends_with_nl(&alternation_str)
                && !Line::ends_with_space(&alternation_str)
            {
                alternation_str.push(' ');
            }
            alternation_str.push_str(&next_part);
        }
        if split_top_level_alternatives && !Line::ends_with_nl(&alternation_str) {
            alternation_str.push('\n');
        }
        alternation_str
    }
}

impl Fmt for AlternationList {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let factor = self.factor.txt(options, prev_ends_nl);
        // Trailing slot of an alternative (e.g. `A B // Comment1`): left-padded
        // so the comment stays attached with its separating space; a line
        // comment forces exactly one newline here (golden tests).
        format!("{factor}{}", render_slot_left(&self.comments, options))
    }
}

impl Fmt for Alternations {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        let mut all_alternations_str = self.alternation.txt(options, false);
        for a in &self.alternations_list {
            all_alternations_str.push_str(&a.txt(options, false));
        }
        if options.nesting_depth <= 1
            && !all_alternations_str.contains("//")
            && !all_alternations_str.contains("/*")
        {
            let single_line_rhs = normalize_to_single_line(&all_alternations_str);
            if !rhs_exceeds_max_line_length(options, &single_line_rhs) {
                return single_line_rhs;
            }
        }
        all_alternations_str
    }
}

impl Fmt for AlternationsList {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        let part = &self.alternation_part;
        let left_padding = if options.nesting_depth <= 1 { "    " } else { " " };
        // Slot between `|` and the alternation; an empty slot yields the old
        // single separator space.
        let slot = render_slot_or_space(&part.comments, options);
        format!(
            "{left_padding}{}{slot}{}",
            part.alternation_separator,
            part.alternation.txt(options, false),
        )
    }
}

impl Fmt for Factor {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let next_depth_option = options.clone().next_depth();
        match self {
            Factor::Group(g) => g.group.txt(&next_depth_option, prev_ends_nl),
            Factor::Repeat(r) => r.repeat.txt(&next_depth_option, prev_ends_nl),
            Factor::Optional(o) => o.optional.txt(&next_depth_option, prev_ends_nl),
            Factor::Symbol(s) => handle_symbol(&s.symbol, options),
        }
    }
}

impl Fmt for GrammarDefinition {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        let section_separator = self.section_separator.section_separator.text().to_string();
        // Slot right after `%%`. Rendered as its own line block (leading comment
        // of the first production): one newline closes the empty golden-style
        // separator line, and the block's forced trailing newline lets the
        // first production skip its own leading separator.
        let slot = if slot_is_empty(&self.comments) {
            String::new()
        } else {
            let core = render_slot_unclosed(&self.comments, options);
            format!("\n{core}\n")
        };

        // Threading: a production whose trailing comment was rendered as an
        // own-line block already closes its line — the next production must
        // not add another leading separator (golden list-exp).
        let mut prev_ends_nl = !slot.is_empty();
        let mut grammar_definition_list_str = String::new();
        for p in &self.grammar_definition_list {
            grammar_definition_list_str.push_str(
                &p.grammar_element.production.txt(options, prev_ends_nl),
            );
            prev_ends_nl = matches!(
                trailing_comment_mode(&p.grammar_element.production),
                TrailingCommentMode::OwnLine
            );
        }
        format!("\n{section_separator}\n{slot}{grammar_definition_list_str}")
    }
}

impl Fmt for Group {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let alternations_str = self.alternations.txt(options, prev_ends_nl);
        let single_line_alternations = normalize_to_single_line(&alternations_str);
        let group_rhs = format!("( {single_line_alternations} )");
        let split_group_alternatives = options.nesting_depth == 2
            && !self.alternations.alternations_list.is_empty()
            && !alternations_str.contains('\n')
            && rhs_exceeds_max_line_length(options, &group_rhs);
        let alternations_str = if split_group_alternatives {
            alternations_str.replace(" | ", "\n    | ")
        } else {
            alternations_str
        };
        let sep = if Line::ends_with_space(&alternations_str) { "" } else { " " };
        // Slot after `(`: left-padded; the literal space below keeps the
        // empty-slot layout identical to the old formatter.
        format!(
            "{}{} {}{}{}",
            self.l_paren,
            render_slot_left(&self.comments, options),
            alternations_str,
            sep,
            self.r_paren,
        )
    }
}

impl Fmt for LookAhead {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let look_ahead_group_str = self.look_ahead_group.txt(options, prev_ends_nl);
        let token_literal_str = self.token_literal.txt(options, false);
        format!("{look_ahead_group_str}{token_literal_str}")
    }
}

impl Fmt for NonTerminal {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let ast_control_str = if let Some(non_terminal_opt) = self.non_terminal_opt.as_ref() {
            non_terminal_opt.txt(options, false)
        } else {
            String::default()
        };
        // Comments before a symbol are rendered by the preceding alternative's
        // trailing slot (with its continuation indent), not here.
        format!("{}{}", self.identifier.txt(options, prev_ends_nl), ast_control_str)
    }
}

impl Fmt for NonTerminalOpt {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        self.a_s_t_control.txt(options, prev_ends_nl)
    }
}

impl Fmt for Optional {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let alternations_str = self.alternations.txt(options, prev_ends_nl);
        let single_line_alternations = normalize_to_single_line(&alternations_str);
        let optional_rhs = format!("[ {single_line_alternations} ]");
        let split_optional_alternatives = options.nesting_depth == 2
            && !self.alternations.alternations_list.is_empty()
            && !alternations_str.contains('\n')
            && rhs_exceeds_max_line_length(options, &optional_rhs);
        let alternations_str = if split_optional_alternatives {
            alternations_str.replace(" | ", "\n    | ")
        } else {
            alternations_str
        };
        let sep = if Line::ends_with_space(&alternations_str) { "" } else { " " };
        format!(
            "{}{} {}{}{}",
            self.l_bracket,
            render_slot_left(&self.comments, options),
            alternations_str,
            sep,
            self.r_bracket,
        )
    }
}

impl Fmt for ParolLs {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        // File-start slot: comments keep their own line (former
        // comment_opts_force_single_newline behavior).
        let header_comments = render_slot(&self.comments, &slot_options_force_single_newline(options));
        let prolog = self.prolog.txt(options, false);
        let nl_opt = if Line::ends_with_nl(&prolog) { "" } else { "\n" };
        let grammar_definition = self.grammar_definition.txt(options, false);
        format!("{header_comments}{prolog}{nl_opt}{grammar_definition}")
    }
}

impl Fmt for Repeat {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let alternations_str = self.alternations.txt(options, prev_ends_nl);
        let single_line_alternations = normalize_to_single_line(&alternations_str);
        let repeat_rhs = format!("{{ {single_line_alternations} }}");
        let split_repeat_alternatives = options.nesting_depth == 2
            && !self.alternations.alternations_list.is_empty()
            && !alternations_str.contains('\n')
            && rhs_exceeds_max_line_length(options, &repeat_rhs);
        let alternations_str = if split_repeat_alternatives {
            alternations_str.replace(" | ", "\n    | ")
        } else {
            alternations_str
        };
        let sep = if Line::ends_with_space(&alternations_str) { "" } else { " " };
        format!(
            "{}{} {}{}{}",
            self.l_brace,
            render_slot_left(&self.comments, options),
            alternations_str,
            sep,
            self.r_brace,
        )
    }
}

impl Fmt for Symbol {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        handle_symbol(self, options)
    }
}