// Dark-mode page fill, status badges, and auto-height clip: true card with descenders.
#set page(paper: "a4", margin: 20mm, fill: rgb("#0f172a"))
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#f8fafc"))

= Dark Mode Document & Status Badges

This paragraph sits on an explicitly dark page (`page(fill: rgb("#0f172a"))`).

#v(8pt)
// Inline status badges on dark background
#let badge(bg, fg, label) = box(
  inset: (x: 7pt, y: 3pt),
  radius: 4pt,
  fill: bg,
)[#text(size: 8.5pt, weight: "bold", fill: fg)[#label]]

#badge(rgb("#14532d"), rgb("#dcfce7"), "PASS")
#h(6pt)
#badge(rgb("#78350f"), rgb("#fef3c7"), "WARN")
#h(6pt)
#badge(rgb("#7f1d1d"), rgb("#fee2e2"), "FAIL")

#v(12pt)
// Auto-height clip: true card with clean inset (must NOT trigger clipped-overflow)
#block(
  width: 100%,
  clip: true,
  radius: 6pt,
  inset: 10pt,
  fill: rgb("#1e293b"),
  stroke: 0.6pt + rgb("#334155"),
)[
  *Clipped card with `height: auto`:* \
  Descenders such as g, j, p, q, y must never trigger a false alarm in an auto-height `clip: true` card.
]
