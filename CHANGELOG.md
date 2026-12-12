# Changelog

All notable changes to `typst-lens` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-12

### Added
- Deterministic layout preflight linter built on Typst `=0.15.1` and `typst-kit =0.15.1` with embedded `typst-assets` fonts (`--features embedded-fonts` enabled by default).
- Six calibrated frame-level preflight rules:
  - `glyph/missing` (default `error`): detects `.notdef` glyphs while ignoring whitespace and Unicode `Default_Ignorable` codepoints.
  - `layout/clipped-overflow` (default `error`): detects text clipped by `clip: true` containers while skipping `image(..., fit: "cover")`. For outer ancestors, nested `clip: true` containers narrow the effective text bounds, so text hidden by an inner clip no longer produces a false outer overflow; the clip that actually hides the text still reports it.
  - `layout/box-overflow` (default `error`): detects overflow from `#block`, `#box`, `#rect`, and `#circle` containers using Typst's `cap-height..baseline` model, with the same nested-clip effective bounds for outer ancestors. A small rightward overhang of optical right-margin hanging punctuation in justified paragraphs is tolerated.
  - `layout/page-overflow` (default `error`): detects visible text extending past physical page edges or an optional `--margin` safety inset.
  - `layout/text-overlap` (default `error`): y-sorted sweep-line collision detector over clipped visible ink boxes. Headers and footers are checked (identified through Typst's `ArtifactKind`); `page.background` and `#pdf.artifact(kind: "watermark")` content is skipped, as are equations, rotated text, and low-opacity text. Unrotated opaque text in `page.foreground` is reported unless marked as a watermark artifact or suppressed. Per-page caps (`50` reported unsuppressed findings, `2,000` candidate collisions, `50,000` pair checks) are applied after suppression and truncation is reported visibly (and fails `--strict`). Each pair diagnostic carries `related_locations` pointing at the other text run.
  - `a11y/contrast` (default `warn`): **WCAG 2.1 AA only**. Uses the effective scaled font size for the large-text threshold, painter's order alpha compositing, opaque solid cards that correctly cover gradients and other unclear layers, conservative skips on complex backgrounds, `raw` block deduplication, and luminance-aware hints (lighten or darken depending on the background).
- Font and text-loss preflight safeguards:
  - Exit `2` when no fonts are available at all, when a `--font-path` does not exist or is not a directory, and when an explicit `--pages` selection matches no page of the document. A deliberate `[ignore].pages` still exits `0` with `checked_pages: 0`.
  - Two-signal missing-font and text-loss detection: Typst's `unknown font family` warnings, plus a missing default font (`Libertinus Serif`) or zero laid-out text runs despite text in the source (for example `fallback: false` or CJK text without a covering font).
  - `--allow-missing-font <FAMILY>` and `[project] allow_missing_fonts = []` for expected, package-provided fonts.
  - `--strict` fails on linter warnings, un-allowlisted font warnings, and truncated checks; ordinary non-font Typst compiler warnings are shown but do not fail it.
  - Compiler warnings and notes are visible in `pretty`, `short`, `json`, and `sarif` output; `pretty` prints `checked:` instead of `ok:` when font warnings or truncation occurred.
- CLI commands `check`, `rules`, and `init` with `typst compile` flag parity (`--root`, `--font-path`, `--ignore-system-fonts`, `--ignore-embedded-fonts`, `--input`, `--package-path`, `--package-cache-path`, `--creation-timestamp`, `--features`) plus `--offline`, `--strict`, `--margin`, `--pages`, `--allow-missing-font`, `--deny`/`--warn`/`--allow`. Missing input files, compile errors, and invalid configuration or flags exit `2` with diagnostics on `stderr` and an empty `stdout`, including under `-f json` and `-f sarif`.
- Auto-discovered `typst-lens.toml` configuration. `[ignore].files` patterns match paths relative to the Typst root and to the directory containing the discovered `typst-lens.toml`.
- Typst-AST inline suppression comments (`// typst-lens: ignore[...]`, `// typst-lens: ignore-file[...]`): block comments are masked out when deciding which line a comment targets (prefix and trailing `/* ... */` comments target their own line), and a `layout/text-overlap` pair can be suppressed from either side of the colliding pair.
- Four output formats: `pretty` and `short` (`codespan-reporting`), versioned JSON (`typst-lens.report.v1` / `typst-lens.batch.v1`, with `checked_pages`, `compiler_warnings`, `font_warnings`, and `truncated` in `summary`), and OASIS SARIF `2.1.0` for GitHub Code Scanning (`columnKind: "unicodeCodePoints"`, RFC 3986 percent-encoded URIs, `relatedLocations`, `invocations` with `executionSuccessful`/`exitCode`/`toolExecutionNotifications`; no custom `primaryLocationLineHash`, so GitHub computes its own).
- Hardened Linux composite GitHub Action (`action.yml`): `x86_64` and `aarch64` runners, SHA256 verification of the downloaded release archive, newline-separated `input` list (safe for paths with spaces), rejection of `-f`/`--format` in `args` when `upload-sarif: true`, propagation of SARIF generation failures, optional `binary-path` input for testing a local binary before tagging, and `github/codeql-action/upload-sarif@v4`.
- Third-party notice bundle: `NOTICE` plus `THIRD_PARTY_NOTICES.md` ship in the source crate, in every release archive, and in the Action install directory.
- `SECURITY.md` with the trust boundary (`--offline` is not a sandbox), CI hardening advice for untrusted documents, and the tracked transitive advisories `RUSTSEC-2026-0194`/`RUSTSEC-2026-0195` for `quick-xml 0.38.4` (via `typst` → `hayagriva` → `citationberg`), audited in CI through `.cargo/audit.toml`.
