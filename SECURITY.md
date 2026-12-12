# Security Policy

## Reporting a vulnerability

Please report suspected vulnerabilities **privately** through
[GitHub Security Advisories](https://github.com/juvenile454/typst-lens/security/advisories/new)
on `juvenile454/typst-lens`. Do not open a public issue for an unfixed vulnerability.

Include the `typst-lens --version` output, the operating system, and a minimal `.typ` file or
command line that reproduces the problem. Only the latest `0.1.x` release is supported.

## Trust boundary: `typst-lens` runs the document it checks

`typst-lens` compiles the `.typ` files you give it in-process with Typst 0.15.1 before it
inspects the layout. Checking a document therefore means *evaluating* it:

- Typst markup is a Turing-complete scripting language. A hostile document can loop, allocate
  large amounts of memory, or produce huge layouts.
- The compiler reads any file below the Typst root (`--root`, by default the input file's
  directory) and loads fonts from `--font-path` and, unless `--ignore-system-fonts` is set,
  from the system.
- Typst parses CSL (XML) bibliography styles, images, and fonts that the document references.
- `--offline` only prevents `@preview` package **downloads** (cached packages still load). It
  is **not a sandbox**: it does not restrict file reads, CPU, memory, or run time.

Treat checking a document like running `typst compile` on it.

## Recommended CI hardening for untrusted documents

When you check documents from pull requests of untrusted contributors (for example forks):

- Run the check in an **isolated job or runner** that holds **no secrets** and no deploy
  credentials. Do not check out untrusted code into a job that has them.
- Grant the workflow token **minimal permissions**: `contents: read` for the check itself.
  Uploading SARIF to Code Scanning needs `security-events: write`; keep that in a job that is
  separate from, or cautious about, untrusted input, and remember that GitHub does not hand
  write tokens to workflows triggered by fork pull requests.
- Set **time and memory limits** (for example `timeout-minutes:` on the job, `timeout` and
  `ulimit -v` or container limits around the command).
- Pass `--offline` and pin a pre-populated `--package-cache-path` if you do not want documents
  to trigger package downloads.
- Pin the [action](docs/automation.md#github-action) to a reviewed commit SHA and select
  the binary release separately with `version`. Verify archives against `SHA256SUMS.txt`.
  Set `upload-sarif: "false"` for a check that should not upload reports.

## Sensitive data in diagnostics

Diagnostics quote short excerpts of the checked document: messages contain truncated text
runs (for example `"CI before publishing."`), and `pretty` output shows source lines. Console
logs, `--format json` reports, and **SARIF uploaded to GitHub Code Scanning** can therefore
contain text from the checked documents. In a public repository, Code Scanning alerts are
visible according to the repository's access rules. Do not check documents that contain
secrets or confidential text in jobs whose logs or alerts are broader than the document's
audience.

## Known transitive advisories (dependency audit status)

`cargo audit` currently reports two denial-of-service advisories for the transitive
dependency `quick-xml 0.38.4`:

| Advisory | Crate | Fixed in |
|---|---|---|
| [RUSTSEC-2026-0194](https://rustsec.org/advisories/RUSTSEC-2026-0194.html) | `quick-xml 0.38.4` | `0.41.0` |
| [RUSTSEC-2026-0195](https://rustsec.org/advisories/RUSTSEC-2026-0195.html) | `quick-xml 0.38.4` | `0.41.0` |

- **Path:** `typst =0.15.1` → `hayagriva 0.10.1` → `citationberg 0.7.0` → `quick-xml 0.38.x`.
  `citationberg 0.7.0` requires `quick-xml 0.38.x`, so a plain `Cargo.lock` update cannot fix
  it, and `typst-lens` deliberately pins `typst =0.15.1`.
- **Reachability:** Typst loads CSL styles as XML for `#bibliography`. Whether the advisories
  are reachable through those code paths has **not** been demonstrated, and no attack on
  `typst-lens` has been shown. Treat it as a possible denial of service on hostile input,
  which the isolation advice above already covers.
- **Tracking:** both advisories are ignored with a written justification in
  [`.cargo/audit.toml`](https://github.com/juvenile454/typst-lens/blob/main/.cargo/audit.toml). The CI `security-audit` job runs `cargo audit` on
  every push to `main`, every pull request, and weekly, so any *new* security vulnerability
  advisory fails the build (informational `unmaintained`, `unsound`, and `yanked` notices are
  logged as warnings).
- **Next step:** re-evaluate immediately when Typst is upgraded past `0.15.1`, then remove
  the ignores.

## Scope

In scope: memory-safety or logic bugs in `typst-lens` itself, the composite GitHub Action
(`action.yml`), the release workflow and archives, and the SARIF/JSON output. Out of scope:
vulnerabilities in Typst or other third-party crates that are not made worse by `typst-lens`
(report those upstream), and resource exhaustion by documents that Typst itself accepts.
