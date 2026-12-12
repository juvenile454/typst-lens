// Multi-file project testing #import, #include, custom macros, and #for loops.
#import "lib.typ": metric-card
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

#include "chapters/ch1.typ"

#v(10pt)
#grid(
  columns: (1fr, 1fr),
  gutter: 10pt,
  metric-card("Latency", "12.4 ms"),
  metric-card("False Positives", "0"),
)

#v(10pt)
#for i in range(1, 4) [
  - Item number #i generated from a `#for` loop
]
