// Contrast failures (pale gray on white, dark on dark, low-alpha text) plus large-text & gradient counter-proofs.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Test: Text Contrast (WCAG 2.1 AA)

// Bug 1: Pale gray #B8C2CC on white (~1.81:1 < 4.5:1)
#text(fill: rgb("#B8C2CC"))[Subtitle that is far too faint on a white background]

#v(8pt)
// Bug 2: Dark slate text on dark navy fill (~1.11:1)
#block(fill: rgb("#1e3a5f"), inset: 8pt)[
  #text(fill: rgb("#334155"))[Unreadable dark text on a dark navy panel]
]

#v(8pt)
// Bug 3: Translucent black text (25% alpha over white -> ~1.83:1)
#text(fill: rgb(0, 0, 0, 25%))[Faint text via low foreground alpha]

#v(8pt)
// Counter-proof 1: Large text (18pt bold) at #888888 (~3.54:1 >= 3.0:1 AA Large OK)
#text(size: 18pt, weight: "bold", fill: rgb("#888888"))[Large Heading at 3.54:1 (WCAG AA Large OK)]

#v(8pt)
// Counter-proof 2: Text on linear gradient -> must be skipped safely
#block(fill: gradient.linear(rgb("#e2e8f0"), rgb("#cbd5e1")), inset: 8pt)[
  #text(fill: rgb("#94a3b8"))[Text over gradient (safely skipped)]
]
