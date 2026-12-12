// Formal invoice with fold marks placed near the page edge and currency/minus glyphs.
#set page(
  paper: "a4",
  margin: (top: 20mm, bottom: 25mm, left: 25mm, right: 20mm),
  background: {
    // Decorative fold and punch marks near the left edge (non-text shapes)
    place(top + left, dx: 5mm, dy: 105mm, line(length: 4mm, stroke: 0.4pt + gray))
    place(top + left, dx: 5mm, dy: 148.5mm, line(length: 6mm, stroke: 0.4pt + gray))
    place(top + left, dx: 5mm, dy: 210mm, line(length: 4mm, stroke: 0.4pt + gray))
  },
  footer: [
    #set text(size: 7.5pt, fill: rgb("#475569"))
    #line(length: 100%, stroke: 0.4pt + rgb("#cbd5e1"))
    Example Studio · 1 Main Street · 79100 Freiburg · IBAN DE89 3704 0044 0532 0130 00
  ],
)
#set text(font: "Libertinus Serif", size: 10pt, lang: "en", fill: rgb("#111827"))

#align(right)[
  #text(size: 16pt, weight: "bold")[INVOICE] \
  #text(size: 9pt, fill: rgb("#4b5563"))[No. INV-2026-0412 · Date: 2026-12-11]
]

#v(18mm)
#block(width: 85mm)[
  #text(size: 7.5pt, fill: rgb("#4b5563"))[Example Studio · 1 Main Street · 79100 Freiburg] \
  #v(4pt)
  *Sample Client Inc.* \
  Purchasing Department \
  42 Industrial Avenue \
  79108 Freiburg
]

#v(12mm)
#table(
  columns: (auto, 1fr, auto, auto, auto),
  align: (right, left, right, right, right),
  stroke: (x: none, y: 0.5pt + rgb("#d1d5db")),
  inset: 6pt,
  table.header[*Item*][*Description*][*Qty*][*Unit Price*][*Total*],
  [1], [Software architecture & consulting], [12 hrs], [115.00 €], [1,380.00 €],
  [2], [CI pipeline & test automation], [8 hrs], [115.00 €], [920.00 €],
  [3], [Returning client discount], [1], [−100.00 €], [−100.00 €],
)

#v(8pt)
#align(right)[
  #table(
    columns: (auto, 90pt),
    align: (left, right),
    stroke: none,
    inset: 4pt,
    [Subtotal net], [2,200.00 €],
    [VAT 19%], [418.00 €],
    [*Total gross*], [*2,618.00 €*],
  )
]
