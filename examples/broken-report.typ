// Temporary line-shift probe line 1
// Temporary line-shift probe line 2
// Compact demo report with 4 intentional layout & typography defects.
// Run: typst-lens check examples/broken-report.typ
#set page(width: 148mm, height: 170mm, margin: 12mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

#text(size: 17pt, weight: "bold")[Quarterly Release Report — Q4] \
#v(2pt)
// Defect 1 (a11y/contrast): faint #B8C2CC subtitle on white (1.81:1 < 4.5:1)
#text(size: 9.5pt, fill: rgb("#B8C2CC"))[Internal Operations Summary · Confidential Draft]

#v(10pt)
#grid(
  columns: (1fr, 1fr),
  gutter: 10pt,
  // Defect 2 (layout/clipped-overflow): clipped KPI card silently cuts off the last line
  block(
    width: 100%, height: 48pt, clip: true, inset: 8pt, radius: 5pt,
    fill: rgb("#f8fafc"), stroke: 0.7pt + rgb("#cbd5e1"),
  )[
    #text(size: 8pt, fill: rgb("#475569"))[THROUGHPUT] \
    #text(size: 15pt, weight: "bold")[1,420 units/h] \
    #text(size: 8.5pt, fill: rgb("#15803d"))[+8.4% vs. previous quarter — peak load verified on Line 2]
  ],
  block(
    width: 100%, height: 48pt, inset: 8pt, radius: 5pt,
    fill: rgb("#f8fafc"), stroke: 0.7pt + rgb("#cbd5e1"),
  )[
    #text(size: 8pt, fill: rgb("#475569"))[BUILD STATUS] \
    // Defect 3 (glyph/missing): missing emoji glyph with fallback disabled -> tofu box
    #text(size: 14pt, weight: "bold", fallback: false)[Ready #"\u{1F680}"]
  ],
)

#v(18pt)
*Executive Notes*
#v(4pt)
// Defect 4 (layout/box-overflow): fixed-height note box overflows its border
#block(
  width: 100%, height: 28pt, inset: 6pt, radius: 4pt,
  fill: rgb("#f8fafc"), stroke: 0.8pt + rgb("#94a3b8"),
)[
  Automated preflight checks run directly on Typst's laid-out frames so silent clipping, overflowing containers, text collisions, and missing glyphs are caught in CI before publishing.
]
