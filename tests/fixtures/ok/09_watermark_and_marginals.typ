// Rotated low-opacity watermark in page.background plus an intentional marginal note inside page bounds.
#set page(
  paper: "a4",
  margin: (top: 25mm, bottom: 25mm, left: 22mm, right: 48mm),
  background: {
    // Typical diagonal low-opacity watermark in page.background
    place(center + horizon)[
      #rotate(-40deg)[
        #text(size: 72pt, weight: "bold", fill: rgb(15, 23, 42, 10%))[DRAFT]
      ]
    ]
  },
)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

= Watermark and Marginal Notes

#place(top + right, dx: 40mm)[
  #block(width: 34mm)[
    #set text(size: 8pt, fill: rgb("#334155"))
    *Margin note:* Placed intentionally in the outer margin while remaining inside the physical page edge.
  ]
]

This body paragraph runs directly over the translucent "DRAFT" watermark in the page background. A well-calibrated preflight linter must flag neither a text collision nor a contrast warning against the decorative watermark.

#v(8pt)
#lorem(60)
