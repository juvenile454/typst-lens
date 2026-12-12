# Contributing to typst-lens

## Report a problem

For a missed error or a false alarm, [open an issue](https://github.com/juvenile454/typst-lens/issues)
with a minimal `.typ` file, the exact command, `typst-lens --version`, your platform and
the expected and actual results. Include relevant fonts and config settings. Remove
private text from the document **and** the diagnostics before sharing.

For suspected vulnerabilities, use [private reporting](SECURITY.md#reporting-a-vulnerability)
instead of opening an issue or a pull request.

## Run locally

Use Rust 1.92 or newer with `rustfmt` and `clippy`. On Linux, install `pkg-config` and the
OpenSSL development headers. From the repository root:

```sh
cargo run --locked -- check examples/fixed-report.typ --ignore-system-fonts --strict
cargo run --locked -- check examples/broken-report.typ --ignore-system-fonts
```

The first command should pass. The second should exit `1` with **three errors and one
warning**. The [quick start](README.md#quick-start) explains the difference.

## Find the right module

| Area | Start here |
| --- | --- |
| Commands and configuration | [CLI](src/cli.rs), [entry point](src/main.rs), [TOML and overrides](src/config.rs) |
| Compilation and layout | [Pipeline](src/lib.rs), [files, packages and fonts](src/world.rs), [frame extraction](src/extract.rs) |
| Rules and exceptions | [Page model](src/model.rs), [rule registry](src/rules/mod.rs), [comment parser](src/ignore.rs) |
| Reports | [Dispatch](src/output/mod.rs), [terminal](src/output/pretty.rs), [JSON](src/output/json.rs), [SARIF](src/output/sarif.rs) |
| Automation | [Composite action](action.yml), [CI](https://github.com/juvenile454/typst-lens/blob/main/.github/workflows/ci.yml), [release packaging](https://github.com/juvenile454/typst-lens/blob/main/.github/workflows/release.yml) |

Keep the model, configuration, rules and output independent of Typst. Confine Typst
APIs to the world, extraction and comment adapters and the orchestration in `lib.rs`
and `main.rs`. This lets unit tests exercise the rules without compiling a document.

## Change a rule

1. Start with a failing case and a similar layout that **must not** be flagged. Add
   unit tests beside the rule in `src/rules/`. Prefer skipping genuinely ambiguous
   cases over guessing, for example when the background color is unknown.
2. Add small documents under [ok](tests/fixtures/ok/) and [fail](tests/fixtures/fail/).
   Use embedded fonts such as Libertinus Serif, New Computer Modern or DejaVu Sans Mono.
   Extend [the corpus assertions](tests/corpus_regression.rs), then run
   `cargo test --locked --test corpus_regression`. Check representative Typst Universe
   templates before tightening a rule.
3. Keep the registry, `STARTER_CONFIG` in `src/config.rs`, [sample TOML](examples/typst-lens.toml)
   and [rule reference](docs/rules.md) consistent. Update the [configuration guide](docs/configuration.md)
   and README when the user-facing behavior changes.
4. Check [CLI contracts](tests/cli_contract.rs) and [inline ignores](tests/inline_ignore.rs)
   as appropriate. The latter tests the README shadow example verbatim. Keep the two
   [demo reports](examples/) aligned if you change the comparison image or its measurements.

## Before opening a pull request

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

For packaging or dependency changes, verify the notice bundle with
`python3 scripts/verify-notices.py --dir . --require-openssl`.

Keep the change focused. Explain the behavior before and after, list the checks you ran
and use English for code, comments, fixtures, documentation and commit messages.
