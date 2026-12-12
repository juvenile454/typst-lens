// Multi-page business report: TOC, KPI grid, multi-page table, headers, footers, footnote.
#set page(
  paper: "a4",
  margin: (top: 25mm, bottom: 25mm, left: 22mm, right: 22mm),
  header: context {
    if counter(page).get().first() > 1 [
      #set text(size: 8.5pt, fill: rgb("#475569"))
      Quarterly Report Q3 2026 #h(1fr) Confidential
      #line(length: 100%, stroke: 0.5pt + rgb("#cbd5e1"))
    ]
  },
  footer: context [
    #set text(size: 8.5pt, fill: rgb("#475569"))
    #line(length: 100%, stroke: 0.5pt + rgb("#cbd5e1"))
    Acme Manufacturing Ltd. #h(1fr) Page #counter(page).display("1 / 1", both: true)
  ],
)
#set text(font: "Libertinus Serif", size: 10pt, lang: "en", fill: rgb("#0f172a"))
#set par(justify: true, leading: 0.65em)

#block(width: 100%, fill: rgb("#0f172a"), inset: 20pt, radius: 6pt)[
  #text(size: 20pt, weight: "bold", fill: white)[Quarterly Business Report Q3 2026] \
  #v(4pt)
  #text(size: 11pt, fill: rgb("#cbd5e1"))[Revenue trends, production utilization, and outlook]
]

#v(12pt)
#outline(title: "Table of Contents", indent: 1em)
#v(12pt)

= Key Metrics Overview

#grid(
  columns: (1fr, 1fr, 1fr, 1fr),
  gutter: 8pt,
  ..(("Revenue", "$4.82M", "+8.4%"),
     ("EBITDA", "$0.91M", "+11.2%"),
     ("Order Backlog", "$6.30M", "+4.1%"),
     ("Margin", "18.9%", "−1.2 pp")).map(item => {
       let (k, val, d) = item
       block(
         width: 100%, height: 72pt, inset: 8pt, radius: 4pt,
         fill: rgb("#f8fafc"), stroke: 0.6pt + rgb("#cbd5e1"),
       )[
         #text(size: 8pt, fill: rgb("#475569"))[#k] \
         #v(4pt)
         #text(size: 14pt, weight: "bold", fill: rgb("#0f172a"))[#val] \
         #v(2pt)
         #text(size: 8.5pt, fill: rgb("#1d4ed8"))[#d]
       ]
     })
)

#v(10pt)
Supply chain lead times stabilized significantly during the third quarter.#footnote[All figures are preliminary and unaudited.] Average capacity utilization reached 87 percent.

#pagebreak()
= Cost Center Breakdown

#table(
  columns: (1.5fr, 1fr, 1fr, 1fr),
  inset: 6pt,
  stroke: 0.5pt + rgb("#cbd5e1"),
  fill: (_, y) => if y == 0 { rgb("#1e293b") } else if calc.rem(y, 2) == 0 { rgb("#f8fafc") },
  table.header(
    text(fill: white, weight: "bold")[Cost Center],
    text(fill: white, weight: "bold")[Plan (\$k)],
    text(fill: white, weight: "bold")[Actual (\$k)],
    text(fill: white, weight: "bold")[Variance],
  ),
  ..range(1, 36).map(i => (
    [Unit #i — Production & QA],
    [#(100 + i * 7)],
    [#(98 + i * 7)],
    [+2.1%],
  )).flatten()
)
