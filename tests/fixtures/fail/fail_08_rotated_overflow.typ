// Rotated text overflowing the right page edge (plus low-res raster image for future v0.2 reference).
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Test: Rotated Page-Edge Overflow

// 40x40px raster image (valid in v0.1; no false positive)
#image("assets/thumb_lowres.png", width: 144pt)

#v(10pt)
// Rotated text extending past the right page edge
#place(top + left, dx: 520pt, dy: 260pt)[
  #rotate(15deg)[Rotated text extending past the right page edge!]
]
