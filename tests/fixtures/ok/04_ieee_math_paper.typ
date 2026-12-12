// Two-column IEEE-style math paper: equations, matrices, integrals, roots, accents, footnotes.
#set page(paper: "a4", margin: 18mm, columns: 2)
#set text(font: "Libertinus Serif", size: 9.5pt, lang: "en")
#set par(justify: true)
#set math.equation(numbering: "(1)")

#place(top + center, scope: "parent", float: true)[
  #align(center)[
    #text(size: 15pt, weight: "bold")[Deterministic Geometric Preflight for Typeset Documents] \
    #v(4pt)
    #text(size: 10pt)[A. Author, B. Coauthor — Department of Document Engineering]
    #v(8pt)
  ]
]

= Introduction
Inline mathematics such as $alpha^2 + beta_i <= sum_(k=1)^n x_k / sqrt(k)$ and $hat(y)_t = tilde(f)(x_t)$ must never trigger text-overlap warnings even when superscripts, accents, and subscripts sit close to base glyphs.#footnote[See standard typographic spacing rules for mathematical typesetting.]

= Formulation
Consider the continuous energy functional and matrix operator:
$ E(u) = integral_0^infinity (frac(1, 2) |nabla u(x)|^2 + V(x) u(x)^2) dif x $ <eq:energy>

With discrete approximation using matrices and binomial coefficients:
$ A = mat(
  1, -alpha_1, dots.c, 0;
  0, 1, dots.down, -alpha_n;
  dots.v, dots.v, dots.down, dots.v;
  0, 0, dots.c, 1
), quad binom(n, k) = frac(n!, k!(n-k)!) $

Furthermore, roots, wide hats, and underbraces:
$ underbrace(x_1 + x_2 + dots.c + x_m, m "terms") = sqrt(frac(a^2 + b^2, c_(i,j)^2 + 1)) $

As shown in @eq:energy, the residual converges uniformly across both columns.
#lorem(90)
