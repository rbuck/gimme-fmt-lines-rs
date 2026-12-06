# gimmelines

Gimme lines between functions. A supplemental Rust formatter that inserts
missing blank lines between selected adjacent Rust declarations without rewriting
source code.

Rustfmt preserves a blank line between functions but does not normally insert
one where it is missing. `gimmelines` fills that gap using the Tree-sitter Rust
syntax tree and insertion-only edits to the original source. It complements
Rustfmt rather than replacing it.

## Example

Before:

```rust
fn first() {}
fn second() {}
```

After:

```rust
fn first() {}

fn second() {}
```

## Installation

Build from source with stable Rust and a C toolchain (required by Tree-sitter):

```sh
git clone https://github.com/rbuck/gimme-fmt-lines-rs.git
cd gimme-fmt-lines-rs
cargo install --locked --path .
```

After publication on crates.io:

```sh
cargo install --locked gimmelines
```

## Usage

```sh
cargo fmt --all
gimmelines src tests
gimmelines --check src tests
gimmelines src/lib.rs
```

With no paths, the current directory is used. Files and directories may be
mixed; directories are traversed recursively. Hidden entries, `target`
directories and symlinks are skipped during traversal. Only `.rs` files are
processed. `.gitignore` rules are not currently consulted.

Use `--check` to report files that need formatting without modifying them.
Use `--help` for command-line usage.

| Exit status | Meaning |
| --- | --- |
| 0 | Success; in check mode, no changes needed |
| 1 | Check mode found changes needed |
| 2 | Error |

## Formatting contract

- Insert missing newlines between consecutive free functions, methods, trait
  function signatures and nested functions.
- Insert missing blank lines for `fn`, `struct`, `enum` or `impl` followed by
  `impl`, and for `impl` or `enum` followed by `enum`, within the same scope.
- Preserve existing source bytes, including existing blank lines.
- Keep standalone comments and attributes with the following declaration, and
  same-line trailing comments with the preceding declaration.
- Preserve LF and CRLF line endings in normally consistent files.
- Do not reorder declarations, rewrite expressions or expand macros.
- Reject source containing Tree-sitter parse errors before writing any files.

The formatter does not invoke the Rust compiler or resolve project dependencies.
Tree-sitter grammar support determines which syntax can be parsed; parsing is
not equivalent to compiler validation. Files are validated before writes begin,
but an I/O failure during writing may leave earlier files updated.

## Library usage

```rust
let source = "fn a() {}\nfn b() {}\n";
let formatted = gimmelines::format(source).unwrap();
assert_eq!(formatted, "fn a() {}\n\nfn b() {}\n");
```

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for build, verification and release steps.

## Acknowledgments

The design was informed by Rustfmt commit
[`a5ea23a5a8a374e542c20a8cc7f984dd73b601c0`](https://github.com/rust-lang/rustfmt/commit/a5ea23a5a8a374e542c20a8cc7f984dd73b601c0),
particularly its vertical whitespace handling and regression behavior.
The implementation and tests are independently written; no Rustfmt source code
is copied.

## License

Licensed under the [MIT License](LICENSE).
