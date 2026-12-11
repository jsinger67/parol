# Change Log

All notable changes to the "parol-vscode" extension will be documented in this file.

Check [Keep a Changelog](http://keepachangelog.com/) for recommendations on how to structure this
file.

## v0.6.3 - Not yet released

- Dependency maintenance and security updates:
  - Fix vulnerabilities GHSA-g3hv-75wg-m249 / CVE-2026-118764 and GHSA-c859-jr93-m5j4 /
    CVE-2026-140006 ([#1428](https://github.com/jsinger67/parol/issues/1428)):
    - Update `vscode-languageclient` from 10.1.2 to 12.0.0, which depends on `minimatch` ^11.0.9.
    - Override transitive `minimatch` with `^11.0.12` to resolve the vulnerable `@vscode/vsce`
      constraint (`^10.2.6`, no patched 10.x release exists).
    - Update `@vscode/vsce` from 4.0.0 to 4.1.1.
  - Update `engines.vscode` from ^1.140.0 to ^1.146.0 to match `@types/vscode` ^1.146.0 (required
    by `vsce` packaging; raises the minimum VS Code version for users).

## v0.6.2 - 2026-12-06

- Dependency maintenance and security updates:
  - Fix vulnerability CVE-2026-137198.
  - Override `cross-spawn` with `^7.1.0` and update the lockfile to `cross-spawn` 7.1.2.
  - Update `@types/node` from 26.6.4 to 26.6.5.
  - Update Prettier from 3.9.9 to 3.9.10.
  - Update TypeScript-ESLint packages to 8.71.1.
  - Update transitive `qs` from 6.15.3 to 6.17.1.
  - Update transitive `@azure/msal-node` from 6.0.1 to 7.2.4 and `@azure/identity` from 4.13.3 to
    4.14.1.

## v0.6.1 - 2026-10-10

- Dependency maintenance and security updates:
  - Update `vscode-languageclient` from 9.0.1 to 10.1.2.
  - Update `@types/vscode` to 1.140.0 for latest VS Code API support.
  - Update `@types/node` and other development dependencies.
  - Update TypeScript-ESLint packages to latest versions.
  - Update `eslint` and other development tools.

## v0.6.0 - 2026-05-11

- Add keyword `%skip` for syntax highlighting to match newer `parol` grammar features.
- Security and dependency maintenance since `v0.5.5`:
  - Resolve GHSA-w5hq-g745-h8pq / issue #1191 by overriding `uuid` to `^14.0.0`.
  - Resolve additional Dependabot alerts related to `minimatch` by:
    - Updating nested lockfile resolution (`minimatch` to `10.2.1` where applicable).
    - Updating transitive dependencies and lockfile entries (`brace-expansion`, `picomatch`,
      `lodash`, and related npm graph updates).
  - Keep explicit maintainer guidance in README/dependabot config for unavoidable upstream
    transitive `minimatch` constraints in packaging toolchain.
- Compatibility note: quick fixes and code actions are provided by `parol-ls`; install or update
  `parol-ls` to the latest version to use them in VS Code.

## v0.5.5 - 2026-03-20

- Fix vulnerability warning CVE-2026-26996 (transitive `minimatch` ReDoS)
  - Updated transitive `minimatch` from 3.1.2 to 3.1.5
- Fix additional Dependabot vulnerability warnings in transitive dependencies
  - Updated `lodash` from 4.17.21 to 4.17.23
  - Updated `qs` from 6.14.1 to 6.14.2
  - Updated `flatted` from 3.3.3 to 3.4.2

## v0.5.4 - 2025-12-31

- Fix vulnerability warning CVE-2025-15284
  - Update of dependencies

## v0.5.3 - 2025-12-06

- Fix vulnerability warning CVE-2025-65945
  - Update of dependencies

## v0.5.2 - 2025-11-18

- Fix vulnerability warning CVE-2025-64756

## v0.5.1 - 2025-11-15

- Fix vulnerability warning CVE-2025-64718

## v0.5.0 - 2025-08-30

### feat: add %allow_unmatched scanner directive support

- Implemented the %allow_unmatched directive in the Parol grammar, allowing unmatched input to be
  skipped during parsing.
- Updated the grammar configuration to include the new directive.
- Added tests for various scenarios involving unmatched input, ensuring correct behavior with both
  matched and unmatched cases.
- Created example files demonstrating the usage of %allow_unmatched, including README documentation.
- Enhanced existing examples and parsers to accommodate the new functionality.
- Updated the VSCode extension to recognize the new directive in syntax highlighting.

## v0.4.0 - 2025-07-27

- Support for syntax extension 'named members'
- Support for directives `%nt_type`, `%t_type`
- Support extended scanner state switching in scanner declarations

## v0.3.2 - 2024-12-27

- Included lookahead operators into the syntax highlighting

## v0.3.1 - 2024-12-25

- Fixed regexes for Regex and String terminals

## v0.3.0 - 2024-05-16

- Add new keywords "%on" and "%enter" to syntax.

## v0.2.0 - 2024-04-01

- Support grammar type specification in par files with the `%grammar_type` directive
- Little fix in tm-grammar specification regarding regex-like quoted strings

## v0.1.15

- Support of several new formatting options
  - formatting.empty_line_after_prod
    - Add an empty line after each production
  - formatting.prod_semicolon_on_nl
    - Place the semicolon after each production on a new line
  - formatting.max_line_length
    - Maximum number of characters per line

  This requires `Parol Language Server` (`parol-ls`) of version >= 0.13.0.

## v0.1.13

- Added missing license file

## v0.1.12

- Infrastructural changes
  - Moved repository into parol workspace
  - Changed repository reference in package.json
- Update license to dual-license either MIT License or Apache License, Version 2.0

## v0.1.11

- Support for new parol features from 0.14.0 (new terminal representation forms)

## v0.1.10

- Improved support for configuration properties.

## v0.1.9

- Add basic support for configuration properties and the client informs the language server about
  changed configuration properties.

## v0.1.8

- Notify if a newer language server is available

## v0.1.7

- Improved detection of the language server's version

## v0.1.6

- Minor improvements

## v0.1.5

- Add Support for parol-ls Language Server

## v0.1.4

- New artwork
- Support of new language features of parol v0.10.2
- Availability in VS Code marketplace [parol-vscode](https://marketplace.visualstudio.com/items?itemName=jsinger67.parol-vscode)

## v0.1.3

- Add support for cut operator of parol v0.9.4

## v0.1.1

- Language icons are available now
- Providing vsix package

## v0.1.0

- Initial release
  - Support for syntax highlighting and folding is available
