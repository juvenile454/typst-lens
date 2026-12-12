# Changelog

All notable changes to `typst-lens` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-12

### Layout checks

`typst-lens` checks the finished layout before you export a PDF. It includes Typst
0.15.1 and its default fonts. No browser or template annotations are required.

- **Clipping and overflow:** find text cut off by a clip, spilling out of a box or
  running past a page edge. Set `--margin` to enforce an inset. Nested clips limit
  what outer boxes see; the checks allow for hanging punctuation and math.
- **Text collisions:** find overlapping runs, including headers and footers. Reports
  link both source locations when available. Safety limits are visible in reports.
- **Missing glyphs:** find characters that render as a missing-glyph box. Separate
  warnings flag unavailable font families and possible text loss.
- **Contrast:** check text on solid backgrounds against WCAG 2.1 AA, accounting for
  scaling and transparency. Uncertain backgrounds are skipped rather than guessed.

### Command line

- Run `typst-lens check` on one or more files, inspect defaults with `typst-lens rules`
  and create a project config with `typst-lens init`.
- Set thresholds in `typst-lens.toml`, override severity on the command line and use
  Typst comments for local exceptions. The examples include a broken report and its fix.
- Pass the same project root, inputs, fonts and packages as your Typst build. `--offline`
  blocks package downloads. `--allow-missing-font` covers expected family warnings.
- Exit `0` means pass, `1` means a failed policy and `2` means the check could not run.
  Add `--strict` to fail on rule warnings, unexpected font warnings and truncated checks.

### Automation

- Human-readable `pretty` and `short` output, versioned JSON (`typst-lens.report.v1`
  and `typst-lens.batch.v1`) and SARIF 2.1.0 for GitHub Code Scanning.
- Linux composite GitHub Action for x86-64 and ARM64, with SHA-256 verification,
  multiple input paths, optional SARIF upload and a local binary override.

### Distribution and security

- Release targets: Linux (static musl) and macOS on x86-64 and ARM64, plus Windows
  on x86-64. The source crate and binary archives include third-party notices.
- The security policy covers untrusted documents and two tracked transitive `quick-xml`
  advisories, `RUSTSEC-2026-0194` and `RUSTSEC-2026-0195`. Offline mode is not a sandbox.
