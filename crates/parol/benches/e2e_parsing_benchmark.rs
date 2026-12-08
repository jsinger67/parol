use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use parol::analysis::{FirstCache, FollowCache, first_k, follow_k};
use parol::GrammarConfig;

/// Load the complex Modelica grammar
fn load_modelica_grammar() -> GrammarConfig {
    let grammar_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("benches")
        .join("data")
        .join("modelica.par");
    let grammar_content =
        std::fs::read_to_string(&grammar_path).expect("Failed to read grammar file");
    parol::obtain_grammar_config_from_string(&grammar_content, false)
        .expect("Failed to parse grammar")
}

/// Load the Modelica input file for parsing
fn load_modelica_input() -> String {
    let input_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("benches")
        .join("modelica_input.mo");
    std::fs::read_to_string(&input_path).unwrap_or_else(|_| {
        // If the file doesn't exist, create a reasonable fallback
        "package TestPackage\n  model TestModel\n    Real x, y, z;\n  equation\n    der(x) = y;\n    der(y) = z;\n    der(z) = -x - y - z;\n  end TestModel;\nend TestPackage;".to_string()
    })
}

/// Benchmark: Grammar analysis (FIRST and FOLLOW calculation)
fn benchmark_grammar_analysis(c: &mut Criterion) {
    let grammar = load_modelica_grammar();

    c.bench_function("grammar_analysis_first_follow", |b| {
        b.iter(|| {
            let first_cache = FirstCache::new();
            let _ = first_k(&grammar, 3, &first_cache);
            let follow_cache = FollowCache::new();
            let _ = follow_k(&grammar, 3, &first_cache, &follow_cache);
        })
    });
}

/// Benchmark: Input processing complexity
/// This measures how complex the input file is in terms of tokens and depth
fn benchmark_input_complexity(c: &mut Criterion) {
    let input = load_modelica_input();

    c.bench_function("input_complexity_analysis", |b| {
        b.iter(|| {
            let lines = input.lines().count();
            let tokens = input.split_whitespace().count();
            let nesting_depth = input.chars().filter(|&c| c == '{').count().max(
                input.chars().filter(|&c| c == '[').count()
            );
            (lines, tokens, nesting_depth)
        })
    });
}

/// Benchmark: Grammar complexity metrics
/// Measures how complex the grammar is to analyze
fn benchmark_grammar_complexity(c: &mut Criterion) {
    let grammar = load_modelica_grammar();

    c.bench_function("grammar_complexity_metrics", |b| {
        b.iter(|| {
            let non_terminal_set = grammar.cfg.get_non_terminal_set();
            let non_terminal_count = non_terminal_set.len();
            // Count terminals from ordered terminals
            let terminals = grammar.cfg.get_ordered_terminals_owned();
            let terminal_count = terminals.len();
            (terminal_count, non_terminal_count)
        })
    });
}

/// Combined end-to-end benchmark simulating actual parser usage
/// This combines grammar analysis and input metrics to simulate real-world parsing
fn benchmark_combined_e2e(c: &mut Criterion) {
    c.bench_function("combined_e2e_full_scenario", |b| {
        b.iter(|| {
            // Load grammar
            let grammar = load_modelica_grammar();

            // Analyze grammar (FIRST and FOLLOW sets)
            let first_cache = FirstCache::new();
            let first_sets = first_k(&grammar, 3, &first_cache);

            let follow_cache = FollowCache::new();
            let follow_sets = follow_k(&grammar, 3, &first_cache, &follow_cache);

            // Load and analyze input
            let input = load_modelica_input();
            let input_lines = input.lines().count();
            let input_tokens = input.split_whitespace().count();

            // Grammar metrics
            let non_terminal_set = grammar.cfg.get_non_terminal_set();
            let terminals = grammar.cfg.get_ordered_terminals_owned();

            (
                first_sets, follow_sets, input_lines, input_tokens, 
                terminals.len(), non_terminal_set.len()
            )
        })
    });
}

criterion_group! {
    name = e2e_parsing_benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(3))
        .sample_size(10)
        .measurement_time(Duration::from_secs(30));
    targets = 
        benchmark_grammar_analysis,
        benchmark_input_complexity,
        benchmark_grammar_complexity,
        benchmark_combined_e2e
}

criterion_main!(e2e_parsing_benches);
