# Contributing

## Development principles

- Keep changes small and independently testable.
- Preserve the insertion-only formatting contract.
- Maintain ASCII-only source files; use escapes where necessary.
- Do not introduce runtime dependencies without justification.
- Add regression tests for formatting changes.
- Document architectural and command-line behavior changes explicitly.

## Build

```sh
cargo build --locked
cargo build --release --locked
```

## Test

```sh
cargo test --locked
```

## Format

```sh
cargo fmt --all
```

## Run locally

```sh
cargo run --locked -- --check src tests
cargo install --locked --path .
```

## Install on macOS

Installation requires a stable Rust toolchain and the Xcode Command
Line Tools. Tree-sitter requires a C compiler.

If the Xcode Command Line Tools are not installed:

```sh
xcode-select --install
```

Install from the repository root:

```sh
cargo install --locked --path .
```

Reinstall after making local changes:

```sh
cargo install --locked --path . --force
```

Cargo builds an optimized release binary and installs it into
`~/.cargo/bin/` by default.

Verify the installation:

```sh
command -v gimmelines
gimmelines --version
gimmelines --help
```

Ensure `~/.cargo/bin` is included in your PATH.

## Uninstall

```sh
cargo uninstall gimmelines
```

## Pre-commit verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo package --locked --list
git diff --check
```

All verification checks must pass before committing changes.

## Release

1. Update the version in `Cargo.toml` and refresh `Cargo.lock` with
   `cargo check`. Review the lockfile diff and commit both files.
2. Run pre-commit verification and validate the package:

   ```sh
   cargo publish --locked --dry-run
   ```

3. Push the release commit and create an annotated tag matching the package
   version:

   ```sh
   VERSION=0.1.0
   git push
   git tag -a "v$VERSION" -m "gimmelines $VERSION"
   git push origin "v$VERSION"
   ```

   Replace the example version with the intended release version. Do not reuse
   or move a published release tag.
4. Verify the release workflow succeeds and creates a GitHub Release with
   generated notes and automatic source archives.
5. Publish manually to crates.io using a configured Cargo credential provider:

   ```sh
   cargo publish --locked
   ```

   Use a token authorized for the intended publication. Never commit credentials.

## Archive a committed snapshot

```sh
bash scripts/archive.sh
```

The archive contains committed files from HEAD, not uncommitted changes.
