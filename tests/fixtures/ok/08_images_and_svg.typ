// SVG logo, raster image with `fit: "cover"` inside `clip: true`, and text overlaid on an image.
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Images, SVG, and `fit: "cover"` Cropping

// 1. Vector SVG
#image("assets/logo.svg", width: 90pt)

#v(10pt)
// 2. High-resolution raster image with fit: "cover" inside rounded clip box (must NOT trigger clipped-overflow)
#figure(
  block(width: 140pt, height: 70pt, radius: 8pt, clip: true)[
    #image("assets/photo_hires.png", width: 140pt, height: 70pt, fit: "cover")
  ],
  caption: [Cropped cover banner in a 2:1 frame (`fit: "cover"`).]
)

#v(12pt)
// 3. Text overlay on raster image (contrast rule must safely skip image backgrounds)
#block(width: 180pt, height: 80pt, clip: true, radius: 4pt)[
  #image("assets/photo_hires.png", width: 180pt, height: 80pt, fit: "cover")
  #place(bottom + left, dx: 10pt, dy: -10pt)[
    #text(fill: white, weight: "bold", size: 12pt)[Image Overlay Title]
  ]
]
