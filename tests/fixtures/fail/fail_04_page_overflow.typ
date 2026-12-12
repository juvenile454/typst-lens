// Page-edge overflows via #place and oversized #table, plus a full-bleed background bar counter-proof.
#set page(
  paper: "a4",
  margin: 20mm,
  background: {
    // Counter-proof: full-bleed header rectangle touching the page edge must NOT trigger page-overflow
    place(top + left, rect(width: 100%, height: 14mm, fill: rgb("#0f172a"), stroke: none))
  },
)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

#v(12mm)
= Test: Page-Edge Overflow

// Bug 1: #place text extending past the right A4 page edge (595.28pt)
#place(top + left, dx: 490pt, dy: 90pt)[
  This placed text runs far past the right physical edge of the page!
]

#v(25pt)
// Bug 2: Wide table overflowing past the right page edge
#table(
  columns: (180pt, 180pt, 180pt, 120pt),
  stroke: 0.5pt + gray,
  inset: 4pt,
  [Column 1], [Column 2], [Column 3], [Overflow Column 4],
)
