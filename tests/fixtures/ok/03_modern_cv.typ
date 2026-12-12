// Modern CV with full-bleed dark sidebar, white text on dark background, and rounded badges.
#set page(
  paper: "a4",
  margin: (left: 68mm, right: 16mm, top: 18mm, bottom: 16mm),
  background: {
    // Full-bleed sidebar reaching all the way to the page edge
    place(top + left, rect(width: 60mm, height: 100%, fill: rgb("#1e293b"), stroke: none))
    place(top + left, dx: 8mm, dy: 18mm, block(width: 44mm)[
      #set text(font: "Libertinus Serif", fill: white, size: 9pt)
      #text(size: 16pt, weight: "bold")[Alex Example] \
      #text(size: 9.5pt, fill: rgb("#93c5fd"))[Systems Engineer]
      #v(14pt)
      #text(weight: "bold", fill: rgb("#cbd5e1"))[CONTACT]
      #v(4pt)
      Freiburg, Germany \
      alex\@example.org \
      github.com/example
      #v(14pt)
      #text(weight: "bold", fill: rgb("#cbd5e1"))[SKILLS]
      #v(6pt)
      #for s in ("Rust", "Typst", "Linux", "CI/CD", "Embedded") {
        box(inset: (x: 6pt, y: 3pt), radius: 3pt, fill: rgb("#334155"))[#text(size: 8pt, fill: white)[#s]]
        h(4pt)
      }
    ])
  }
)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Profile
Experienced engineering lead focused on deterministic tooling, automated quality assurance, and lean Rust systems.

= Experience
*Lead Engineer — Example Works Ltd.* #h(1fr) _2022 – present_ \
Built deterministic build and preflight pipelines for technical documentation and production data.

*Software Engineer — Northlight Systems* #h(1fr) _2019 – 2022_ \
Developed command-line utilities, embedded firmware, and automated hardware test benches.
