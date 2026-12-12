// Multilingual scripts and RTL directionality using embedded Libertinus Serif coverage.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 11pt, fill: rgb("#0f172a"))

= Multilingual Text and RTL Layout

English: Checking kerning, punctuation, quotes ("quoted"), and currency (€, \$, £).

German: Überprüfung von Umlauten (ÄÖÜäöüß) und Sonderzeichen (§, –, —, „Anführungszeichen“).

Greek: Αθήνα — αβγδεζηθικλμνξοπρστυφχψω.

Cyrillic: Проверка макета и переносов на кириллице.

#block(width: 100%)[
  #set text(dir: rtl, lang: "he")
  שלום עולם — בדיקת פריסה מימין לשמאל
]
