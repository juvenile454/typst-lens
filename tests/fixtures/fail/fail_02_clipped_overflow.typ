// Silent clipping inside `clip: true` containers, plus `image(..., fit: "cover")` counter-proof.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Test: Silent Clipping (`clip: true`)

// Bug 1: Vertical clipping of overflowing paragraph
#block(width: 140pt, height: 24pt, clip: true, fill: rgb("#f1f5f9"), stroke: 0.6pt + rgb("#94a3b8"), inset: 4pt)[
  This paragraph is far too long for a fixed 24pt clipped box and silently loses multiple lines of content.
]

#v(12pt)
// Bug 2: Horizontal clipping of an unbreakable token
#block(width: 65pt, height: 24pt, clip: true, stroke: 0.6pt + rgb("#94a3b8"), inset: 4pt)[
  UnbreakableSuperLongIdentifier1234567890
]

#v(12pt)
// Counter-proof: image with fit: "cover" inside clip: true must NOT trigger layout/clipped-overflow
#block(width: 120pt, height: 50pt, clip: true, radius: 6pt)[
  #image("../ok/assets/photo_hires.png", width: 120pt, height: 50pt, fit: "cover")
]
