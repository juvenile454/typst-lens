#let metric-card(title, value, height: 52pt) = block(
  width: 100%,
  height: height,
  inset: 8pt,
  radius: 4pt,
  fill: rgb("#f1f5f9"),
  stroke: 0.5pt + rgb("#94a3b8"),
)[
  #text(size: 8pt, fill: rgb("#475569"))[#title] \
  #v(3pt)
  #text(size: 13pt, weight: "bold", fill: rgb("#0f172a"))[#value]
]
