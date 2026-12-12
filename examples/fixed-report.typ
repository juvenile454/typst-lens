// The same report as broken-report.typ, with all four issues fixed.
// Run: typst-lens check examples/fixed-report.typ --strict
#set page(width: 148mm, height: 170mm, margin: 12mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

#text(size: 17pt, weight: "bold")[Quarterly Release Report — Q4] \
#v(2pt)
// 1. Darken the subtitle so it meets the normal-text contrast threshold.
#text(size: 9.5pt, fill: rgb("#475569"))[Internal Operations Summary · Confidential Draft]

#v(10pt)
#grid(
  columns: (1fr, 1fr),
  gutter: 10pt,
  // 2. Let the card grow when the last line wraps, even with clipping on.
  block(
    width: 100%, height: auto, clip: true, inset: 8pt, radius: 5pt,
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
    // 3. Use a text label instead of an emoji the selected font cannot draw.
    #text(size: 14pt, weight: "bold", fallback: false)[Ready]
  ],
)

#v(18pt)
*Executive Notes*
#v(4pt)
// 4. Size the note to its contents rather than assuming it fits in 28pt.
#block(
  width: 100%, height: auto, inset: 6pt, radius: 4pt,
  fill: rgb("#f8fafc"), stroke: 0.8pt + rgb("#94a3b8"),
)[
  Automated preflight checks run directly on Typst's laid-out frames so silent clipping, overflowing containers, text collisions, and missing glyphs are caught in CI before publishing.
]
