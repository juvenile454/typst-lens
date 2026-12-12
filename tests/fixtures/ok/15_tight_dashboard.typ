// Compact single-page operations dashboard with 4 KPI cards and summary table.
#set page(paper: "a4", margin: 16mm)
#set text(font: "Libertinus Serif", size: 9.5pt, fill: rgb("#0f172a"))

#text(size: 16pt, weight: "bold")[Compact Operations Dashboard]
#v(2pt)
#text(size: 9pt, fill: rgb("#475569"))[2026-12-11 · Plant Freiburg · AA contrast verified (\#475569 on white = 7.58:1)]

#v(10pt)
#grid(
  columns: (1fr, 1fr, 1fr, 1fr),
  gutter: 8pt,
  ..(("Throughput", "1,420 /h"), ("Scrap Rate", "0.42%"), ("Availability", "98.7%"), ("OEE", "86.1%")).map(item => {
    let (l, val) = item
    block(width: 100%, height: 54pt, inset: 8pt, radius: 4pt, fill: rgb("#f8fafc"), stroke: 0.6pt + rgb("#cbd5e1"))[
      #text(size: 8pt, fill: rgb("#475569"))[#l] \
      #v(4pt)
      #text(size: 14pt, weight: "bold")[#val]
    ]
  })
)

#v(10pt)
#table(
  columns: (60pt, 1fr, 70pt, 70pt),
  inset: 5pt,
  stroke: 0.5pt + rgb("#cbd5e1"),
  [*Line*], [*Status*], [*Cycle Time*], [*Shift*],
  [L-01], [Production active], [14.2 s], [Early],
  [L-02], [Setup complete], [16.8 s], [Early],
  [L-03], [Maintenance scheduled], [15.0 s], [Late],
)
