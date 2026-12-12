# typst-lens

[![CI on main](https://github.com/juvenile454/typst-lens/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/juvenile454/typst-lens/actions/workflows/ci.yml)
[![Typst 0.15.1](https://img.shields.io/badge/Typst-0.15.1-087E8B)](https://typst.app/)
[![Rust 1.92 or newer](https://img.shields.io/badge/Rust-1.92%2B-99512E)](https://rust-lang.org/tools/install/)

**Catch layout errors in Typst before you export a PDF.** `typst-lens` checks the
finished pages and points back to your `.typ` source. No browser or template changes required.

[Quick start](#quick-start) · [Rules](#preflight-rules) · [Config](#configuration) · [CI](docs/automation.md) · [Contribute](CONTRIBUTING.md)

<p>
<picture>
  <source media="(max-width: 640px)" srcset="assets/hero-comparison-mobile.png">
  <img src="assets/hero-comparison.png" alt="The 48pt card clips “verified on Line 2” by 6.0pt at broken-report.typ:22:73. With automatic height, the entire line is visible.">
</picture>
</p>

Both reports compile, but the [original](examples/broken-report.typ#L22) hides
“verified on Line 2”. The [fix](examples/fixed-report.typ#L17) lets the card grow to fit the text.

## Quick start

Build from source with **Rust 1.92+**. On Linux, install `pkg-config` and the OpenSSL
development headers first. Typst is built in; you do not need a separate Typst CLI.

```sh
git clone https://github.com/juvenile454/typst-lens
cd typst-lens
cargo install --path . --locked
```

Check your own file with `typst-lens check report.typ`, or try the two examples from
the checkout. Run them separately: the first is **supposed to fail**.

```sh
typst-lens check examples/broken-report.typ --ignore-system-fonts
```

**Exit 1 · 3 errors, 1 warning.** A glyph is missing, the notes overflow, the subtitle
is too pale and the first card is clipped. Here’s the start of that diagnostic:

```text
error[layout/clipped-overflow]: text clipped by 6.0pt (bottom): "verified on Line 2"
   ┌─ broken-report.typ:22:73
```

```sh
typst-lens check examples/fixed-report.typ --ignore-system-fonts --strict
```

**Exit 0 · no findings.** The corrected report passes without disabling any rules.

<details>
<summary>Linux build alternative and release downloads</summary>

To build with vendored OpenSSL, use `cargo install --path . --locked --features vendor-openssl`.
You need a C compiler, `make` and Perl.

For prebuilt binaries, check [GitHub Releases](https://github.com/juvenile454/typst-lens/releases).
Use the source instructions above if the release is not available. The archive formats
are `.tar.xz` for Linux (musl) and macOS, and `.zip` for Windows. Download the matching
`SHA256SUMS.txt` and verify your archive before extracting it. With GNU coreutils, in
a directory containing just the archive and checksum file, run:

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
```

The archive includes the binary, README and license notices. The examples, illustration
and guides live in the [source repository](https://github.com/juvenile454/typst-lens).
The source build does not require `typst-lens` on crates.io. The manifest also contains
`cargo binstall` metadata, which requires published GitHub archives.

</details>

## Preflight rules

The first five rules report errors by default. Low contrast is a warning.

| Rule | What it catches |
| --- | --- |
| [`layout/clipped-overflow`](docs/rules.md#clipping) | Text cut off by a clip |
| [`layout/box-overflow`](docs/rules.md#box-overflow) | Text outside its container |
| [`layout/page-overflow`](docs/rules.md#page-overflow) | Text past the page edge or safety margin |
| [`layout/text-overlap`](docs/rules.md#text-overlap) | Colliding text runs |
| [`glyph/missing`](docs/rules.md#missing-glyphs) | Characters the font cannot draw |
| [`a11y/contrast`](docs/rules.md#contrast) | Low contrast on solid backgrounds |

Run `typst-lens rules` for defaults. See the [rule reference](docs/rules.md) for
thresholds, known blind spots and [measurements](docs/rules.md#calibration-and-performance).
A clean report is not a PDF/UA certification.

## Configuration

Start without a config. To share defaults, run `typst-lens init` in your project.
It creates `typst-lens.toml` with the [default settings](examples/typst-lens.toml).
To enforce a margin and fail on low contrast for a single run:

```sh
typst-lens check report.typ --margin 10mm --deny a11y/contrast
```

<details>
<summary>Example: allow an intentional text shadow and muted caption</summary>

A standalone comment targets the next line of code. A trailing comment targets
its own line. For an overlap, either side of the pair can carry the exception.

```typst
// Intentional drop-shadow overlay (overlap + contrast suppressed) and muted caption
#place(top + left)[#text(size: 16pt, weight: "bold")[Heading]]
// typst-lens: ignore[layout/text-overlap, a11y/contrast]
#place(top + left, dx: 1pt, dy: 1pt)[#text(size: 16pt, weight: "bold", fill: rgb("#cbd5e1"))[Heading]]

#v(28pt)
#text(fill: rgb("#94a3b8"))[Muted caption] // typst-lens: ignore[a11y/contrast]
```

</details>

The [configuration guide](docs/configuration.md) covers discovery, fonts, packages,
page selection and inline ignores. `typst-lens check --help` lists every flag.

## CI and reports

```sh
typst-lens check report.typ --format json
typst-lens check report.typ --format sarif > report.sarif
```

### Exit codes

- **`0`** — passed. Warnings are allowed by default.
- **`1`** — failed the selected policy. `--strict` also fails on rule warnings, font warnings not on the
  allowlist and truncated checks.
- **`2`** — could not run, for example because the document did not compile. Read stderr.

See [JSON, SARIF and the GitHub Action](docs/automation.md) for batch output, examples
and CI permissions.

**Check untrusted documents in isolation.** Typst evaluates the source, and diagnostics
can include document text. `--offline` is not a sandbox. Read the [security policy](SECURITY.md)
for CI precautions, two tracked `quick-xml` advisories and private reporting.

## Compatibility

| typst-lens | Built-in Typst | Minimum Rust |
| --- | --- | --- |
| `0.1.x` | `0.15.1` | `1.92` |

Use the same Typst version, fonts and inputs as your PDF build. See the
[changelog](CHANGELOG.md) for release notes and [Contributing](CONTRIBUTING.md)
for the code map and local checks.

## License

[Apache 2.0](LICENSE). Keep [NOTICE](NOTICE) and [third-party notices](THIRD_PARTY_NOTICES.md)
with redistributed binaries. They cover embedded fonts, CSL styles and locales, and other
dependencies. They ship with the source crate and the archives used by the GitHub Action. For
binary-only installs, use the notices from the matching source version.
