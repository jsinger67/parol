# Getting Started

## Installation

Before you can use `parol`, you need to install it.

Since `parol` generates Rust code, a Rust toolchain must be installed. If you do not have Rust,
visit [Rustup](https://rustup.rs/) or [Install Rust](https://www.rust-lang.org/tools/install).

`parol` requires only stable Rust.

To install `parol` on your platform, run:

```shell
cargo install parol
```

To verify the installation, execute:

```shell
parol -V
parol 4.0.1
```

If you see an error indicating the tool could not be found, check your PATH variable. It should
include `~/.cargo/bin`.

### Video Introduction

For a visual introduction, watch the [introductory video](https://youtu.be/TJMwMqD4XSo) on YouTube.

Consider to visit the [The Parol Parser Generator](https://www.youtube.com/@user-b5n3l) YouTube
channel. And if you don't want to miss new videos, please subscribe.

## Generate a Project with `parol`

Use the `parol new` subcommand to create a new project:

```shell
parol new --bin --path ./my_grammar
```

For C#, use:

```shell
parol new --bin -L c-sharp --path ./my_grammar_cs
```

The generated C# project references `Parol.Runtime` from NuGet by default.
Practical C# examples are available in
[calc_csharp](https://github.com/jsinger67/parol/tree/main/examples/calc_csharp)
and
[json_parser_csharp](https://github.com/jsinger67/parol/tree/main/examples/json_parser_csharp).

C# code generation supports LL(k) and LALR(1) grammars.
You can use `%grammar_type 'LALR(1)'` in C# projects as well.

Change into the new project folder and start the initial build. `parol` will generate two files from
the initial grammar definition.

```shell
cd ./my_grammar
cargo build
```

For C#, use the C# project folder and build with:

```shell
cd ./my_grammar_cs
dotnet build
```

> Please note, that there is a dedicated video on YouTube about
[C# Parser Generation with Parol](https://youtu.be/cOMHdoxLiYg).

Run the test with the generated parser:

```shell
cargo run ./test.txt
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.87s
     Running `target\debug\my_grammar.exe ./test.txt`
Parsing took 0 milliseconds.
Success!
MyGrammar { my_grammar: Token { text: "Hello world!", token_type: 5, location: Location {
start_line: 4, start_column: 5, end_line: 4, end_column: 17, start: 62, end: 74, file_name:
"./test.txt" }, token_number: 2 } }
```

`parol` has generated a complete parser with AST types suitable for your grammar description.

Now, open your preferred editor:

```shell
code .
```

Edit the grammar description in `my_grammar.par` to fit your requirements. Any subsequent invocation
of `cargo build` will trigger `parol` to regenerate the derived sources automatically if
`my_grammar.par` has changed.

**This is all you need to set up a working development environment.**

For documentation editing conventions, see the
[Writing Style Guide](./UsefulTips.md#writing-style-guide).

> ## VS Code Extension and Language Server
> 
> A VS Code extension, [parol-vscode](https://github.com/jsinger67/parol/tree/main/tools/parol-vscode),
> is available.
> 
> Install this extension from the VS Code
> [Marketplace](https://marketplace.visualstudio.com/items?itemName=jsinger67.parol-vscode).
> It provides syntax highlighting, folding, and language icons, which will be useful for you.
> 
> The extension utilizes a
> [Language Server](https://github.com/jsinger67/parol/tree/main/crates/parol-ls) that must be
> installed separately.
> 
> ```shell
> cargo install --force parol-ls
> ```
> 
> The extension exposes language server settings, for example the lookahead limit
> (`parol-vscode.max_k`) and formatting options (`parol-vscode.formatting.*`).
> 
> For Neovim, Helix, Emacs, and other editors that work with standard LSP clients, see
> [Editor Support](./EditorSupport.md).
