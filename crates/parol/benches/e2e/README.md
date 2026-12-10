# End-to-End Parsing Benchmark

Measures the full parsing pipeline — lexing + LL(k) parsing + parse tree
construction — of [`benches/modelica_input.mo`](../modelica_input.mo) with the
parser generated from [`benches/data/modelica.par`](../data/modelica.par).

The parser is generated at build time and included into the benchmark target,
so the measured time covers only the actual parsing work **in-process**. An
earlier version of this benchmark spawned the parser as a subprocess; on
Windows the 10–50 ms process-startup overhead dominated the ~2 ms parse time
and made the measurement meaningless.

## Running

```bash
cargo bench --manifest-path crates/parol/benches/e2e/Cargo.toml
```

The first build generates the parser (~1 min including dependency compilation);
afterwards only changed inputs trigger recompilation. A quick smoke test
without statistics:

```bash
cargo bench --manifest-path crates/parol/benches/e2e/Cargo.toml -- --test
```

## How it works

- [`build.rs`](build.rs) generates `modelica_parser.rs` and
  `modelica_grammar_trait.rs` into `OUT_DIR` (equivalent to
  `parol -f ../data/modelica.par -p <OUT_DIR>/modelica_parser.rs -a <OUT_DIR>/modelica_grammar_trait.rs -t ModelicaGrammar -m modelica_grammar -x`),
  using the same `parol::build::Builder` API that the `build.rs` of a
  `parol new` project uses. Nothing generated is checked into the repository.
- [`benches/e2e_parsing.rs`](benches/e2e_parsing.rs) pulls the generated files
  in via `include!` and provides the hand-written user grammar module
  (`modelica_grammar::ModelicaGrammar`) expected by the generated parser.
- The benchmark acts as a **pure acceptor**: no semantic actions are needed,
  so the user grammar is an empty struct with an empty
  `impl ModelicaGrammarTrait` (all trait methods have no-op defaults). The
  measured time therefore reflects lexing, lookahead-driven parsing, and
  `ParseTree` construction only.

## Why this package is excluded from the workspace

The package is listed in the `exclude` list of the root `Cargo.toml` so that
regular workspace builds, tests, and CI are not affected by the parser
generation in `build.rs` and by the separate `target/` directory.

Consequences:

- It has its own `Cargo.lock` (seeded from the workspace root lock file), which
  is deliberately tracked via a `!Cargo.lock` negation in
  [`.gitignore`](.gitignore). A fresh dependency resolution would currently
  pick `syntree_layout 0.5.1`, which requires `syntree 0.20` and is
  incompatible with the `syntree 0.19` used by `parol`.
- Its `[profile.*]` sections mirror the profiles of the root workspace
  (`lto = true`, `opt-level = 3` build overrides) so that the measurements are
  comparable with release builds of the generated parsers.

## Gotchas

- The generated trait file starts with inner attributes (`#![allow(...)]`),
  which are not permitted inside an `include!` expansion. `build.rs` strips
  them after generation — they only suppress clippy lints.
- When running the compiled benchmark binary directly (instead of through
  `cargo bench`), criterion 0.8 defaults to test mode; pass `--bench`
  explicitly to get real measurements.
- If `benches/data/modelica.par` or `benches/modelica_input.mo` change, the
  parser is regenerated automatically; a stale grammar/input combination makes
  the benchmark fail with a clear "grammar and input are out of sync" message.