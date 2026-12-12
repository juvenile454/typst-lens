// Container overflow across #block, inline #box (+ text collision), and #rect (Soft-Frame in Typst 0.15).
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Test: Container Overflow (`block`, `box`, and `rect`)

// Bug 1: Fixed-height #block overflow
#block(width: 120pt, height: 24pt, fill: rgb("#f8fafc"), stroke: 0.6pt + rgb("#94a3b8"), inset: 4pt)[
  This paragraph clearly breaks out of the fixed 24pt height of the enclosing block toward the bottom.
]

#v(55pt)
// Bug 2: Inline #box with fixed width/height overflowing into following text
Before #box(width: 45pt, height: 14pt, stroke: 0.5pt + red)[WayTooLongInlineBoxLabel] After.

#v(24pt)
// Bug 3: #rect with fixed height (Soft-Frame in Typst; must still be detected!)
#rect(width: 120pt, height: 24pt, fill: rgb("#fef2f2"), stroke: 0.6pt + rgb("#dc2626"), inset: 4pt)[
  This paragraph spills out of a `#rect(width: 120pt, height: 24pt)` to verify Soft-Frame rect detection.
]
