// Vector diagram built with Typst primitives (#place, #rect, #line).
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= System Pipeline (Typst Vector Primitives)

#v(12pt)
#block(width: 100%, height: 140pt, fill: rgb("#f8fafc"), stroke: 0.6pt + rgb("#cbd5e1"), radius: 6pt)[
  #place(top + left, dx: 20pt, dy: 45pt)[
    #rect(width: 100pt, height: 48pt, fill: rgb("#dbeafe"), stroke: 1pt + rgb("#1d4ed8"), radius: 4pt)[
      #align(center + horizon)[*`.typ` Source*]
    ]
  ]
  #place(top + left, dx: 120pt, dy: 69pt, line(length: 45pt, stroke: 1.5pt + rgb("#334155")))
  #place(top + left, dx: 165pt, dy: 45pt)[
    #rect(width: 115pt, height: 48pt, fill: rgb("#dcfce7"), stroke: 1pt + rgb("#15803d"), radius: 4pt)[
      #align(center + horizon)[*`typst::compile`*]
    ]
  ]
  #place(top + left, dx: 280pt, dy: 69pt, line(length: 45pt, stroke: 1.5pt + rgb("#334155")))
  #place(top + left, dx: 325pt, dy: 45pt)[
    #rect(width: 115pt, height: 48pt, fill: rgb("#fef3c7"), stroke: 1pt + rgb("#b45309"), radius: 4pt)[
      #align(center + horizon)[*`Frame` Linter*]
    ]
  ]
]
