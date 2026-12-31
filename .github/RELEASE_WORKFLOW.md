# GitHub Actions Binary Release Workflow

This guide explains the automated binary release workflow for `parol` and `parol-ls`.

## How It Works

The workflow is triggered automatically when you push a **git tag** matching one of the patterns:
- `v*` (e.g., `v5.0.4`) - releases **both** binaries (`parol` and `parol-ls`)
- `parol-v*` (e.g., `parol-v5.0.4`) - releases **only** the `parol` binary
- `parol-ls-v*` (e.g., `parol-ls-v5.0.4`) - releases **only** the `parol-ls` binary

The tag pattern determines which binary is built and uploaded to the release. A release created
from a tag like `parol-v5.0.4` builds and publishes only the `parol` binary, while a release
created from a tag like `parol-ls-v5.0.4` builds and publishes only the `parol-ls` binary.

## Supported Platforms

The workflow builds binaries for:

| Platform | Target | OS |
|----------|--------|-----|
| Linux x86_64 | `x86_64-unknown-linux-gnu` | ubuntu-latest |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | ubuntu-latest (with cross) |
| macOS Apple Silicon | `aarch64-apple-darwin` | macos-latest |
| Windows x86_64 | `x86_64-pc-windows-msvc` | windows-latest |

> **Note:** The macOS Intel target (`x86_64-apple-darwin`, runner `macos-13`) is currently
> disabled in the workflow matrix because that runner times out permanently. See the comment in
> the `strategy.matrix` section of `.github/workflows/release.yml`.

## Usage

### Creating a Release

1. **Update version numbers** in `Cargo.toml` files:
   ```toml
   # crates/parol/Cargo.toml
   [package]
   version = "5.0.4"
   
   # crates/parol-ls/Cargo.toml
   [package]
   version = "5.0.4"
   ```

2. **Commit your changes**:
   ```bash
   git add .
   git commit -m "Release v5.0.4"
   ```

3. **Create a git tag**:
   ```bash
   # Release both binaries
   git tag v5.0.4
   git push origin main --tags

   # Release only the parol binary
   git tag parol-v5.0.4
   git push origin main --tags

   # Release only the parol-ls binary
   git tag parol-ls-v5.0.4
   git push origin main --tags
   ```

4. **The workflow will automatically**:
   - Build binaries for all platforms
   - Create checksums (SHA256)
   - Create a GitHub Release
   - Upload all binaries and checksums

   Only the binary(s) covered by the tag are built and uploaded. For a tag like `parol-v5.0.4`
   only the `parol` binary is released, for a tag like `parol-ls-v5.0.4` only the `parol-ls` binary
   is released.

### Monitoring the Build

1. Go to your repository on GitHub
2. Click the **Actions** tab
3. Find the **Release Binaries** workflow run
4. View build progress and status

## Release Artifacts

A release contains the binary(s) selected by the tag:

- **Binaries** (platform-specific):
  - `parol` / `parol.exe` - Parser generator CLI
  - `parol-ls` / `parol-ls.exe` - Language server

- **Archives** — one per released binary, named after its content:
  - `parol-<target>.tar.gz` / `parol-<target>.zip` - contains the `parol` binary
  - `parol-ls-<target>.tar.gz` / `parol-ls-<target>.zip` - contains the `parol-ls` binary
  - A `parol-v*` tag ships only the `parol` archives, a `parol-ls-v*` tag only the `parol-ls`
    archives, and a plain `v*` tag ships both. Archives are `.tar.gz` on Unix, `.zip` on Windows.

- **Checksums**:
  - `checksums.txt` - SHA256 hashes for verification; included in every archive and merged into
    a single root file at the release

## Verifying Downloads

Users can verify binary integrity:

```bash
# Download the checksum file and binaries
sha256sum -c checksums.txt
```

> **Note:** On Windows releases, `checksums.txt` is generated with `certutil -hashfile`, whose
> output format differs from the Unix `sha256sum` format; compare the hash value manually there.

## Pre-release Versions

To create a pre-release, use tags with `alpha`, `beta`, or `rc`:
```bash
git tag v5.0.4-alpha.1
git push origin main --tags
```

These will be marked as pre-releases on GitHub.

## Troubleshooting

### ARM64 Linux Builds Slow
ARM64 builds use `cross` (which emulates), so they're slower. This is expected.

### Build Fails for Specific Platform
1. Check the **Actions** tab for detailed logs
2. Common issues:
   - Missing dependencies (usually auto-installed)
   - Target not installed (handled automatically)
   - Compilation errors in platform-specific code

### Binaries Too Large
The workflow strips debug symbols on Unix. Windows binaries are usually larger.

## Customization

To modify the workflow, edit `.github/workflows/release.yml`:

- Add/remove platforms in the `strategy.matrix` section
- Change which crates are built
- Modify archive format or compression
- Add additional post-build steps

## Notes

- The workflow runs in parallel across all platforms for speed (fail-fast is disabled, so a
  single platform failure does not cancel the other builds)
- Binaries are optimized for size with `--release` builds
- Each platform has its own artifact upload
- GitHub Actions provides free build minutes for public repositories
