# Rule reference

[Quick start](../README.md#quick-start) · [Configuration](configuration.md) · [CI and reports](automation.md)

`typst-lens` inspects text **after** Typst has laid it out. It can tell which words
cross a boundary, but not whether you intended that effect. Each rule below includes
its defaults, a possible fix and cases where the check deliberately stays silent.

[Clipping](#clipping) · [Box overflow](#box-overflow) · [Page overflow](#page-overflow) ·
[Text overlap](#text-overlap) · [Missing glyphs](#missing-glyphs) · [Contrast](#contrast)

## Clipping

`layout/clipped-overflow` · **error** · `tolerance_pt = 1.5`

A `clip: true` container can hide part of a line or an entire line without a compiler
error. Increase the height, let it grow with `height: auto`, or shorten the text.
Removing the clip alone can leave a [box overflow](#box-overflow).

The rule reports one finding per affected container. It ignores the internal crop used
by `image(..., fit: "cover")`. An inner clip limits what outer containers see, so the
clip that hides the text is reported, not every ancestor.

**Try it:** compare the first card in the [broken](../examples/broken-report.typ)
and [fixed](../examples/fixed-report.typ) reports. The text is identical.

## Box overflow

`layout/box-overflow` · **error** · `tolerance_pt = 1.5` · `math_tolerance_pt = 3.0`

Text extends beyond an unclipped container such as a `#block`, `#box`, `#rect` or
`#circle`. Check the available width after insets and avoid fixed heights for content
that can wrap.

Both container checks measure from cap height to baseline, so ordinary descenders
do not count as overflow. The box check also tolerates hanging punctuation up to
`0.25em` at either horizontal edge. Nested clips limit the visible child bounds.

Typst 0.15.1 can fold a small soft frame (up to five items) into its parent. In that
case a small rectangle may no longer have its own boundary to check. A fixed-height
`#block` preserves a hard frame.

## Page overflow

`layout/page-overflow` · **error** · `tolerance_pt = 1.0` · no inset by default

Visible text crosses the physical page edge. Move it inward or allow it to wrap.
For print, `typst-lens check report.typ --margin 10mm` checks a safety inset from
all four edges. This does not change the document's own margins. Use `pt`, `mm`,
`cm`, `in` or `0`.

The check uses visible ink after clipping. It includes ordinary headers and footers
and transformed bounds for rotated text. Full-bleed shapes and fully clipped text do
not count. In backgrounds and artifacts, rotated, skewed or low-opacity text is exempt.

## Text overlap

`layout/text-overlap` · **error** · `min_overlap_pt = 2.0` · `min_vertical_ratio = 0.25`

Two visible text runs collide. Check the positions of both runs, especially fixed
placements and page furniture. The second location, when available, appears in
`related_locations` in JSON and `relatedLocations` in SARIF.

- Both dimensions of the intersection must reach `min_overlap_pt`. It must cover at
  least `min_vertical_ratio` of the shorter run's height and either 3 pt or 35% of the
  narrower run's width.
- The check includes headers, footers and ordinary `page.foreground` text. It skips
  equations, rotated or skewed text, solid text below 25% opacity, `page.background`
  and explicit watermark artifacts. Mark a watermark with
  `#pdf.artifact(kind: "watermark")[...]` or use a [local ignore](configuration.md#inline-ignores).

### When a check is truncated

A top-to-bottom sweep avoids comparing runs that cannot touch vertically. Dense rows
can still require many comparisons, so these limits apply **per page**:

| Limit | What counts |
| ---: | --- |
| 50 | Reported collisions, excluding suppressed findings |
| 2,000 | Confirmed collisions, including suppressed ones |
| 50,000 | Pair comparisons, even if the runs do not collide |

If the check stops early, every output format includes a note, JSON sets
`summary.truncated` to `true`, and `--strict` fails. Treat the results as incomplete.

## Missing glyphs

`glyph/missing` · **error**

The chosen font produced glyph ID zero (`.notdef`), often drawn as an empty box.
Choose a font that covers the reported code point or enable fallback. Whitespace
and Unicode default-ignorable characters are excluded.

A silent fallback that produces a valid glyph is not an error. An unavailable font
*family* is a separate [font warning](configuration.md#missing-fonts), not proof that
an individual character is missing.

## Contrast

`a11y/contrast` · **warning** · `min_ratio = 4.5` · `min_large_ratio = 3.0` · `check_raw = true`

The default thresholds follow WCAG 2.1 AA: **4.5:1** for normal text and **3:1** for
large text (at least 18 pt, or 14 pt if bold, after scaling). Darken text on a light
background or lighten it on a dark one.

The rule composites solid colors in drawing order. It skips uncertain backgrounds
such as images, gradients, patterns, transparent pages and complex or partially
covering shapes. An opaque solid card on top of a gradient can still be checked.
Repeated color pairs in a syntax-highlighted `raw` block produce one warning per pair.
Set `check_raw = false` to skip those blocks.

This is a text contrast check, **not** a PDF/UA or accessibility certification.

## Source locations and scope

The reported column marks the start of the source range Typst provides, not necessarily
its first hidden word. In the [demo](../examples/broken-report.typ#L22), `22:73` points
to the dash before “peak load”, even though the hidden text starts at “verified”.

Passing `"strings"` to a macro rather than `[content]` can point to the definition
instead of the call site. Generated content may have no source location at all.
Use `typst compile` for PDF output, `typstyle` for formatting, `tinymist` for editor
diagnostics and a dedicated validator such as veraPDF for PDF/UA structure.

## Calibration and performance

The [regression corpus](../tests/corpus_regression.rs) covers 18 clean documents and
8 deliberately broken cases. The clean set produced no geometry or missing-glyph false
positives; all eight failure cases triggered their expected checks. These are regression
results, not a detection rate for arbitrary documents.

A separate smoke test found no errors or geometric or glyph false positives across ten
Typst Universe packages: `cheq`, `cetz`, `touying`, `charged-ieee`, `ilm`, `gentle-clues`,
`codly`, `fletcher`, `basic-resume` and `lovelace`. Templates such as `touying` and `codly`
can still trigger contrast warnings. Review those before adopting `--strict`.

Indicative local measurements on Ubuntu 24.04, Intel Core i5-1340P, release build with
`--ignore-system-fonts`. Times include compilation, frame extraction, all six rules and
inline ignores. They are not performance guarantees.

| Document | Pages | Elapsed | Peak RSS |
| --- | ---: | ---: | ---: |
| Short report | 1 | 6.4 ms | 25.4 MB |
| Technical report | 14 | 19.0 ms | 31.3 MB |
| 100 sections and tables | 100 | 79–104 ms | 60.4 MB |
