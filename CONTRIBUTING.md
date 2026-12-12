# Contributing to `typst-lens`

Thank you for your interest in contributing to `typst-lens`!

## Development Setup

- **Rust toolchain:** Rust `1.92` or newer (Edition 2024).
- **Run checks locally:**

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

## Architecture Guidelines

- **Strict Typst isolation:** Keep `typst`, `typst-layout`, and `typst-kit` usage confined to `src/world.rs` (world, fonts, packages), `src/extract.rs` (frame extraction), and the small AST comment walker in `src/ignore.rs`. The only other Typst imports are thin orchestration glue: `src/lib.rs` (invoking the compiler, `FontStore`/`PagedDocument` types, and the AST checks that feed the missing-font and text-loss safeguards) and `src/main.rs` (building the font store). `src/model.rs`, `src/rules/*`, `src/config.rs`, and `src/output/*` must stay 100% Typst-independent so rules remain unit-testable without compiling documents and future Typst minor upgrades stay localized.
- **Zero-false-positive bias:** Before adding or tightening a rule, test it against the full `tests/fixtures/ok/` regression corpus and representative Typst Universe templates. If a case is ambiguous (for example, text over a gradient or complex curve), prefer skipping safely over emitting a false alarm.

## Adding or Updating a Rule

1. Add pure unit tests in `src/rules/<rule>.rs` covering both positive detection and counter-proof edge cases.
2. Add or extend `.typ` fixtures under `tests/fixtures/ok/` and `tests/fixtures/fail/` using Typst's embedded fonts (`Libertinus Serif`, `New Computer Modern`, `DejaVu Sans Mono`) so CI runs deterministically on Linux, macOS, and Windows with `--ignore-system-fonts`.
3. Update `tests/corpus_regression.rs` and document any new config options in `src/rules/mod.rs`, `src/config.rs` (`STARTER_CONFIG`), `examples/typst-lens.toml`, and `README.md`. The drop-shadow ignore example in `README.md` is verified byte-for-byte by `tests/inline_ignore.rs`; change both together.

## Pull Requests

- Report security-sensitive findings privately as described in [`SECURITY.md`](SECURITY.md), not in public issues or PRs.
- Keep PRs focused and well-scoped.
- Ensure `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` all pass.
- All code, comments, fixtures, tests, and commit messages should be in English.
