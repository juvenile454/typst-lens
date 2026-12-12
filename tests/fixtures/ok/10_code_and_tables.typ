// Syntax-highlighted raw block on light gray background, #rect callout, and colspan/rowspan table.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Code Blocks, Callouts, and Complex Tables

Inline code such as `typst-lens check report.typ --format json` inside running prose.

#block(width: 100%, fill: rgb("#f1f5f9"), stroke: 0.5pt + rgb("#cbd5e1"), inset: 10pt, radius: 5pt)[
  #set text(size: 8.5pt)
  ```rust
  pub fn check_document(doc: &PagedDocument) -> Vec<Finding> {
      doc.pages().iter().enumerate().flat_map(|(i, p)| inspect_page(i, p)).collect()
  }
  ```
]

#v(10pt)
#rect(width: 100%, fill: rgb("#eff6ff"), stroke: (left: 3pt + rgb("#2563eb")), inset: 10pt)[
  *Note:* This callout uses `#rect(...)` with a left accent border.
]

#v(10pt)
#table(
  columns: (1fr, 1fr, 1fr),
  inset: 6pt,
  stroke: 0.5pt + rgb("#94a3b8"),
  table.cell(colspan: 2, fill: rgb("#e2e8f0"))[*Combined (colspan=2)*], [*Value*],
  table.cell(rowspan: 2, fill: rgb("#f8fafc"))[Group A], [Metric 1], [99.4%],
  [Metric 2], [12.3 ms],
)
