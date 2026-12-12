# Configuration

[Quick start](../README.md#quick-start) · [Rule reference](rules.md) · [CI and reports](automation.md)

Run `typst-lens check report.typ` without a config file to use the defaults. To share
settings with your team, run `typst-lens init` in the project directory. It writes
[`typst-lens.toml`](../examples/typst-lens.toml) and refuses to overwrite an existing
file unless you pass `--force`.

## Start small

For example, require a 10 mm safety margin and treat low contrast as an error.
This is a complete config; omitted rules keep their defaults.

```toml
[rules."layout/page-overflow"]
margin = "10mm"

[rules."a11y/contrast"]
severity = "error"
```

To try the same policy without editing a file:

```sh
typst-lens check report.typ --margin 10mm --deny a11y/contrast
```

- Use `--deny`, `--warn` or `--allow` with a rule ID to set `error`, `warn` or `off`.
  Repeat a flag for multiple rules. If the same rule appears in several groups,
  `--deny` wins over `--warn`, which wins over `--allow`.
- To change just the severity in TOML, use `[rules]` with an entry such as
  `"glyph/missing" = "warn"`. Use a table instead when setting thresholds too.
- `--strict` changes the [pass criteria](automation.md#exit-codes), not the rule settings.
  Run `typst-lens rules` for defaults or `typst-lens check --help` for all options.

## Which file applies?

For **each input**, the search starts in its directory and stops at the first
`typst-lens.toml`. The upper limit is the explicit `--root` directory, or the first
ancestor containing `.git` if no root was supplied. The boundary directory itself is
searched. Without either boundary the search can reach the filesystem root.

`--config path/to/policy.toml` selects one file for all inputs. `--no-config` disables
discovery. Choose one, not both. Command-line overrides apply last.

The **Typst root** controls document paths and defaults to the input's directory.
Finding a config higher up does not change it. For example, run
`typst-lens check --root . chapters/main.typ` to resolve `/images` from the project root.

## Match your build

Use the same fonts, package versions, inputs and Typst version as the build that produces
your PDF. Otherwise, a different line break can change a preflight result.

```sh
typst-lens check report.typ --root . --font-path fonts --ignore-system-fonts
typst-lens check report.typ --input edition=print --creation-timestamp 1700000000
```

- **Fonts.** Default builds include Typst's embedded fonts and scan the system.
  `--ignore-system-fonts` disables the scan; `--ignore-embedded-fonts` disables the
  bundled set. Repeat `--font-path` to add directories. Command-line paths come before
  `[project].font_paths`, which resolve relative to the config file.
- **Packages.** `--package-path` selects a local package directory. `--package-cache-path`
  selects the download cache. `--offline` prevents `@preview` downloads but still allows
  cached packages. It is [not a sandbox](../SECURITY.md).
- **Document inputs.** Repeat `--input KEY=VALUE` for `sys.inputs`. A fixed Unix timestamp
  controls `datetime.today()`. Use `--features` for experimental Typst features.
- **Environment.** `TYPST_ROOT`, `TYPST_FONT_PATHS`, `TYPST_PACKAGE_PATH`,
  `TYPST_PACKAGE_CACHE_PATH` and `SOURCE_DATE_EPOCH` supply the corresponding CLI values.

### Missing fonts

An unknown family can change line breaks or leave text missing. First check the font
files on the machine that runs the check. For a known, intentional fallback, use
`--allow-missing-font "Family Name"` (repeatable) or the following settings:

```toml
[project]
ignore_system_fonts = true
font_paths = ["fonts"]
allow_missing_fonts = ["Family Name"]
offline = true
```

The allowlist matches family names case-insensitively. It does not install a font or
suppress a [`glyph/missing`](rules.md#missing-glyphs) error. Compiler warnings remain in
the report; allowed family warnings do not count against `--strict`.

The default-font check looks for **Libertinus Serif** unless it sees a top-level font
setting. If you disable embedded fonts and set a font only through a show rule, you may
need to allowlist `"Libertinus Serif"` after confirming the result. The text-loss check
can recognize static markup and literal `fallback: false`, but can miss text generated
entirely by functions with a computed fallback setting.

## Limit the scope

`--pages 1-3,5` checks physical pages 1, 2, 3 and 5, not printed page labels. A selection
that matches no page is an error. For recurring exceptions, use a config section:

```toml
[ignore]
pages = [1]
files = ["generated/*.typ"]
```

- `pages` skips rule checks. Deliberately skipping every page can pass with
  `checked_pages: 0`; inspect this field if your CI requires coverage.
- `files` suppresses findings by source path. It does **not** prevent compilation.
  A glob can match relative to either the Typst root or the config directory.
  With a project-level config, `generated/*.typ` therefore matches
  `typst-lens check generated/one.typ` even without `--root`.

## Inline ignores

Prefer a local exception when a design choice affects only one element:

```typst
// typst-lens: ignore[a11y/contrast] -- decorative page ornament
#text(fill: rgb("#cbd5e1"))[◆]
```

A standalone comment targets the next line of code. A trailing comment or a
`/* typst-lens: ignore[...] */` alongside code targets that line. Only actual Typst
comments count, never text inside strings. Unknown rule IDs produce a warning on stderr.

For several rules, separate IDs with commas. See the [drop-shadow example](../README.md#configuration).
Either side of a `layout/text-overlap` pair can carry the ignore. A file-level exception
on a related location applies only to project files, not third-party package files.

To suppress one rule for an entire file, put the directive in the first ten lines:

```typst
// typst-lens: ignore-file[a11y/contrast]
```
