use crate::parol_ls_grammar_trait::{
    IdentifierList, IdentifierListList, StartDeclaration, UserTypeDeclaration, UserTypeName,
};

use super::super::fmt_options::FmtOptions;
use super::helpers::{render_slot_left, render_slot_or_space};
use super::traits::Fmt;

impl Fmt for StartDeclaration {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        // Slot between `%start` and the grammar name.
        let between = render_slot_or_space(&self.comments, options);
        // Trailing slot after the grammar name: left-padded so a same-line
        // comment keeps its separating space (golden: `%start Scanners // LC1`).
        let trailing = render_slot_left(&self.comments0, options);
        format!(
            "{}{}{}{}",
            self.start_keyword, between, self.identifier.txt(options, false), trailing,
        )
    }
}

impl Fmt for IdentifierList {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        let mut acc = self.identifier.txt(options, false);
        for item in &self.identifier_list_list {
            acc.push_str(&item.txt(options, false));
        }
        acc
    }
}

impl Fmt for IdentifierListList {
    fn txt(&self, options: &FmtOptions, _prev_ends_nl: bool) -> String {
        // Slot between the comma and the next identifier; empty slots fall
        // back to the plain ", " separator of the former formatter.
        let between = render_slot_or_space(&self.comments, options);
        format!("{}{}{}", self.comma, between, self.identifier.txt(options, false))
    }
}

impl Fmt for crate::parol_ls_grammar_trait::String {
    fn txt(&self, _options: &FmtOptions, _prev_ends_nl: bool) -> String {
        self.string.text().to_string()
    }
}

impl Fmt for UserTypeDeclaration {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let user_type_name = self.user_type_name.txt(options, prev_ends_nl);
        format!("{} {}", self.colon, user_type_name)
    }
}

impl Fmt for UserTypeName {
    fn txt(&self, options: &FmtOptions, prev_ends_nl: bool) -> String {
        let mut acc = self.identifier.txt(options, prev_ends_nl);
        for item in &self.user_type_name_list {
            acc.push_str(&item.txt(options, false));
        }
        acc
    }
}