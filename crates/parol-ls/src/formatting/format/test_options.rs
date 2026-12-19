//! Inline characterization tests for individual formatting options.
//!
//! These replace the old "every input × every option folder" matrix: each
//! test exercises exactly one option dimension with a minimal grammar and a
//! concrete expected string, so a behavioral change in WP3 is attributable to
//! one option at a time (two-layer approach from the .claude plan).

use super::test::{format_grammar, parse_grammar};
use super::super::{
    FmtOptions,
    fmt_options::{LineEnd, Padding, Trimming},
};

const SMALL: &str = "%start Test\n%%\nTest: \"a\" | \"b\";\n";

const TWO_PRODS: &str = "%start Test\n%%\nTest: \"a\";\nOther: \"b\";\n";

const LONG_RHS: &str =
    "%start Test\n%%\nTest: \"aaaaaaa\" | \"bbbbbbb\" | \"ccccccc\" | \"ddddddd\";\n";

/// Every comment in this fixture sits in an AST slot that the formatter
/// renders in place (WP3): a line comment before `%title`, a trailing comment
/// after a user-type value, one between production name and colon, and two
/// inside the alternatives.
const COMMENTED: &str = "%start Test\n// own line comment before the title declaration\n%title \"Doc\"\n%user_type UserDefinedTypeName1 = SomeBase /* trailing-after-value */\n%%\nTest /* before-LHS */ : Sub /* mid-RHS-before-separator */ | Other /* before-semi */ ;\n";

fn options_for(f: impl FnOnce(&mut FmtOptions)) -> FmtOptions {
    let mut o = FmtOptions {
        empty_line_after_prod: true,
        prod_semicolon_on_nl: true,
        max_line_length: 100,
        padding: Padding::None,
        line_end: LineEnd::Unchanged,
        trimming: Trimming::Unchanged,
        nesting_depth: 0,
    };
    f(&mut o);
    o
}

fn fmt(input: &str, options: FmtOptions) -> String {
    let grammar = parse_grammar(input);
    format_grammar(&grammar, &options)
}

// ---------------------------------------------------------------------------
// Structural options
// ---------------------------------------------------------------------------

#[test]
fn semicolon_on_new_line_true() {
    assert_eq!(
        fmt(SMALL, options_for(|_| {})), // prod_semicolon_on_nl = true (default)
        "%start Test\n\n%%\n\nTest: \"a\" | \"b\"\n    ;\n",
    );
}

#[test]
fn semicolon_on_new_line_false() {
    assert_eq!(
        fmt(SMALL, options_for(|o| o.prod_semicolon_on_nl = false)),
        "%start Test\n\n%%\n\nTest: \"a\" | \"b\";\n",
    );
}

#[test]
fn empty_line_after_prod_true() {
    assert_eq!(
        fmt(TWO_PRODS, options_for(|_| {})),
        "%start Test\n\n%%\n\nTest: \"a\"\n    ;\n\nOther\n    : \"b\"\n    ;\n",
    );
}

#[test]
fn empty_line_after_prod_false() {
    assert_eq!(
        fmt(TWO_PRODS, options_for(|o| o.empty_line_after_prod = false)),
        // No trailing newline with this option set (the prolog list ends
        // right after the last production).
        "%start Test\n\n%%\n\nTest: \"a\"\n    ;\nOther\n    : \"b\"\n    ;",
    );
}

#[test]
fn short_rhs_collapses_to_single_line() {
    assert_eq!(
        fmt(LONG_RHS, options_for(|_| {})), // max_line_length = 100
        "%start Test\n\n%%\n\nTest: \"aaaaaaa\" | \"bbbbbbb\" | \"ccccccc\" | \"ddddddd\"\n    ;\n",
    );
}

#[test]
fn long_rhs_splits_alternations() {
    assert_eq!(
        fmt(LONG_RHS, options_for(|o| o.max_line_length = 40)),
        "%start Test\n\n%%\n\nTest: \"aaaaaaa\"\n    | \"bbbbbbb\"\n    | \"ccccccc\"\n    | \"ddddddd\"\n    ;\n",
    );
}

// ---------------------------------------------------------------------------
// Comment rendering options (line_end / padding / trimming)
//
// Characterization of the slot-driven formatter (WP3): every comment occupies
// its own syntactic slot and is rendered in place. Line comments are
// normalized to a trailing newline; `LineEnd` variants reflow layouts around
// them. Slot padding/trimming is fixed by the formatter's attachment rules
// (left-padded slots), so padding/trimming options have no visible effect on
// this fixture — they are anchored here so that any change is deliberate.
// ---------------------------------------------------------------------------

const DEFAULT_RENDER: &str = "%start Test // own line comment before the title declaration\n%title \"Doc\"\n%user_type UserDefinedTypeName1 = SomeBase /* trailing-after-value */\n\n%%\n\nTest /* before-LHS */\n    : Sub /* mid-RHS-before-separator */\n    | Other /* before-semi */\n    ;\n";

#[test]
fn commented_default() {
    assert_eq!(fmt(COMMENTED, options_for(|_| {})), DEFAULT_RENDER);
}

/// `ForceSingleNewline` normalizes every rendered comment block to end with
/// exactly one newline; line comments therefore no longer glue onto the
/// following declaration.
#[test]
fn commented_force_single_newline() {
    assert_eq!(
        fmt(
            COMMENTED,
            options_for(|o| o.line_end = LineEnd::ForceSingleNewline),
        ),
        "%start Test // own line comment before the title declaration\n%title \"Doc\"\n%user_type UserDefinedTypeName1 = SomeBase /* trailing-after-value */\n\n%%\n\nTest /* before-LHS */\n\n    : Sub /* mid-RHS-before-separator */\n    | Other /* before-semi */\n    ;\n",
    );
}

#[test]
fn commented_force_add() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.line_end = LineEnd::ForceAdd)),
        "%start Test // own line comment before the title declaration\n%title \"Doc\"\n%user_type UserDefinedTypeName1 = SomeBase /* trailing-after-value */\n\n%%\n\nTest /* before-LHS */\n\n    : Sub /* mid-RHS-before-separator */\n    | Other /* before-semi */\n    ;\n",
    );
}

#[test]
fn commented_force_remove() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.line_end = LineEnd::ForceRemove)),
        DEFAULT_RENDER,
    );
}

#[test]
fn commented_padding_left() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.padding = Padding::Left)),
        DEFAULT_RENDER,
    );
}

#[test]
fn commented_padding_right() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.padding = Padding::Right)),
        DEFAULT_RENDER,
    );
}

#[test]
fn commented_padding_both() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.padding = Padding::Both)),
        DEFAULT_RENDER,
    );
}

#[test]
fn commented_trimming_trim_left() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.trimming = Trimming::TrimLeft)),
        DEFAULT_RENDER,
    );
}

#[test]
fn commented_trimming_trim_right() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.trimming = Trimming::TrimRight)),
        DEFAULT_RENDER,
    );
}

#[test]
fn commented_trimming_trim() {
    assert_eq!(
        fmt(COMMENTED, options_for(|o| o.trimming = Trimming::Trim)),
        DEFAULT_RENDER,
    );
}

// ---------------------------------------------------------------------------
// Trailing comments after the production semicolon (position-based rule)
//
// Same line as the semicolon => attached to that line. Own line => formatted
// like the leading comment of the next production (its own line block; with
// `empty_line_after_prod` the separation is an empty line).
// ---------------------------------------------------------------------------

const TRAILING_ATTACHED: &str = "%start G\n%%\nG: A; // note about G\nA: \"a\";\n";

const TRAILING_OWN_LINE: &str = "%start G\n%%\nG: A;\n// note about G\nA: \"a\";\n";

#[test]
fn trailing_comment_same_line_as_semicolon_stays_attached() {
    assert_eq!(
        fmt(TRAILING_ATTACHED, options_for(|_| {})),
        "%start G\n\n%%\n\nG   : A\n    ; // note about G\n\nA   : \"a\"\n    ;\n",
    );
}

#[test]
fn trailing_comment_on_own_line_becomes_leading_comment_of_next_production() {
    assert_eq!(
        fmt(TRAILING_OWN_LINE, options_for(|_| {})),
        "%start G\n\n%%\n\nG   : A\n    ;\n\n// note about G\nA   : \"a\"\n    ;\n",
    );
}

#[test]
fn trailing_comment_on_own_line_without_empty_line_option() {
    assert_eq!(
        fmt(
            TRAILING_OWN_LINE,
            options_for(|o| o.empty_line_after_prod = false),
        ),
        "%start G\n\n%%\n\nG   : A\n    ;\n// note about G\nA   : \"a\"\n    ;",
    );
}

#[test]
fn trailing_comment_position_rule_is_stable_on_reparse() {
    // Reformatting the own-line output must not move the comment (it stays on
    // its own line, so the rule picks the same branch again).
    let first = fmt(TRAILING_OWN_LINE, options_for(|_| {}));
    let grammar = parse_grammar(&first);
    let second = format_grammar(&grammar, &options_for(|_| {}));
    assert_eq!(first, second);

    // Same for the attached variant.
    let first = fmt(TRAILING_ATTACHED, options_for(|_| {}));
    let grammar = parse_grammar(&first);
    let second = format_grammar(&grammar, &options_for(|_| {}));
    assert_eq!(first, second);
}

// ---------------------------------------------------------------------------
// Comment slots immediately before literal separators
// ---------------------------------------------------------------------------

/// Format with default options and assert that the result is stable: it must
/// re-parse, and formatting it once more must yield exactly the same text.
fn fmt_stably(input: &str) -> String {
    let first = fmt(input, options_for(|_| {}));
    let grammar = parse_grammar(&first); // formatted output must re-parse
    let second = format_grammar(&grammar, &options_for(|_| {}));
    assert_eq!(first, second, "formatted output is not stable on re-parse");
    first
}

/// A line comment between `%scanner` name and `{` closes its own line; the
/// brace must then start at column 0 of the next line instead of getting a
/// stray leading space after the comment.
#[test]
fn scanner_line_comment_moves_brace_below_name() {
    let input = "%start Sc\n%scanner WS // note\n{\n    %auto_ws_off\n}\n%%\nSc: \"x\";\n";
    assert_eq!(
        fmt_stably(input),
        "%start Sc\n\n%scanner WS // note\n{\n    %auto_ws_off\n}\n\n%%\n\nSc  : \"x\"\n    ;\n",
    );
}

/// A line comment in the state-list slot before `>` has no literal separator
/// of its own, so the comment's trailing newline already moves `>` to the next
/// line at column 0; this test pins that shape (and its reparse stability).
#[test]
fn state_list_line_comment_moves_angle_below() {
    let input = "%start G\n%%\nG: Token;\nToken: <INITIAL // note\n> \"x\";\n";
    assert_eq!(
        fmt_stably(input),
        "%start G\n\n%%\n\nG   : Token\n    ;\n\nToken\n    : <INITIAL // note\n>\"x\"\n    ;\n",
    );
}

/// A line comment right after the production colon closes its own line; the
/// alternatives then continue on the next line with the standard 4-space
/// indent instead of starting at column 1.
#[test]
fn production_colon_line_comment_indents_alternatives() {
    let input = "%start G\n%%\nG : // note\nA \"a\";\nA: \"a\";\n";
    assert_eq!(
        fmt_stably(input),
        "%start G\n\n%%\n\nG   : // note\n    A \"a\"\n    ;\n\nA   : \"a\"\n    ;\n",
    );
}

// ---------------------------------------------------------------------------
// Line-ending handling
// ---------------------------------------------------------------------------

/// A CRLF input document must parse and format to content-wise identical
/// output as its LF counterpart, and formatting stays stable across two
/// passes. The tokenizer/parser normalizes `\r\n` to `\n`, so the formatter
/// never re-introduces carriage returns — `LineEnd::Unchanged` therefore
/// means "leave token-internal newlines alone", not "emit CRLF". (The corpus
/// golden `crlf_single_alternation.par` covers the same invariant at file
/// level; this test pins it inline without the harness normalization.)
#[test]
fn crlf_input_formats_identically_to_lf() {
    use super::traits::Fmt;

    let input_lf = "%start G\n// note\n%%\nG: A;\nA: \"a\";\n";
    let input_crlf = input_lf.replace('\n', "\r\n");

    let options = options_for(|_| {});
    let grammar = parse_grammar(&input_crlf);
    let formatted = grammar
        .grammar
        .as_ref()
        .expect("parsed grammar")
        .txt(&options, false);

    let lf_formatted = fmt(input_lf, options_for(|_| {}));
    assert_eq!(formatted.replace("\r\n", "\n"), lf_formatted);

    // Idempotent under CRLF: reformatting the formatted output changes nothing.
    let grammar2 = parse_grammar(&formatted);
    let second = grammar2
        .grammar
        .as_ref()
        .expect("parsed grammar")
        .txt(&options, false);
    assert_eq!(formatted, second);
}

// ---------------------------------------------------------------------------
// Invariants over the full golden corpus
// ---------------------------------------------------------------------------

/// Formatting is idempotent: `format(parse(format(x))) == format(x)` for
/// every input in data/input. This guards against layout instability across
/// option combinations without asserting any concrete output text.
#[test]
fn formatting_is_idempotent_for_all_inputs() {
    let input_folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/input");
    let variants: Vec<(&str, FmtOptions)> = vec![
        ("default", options_for(|_| {})),
        (
            "semicol_on_nl_false",
            options_for(|o| o.prod_semicolon_on_nl = false),
        ),
        (
            "no_empty_line_after_prod",
            options_for(|o| o.empty_line_after_prod = false),
        ),
    ];

    let mut checked = 0;
    for entry in std::fs::read_dir(&input_folder).unwrap().flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("par") {
            continue;
        }
        let input = std::fs::read_to_string(&path).unwrap();
        for (variant, options) in &variants {
            let first = fmt(&input, options.clone());
            let grammar = parse_grammar(&first); // formatter output must re-parse
            let second = format_grammar(&grammar, options);
            assert_eq!(
                first, second,
                "formatting not idempotent for {} (variant {})",
                path.display(),
                variant,
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no input files found in data/input");
}

/// Debug utility: dumps current output of the COMMENTED fixture for every
/// comment-related option. Run with
/// `cargo test -p parol-ls --bin parol-ls dump_commented -- --ignored --nocapture`.
#[test]
#[ignore = "debug dump only"]
fn dump_commented() {
    macro_rules! dump_case {
        ($name:expr, $f:expr) => {
            println!("===== BEGIN {} =====", $name);
            print!("{}", fmt(COMMENTED, options_for($f)));
            println!("===== END {} =====", $name);
        };
    }

    dump_case!("default", |_| {});
    dump_case!("force_single_newline", |o| o.line_end = LineEnd::ForceSingleNewline);
    dump_case!("force_add", |o| o.line_end = LineEnd::ForceAdd);
    dump_case!("force_remove", |o| o.line_end = LineEnd::ForceRemove);
    dump_case!("padding_left", |o| o.padding = Padding::Left);
    dump_case!("padding_right", |o| o.padding = Padding::Right);
    dump_case!("padding_both", |o| o.padding = Padding::Both);
    dump_case!("trimming_trim_left", |o| o.trimming = Trimming::TrimLeft);
    dump_case!("trimming_trim_right", |o| o.trimming = Trimming::TrimRight);
    dump_case!("trimming_trim", |o| o.trimming = Trimming::Trim);
}
