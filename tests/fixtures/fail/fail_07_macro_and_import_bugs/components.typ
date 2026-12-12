#let bad-card(label, body) = block(
  width: 110pt,
  height: 22pt,
  fill: rgb("#f8fafc"),
  stroke: 0.6pt + rgb("#94a3b8"),
  inset: 4pt,
)[
  #text(size: 8pt, fill: rgb("#cbd5e1"))[#label] \
  #text(size: 10pt)[#body]
]
