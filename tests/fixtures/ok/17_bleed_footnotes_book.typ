// Book layout with page(bleed: 3mm), full-bleed header banner, TOC, footnotes, quote, terms, figure.
#set page(
  paper: "a4",
  margin: (top: 24mm, bottom: 24mm, left: 22mm, right: 22mm),
  bleed: 3mm,
  background: {
    // Full-bleed header band including 3 mm bleed (negative origin -bleed.left, -bleed.top)
    place(top + left, rect(width: 100%, height: 10mm, fill: rgb("#0f172a"), stroke: none))
  },
  footer: context [
    #set text(size: 8.5pt, fill: rgb("#475569"))
    Front Matter #h(1fr) #counter(page).display("i")
  ],
)
#set text(font: "Libertinus Serif", size: 10pt, lang: "en", fill: rgb("#0f172a"))
#set par(justify: true)

#outline(title: "Contents")
#v(10pt)

= Introduction
This section exercises `page(bleed: 3mm)`, lists, block quotes, term lists, and footnotes.#footnote[First footnote on page 1.]

#quote(attribution: [Typst Layout Specification])[
  Deterministic typesetting engines enable reproducible layout verification inside CI pipelines.
]

/ Preflight: Automated verification of laid-out pages before printing or publishing.
/ Frame: Typst's internal representation of a finalized page layout.

+ First numbered item with a #footnote[Second footnote in the same document.]
+ Second numbered item with nested bullets:
  - Sub-item A
  - Sub-item B

#pagebreak()
#set page(footer: context [
  #set text(size: 8.5pt, fill: rgb("#475569"))
  Main Body #h(1fr) Page #counter(page).display("1")
])
#counter(page).update(1)

= Main Body
#lorem(120)

#figure(
  table(
    columns: (1fr, 1fr, 1fr),
    inset: 6pt,
    stroke: 0.5pt + rgb("#94a3b8"),
    [*Rule*], [*Default*], [*Severity*],
    [`glyph/missing`], [enabled], [error],
    [`layout/clipped-overflow`], [enabled], [error],
    [`a11y/contrast`], [enabled], [warn],
  ),
  caption: [Overview of preflight rules in the main body.],
)
