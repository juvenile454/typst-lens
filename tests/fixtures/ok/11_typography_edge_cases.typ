// Typography stress test: italic overhang, ligatures, tight leading, Default_Ignorable, sub/super, highlight.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 11pt, fill: rgb("#111827"))

= Typography Edge Cases

// Italic f/j overhang, ligatures, diacritics, and descenders
#block(width: 140pt, stroke: 0.4pt + gray, inset: 4pt)[
  #emph[fluffy giraffe jumping quickly] — Ligatures: fi fl ffi ffl. \
  Diacritics: äöüÄÖÜß éàôñ čšž a#"\u{0301}"
]

#v(8pt)
// Tight line leading with descenders (gjpqy) and tall umlauts (ÄÖÜ)
#set par(leading: 0.45em)
Tightly leaded typography exercises gjpqy descenders directly above ÄÖÜß ascenders across adjacent lines without triggering false text-overlap diagnostics.
#set par(leading: 0.65em)

#v(8pt)
// Default_Ignorable codepoints (soft hyphen, ZWS, NBSP, word joiner) must NOT trigger glyph/missing
Soft#"\u{00AD}"hyphen, zero#"\u{200B}"width, non#"\u{00A0}"breaking, word#"\u{2060}"joiner.

#v(8pt)
// Subscript, superscript, underline, strike, highlight
H#sub[2]O and E = mc#super[2], plus #underline[underlined], #strike[struck], and #highlight(fill: rgb("#fef08a"))[highlighted].
