// Span resolution across imported macros, #for loops, and #lorem().
#import "components.typ": bad-card
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Test: Macros, Imports, and Loops

#bad-card("KPI-1", "This string from main.typ clearly overflows the fixed 22pt card in components.typ.")

#v(40pt)
#for idx in range(2) [
  #block(width: 90pt, height: 14pt, clip: true)[
    #("Loop item " + str(idx) + " containing far too much text for 14pt height")
  ]
  #v(4pt)
]

#v(10pt)
// Generated text via lorem() inside an undersized clipped box
#block(width: 100pt, height: 18pt, clip: true)[#lorem(15)]
