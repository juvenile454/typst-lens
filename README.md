# typst-lens

**Deterministic layout preflight linter for Typst documents** — catches silent clipping, container and page overflow, text collisions, missing glyphs, and low contrast without a browser, in milliseconds.

[![CI](https://github.com/juvenile454/typst-lens/actions/workflows/ci.yml/badge.svg)](https://github.com/juvenile454/typst-lens/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Typst 0.15.1](https://img.shields.io/badge/Typst-0.15.1-239dad.svg)](https://typst.app)

![typst-lens hero comparison showing compiled PDF defects alongside terminal diagnostics](assets/hero-comparison.png)

*The measurements in the graphic match a real run on [`examples/broken-report.typ`](examples/broken-report.typ) (`3 errors, 1 warning`); the terminal excerpt is compactly styled and not a verbatim copy of the real output.*

Typst compiles broken layouts cleanly (`exit 0`): a clipped KPI card silently drops lines, an unclipped box overprints the next paragraph, a missing glyph becomes a tofu box, and pale text slips past code review. `typst-lens` compiles your `.typ` files in-process using Typst 0.15.1 and inspects the finalized `Frame` geometry directly — zero headless Chromium, zero `<label>` boilerplate, exact `file:line:col` spans.

---

## Quickstart

### Install

**From a checkout (works today, Rust 1.92+):**

```bash
git clone https://github.com/juvenile454/typst-lens
cd typst-lens
cargo install --path . --locked
```

On Linux, building from source with default features links against system OpenSSL (requires OpenSSL development headers and `pkg-config`). Alternatively, build with vendored OpenSSL via `cargo install --path . --locked --features vendor-openssl` (requires a C compiler and `perl`).

**Prebuilt release archives:** once `v0.1.0` is published, [GitHub Releases](https://github.com/juvenile454/typst-lens/releases) will provide `typst-lens-v0.1.0-<target>.tar.xz` (Linux `musl` and macOS) or `.zip` (Windows) together with `SHA256SUMS.txt`. Verify the download before unpacking:

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

Each archive contains the binary plus `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md`, and `README.md`. The demo document `examples/broken-report.typ` lives in the repository checkout, **not** inside the release archive.

**`cargo binstall`:** `typst-lens` is not published on crates.io, so the bare `cargo binstall typst-lens` does not resolve it. Once the GitHub release exists, point `cargo binstall` at the checkout's manifest, which carries the `binstall` metadata and the release URL template (not yet exercised against a published release):

```bash
cargo binstall --manifest-path Cargo.toml typst-lens
```

Publishing to crates.io is an optional, separate step; this README will say so when it happens.

### Run on any Typst document (zero config)

```bash
typst-lens check report.typ

# Try the bundled demo document from a checkout (4 intentional defects: 3 errors, 1 warning):
typst-lens check examples/broken-report.typ

# List all rules and options:
typst-lens rules

# Generate a starter typst-lens.toml:
typst-lens init
```

`typst-lens check` mirrors `typst compile` flags (`--root`, `--font-path`, `--ignore-system-fonts`, `--ignore-embedded-fonts`, `--input K=V`, `--package-path`, `--package-cache-path`, `--creation-timestamp`, `--features`) and adds preflight controls (`--format`, `--strict`, `--allow-missing-font`, `--offline`, `--margin`, `--deny`/`--warn`/`--allow`, `--pages`, `--config`/`--no-config`).

---

## Preflight Rules

| Rule ID | Default | What it catches | Key safeguards |
|---|---|---|---|
| `glyph/missing` | `error` | Missing glyphs (`.notdef` / tofu boxes) | Skips whitespace & Unicode `Default_Ignorable` (`U+00AD`, `U+200B`, `U+2060`, VS) |
| `layout/clipped-overflow` | `error` | Text silently cut off inside `clip: true` containers | Ignores Typst's internal `image(..., fit: "cover")` clips; 1 finding per container; see nested clips below |
| `layout/box-overflow` | `error` | Text overflowing `#block`, `#box`, `#rect`, or `#circle` bounds | Uses `cap-height..baseline` box to eliminate Typst auto-height descender FPs; 3.0pt slack in equations; nested `clip: true` containers narrow the child bounds seen by outer ancestors (hidden text causes no false outer overflow); optical horizontal hanging punctuation (up to 0.25em on left/right edges) is tolerated |
| `layout/page-overflow` | `error` | Visible text extending past the page edge (or `--margin`) | Ignores full-bleed background shapes, clipped-out text, and low-opacity rotated watermarks; checks headers/footers |
| `layout/text-overlap` | `error` | Visible text runs colliding with each other | Clips before intersecting; y-sorted sweep-line; checks headers and footers; skips equations, rotated text, `page.background`, and `#pdf.artifact(kind: "watermark")`; per-page caps (see below) |
| `a11y/contrast` | `warn` | Low text contrast (**WCAG 2.1 AA** only) | Painter's order + alpha compositing; uses the effective scaled font size; opaque solid cards over gradients or other unclear layers are evaluated against the card; direction-aware hints (lighten vs. darken); conservatively skips gradients, tilings, images, transparent pages, and complex curves; deduplicates syntax-highlighted `raw` blocks |

**Details for `layout/text-overlap`:**

- The detector is a *y-sorted sweep-line*. It does not promise linear complexity: many boxes at the same height are still compared pairwise, which is why a pair-check cap exists.
- Per-page caps: at most `50` reported (unsuppressed) findings, `2,000` candidate collisions, and `50,000` pair checks. Hitting a cap is **reported visibly** (a note in every output format, `truncated: true` in JSON, a non-zero exit under `--strict`) instead of silently dropping findings. Suppressed findings do not count toward the 50.
- Headers and footers are checked. `page.background` content and `#pdf.artifact(kind: "watermark")` content are skipped.
- Typst 0.15.1 does **not** tag `page.foreground` as an artifact. Rotated or low-opacity (`alpha < 0.25`) foreground text stays exempt, but unrotated opaque text in `page.foreground` that overlaps body text **is** reported. Mark real watermarks with `#pdf.artifact(kind: "watermark")[...]` or suppress them with an inline ignore.
- Each collision lists the other text run as a related location (`related_locations` in JSON, `relatedLocations` in SARIF).

---

## Configuration & Inline Ignores

`typst-lens` automatically discovers `typst-lens.toml` upward from the input file up to `--root` (or `.git`). CLI flags always take precedence. `typst-lens init` writes a starter `typst-lens.toml` with these defaults (see also [`examples/typst-lens.toml`](examples/typst-lens.toml)):

```toml
# typst-lens.toml
[project]
ignore_system_fonts = false  # set true for fast, reproducible CI runs
ignore_embedded_fonts = false
offline = false
font_paths = []
# Font families whose "unknown font family" warnings are expected (case-insensitive)
allow_missing_fonts = []

[rules]
"glyph/missing" = "error"

[rules."layout/clipped-overflow"]
severity = "error"
tolerance_pt = 1.5

[rules."layout/box-overflow"]
severity = "error"
tolerance_pt = 1.5
math_tolerance_pt = 3.0

[rules."layout/page-overflow"]
severity = "error"
tolerance_pt = 1.0
# margin = "10mm"            # optional inner safety margin

[rules."layout/text-overlap"]
severity = "error"
min_overlap_pt = 2.0
min_vertical_ratio = 0.25

[rules."a11y/contrast"]
severity = "warn"
min_ratio = 4.5              # WCAG 2.1 AA normal text
min_large_ratio = 3.0        # WCAG 2.1 AA large text
check_raw = true

[ignore]
pages = []                   # e.g. [1] to skip a decorative cover page
files = []                   # e.g. ["generated/*.typ"]
```

### `[ignore].files` path basis

Each pattern is matched against the file's path relative to the **Typst root** (`--root`, by default the input file's directory) **and** against its path relative to the **directory containing the discovered `typst-lens.toml`**. With a project-level `typst-lens.toml` and `files = ["generated/*.typ"]`, `typst-lens check generated/one.typ` is therefore ignored without passing `--root`.

### Missing fonts

If a document names a font family that is not available (Typst warns `unknown font family`), or the default font `Libertinus Serif` is missing, text can silently vanish or change layout. `typst-lens` reports such **font warnings** in every output format and fails `--strict` on them. Declare expected gaps, for example fonts that a package ships itself, with `--allow-missing-font <FAMILY>` (repeatable, case-insensitive) or `[project] allow_missing_fonts = ["Family"]`.

If you disable the embedded fonts (`--ignore-embedded-fonts`) and set your font only through a show rule such as `#show: it => text(font: "...", it)`, the default-font check cannot see it; allowlist `"Libertinus Serif"` in that case. Conversely, the AST text-loss heuristic detects literal `fallback: false` and static markup text; dynamically computed `fallback` booleans in documents that generate all text from functions without `Libertinus Serif` remain outside static AST inspection.

### Inline ignores

For localized intentional exceptions, add an AST-parsed comment directly in your `.typ` file (comment-like text inside string literals is never misread). This example passes standalone on a plain white page, even under `--strict` (it is verified by the test suite):

```typst
// Intentional drop-shadow overlay (overlap + contrast suppressed) and muted caption
#place(top + left)[#text(size: 16pt, weight: "bold")[Heading]]
// typst-lens: ignore[layout/text-overlap, a11y/contrast]
#place(top + left, dx: 1pt, dy: 1pt)[#text(size: 16pt, weight: "bold", fill: rgb("#cbd5e1"))[Heading]]

#v(28pt)
#text(fill: rgb("#94a3b8"))[Muted caption] // typst-lens: ignore[a11y/contrast]
```

- A comment on its own line applies to the next line of code; a trailing comment applies to its own line.
- Block comments work the same way: a prefix or trailing `/* typst-lens: ignore[...] */ #code` targets the line it sits on.
- `layout/text-overlap` reports a colliding **pair**, so it can be suppressed from **either side** of the pair (either text run's line, or the `ignore-file` / `[ignore].files` entry of a *project* file).

File-level ignores are supported within the first 10 lines:

```typst
// typst-lens: ignore-file[a11y/contrast]
```

---

## CI & GitHub Code Scanning (SARIF 2.1.0)

Run the CLI directly in any CI system:

```bash
typst-lens check docs/report.typ --ignore-system-fonts --offline
```

Add `--strict` when you want more than errors to fail the build. It is **optional** and stricter than the default (see [Exit Codes](#exit-codes)); start without it. `--strict` makes these exit `1`:

- linter warnings (for example `a11y/contrast`),
- font warnings that are not allowlisted (including a missing default font or text that vanished from the layout),
- checks that were truncated by a safety cap.

Ordinary Typst compiler warnings that are not font-related (such as package deprecations) are printed but do **not** fail `--strict`.

### Composite GitHub Action

Use the bundled composite action to fail PRs on layout regressions and surface findings inline in GitHub Code Scanning (available once `v0.1.0` is published):

```yaml
name: Typst Preflight
on: [push, pull_request]

jobs:
  preflight:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      security-events: write
    steps:
      - uses: actions/checkout@v4
      - uses: juvenile454/typst-lens@v0.1.0
        with:
          input: |
            docs/report.typ
            docs/slides.typ
          args: --ignore-system-fonts
          upload-sarif: "true"
```

Requirements and limits:

- **Linux runners only** (`x86_64` and `aarch64`); the action needs `python3`, `curl`, `tar`, and `sha256sum`.
- `input` is **newline-separated**: one file path per line (paths with spaces are safe).
- With `upload-sarif: "true"` the action selects the output format itself. Do **not** pass `-f`/`--format` in `args`; it is rejected with exit `2`.
- GitHub Code Scanning needs `permissions: security-events: write`, and either a public repository or GitHub Advanced Security.
- The optional `binary-path` input uses a locally built binary instead of downloading a release, so you can test the action before tagging (`uses: ./`).
- `version` (default `v0.1.0`) selects the release archive to download and verify against `SHA256SUMS.txt`.

Or generate SARIF yourself:

```bash
typst-lens check docs/report.typ --ignore-system-fonts --format sarif > typst-lens.sarif
```

---

## AI Agent Integration (`--format json`)

`typst-lens check doc.typ --format json` emits a compact, deterministically sorted **`typst-lens.report.v1`** payload (for multiple files, **`typst-lens.batch.v1`** `{ schema, ok, reports }`). The excerpt below is shortened (one of four diagnostics shown); `duration_ms` varies from run to run, everything else is deterministic for a fixed `--creation-timestamp`:

```json
{
  "schema": "typst-lens.report.v1",
  "tool": { "name": "typst-lens", "version": "0.1.0", "typst_version": "0.15.1" },
  "input": "examples/broken-report.typ",
  "ok": false,
  "summary": {
    "pages": 1, "checked_pages": 1, "errors": 3, "warnings": 1, "suppressed": 0,
    "compiler_warnings": 0, "font_warnings": 0, "truncated": false, "duration_ms": 7.2
  },
  "compiler_warnings": [],
  "diagnostics": [
    {
      "rule": "layout/box-overflow",
      "severity": "error",
      "page": 1,
      "message": "text overflows block container by 10.7pt (bottom): \"CI before publishing.\"",
      "location": { "file": "broken-report.typ", "line": 42, "column": 52, "origin": "project" },
      "metrics": { "overflow_pt": 10.7, "direction": "bottom", "container_kind": "block", "overflowing_runs": 1, "container_pt": [351.5, 28.0] },
      "hint": "Increase container height by at least 10.7pt, shorten the text, or set `height: auto`."
    }
  ]
}
```

### Exit Codes

| Exit code | Meaning |
|---|---|
| `0` | Passed: no `error` diagnostics (and, with `--strict`, no `warn` diagnostics, no font warnings, and no truncated check) |
| `1` | One or more preflight diagnostics exceeded the threshold |
| `2` | Usage, configuration, or I/O problem — see below |

Exit `2` is returned for: a missing input file, a Typst compilation error, an invalid configuration file or flag, an offline package download that is blocked, **0 available fonts**, a nonexistent or non-directory `--font-path`, and a `--pages` selection that matches 0 pages of the document. In all of these cases `typst-lens` writes the error to **`stderr`** and keeps **`stdout` completely empty** — even with `-f json` and `-f sarif` — so machine consumers never parse a half-written report. (Pages skipped deliberately through `[ignore].pages` exit `0` and report `checked_pages: 0`.)

---

## Security & Trust Boundary

`typst-lens` evaluates the documents it checks. `--offline` blocks `@preview` package downloads, but it is **not a sandbox**: Typst markup is Turing-complete, reads files inside `--root`, and parses CSL XML. Check untrusted pull-request documents only in isolated jobs without secrets, with minimal token permissions (`contents: read`) and time and memory limits. Console output, JSON, and SARIF uploads can contain short text excerpts from the checked documents.

The transitive dependency `quick-xml 0.38.4` has two open denial-of-service advisories (`RUSTSEC-2026-0194`, `RUSTSEC-2026-0195`) that cannot be fixed without a Typst upgrade; they are tracked in `.cargo/audit.toml` and audited in CI. See [`SECURITY.md`](SECURITY.md) for the full policy, hardening advice, and how to report a vulnerability privately.

---

## Benchmarks & False-Positive Calibration

Indicative single measurements on Ubuntu 24.04 (Intel Core i5-1340P, release binary, `--ignore-system-fonts`, end-to-end compile + frame extraction + all 6 rules + AST ignores). They are not guarantees for arbitrary documents:

| Document | Pages | End-to-End Time | Peak RSS | Findings |
|---|---:|---:|---:|---:|
| Single-page report | 1 | ~6.4 ms | 25.4 MB | 0 |
| Medium technical report | 14 | ~19.0 ms | 31.3 MB | 0 |
| Stress document (100 sections + 100 tables) | 100 | ~79–104 ms | 60.4 MB | 0 |

- **Regression corpus:** 0 geometric or glyph false positives across all 18 clean fixtures (multi-page reports, invoices, CVs, two-column IEEE math, slides, RTL/multilingual, bleed, dark mode, images/SVGs, gradients) and 100% recall across all 8 failure fixtures. This is a regression corpus, not a general detection rate.
- **Typst Universe smoke test:** 0 errors and 0 geometric/glyph false positives across 10 popular packages (`@preview/cheq`, `cetz`, `touying`, `charged-ieee`, `ilm`, `gentle-clues`, `codly`, `fletcher`, `basic-resume`, `lovelace`). Some templates do produce `a11y/contrast` warnings (for example `touying`, `codly`) and package-internal compiler warnings, so `--strict` is not a drop-in default for every template.

---

## Typst Version Compatibility

Because Typst's Rust crate APIs are pre-1.0, `typst-lens` pins an exact Typst version per minor series:

| `typst-lens` | Typst version | Minimum Rust (MSRV) |
|---|---|---|
| `0.1.x` | `0.15.1` | `1.92` |

---

## Non-Goals & Known Limitations

- **Not a compiler replacement, formatter, AST linter, or PDF/UA validator:** Keep using `typst compile` for output generation, `typstyle` for formatting, `tinymist` for editor diagnostics, and `veraPDF` for PDF/UA accessibility structure validation.
- **Silent font fallback:** When Typst's `fallback: true` silently substitutes another font without a warning, no `.notdef` glyph is produced in the laid-out `Frame`, so `glyph/missing` does not flag it. Missing font *families* are caught through font warnings (see [Missing fonts](#missing-fonts)).
- **Complex backgrounds for `a11y/contrast`:** Text placed over gradients, tiling patterns, raster/SVG images, transparent pages, or non-rectangular complex curves is conservatively skipped rather than guessed; an opaque solid card drawn on top is evaluated normally.
- **Small `#rect` inlining:** In Typst 0.15.1, `Frame::should_inline` inlines small `Soft` frames (`<= 5` items) directly into their parent frame. Fixed-height `#block` elements are always `FrameKind::Hard` and are never inlined.
- **Rotated text collisions:** Rotated/skewed text is checked by `layout/page-overflow` (via transformed bounding box) but excluded from `layout/text-overlap` in v0.1 to avoid axis-aligned bounding-box false positives.
- **Macro string arguments:** Passing plain `"strings"` instead of `[content]` to a macro causes Typst spans to point to the macro definition rather than the call site.

---

## License & Third-Party Notices

Licensed under the [Apache License, Version 2.0](LICENSE). Third-party attributions and license texts are in [`NOTICE`](NOTICE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md): they ship in the source crate, in every release `.tar.xz`/`.zip` archive, and in the GitHub Action's install directory. If you install only the binary (`cargo install`, `cargo binstall`), find the same files in the repository at the matching tag.

These notices cover the fonts embedded through `typst-assets` (Libertinus Serif, New Computer Modern, DejaVu, and others, each under its own license) and the CSL styles and locales embedded by `hayagriva 0.10.1`. The latter are individual `.cbor` files whose attribution travels in their per-file `info` metadata; the attribution requirements are summarized in `THIRD_PARTY_NOTICES.md`.
