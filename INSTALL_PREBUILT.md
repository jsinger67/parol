# Installing Pre-built Binaries

Pre-built binaries for `parol` and `parol-ls` are available on the [GitHub Releases](https://github.com/jsinger67/parol/releases) page.

## Asset Naming

Each release contains one archive per released binary, named after its content:

- `parol-<TARGET>.tar.gz` / `parol-<TARGET>.zip` — contains the `parol` CLI binary
- `parol-ls-<TARGET>.tar.gz` / `parol-ls-<TARGET>.zip` — contains the `parol-ls` language server

Which archives exist depends on the tag that created the release: a `parol-v*` tag ships only the
`parol` archive, a `parol-ls-v*` tag only the `parol-ls` archive, and a plain `v*` tag ships both.
Every archive also contains a `checksums.txt` with SHA256 hashes.

> **Note:** Releases created before this naming change (for example `parol-ls-v5.1.0`) still use
> the legacy archive name `parol-<TARGET>` even when they only contain the `parol-ls` binary.

## Quick Start

### Linux and macOS

```bash
# Download the release for your platform
# Replace <VERSION> with the release version (e.g., v5.1.0)
# Replace <TARGET> with your platform:
#   - x86_64-unknown-linux-gnu (Linux Intel)
#   - aarch64-unknown-linux-gnu (Linux ARM64)
#   - aarch64-apple-darwin (macOS Apple Silicon)
# (macOS Intel is currently disabled in the release workflow; see Platform Support below)
# Note: single-binary releases (parol-v*/parol-ls-v* tags) only provide the
# corresponding archive; download just the one you need.

wget https://github.com/jsinger67/parol/releases/download/<VERSION>/parol-<TARGET>.tar.gz
wget https://github.com/jsinger67/parol/releases/download/<VERSION>/parol-ls-<TARGET>.tar.gz
tar xzf parol-<TARGET>.tar.gz
tar xzf parol-ls-<TARGET>.tar.gz

# Move binaries to a directory in your PATH
sudo mv parol parol-ls /usr/local/bin/

# Verify installation
parol --version
parol-ls --version
```

### Windows

1. Go to [GitHub Releases](https://github.com/jsinger67/parol/releases)
2. Download the `.zip` file(s) for your platform (`parol-*` and/or `parol-ls-*`)
3. Extract the files
4. Add the extraction directory to your `PATH` or move binaries to a directory already in `PATH`

Or use PowerShell:

```powershell
# Example: Download and extract parol and parol-ls for Windows
$version = "<VERSION>"  # Replace with the release tag you want (e.g., parol-ls-v5.1.0)
$target = "x86_64-pc-windows-msvc"

Invoke-WebRequest -Uri "https://github.com/jsinger67/parol/releases/download/$version/parol-$target.zip" `
  -OutFile "parol.zip"
Invoke-WebRequest -Uri "https://github.com/jsinger67/parol/releases/download/$version/parol-ls-$target.zip" `
  -OutFile "parol-ls.zip"
Expand-Archive -Path "parol.zip" -DestinationPath "."
Expand-Archive -Path "parol-ls.zip" -DestinationPath "."

# Verify installation
./parol.exe --version
./parol-ls.exe --version
```

## Verifying Checksums

Each release includes a `checksums.txt` file with SHA256 hashes:

```bash
# Download checksums.txt from the release
# Then verify:
sha256sum -c checksums.txt

# On macOS:
shasum -a 256 -c checksums.txt
```

> **Note:** On Windows releases, `checksums.txt` is generated with `certutil -hashfile`, whose
> output format differs from the Unix `sha256sum` format; compare the hash value manually there.

## Platform Support

| Platform | Binary | Target |
|----------|--------|--------|
| Linux x86_64 | parol, parol-ls | x86_64-unknown-linux-gnu |
| Linux ARM64 | parol, parol-ls | aarch64-unknown-linux-gnu |
| macOS Apple Silicon | parol, parol-ls | aarch64-apple-darwin |
| Windows x86_64 | parol.exe, parol-ls.exe | x86_64-pc-windows-msvc |

> **Note:** The macOS Intel target (`x86_64-apple-darwin`) is currently disabled in the release
> workflow because the `macos-13` runner times out permanently. See
> [.github/RELEASE_WORKFLOW.md](.github/RELEASE_WORKFLOW.md) for details.

## Alternative: Build from Source

If pre-built binaries aren't available for your platform, you can build from source:

```bash
cargo install --force parol
cargo install --force parol-ls
```

## Troubleshooting

### Binary not found after installation
- Ensure the binary directory is in your `PATH` environment variable
- Restart your terminal or reload your shell profile

### Permission denied (Linux/macOS)
```bash
chmod +x parol parol-ls
```

### "parol-ls is not a valid Win32 application"
- Ensure you downloaded the correct Windows binary
- Download `x86_64-pc-windows-msvc` for 64-bit Windows

### Version conflicts
If you have `parol` installed via `cargo install`, you may need to uninstall the older version:
```bash
cargo uninstall parol
cargo uninstall parol-ls
```
