// ============================================================
// MOCKUP v4 — comparaison codex vs compact
// Compilation :
//   typst compile --root . livre/mockup.typ build/mockup.pdf
// ============================================================

#import "template.typ": data, txt, nombre, seuil

// ---- Palette ----
#let accent      = rgb("#990000")
#let text_c      = rgb("#222222")
#let muted       = rgb("#666666")
#let border      = rgb("#b0b0b0")
#let border_soft = rgb("#e0e0e0")

// ============================================================
// Helpers communs
// ============================================================

#let th(label) = text(size: 0.65em, weight: "medium", fill: muted)[#upper(label)]
#let td(v) = text(size: 0.85em)[#v]
#let tdb(v) = text(size: 0.85em, weight: "bold")[#v]

#let stat_cell(cle, val, lang) = stack(
  dir: ttb,
  spacing: 6pt,
  align(center, text(size: 0.6em, weight: "medium", fill: muted, tracking: 0.5pt)[
    #upper(txt(data.libelles.stat.at(cle), lang))
  ]),
  align(center, text(size: 1.4em, weight: "bold", fill: accent)[#val]),
)

#let puce(contenu) = grid(
  columns: (10pt, 1fr),
  align: (left, left),
  text(size: 0.82em, fill: text_c)[•],
  contenu,
)

// ============================================================
// MODE CODEX
// ============================================================
#let profil_v2(u, lang: "fr") = {
  block(
    width: 100%,
    stroke: 0.8pt + border,
    inset: 0pt,
    radius: 3pt,
    breakable: false,
    [
      #block(
        inset: (x: 12pt, y: 10pt),
        stroke: (bottom: 0.8pt + border),
        grid(
          columns: (1fr, auto),
          align: (left + horizon, right + horizon),
          text(size: 1.05em, weight: "bold", fill: accent, tracking: 0.4pt)[
            #upper(txt(u.nom, lang))
          ],
          text(size: 0.75em, weight: "medium", fill: muted)[
            #upper(txt(data.libelles.type.at(u.type), lang))
            #if u.taille > 0 [
              • #upper(txt(data.libelles.stat.at("taille"), lang)) #u.taille
            ]
          ],
        ),
      )
      #block(
        inset: (x: 12pt, y: 8pt),
        stroke: (bottom: 0.8pt + border),
        grid(
          columns: (1fr, 1fr, 1fr, 1fr),
          stat_cell("mouvement", nombre(u.mouvement), lang),
          stat_cell("tir",       seuil(u.tir),       lang),
          stat_cell("combat",    seuil(u.combat),    lang),
          stat_cell("defense",   nombre(u.defense),  lang),
        ),
      )
      #block(
        inset: (x: 12pt, y: 8pt),
        stroke: (bottom: 0.8pt + border),
        table(
          columns: (1.3fr, 1fr, 0.6fr, 1fr, 0.9fr, 0.9fr),
          align: (left, left, center, center, center, right),
          stroke: (x, y) => if y == 0 { (bottom: 0.6pt + border) } else { (bottom: 0.3pt + border_soft) },
          inset: (x: 4pt, y: 4pt),
          th("Format"), th("Socle"), th("PU"),
          th(txt(data.libelles.stat.at("attaques"), lang)),
          th(txt(data.libelles.stat.at("moral"), lang)),
          th("Coût"),
          ..u.formats.map(f => (
            tdb(txt(f.nom, lang)),
            td(if f.id == "individuel" { "<40 × 40" } else { f.socle }),
            td(f.puissance),
            td(nombre(f.attaques)),
            td(nombre(f.moral)),
            text(size: 0.9em, weight: "bold")[#f.points pts],
          )).flatten(),
        ),
      )
      #if u.capacites.len() > 0 or u.options.len() > 0 [
        #block(
          inset: (x: 12pt, y: 8pt),
          stroke: (bottom: 0.8pt + border),
          [
            #if u.capacites.len() > 0 [
              #text(size: 0.65em, weight: "bold", fill: accent, tracking: 0.5pt)[#upper("Capacités")]
              #v(4pt)
              #grid(
                columns: (1fr),
                row-gutter: 6pt,
                ..u.capacites.map(cap => puce(
                  text(size: 0.82em, fill: text_c)[
                    *#txt(cap.nom, lang)* — #txt(cap.texte, lang)
                  ],
                )),
              )
            ]
            #if u.options.len() > 0 [
              #v(8pt)
              #text(size: 0.65em, weight: "bold", fill: accent, tracking: 0.5pt)[#upper("Options")]
              #v(4pt)
              #grid(
                columns: (1fr),
                row-gutter: 4pt,
                ..u.options.map(opt => {
                  let couts = opt.couts.pairs().map(((k, v)) =>
                    txt(data.libelles.format.at(k), lang)
                    + " " + if v >= 0 { "+" + str(v) } else { str(v) }
                  ).join(" / ")
                  puce(text(size: 0.82em, fill: text_c)[
                    *#txt(opt.nom, lang)* (#txt(opt.libelle, lang)) — #couts pts
                  ])
                }),
              )
            ]
          ]
        )
      ]
      #if u.lore != none [
        #block(
          inset: (x: 12pt, y: 10pt),
          text(style: "italic", size: 0.8em, fill: muted)[#txt(u.lore, lang)],
        )
      ]
    ]
  )
}

// ============================================================
// MODE COMPACT
// ============================================================

#let cap_compact(cap, lang) = {
  let nom = txt(cap.nom, lang)
  if cap.val != none { nom + " " + str(cap.val) } else { nom }
}

#let opt_compact(opt, lang) = {
  let couts = opt.couts.pairs().map(((k, v)) =>
    if v >= 0 { "+" + str(v) } else { str(v) }
  ).join(" / ")
  txt(opt.nom, lang) + " " + couts
}

#let profil_compact(u, lang: "fr") = {
  block(
    width: 100%,
    stroke: 0.5pt + border,
    inset: (x: 10pt, y: 6pt),
    radius: 1pt,
    breakable: false,
    [
      // Header
      #grid(
        columns: (1fr, auto),
        align: (left + horizon, right + horizon),
        text(size: 0.95em, weight: "bold", fill: accent, tracking: 0.3pt)[
          #upper(txt(u.nom, lang))
        ],
        text(size: 0.7em, weight: "medium", fill: muted)[
          #upper(txt(data.libelles.type.at(u.type), lang))
          #if u.taille > 0 [
            • #upper(txt(data.libelles.stat.at("taille"), lang)) #u.taille
          ]
        ],
      )

      // Statline
      #v(2pt)
      #grid(
        columns: (auto, auto, auto, auto),
        column-gutter: 14pt,
        text(size: 0.75em, fill: muted)[
          #upper(txt(data.libelles.stat.at("mouvement"), lang)) : #strong(nombre(u.mouvement))
        ],
        text(size: 0.75em, fill: muted)[
          #upper(txt(data.libelles.stat.at("tir"), lang)) : #strong(seuil(u.tir))
        ],
        text(size: 0.75em, fill: muted)[
          #upper(txt(data.libelles.stat.at("combat"), lang)) : #strong(seuil(u.combat))
        ],
        text(size: 0.75em, fill: muted)[
          #upper(txt(data.libelles.stat.at("defense"), lang)) : #strong(nombre(u.defense))
        ],
      )

      // Formats
      #v(4pt)
      #table(
        columns: (1.3fr, 1fr, 0.5fr, 0.6fr, 0.6fr, 0.8fr),
        align: (left, left, center, center, center, right),
        stroke: (x, y) => if y == 0 { (bottom: 0.5pt + border) } else { none },
        inset: (x: 4pt, y: 2pt),
        text(size: 0.6em, weight: "medium", fill: muted)[#upper("Format")],
        text(size: 0.6em, weight: "medium", fill: muted)[#upper("Socle")],
        text(size: 0.6em, weight: "medium", fill: muted)[#upper("PU")],
        text(size: 0.6em, weight: "medium", fill: muted)[#upper("Attaques")],
        text(size: 0.6em, weight: "medium", fill: muted)[#upper("Moral")],
        text(size: 0.6em, weight: "medium", fill: muted)[#upper("Coût")],
        ..u.formats.map(f => (
          text(size: 0.8em, weight: "bold")[#txt(f.nom, lang)],
          text(size: 0.8em)[#if f.id == "individuel" { "<40 × 40" } else { f.socle }],
          text(size: 0.8em)[#f.puissance],
          text(size: 0.8em)[#nombre(f.attaques)],
          text(size: 0.8em)[#nombre(f.moral)],
          text(size: 0.8em, weight: "bold")[#f.points pts],
        )).flatten(),
      )

      // Capacités
      #if u.capacites.len() > 0 [
             #v(4pt)
             #grid(
               columns: (auto, 1fr),
               column-gutter: 6pt,
               align: (left + horizon, left + horizon),
               text(size: 0.7em, weight: "bold", fill: accent, tracking: 0.3pt)[#upper("Capacités")],
               text(size: 0.75em)[#u.capacites.map(c => cap_compact(c, lang)).join(", ")],
             )
           ]

      // Options
      #if u.options.len() > 0 [
             #v(2pt)
             #text(size: 0.75em)[
               #strong(upper("Options")) : #u.options.map(o => opt_compact(o, lang)).join(", ")
             ]
           ]
    ]
  )
}

// ============================================================
// PAGE DE TEST
// ============================================================
#set page(paper: "a4", margin: 1.5cm)
#set text(font: "Liberation Sans", size: 10pt, fill: text_c)

#align(center)[
  #text(size: 16pt, weight: "bold", fill: accent)[Mockup v4 - Codex vs Compact]
]

// Section 1 : codex
#v(1cm)
#text(size: 12pt, weight: "bold", fill: accent)[Mode CODEX - aéré et capacités décrites]
#v(6pt)

#let codex_ids = (
  "brigades",
  "brise_lignes",
  "coureurs_cretes",
  "la_gde_foreuse",
)

#for id in codex_ids [
  #profil_v2(data.unites.at(id))
  #v(10pt)
]

#pagebreak()

// Section 2 : compact
#text(size: 12pt, weight: "bold", fill: accent)[Mode COMPACT - à l'essentiel]

#v(6pt)

#for id in data.sommaires.ligue [
  #profil_compact(data.unites.at(id))
  #v(4pt)
]
