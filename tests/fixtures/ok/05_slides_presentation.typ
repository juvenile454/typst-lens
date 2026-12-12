// 16:9 slide deck with gradient title slide (contrast must safely skip gradients) and 2-column slide.
#set page(width: 254mm, height: 142.875mm, margin: 16mm)
#set text(font: "Libertinus Serif", size: 16pt)

// Slide 1: dark gradient title slide
#page(
  margin: 22mm,
  fill: gradient.linear(rgb("#0f172a"), rgb("#1e3a8a"), angle: 35deg),
)[
  #set text(fill: white)
  #v(1fr)
  #text(size: 36pt, weight: "bold")[typst-lens Architecture] \
  #v(8pt)
  #text(size: 18pt, fill: rgb("#cbd5e1"))[Deterministic Layout Preflight for Typst]
  #v(1fr)
  #text(size: 12pt, fill: rgb("#93c5fd"))[December 2026 · Engineering Review]
]

// Slide 2: two-column content slide on light background
#page(fill: rgb("#ffffff"))[
  #text(size: 24pt, weight: "bold", fill: rgb("#0f172a"))[Key Capabilities]
  #v(10pt)
  #grid(
    columns: (1fr, 1fr),
    gutter: 18pt,
    block(fill: rgb("#f1f5f9"), inset: 14pt, radius: 6pt)[
      #text(weight: "bold", fill: rgb("#0f172a"))[Geometry Rules]
      - Box & clip overflow
      - Page boundary checks
      - Text collision detection
    ],
    block(fill: rgb("#f1f5f9"), inset: 14pt, radius: 6pt)[
      #text(weight: "bold", fill: rgb("#0f172a"))[Typography & A11y]
      - Missing glyph (`.notdef`)
      - WCAG 2.1 contrast check
      - Exact `file:line:col` spans
    ],
  )
]
