use std::process;

use parol::{ParolErrorReporter, build::Builder, parol_runtime::Report};

/// Generate the Modelica parser from the benchmark grammar into `OUT_DIR`.
///
/// This mirrors what the `build.rs` of a `parol new` project does, but writes
/// the generated sources into `OUT_DIR` instead of `src/`, so that the
/// benchmark target can include them and measure parsing in-process.
///
/// Regeneration happens automatically whenever `benches/data/modelica.par`
/// changes (cargo integration emits the corresponding `rerun-if-changed`
/// directive).
fn main() {
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR must be set inside a build script");

    // CLI equivalent is:
    // parol -f ../data/modelica.par -p $OUT_DIR/modelica_parser.rs -a $OUT_DIR/modelica_grammar_trait.rs -t ModelicaGrammar -m modelica_grammar -x
    if let Err(err) = Builder::with_explicit_output_dir(&out_dir)
        .grammar_file("../data/modelica.par")
        .parser_output_file("modelica_parser.rs")
        .actions_output_file("modelica_grammar_trait.rs")
        .user_type_name("ModelicaGrammar")
        .user_trait_module_name("modelica_grammar")
        .trim_parse_tree()
        .generate_parser()
    {
        ParolErrorReporter::report_error(&err, "modelica.par").unwrap_or_default();
        process::exit(1);
    }

    // The generated files start with inner attributes (`#![allow(...)]`),
    // which are not permitted inside an `include!` expansion. Strip them —
    // they only suppress clippy lints in the generated code.
    for file in ["modelica_parser.rs", "modelica_grammar_trait.rs"] {
        strip_inner_attributes(&std::path::Path::new(&out_dir).join(file));
    }
}

fn strip_inner_attributes(path: &std::path::Path) {
    let content = std::fs::read_to_string(path).expect("failed to read generated file");
    let stripped: String = content
        .lines()
        .filter(|line| !line.trim_start().starts_with("#!["))
        .map(|line| format!("{line}\n"))
        .collect();
    std::fs::write(path, stripped).expect("failed to write generated file");
}
