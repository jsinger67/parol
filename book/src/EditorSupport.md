# Editor Support

`parol` ships a [Language Server](https://github.com/jsinger67/parol/tree/main/crates/parol-ls) called `parol-ls`.
It is a standard LSP server that understands Parol grammar description files (`.par`).
VS Code users get syntax highlighting, folding, and language icons through the
[parol-vscode extension](https://marketplace.visualstudio.com/items?itemName=jsinger67.parol-vscode).

This page shows how to use `parol-ls` with other popular editors: Neovim, Helix, Emacs, and Zed.
The setups only require a standard LSP client plugin and the `parol-ls` binary — there is no
editor-specific code involved.

## Installing the Language Server

Install `parol-ls` from crates.io:

```shell
cargo install --force parol-ls
```

Verify the installation:

```shell
parol-ls -V
```

If the tool is not found, make sure that your PATH includes `~/.cargo/bin`.

> **Important: transport mode.** By default, `parol-ls` listens on a TCP socket
> (`127.0.0.1:7061`), which is what the VS Code extension uses. All editor setups below start the
> server with `--stdio`, the transport mode understood by Neovim, Helix, Emacs (eglot/lsp-mode), and
> most other LSP clients.

The server accepts a lookahead limit via `-k`/`--lookahead` (default: 3). Higher values give more
accurate results for grammars with long right-hand sides, but can slow the server down considerably
for complex grammars.

## Server Features

Currently supported LSP features:

- Diagnostics: syntax errors of the grammar are reported as you type
- Go to definition of non-terminal symbols and tokens
- Hover information
- Document symbols (production list)
- Renaming non-terminal symbols (except the start symbol)
- Formatting the whole document
- Code actions

Known limitations:

- **No completion.** The server does not provide `textDocument/completion`.
- **No syntax highlighting via LSP.** Semantic tokens are not implemented. For editors based on
  [Tree-sitter](https://tree-sitter.github.io/) (Neovim, Helix, Zed), syntax highlighting can be
  provided by the community grammar
  [tree-sitter-parol](https://github.com/jsinger67/tree-sitter-parol).

### Configurable Settings

The server reads the following settings from LSP initialization options and configuration changes
(the VS Code extension exposes them as `parol-vscode.*` settings):

| Setting                               | Default | Description                                  |
| ------------------------------------- | ------- | -------------------------------------------- |
| `max_k`                               | 3       | Lookahead limit used by the server           |
| `formatting.empty_line_after_prod`    | true    | Insert an empty line after each production   |
| `formatting.prod_semicolon_on_nl`     | true    | Place the terminating semicolon on a new line|
| `formatting.max_line_length`          | 100     | Maximum line length for formatted output     |

## Neovim

Neovim 0.11 or newer provides built-in LSP support with `vim.lsp.config()` and `vim.lsp.enable()`.
Add the following to your Neovim configuration (e. g. `init.lua`):

```lua
-- Register the .par file extension with a dedicated filetype
vim.filetype.add({
  extension = {
    par = "parol",
  },
})

-- Configure and enable the parol language server
vim.lsp.config("parol_ls", {
  cmd = { "parol-ls", "--stdio" },
  filetypes = { "parol" },
  root_markers = { ".git" },
})
vim.lsp.enable("parol_ls")
```

If `parol-ls` is not on your PATH, use the absolute path to the binary, e. g.
`cmd = { vim.fn.stdpath("data") .. "/../parol-ls", "--stdio" }` or install it into `~/.cargo/bin`
and make sure that directory is visible to Neovim (GUI apps on some platforms do not inherit your
shell PATH).

Verify the setup:

```nvim
:checkhealth vim.lsp
```

Open any `.par` file and run:

```nvim
:lua print(vim.inspect(vim.lsp.get_clients({ bufnr = 0 })))
```

You should see a client named `parol_ls`. For older Neovim versions (< 0.11), start the server
manually with `vim.lsp.start()`, passing the same options.

## Helix

Helix supports custom languages and external language servers via its `languages.toml` file in the
configuration directory (`~/.config/helix/languages.toml` on Linux, `%APPDATA%\helix\languages.toml`
on Windows). The same file can also be placed project-local in a `.helix` folder next to your
grammar files:

```toml
# languages.toml

[language-server.parol-ls]
command = "parol-ls"
args = ["--stdio"]

[[language]]
name = "parol"
scope = "source.parol"
file-types = ["par"]
language-servers = [ "parol-ls" ]
```

Verify that Helix finds the server with:

```shell
hx --health parol
```

Note that Helix highlights code with Tree-sitter grammars only; without a `tree-sitter-parol`
grammar integration, `.par` files are shown unhighlighted, but all LSP features listed above work.

## Emacs

Emacs ships the `eglot` LSP client as a built-in package (since Emacs 29). Add the following to
your initialization file:

```elisp
(require 'eglot)

(define-derived-mode parol-mode prog-mode "Parol"
  "Major mode for Parol grammar files.")

(add-to-list 'auto-mode-alist '("\\.par\\'" . parol-mode))

(with-eval-after-load 'eglot
  (add-to-list 'eglot-server-programs
               `(parol-mode . ("parol-ls" "--stdio")))
  (add-hook 'parol-mode-hook #'eglot-ensure))
```

Opening a `.par` file now starts `parol-ls` automatically via eglot; if that does not happen, run
`M-x eglot`. If you prefer [lsp-mode](https://github.com/emacs-lsp/lsp-mode), register the server
with `lsp-register-client` in the same way (command `parol-ls`, arguments `--stdio`).

## Zed

Zed support is provided by the [zed-parol](https://github.com/jsinger67/zed-parol) extension.
It bundles the Tree-sitter grammar
([tree-sitter-parol](https://github.com/jsinger67/tree-sitter-parol)) together with highlight
queries, so both syntax highlighting and all `parol-ls` features work out of the box.

The extension is installed as a dev extension from a local clone (Zed compiles the grammar and
the extension automatically on first install, which requires an internet connection):

1. Clone the extension repository:

    ```shell
    git clone https://github.com/jsinger67/zed-parol.git
    ```

2. Make sure `parol-ls` is installed and on your PATH (`cargo install --force parol-ls`).

3. In Zed, open the Extensions page and choose **Install Dev Extension**, then select the
   cloned directory.

4. Open any `.par` file. The status bar should show the language `Parol`, syntax highlighting is
   active, and diagnostics/hover/goto-definition/rename/formatting are provided by `parol-ls`,
   started automatically with `--stdio`.

If something does not work, check the Zed log (`zed: open log` command) for grammar compilation or
language server startup errors.

## Verification

Whatever editor you use, the following quick check confirms that everything works:

1. Create a grammar file with an intentional syntax error, for example a missing closing parenthesis:

    ```
    %start Expr

    %%

    Expr: Term { ('+' | '-' Term };
    Term: Factor;
    Factor: Number | '(' Expr ')' | '-' Factor;
    Number: /\d+/;
    ```

2. Open the file in your editor. `parol-ls` should report syntax errors at the position of the
    unmatched brace and semicolon, within a second or so.

3. Fix the error (`'-' Term }` → `'-' Term })`). The diagnostics should disappear.

4. Place the cursor on a non-terminal symbol (e. g. `Factor`) and invoke your editor's go-to-definition
    and hover commands; both should work. Rename should work for non-start symbols.

## Compatibility Matrix

| Editor            | Setup                          | Diagnostics | Go to Definition | Hover | Symbols | Rename | Formatting | Syntax Highlighting |
| ----------------- | ------------------------------ | ----------- | ---------------- | ----- | ------- | ------ | ---------- | ------------------- |
| VS Code           | parol-vscode extension         | ✓           | ✓                | ✓     | ✓       | ✓      | ✓          | ✓ (TextMate grammar)|
| Neovim ≥ 0.11     | built-in LSP, this page        | ✓           | ✓                | ✓     | ✓       | ✓      | ✓          | via tree-sitter-parol|
| Helix             | config.toml, this page         | ✓           | ✓                | ✓     | ✓       | ✓      | ✓          | requires grammar integration |
| Emacs (eglot)     | eglot, this page               | ✓           | ✓                | ✓     | ✓       | ✓      | ✓          | none (no Tree-sitter)|
| Zed               | zed-parol extension            | ✓           | ✓                | ✓     | ✓       | ✓      | ✓          | ✓ (bundled grammar + queries)|

✓ means: provided by `parol-ls` and verified to work with the setup shown above.

## Troubleshooting

- **The editor reports "server not found" or the client never attaches.** Check that `parol-ls`
  is on the PATH visible to the editor process, and that the command line includes `--stdio`.
  Running `parol-ls --version` in a shell of the editor's environment is a quick sanity check.
- **No diagnostics appear.** Make sure the file type of `.par` files is registered (Neovim:
  `vim.filetype.add`, Helix/Emacs: `file-types`/`auto-mode-alist` as shown above) and that the
  server actually started (Neovim: check with `vim.lsp.get_clients()`; Emacs eglot: `M-x eglot`).
- **Diagnostics are delayed or the editor feels slow with large grammars.** Lower the lookahead
  limit by adding `-k 2` to the server command line.
- **Formatting does not change the document.** Formatting reformats the whole grammar file; it is
  triggered explicitly (Neovim: `vim.lsp.buf.format()`, Helix: `M-x` format command via LSP, Emacs:
  `M-x eglot-format-buffer`).

For issues with the language server itself, please
[open an issue in the parol repository](https://github.com/jsinger67/parol/issues).