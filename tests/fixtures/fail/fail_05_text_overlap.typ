// Visible text collisions (table cell spill + unclipped block over paragraph) plus clipped-block counter-proof.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Test: Text-on-Text Collisions

// Bug 1: Long unbreakable word in narrow 45pt table column collides with adjacent cell
#table(
  columns: (45pt, 1fr),
  stroke: 0.5pt + rgb("#94a3b8"),
  inset: 4pt,
  [Supercalifragilistic], [Adjacent cell with important content],
)

#v(18pt)
// Bug 2: Unclipped overflowing block collides directly with the following paragraph
#block(width: 220pt, height: 20pt, stroke: 0.5pt + rgb("#dc2626"))[
  Line one of this block \
  Line two overflows below \
  Line three collides directly with the paragraph underneath
]
This following paragraph is overprinted by the unclipped overflowing block.

#v(28pt)
// Counter-proof: Clipped block above a paragraph -> ONLY clipped-overflow, NO false text-overlap!
#block(width: 220pt, height: 18pt, clip: true, stroke: 0.5pt + rgb("#2563eb"))[
  Clipped line one \
  Clipped line two (hidden) \
  Clipped line three (hidden)
]
This paragraph below the clipped block is NOT visibly collided with.
