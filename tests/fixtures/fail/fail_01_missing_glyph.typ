// Missing glyphs with fallback disabled (embedded Libertinus Serif), plus Default_Ignorable counter-proofs.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", fallback: false, size: 11pt, fill: rgb("#0f172a"))

= Test: Missing Glyphs

Private-use glyph: #"\u{E000}" (guaranteed .notdef).

Unsupported emoji glyph: #"\u{1F680}" (absent from Libertinus Serif).

// Counter-proof: Unicode Default_Ignorable codepoints must NOT trigger glyph/missing
Soft hyphen: super#"\u{00AD}"califragilistic and ZWS#"\u{200B}"word.
