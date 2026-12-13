# CI and reports

[Quick start](../README.md#quick-start) · [Rule reference](rules.md) · [Configuration](configuration.md)

Run the same `check` command locally and in CI. Start with the normal exit policy,
then enable `--strict` when you have reviewed the warnings.

```sh
typst-lens check report.typ --ignore-system-fonts --offline
```

This example uses embedded fonts and assumes packages are already cached. Supply the
same [fonts and inputs](configuration.md#match-your-build) as your production build.

**Untrusted documents:** Typst evaluates the source. `--offline` prevents `@preview`
downloads; it does not prevent file reads or limit resource use. Use an isolated runner
without secrets, minimal permissions, time and memory limits, and a narrow Typst root.
Logs and uploaded reports can contain source text. Read the [security policy](../SECURITY.md)
before checking pull requests from forks.

## Exit codes

| Code | Meaning | What to do |
| ---: | --- | --- |
| `0` | Passed the selected policy | Check coverage if pages can be skipped. |
| `1` | Completed, but the policy failed | Read the report for findings or an incomplete check. |
| `2` | Could not run the check | Read stderr. Do not parse a report. |

By default, errors fail the check. `--strict` also fails on rule warnings, font warnings
that are not allowlisted, and [truncated overlap checks](rules.md#when-a-check-is-truncated).
Other Typst warnings, such as deprecations, do not fail strict mode.

A missing input, invalid flag or config, compilation failure, blocked package download,
invalid font directory, no available fonts or an unmatched `--pages` selection returns
`2` with **empty stdout**, even for JSON and SARIF. No partial batch is emitted for
these errors. Deliberately ignoring every page is different: `checked_pages` can be
zero even when the command succeeds.

## Choose a format

| `--format` | Use it for |
| --- | --- |
| `pretty` (default) | Source excerpts, measurements and hints in a terminal |
| `short` | One-line diagnostics in build logs |
| `json` | Scripts, editors and AI agents |
| `sarif` | GitHub Code Scanning and other SARIF 2.1.0 consumers |

## JSON

From the repository root, the first command returns `1` and still writes valid JSON.
The second demonstrates a batch. Run the commands separately if your shell stops on errors.

```sh
typst-lens check examples/broken-report.typ -f json
typst-lens check examples/*.typ -f json
```

- One input gives a `typst-lens.report.v1` object. Inspect `ok`, `summary`, `diagnostics`,
  `compiler_warnings` and optional `notes`. In `summary`, compare `checked_pages` with
  `pages`, check `truncated`, and separate `errors`, `warnings`, `font_warnings` and
  `suppressed`. `duration_ms` varies between runs.
- Multiple inputs give `typst-lens.batch.v1` with `schema`, `ok` and a `reports` array
  in input order. The batch passes only if every report passes.
- `typst-lens rules -f json` lists the rule IDs, defaults and options under
  `typst-lens.rules.v1`.

Here is the `layout/clipped-overflow` entry from the [broken report](../examples/broken-report.typ),
not the entire report:

```json
{
  "rule": "layout/clipped-overflow",
  "severity": "error",
  "page": 1,
  "message": "text clipped by 6.0pt (bottom): \"verified on Line 2\"",
  "location": {
    "file": "broken-report.typ",
    "line": 22,
    "column": 73,
    "origin": "project"
  },
  "metrics": {
    "clipped_runs": 1,
    "container_pt": [170.0, 47.3],
    "direction": "bottom",
    "overflow_pt": 6.0
  },
  "hint": "Increase clipped container height by at least 6.0pt, shorten the text, or remove `clip: true`."
}
```

Use the rule ID and metrics rather than parsing the English message. `location` can be
`null`; `hint` and `related_locations` are optional. The latter can point to the other
side of a text collision. Diagnostics are sorted deterministically for a fixed layout.

## SARIF

Run from the repository root so file locations resolve against the checkout:

```sh
typst-lens check report.typ -f sarif > report.sarif
```

The SARIF 2.1.0 log combines results in one run. A completed check with findings can
have `executionSuccessful: true` and `exitCode: 1`. Read `toolExecutionNotifications`
for compiler warnings and notes. Columns use Unicode code points. GitHub computes its
own line fingerprints.

## GitHub Action

The [composite action](../action.yml) runs on **Linux** (`x86_64` or `aarch64`).
It uses Bash and Python 3; downloading a release also needs `curl`, `tar` with xz
support and `sha256sum`.

### Check a source checkout

In a checkout of **this repository**, build the binary and use `binary-path` to skip
the download. This works without a published release and does not upload anything.

```yaml
name: Check the fixed report
on: [push]
permissions:
  contents: read
jobs:
  preflight:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    steps:
      - uses: actions/checkout@v4
        with:
          persist-credentials: false
      - run: cargo build --locked
      - uses: ./
        with:
          binary-path: target/debug/typst-lens
          input: examples/fixed-report.typ
          args: --ignore-system-fonts --offline --strict
          upload-sarif: "false"
```

### Use a release in another project

Uses the published `v0.1.0` release archives, verified against `SHA256SUMS.txt`. This
example uploads results only on trusted pushes to `main`. Replace the input paths with
your own. For a locked workflow, pin actions to reviewed commit SHAs and select the
binary version explicitly.

```yaml
name: Typst preflight
on:
  push:
    branches: [main]
permissions:
  contents: read
  security-events: write
jobs:
  preflight:
    runs-on: ubuntu-latest
    timeout-minutes: 5
    steps:
      - uses: actions/checkout@v4
        with:
          persist-credentials: false
      - uses: juvenile454/typst-lens@v0.1.0
        with:
          version: v0.1.0
          input: |
            docs/report.typ
            docs/slides.typ
          args: --ignore-system-fonts
          upload-sarif: "true"
```

- `input` takes one path per line. Spaces inside a path are fine. `args` accepts
  shell-style quoting for additional `check` options.
- `version` defaults to `v0.1.0` and selects the archive verified against `SHA256SUMS.txt`.
  It is independent of the action ref and ignored when `binary-path` is set.
- `upload-sarif` defaults to `"true"`. The action runs a second check to generate SARIF;
  do not pass `-f` or `--format` in `args` in this mode. Uploads require Code Scanning
  and `security-events: write`. In private repositories, also add `actions: read` under
  `permissions` and enable GitHub Code Security. See [GitHub's SARIF upload guide](https://docs.github.com/en/code-security/how-tos/find-and-fix-code-vulnerabilities/integrate-with-existing-tools/upload-sarif-file).
  For a check without uploads, set `upload-sarif: "false"` and keep only `contents: read`.
