// Rotated table headers (-90deg), scaled heading (130%), and #move inside a spacious block.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Rotation, Scaling, and `move`

// Rotated table headers with reflow: true
#table(
  columns: (120pt, 36pt, 36pt, 36pt),
  inset: 6pt,
  stroke: 0.5pt + rgb("#94a3b8"),
  [*Criterion*],
  rotate(-90deg, reflow: true)[*Latency*],
  rotate(-90deg, reflow: true)[*Memory*],
  rotate(-90deg, reflow: true)[*Stability*],
  [Parser], [OK], [OK], [OK],
  [Layout], [OK], [OK], [OK],
)

#v(14pt)
// Scaled title with reflow: true
#scale(x: 130%, y: 130%, reflow: true)[*Scaled Heading*]

#v(14pt)
// Small decorative #move well inside a container
#block(width: 180pt, height: 42pt, stroke: 0.5pt + rgb("#94a3b8"), inset: 6pt)[
  #move(dx: 4pt, dy: 4pt)[Slightly offset text inside frame]
]
