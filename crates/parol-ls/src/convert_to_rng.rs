use crate::parol_ls_grammar_trait::*;
use crate::rng::Rng;

impl From<&ASTControl> for Rng {
    fn from(val: &ASTControl) -> Self {
        match val {
            ASTControl::CutOperator(cut_operator) => Self::from(&cut_operator.cut_operator),
            ASTControl::UserTypeDeclaration(user_type_declaration) => {
                Self::from(&user_type_declaration.user_type_declaration)
            }
            ASTControl::MemberNameASTControlOpt(member_with_user_type_opt) => {
                let member =
                    Self::from(&member_with_user_type_opt.member_name.identifier.identifier);
                member_with_user_type_opt.a_s_t_control_opt.as_ref().map_or(
                    member,
                    |ast_control_opt| {
                        member.extend(Self::from(&ast_control_opt.user_type_declaration))
                    },
                )
            }
        }
    }
}

impl From<&Alternation> for Rng {
    fn from(val: &Alternation) -> Self {
        Self::from_slice(&val.alternation_list)
    }
}

impl From<&AlternationList> for Rng {
    fn from(val: &AlternationList) -> Self {
        Self::from(&val.factor)
    }
}

impl From<&AlternationPart> for Rng {
    fn from(val: &AlternationPart) -> Self {
        Self::from(&val.alternation_separator.alternation_separator).extend(Self::from(
            &val.alternation,
        ))
    }
}

impl From<&AlternationsList> for Rng {
    fn from(val: &AlternationsList) -> Self {
        Self::from(&val.alternation_part)
    }
}

impl From<&Alternations> for Rng {
    fn from(val: &Alternations) -> Self {
        Self::from(&val.alternation).extend(Self::from_slice(&val.alternations_list))
    }
}

impl From<&CutOperator> for Rng {
    fn from(val: &CutOperator) -> Self {
        Self::from(&val.cut_operator)
    }
}

impl From<&Declaration> for Rng {
    fn from(val: &Declaration) -> Self {
        match val {
            Declaration::TitleDecl(title_decl) => {
                Self::from(&title_decl.title_decl.title_keyword.title_keyword).extend(
                    Self::from(&title_decl.title_decl.string),
                )
            }
            Declaration::CommentDecl(comment_decl) => {
                Self::from(&comment_decl.comment_decl.comment_keyword.comment_keyword).extend(
                    Self::from(&comment_decl.comment_decl.string),
                )
            }
            Declaration::UserTypeDecl(user_type_decl) => {
                Self::from(&user_type_decl.user_type_decl.user_type_keyword.user_type_keyword)
                    .extend(Self::from(&user_type_decl.user_type_decl.user_type_name))
            }
            Declaration::TTypeDecl(t_type_decl) => {
                Self::from(&t_type_decl.t_type_decl.t_type_keyword.t_type_keyword).extend(
                    Self::from(&t_type_decl.t_type_decl.t_type),
                )
            }
            Declaration::ScannerDirectives(scanner_directives) => {
                Self::from(&scanner_directives.scanner_directives)
            }
            Declaration::GrammarTypeDecl(grammar_type_decl) => {
                Self::from(
                    &grammar_type_decl.grammar_type_decl.grammar_type_keyword.grammar_type_keyword,
                )
                .extend(Self::from(&grammar_type_decl.grammar_type_decl.literal_string))
            }
            Declaration::NtTypeDecl(nt_type_decl) => Self::from(
                &nt_type_decl.nt_type_decl.nt_type_keyword.nt_type_keyword,
            )
            .extend(Self::from(&nt_type_decl.nt_type_decl.nt_type)),
        }
    }
}

impl From<&LiteralString> for Rng {
    fn from(val: &LiteralString) -> Self {
        Self::from(&val.literal_string)
    }
}

impl From<&LookAhead> for Rng {
    fn from(val: &LookAhead) -> Self {
        Self::from(&val.look_ahead_group).extend(Self::from(&val.token_literal))
    }
}

impl From<&LookAheadGroup> for Rng {
    fn from(val: &LookAheadGroup) -> Self {
        match val {
            LookAheadGroup::PositiveLookahead(look_ahead_group_positive_lookahead) => Self::from(
                &look_ahead_group_positive_lookahead
                    .positive_lookahead
                    .positive_lookahead,
            ),
            LookAheadGroup::NegativeLookahead(look_ahead_group_negative_lookahead) => Self::from(
                &look_ahead_group_negative_lookahead
                    .negative_lookahead
                    .negative_lookahead,
            ),
        }
    }
}

impl From<&DoubleColon> for Rng {
    fn from(val: &DoubleColon) -> Self {
        Self::from(&val.double_colon)
    }
}

impl From<&Factor> for Rng {
    fn from(val: &Factor) -> Self {
        match val {
            Factor::Group(group) => Self::from(&group.group),
            Factor::Repeat(repeat) => Self::from(&repeat.repeat),
            Factor::Optional(optional) => Self::from(&optional.optional),
            Factor::Symbol(symbol) => Self::from(&symbol.symbol),
        }
    }
}

impl From<&GrammarDefinition> for Rng {
    fn from(val: &GrammarDefinition) -> Self {
        Self::from(&val.section_separator).extend(Self::from_slice(
            &val.grammar_definition_list,
        ))
    }
}

impl From<&GrammarDefinitionList> for Rng {
    fn from(val: &GrammarDefinitionList) -> Self {
        Self::from(&val.grammar_element.production)
    }
}

impl From<&Group> for Rng {
    fn from(val: &Group) -> Self {
        Self::from(&val.l_paren).extend(Self::from(&val.r_paren))
    }
}

impl From<&Identifier> for Rng {
    fn from(val: &Identifier) -> Self {
        Self::from(&val.identifier)
    }
}

impl From<&NonTerminal> for Rng {
    fn from(val: &NonTerminal) -> Self {
        let rng = Self::from(&val.identifier.identifier);
        val.non_terminal_opt
            .as_ref()
            .map_or(rng, |non_terminal_opt| {
                rng.extend(Self::from(non_terminal_opt))
            })
    }
}

impl From<&NonTerminalOpt> for Rng {
    fn from(val: &NonTerminalOpt) -> Self {
        Self::from(&val.a_s_t_control)
    }
}

impl From<&Optional> for Rng {
    fn from(val: &Optional) -> Self {
        Self::from(&val.l_bracket).extend(Self::from(&val.r_bracket))
    }
}

impl From<&ParolLs> for Rng {
    fn from(val: &ParolLs) -> Self {
        // We want to ensure that the whole text is replaced with the newly formatted text.
        // Thus we extend the range to maximum.
        Self::from(&val.prolog)
            .extend(Self::from(&val.grammar_definition))
            .extend_to_end()
    }
}

impl From<&Production> for Rng {
    fn from(val: &Production) -> Self {
        Self::from(&val.production_l_h_s).extend(Self::from(&val.semicolon))
    }
}

impl From<&ProductionLHS> for Rng {
    fn from(val: &ProductionLHS) -> Self {
        Self::from(&val.identifier.identifier).extend(Self::from(&val.colon))
    }
}

impl From<&Prolog> for Rng {
    fn from(val: &Prolog) -> Self {
        Self::from(&val.start_declaration).extend(Self::from_slice(&val.prolog_list))
    }
}

impl From<&PrologList> for Rng {
    fn from(val: &PrologList) -> Self {
        Self::from(&val.prolog_element)
    }
}

impl From<&PrologElement> for Rng {
    fn from(val: &PrologElement) -> Self {
        match val {
            PrologElement::Declaration(declaration) => Self::from(&declaration.declaration),
            PrologElement::ScannerState(scanner_state) => Self::from(&scanner_state.scanner_state),
        }
    }
}

impl From<&Repeat> for Rng {
    fn from(val: &Repeat) -> Self {
        Self::from(&val.l_brace).extend(Self::from(&val.r_brace))
    }
}

impl From<&ScannerDirectives> for Rng {
    fn from(val: &ScannerDirectives) -> Self {
        match val {
            ScannerDirectives::LineCommentDecl(line_comment_decl) => {
                Self::from(
                    &line_comment_decl.line_comment_decl.line_comment_keyword.line_comment_keyword,
                )
                .extend(Self::from(&line_comment_decl.line_comment_decl.token_literal))
            }
            ScannerDirectives::BlockCommentDecl(block_comment_decl) => Self::from(
                &block_comment_decl.block_comment_decl.block_comment_keyword.block_comment_keyword,
            )
            .extend(Self::from(
                &block_comment_decl.block_comment_decl.token_literal0,
            )),
            ScannerDirectives::AutoNewlineOffDecl(auto_newline_off_decl) => {
                Self::from(
                    &auto_newline_off_decl.auto_newline_off_decl.auto_newline_off_keyword
                        .auto_newline_off_keyword,
                )
            }
            ScannerDirectives::AutoWsOffDecl(auto_ws_decl) => Self::from(
                &auto_ws_decl.auto_ws_off_decl.auto_ws_off_keyword.auto_ws_off_keyword,
            ),
            ScannerDirectives::SkipDecl(skip_decl) => {
                Self::from(&skip_decl.skip_decl.skip_keyword.skip_keyword).extend(Self::from(
                    &skip_decl.skip_decl.identifier_list,
                ))
            }
            ScannerDirectives::OnDecl(on_decl) => Self::from(
                &on_decl.on_decl.on_keyword.on_keyword,
            )
            .extend(Self::from(&on_decl.on_decl.scanner_state_directives)),
            ScannerDirectives::AllowUnmatchedDecl(allow_unmatched_decl) => {
                Self::from(
                    &allow_unmatched_decl.allow_unmatched_decl.allow_unmatched_keyword
                        .allow_unmatched_keyword,
                )
            }
        }
    }
}

impl From<&ScannerStateDirectives> for Rng {
    fn from(val: &ScannerStateDirectives) -> Self {
        match val {
            ScannerStateDirectives::EnterDecl(scanner_state_directives_enter_decl) => {
                let enter_decl = &scanner_state_directives_enter_decl.enter_decl;
                Self::from(&enter_decl.enter_keyword.enter_keyword).extend(Self::from(
                    &enter_decl.identifier.identifier,
                ))
            }
            ScannerStateDirectives::PushDecl(scanner_state_directives_push_decl) => {
                let push_decl = &scanner_state_directives_push_decl.push_decl;
                Self::from(&push_decl.push_keyword.push_keyword).extend(Self::from(
                    &push_decl.identifier.identifier,
                ))
            }
            ScannerStateDirectives::PopDecl(scanner_state_directives_pop_decl) => {
                Self::from(&scanner_state_directives_pop_decl.pop_decl.pop_keyword.pop_keyword)
            }
        }
    }
}

impl From<&ScannerState> for Rng {
    fn from(val: &ScannerState) -> Self {
        Self::from(&val.scanner_state_keyword.scanner_state_keyword).extend(Self::from(
            &val.r_brace,
        ))
    }
}

impl From<&ScannerStateList> for Rng {
    fn from(val: &ScannerStateList) -> Self {
        Self::from(&val.scanner_state_element)
    }
}

impl From<&SimpleToken> for Rng {
    fn from(val: &SimpleToken) -> Self {
        let rng = Self::from(&val.token_expression);
        val.simple_token_opt
            .as_ref()
            .map_or(rng, |simple_token_opt| {
                rng.extend(Self::from(simple_token_opt))
            })
    }
}

impl From<&SimpleTokenOpt> for Rng {
    fn from(val: &SimpleTokenOpt) -> Self {
        Self::from(&val.a_s_t_control)
    }
}

impl From<&StartDeclaration> for Rng {
    fn from(val: &StartDeclaration) -> Self {
        Self::from(&val.start_keyword.start_keyword).extend(Self::from(
            &val.identifier.identifier,
        ))
    }
}

impl From<&IdentifierList> for Rng {
    fn from(val: &IdentifierList) -> Self {
        let rng = Self::from(&val.identifier.identifier);
        val.identifier_list_list
            .last()
            .map_or(rng, |state_list_list| {
                rng.extend(Self::from(state_list_list))
            })
    }
}

impl From<&IdentifierListList> for Rng {
    fn from(val: &IdentifierListList) -> Self {
        Self::from(&val.comma).extend(Self::from(&val.identifier.identifier))
    }
}

impl From<&String> for Rng {
    fn from(val: &String) -> Self {
        (&val.string).into()
    }
}

impl From<&Symbol> for Rng {
    fn from(val: &Symbol) -> Self {
        match &val.symbol_kind {
            SymbolKind::NonTerminal(non_terminal) => {
                Self::from(&non_terminal.non_terminal.identifier.identifier)
            }
            SymbolKind::SimpleToken(simple_token) => Self::from(&simple_token.simple_token),
            SymbolKind::TokenWithStates(token_with_states) => {
                Self::from(&token_with_states.token_with_states)
            }
        }
    }
}

impl From<&TokenExpression> for Rng {
    fn from(val: &TokenExpression) -> Self {
        let rng = Self::from(&val.token_literal);
        val.token_expression_opt
            .as_ref()
            .map_or(rng, |lookahead| rng.extend(Self::from(lookahead)))
    }
}

impl From<&TokenExpressionOpt> for Rng {
    fn from(val: &TokenExpressionOpt) -> Self {
        Self::from(&val.look_ahead)
    }
}

impl From<&TokenLiteral> for Rng {
    fn from(val: &TokenLiteral) -> Self {
        match val {
            TokenLiteral::String(string) => Self::from(&string.string.string),
            TokenLiteral::LiteralString(literal_string) => {
                Self::from(&literal_string.literal_string.literal_string)
            }
            TokenLiteral::Regex(regex) => Self::from(&regex.regex.regex),
        }
    }
}

impl From<&TokenWithStates> for Rng {
    fn from(val: &TokenWithStates) -> Self {
        let rng = Self::from(&val.l_angle);
        val.token_with_states_opt.as_ref().map_or(
            rng.extend(Self::from(&val.token_expression)),
            |token_with_states| rng.extend(Self::from(token_with_states)),
        )
    }
}

impl From<&TokenWithStatesOpt> for Rng {
    fn from(val: &TokenWithStatesOpt) -> Self {
        Self::from(&val.a_s_t_control)
    }
}

impl From<&UserTypeDeclaration> for Rng {
    fn from(val: &UserTypeDeclaration) -> Self {
        Self::from(&val.colon).extend(Self::from(&val.user_type_name))
    }
}

impl From<&UserTypeName> for Rng {
    fn from(val: &UserTypeName) -> Self {
        let rng = Self::from(&val.identifier.identifier);
        val.user_type_name_list
            .last()
            .map_or(rng, |u| rng.extend(Self::from(u)))
    }
}

impl From<&UserTypeNameList> for Rng {
    fn from(val: &UserTypeNameList) -> Self {
        Self::from(&val.double_colon.double_colon).extend(Self::from(&val.identifier.identifier))
    }
}

// Punctuation and keyword wrappers each hold a single OwnedToken.

impl From<&SectionSeparator> for Rng {
    fn from(val: &SectionSeparator) -> Self {
        Self::from(&val.section_separator)
    }
}

impl From<&LParen> for Rng {
    fn from(val: &LParen) -> Self {
        Self::from(&val.l_paren)
    }
}

impl From<&RParen> for Rng {
    fn from(val: &RParen) -> Self {
        Self::from(&val.r_paren)
    }
}

impl From<&LBracket> for Rng {
    fn from(val: &LBracket) -> Self {
        Self::from(&val.l_bracket)
    }
}

impl From<&RBracket> for Rng {
    fn from(val: &RBracket) -> Self {
        Self::from(&val.r_bracket)
    }
}

impl From<&LBrace> for Rng {
    fn from(val: &LBrace) -> Self {
        Self::from(&val.l_brace)
    }
}

impl From<&RBrace> for Rng {
    fn from(val: &RBrace) -> Self {
        Self::from(&val.r_brace)
    }
}

impl From<&Semicolon> for Rng {
    fn from(val: &Semicolon) -> Self {
        Self::from(&val.semicolon)
    }
}

impl From<&Colon> for Rng {
    fn from(val: &Colon) -> Self {
        Self::from(&val.colon)
    }
}

impl From<&Comma> for Rng {
    fn from(val: &Comma) -> Self {
        Self::from(&val.comma)
    }
}

impl From<&Assign> for Rng {
    fn from(val: &Assign) -> Self {
        Self::from(&val.assign)
    }
}

impl From<&ScannerStateElement> for Rng {
    fn from(val: &ScannerStateElement) -> Self {
        Self::from(&val.scanner_directives)
    }
}

impl From<&LAngle> for Rng {
    fn from(val: &LAngle) -> Self {
        Self::from(&val.l_angle)
    }
}

impl From<&RAngle> for Rng {
    fn from(val: &RAngle) -> Self {
        Self::from(&val.r_angle)
    }
}