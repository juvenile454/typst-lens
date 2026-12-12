// Gradients, tiling patterns, and semi-transparent dark layer over white (alpha compositing).
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Gradients, Patterns, and Semi-Transparent Layers

// 1. Text over gradient -> contrast rule must safely skip
#block(width: 100%, inset: 12pt, radius: 5pt, fill: gradient.linear(rgb("#1e3a8a"), rgb("#0ea5e9")))[
  #text(fill: white, weight: "bold")[White text on blue linear gradient]
]

#v(10pt)
// 2. Text over tiling -> contrast rule must safely skip
#let pat = tiling(size: (12pt, 12pt))[
  #place(rect(width: 12pt, height: 12pt, fill: rgb("#f1f5f9"), stroke: none))
  #place(line(start: (0pt, 12pt), end: (12pt, 0pt), stroke: 0.5pt + rgb("#cbd5e1")))
]
#block(width: 100%, inset: 12pt, fill: pat)[
  #text(fill: rgb("#0f172a"))[Dark text over hatched tiling pattern]
]

#v(10pt)
// 3. Semi-transparent dark blue (85% alpha) over white -> effective color #323949, contrast > 10:1
#block(width: 100%, inset: 12pt, radius: 5pt, fill: rgb(15, 23, 42, 85%))[
  #text(fill: white)[White text on 85%-opacity dark navy composited over white]
]
