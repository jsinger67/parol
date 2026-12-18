use std::{ffi::OsStr, fs};

use parol_runtime::Report;

use super::traits::Fmt;
use crate::{
    formatting::{
        FmtOptions,
        fmt_options::{LineEnd, Padding, Trimming},
    },
    parol_ls_grammar::ParolLsGrammar,
    parol_ls_parser::parse,
    utils::RX_NEW_LINE,
};

struct LsErrorReporter;
impl Report for LsErrorReporter {}

const INPUT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/input");
const ACTUAL_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/actual");

// Use this to skip certain tests if they are not ready yet
const SKIP_LIST: &[&str] = &[]; //&["complex1.par"];

// Use this if you only want to debug a view tests
const SELECTED_TESTS: &[&str] = &[]; //&["single_group.par"];

/// The canonical layout-suite configuration. Formatting options are covered
/// individually by inline characterization tests in [`super::test_options`]
/// instead of a full input × options matrix (see .claude plan WP4).
const DEFAULT_OPTIONS: FmtOptions = FmtOptions {
    empty_line_after_prod: true,
    prod_semicolon_on_nl: true,
    max_line_length: 100,
    padding: Padding::None,
    line_end: LineEnd::Unchanged,
    trimming: Trimming::Unchanged,
    nesting_depth: 0,
};

const EXPECTED_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/expected/options_default");

/// Parses `input` with the LS grammar and returns the document state.
pub(crate) fn parse_grammar(input: &str) -> ParolLsGrammar {
    let mut grammar = ParolLsGrammar::new();
    let path = std::path::Path::new("test.par");
    if let Err(e) = parse(input, path, &mut grammar) {
        LsErrorReporter::report_error(&e, path).unwrap();
        panic!("Parsing failed: {e:?}");
    }
    grammar
}

/// Formats a parsed document and normalizes line endings for comparison.
pub(crate) fn format_grammar(grammar: &ParolLsGrammar, options: &FmtOptions) -> String {
    let grammar_node = grammar.grammar.as_ref().expect("parsed grammar");
    RX_NEW_LINE.replace_all(&grammar_node.txt(options, false), "\n").to_string()
}

#[test]
// #[ignore = "Not ready yet"]
fn test_formatting() {
    let mut error_count = 0;
    let mut tests_run = 0;

    eprintln!("from folder {INPUT_FOLDER}:");
    for entry in std::path::Path::new(INPUT_FOLDER)
        .read_dir()
        .unwrap()
        .flatten()
    {
        if skip_test(&entry.file_name()) {
            continue;
        }
        if entry.path().extension().unwrap().to_str().unwrap() == "par" {
            eprintln!("\nParsing {}...", entry.path().display());
            let expected_sub_folder = EXPECTED_FOLDER;
            let actual_sub_folder = "options_default";
            if !process_single_file(entry.file_name().as_os_str(), &DEFAULT_OPTIONS, expected_sub_folder, actual_sub_folder)
            {
                error_count += 1;
            }
            tests_run += 1;
        }
    }
    eprintln!("Found {error_count} formatting error(s) in {tests_run} tests.");
    assert_eq!(0, error_count);
}

fn process_single_file(
    file_name: &OsStr,
    fmt_options: &FmtOptions,
    expected_folder: &str,
    actual_folder: &str,
) -> bool {
    let mut input_file = std::path::PathBuf::from(INPUT_FOLDER);
    input_file.push(file_name);
    let input_grammar = fs::read_to_string(input_file.clone()).unwrap();
    let grammar = parse_grammar(&input_grammar);

    // We generate the new formatting by calling Fmt::txt()
    let formatted_grammar = format_grammar(&grammar, fmt_options);

    let mut actual_file = std::path::PathBuf::from(ACTUAL_FOLDER);
    actual_file.push(actual_folder);
    fs::DirBuilder::new().recursive(true).create(actual_file.clone()).unwrap();
    // Only to support debugging we write out the currently generated source
    actual_file.push(file_name);
    fs::write(actual_file, formatted_grammar.clone()).unwrap();

    let mut expected_file = std::path::PathBuf::from(expected_folder);
    expected_file.push(file_name);
    eprintln!("expected_file: '{}'", expected_file.display());
    let expected_format = fs::read_to_string(expected_file).unwrap();
    let expected_format = RX_NEW_LINE.replace_all(&expected_format, "\n");

    if expected_format != formatted_grammar {
        eprintln!("=====================================================");
        eprintln!("expecting:\n'{expected_format}'");
        eprintln!("-----------------------------------------------------");
        eprintln!("received:\n'{formatted_grammar}'");
        eprintln!("=====================================================");
        false
    } else {
        true
    }
}

#[allow(clippy::const_is_empty)]
fn skip_test(file_name: &OsStr) -> bool {
    SKIP_LIST.contains(&file_name.to_str().unwrap())
        || (!SELECTED_TESTS.is_empty() && !SELECTED_TESTS.contains(&file_name.to_str().unwrap()))
}