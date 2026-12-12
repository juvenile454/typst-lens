// Business letter with fold marks and auto-height address block containing descenders.
#set page(
  paper: "a4",
  margin: (top: 27mm, left: 25mm, right: 20mm, bottom: 25mm),
  background: {
    place(top + left, dx: 4mm, dy: 87mm, line(length: 4mm, stroke: 0.4pt + gray))
    place(top + left, dx: 4mm, dy: 148.5mm, line(length: 6mm, stroke: 0.4pt + gray))
    place(top + left, dx: 4mm, dy: 192mm, line(length: 4mm, stroke: 0.4pt + gray))
  },
)
#set text(font: "Libertinus Serif", size: 10.5pt, lang: "en", fill: rgb("#111827"))

#align(right)[
  *Sender Corp.* \
  10 High Street \
  79098 Freiburg \
  December 11, 2026
]

#v(12mm)
#block(width: 85mm)[
  #text(size: 7.5pt, fill: rgb("#4b5563"))[Sender Corp. · 10 High Street · 79098 Freiburg] \
  #v(3pt)
  Recipient Group \
  Attn: Ms. Example \
  5 Station Road \
  79100 Freiburg
]

#v(16mm)
*Subject: Project Acceptance Confirmation*

#v(6mm)
Dear Ms. Example,

We hereby confirm timely acceptance of the agreed deliverables. All accompanying verification reports have been reviewed and filed.

#v(10mm)
Sincerely,

#v(14mm)
Jordan Taylor \
Project Lead
