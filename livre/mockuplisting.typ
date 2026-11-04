// ============================================================
// MOCKUP v5 — comparaison Armée "complet" vs "renvoi"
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

#let th(label) = text(size: 0.6em, weight: "medium", fill: muted)[#upper(label)]

#let cap_compact(cap, lang) = {
  let nom = txt(cap.nom, lang)
  if cap.val != none { nom + " (" + str(cap.val) + ")" } else { nom }
}

#let opt_compact(opt, lang) = {
  let couts = opt.couts.pairs().map(((k, v)) =>
    if v >= 0 { "+" + str(v) } else { str(v) }
  ).join(" / ")
  txt(opt.nom, lang) + " " + couts
}


#let section_header(label) = grid(
  columns: (auto, 1fr),
  column-gutter: 8pt,
  align: (left + horizon, right + horizon),
  text(size: 0.65em, weight: "bold", fill: accent, tracking: 0.5pt)[#upper(label)],
  line(length: 100%, stroke: (paint: border_soft, thickness: 0.4pt)),
)

#let option_couts(opt, lang) = {
  opt.couts.pairs().map(((k, v)) =>
    txt(data.libelles.format.at(k), lang) + " " + if v >= 0 { "+" + str(v) } else { str(v) }
  ).join(" / ")
}

// ============================================================
// MODE ARMÉE — Variante A : descriptions complètes
// ============================================================
#let profil_armee_complet(u, lang: "fr") = {
  block(
    width: 100%,
    stroke: 0.5pt + border,
    inset: (x: 10pt, y: 6pt),
    radius: 1pt,
    breakable: false,
    [
      #set block(spacing: 0pt)
      #set par(spacing: 0pt)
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
      #v(6pt)
      #grid(
        columns: (auto, auto, auto, auto),
        column-gutter: 14pt,
        [
          #text(size: 0.7em, fill: muted)[#upper(txt(data.libelles.stat.at("mouvement"), lang)) :]
          #text(size: 0.85em, weight: "bold", fill: text_c)[#nombre(u.mouvement)]
        ],
        [
          #text(size: 0.7em, fill: muted)[#upper(txt(data.libelles.stat.at("tir"), lang)) :]
          #text(size: 0.85em, weight: "bold", fill: text_c)[#seuil(u.tir)]
        ],
        [
          #text(size: 0.7em, fill: muted)[#upper(txt(data.libelles.stat.at("combat"), lang)) :]
          #text(size: 0.85em, weight: "bold", fill: text_c)[#seuil(u.combat)]
        ],
        [
          #text(size: 0.7em, fill: muted)[#upper(txt(data.libelles.stat.at("defense"), lang)) :]
          #text(size: 0.85em, weight: "bold", fill: text_c)[#nombre(u.defense)]
        ],
      )

      // Table formats
      #v(6pt)
      #table(
        columns: (1.3fr, 1fr, 0.5fr, 0.6fr, 0.6fr, 0.8fr),
        align: (left, left, center, center, center, right),
        stroke: (x, y) => if y == 0 { (bottom: 0.5pt + border) } else { none },
        inset: (x: 4pt, y: 2pt),
        th("Format"), th("Socle"), th("PU"),
        th(txt(data.libelles.stat.at("attaques"), lang)),
        th(txt(data.libelles.stat.at("moral"), lang)),
        th("Coût"),
        ..u.formats.map(f => (
          text(size: 0.8em, weight: "bold")[#txt(f.nom, lang)],
          text(size: 0.8em)[#if f.id == "individuel" { "<40 × 40" } else { f.socle }],
          text(size: 0.8em)[#f.puissance],
          text(size: 0.8em)[#nombre(f.attaques)],
          text(size: 0.8em)[#nombre(f.moral)],
          text(size: 0.8em, weight: "bold")[#f.points pts],
        )).flatten(),
      )

      // CAPACITÉS
      #if u.capacites.len() > 0 [
        #v(6pt)
        #section_header("Capacités")
        #v(4pt)
        #for (i, cap) in u.capacites.enumerate() [
          #block(
            above: 0pt,
            below: if i < u.capacites.len() - 1 { 5pt } else { 0pt },
            text(size: 0.75em, [
              #set par(hanging-indent: 10pt, justify: false)
              • *#cap_compact(cap, lang)* : #txt(cap.texte, lang)
            ])
          )
        ]
      ]

      // OPTIONS
      #if u.options.len() > 0 [
        #v(6pt)
        #section_header("Options")
        #v(4pt)
        #for (i, opt) in u.options.enumerate() [
          #block(
            above: 0pt,
            below: if i < u.options.len() - 1 { 3pt } else { 0pt },
            text(size: 0.75em, [
              #set par(hanging-indent: 10pt, justify: false)
              • *#txt(opt.nom, lang)* (#txt(opt.libelle, lang)) — #option_couts(opt, lang) pts
            ])
          )
        ]
      ]

      // LORE
      #if u.lore != none [
        #v(6pt)
        #line(length: 100%, stroke: (paint: border_soft, thickness: 0.4pt, dash: "dashed"))
        #v(6pt)
        #text(style: "italic", size: 0.75em, fill: muted)[#txt(u.lore, lang)]
      ]
    ]
  )
}

// ============================================================
// MODE ARMÉE — Variante B : renvoi au chapitre Capacités
// ============================================================
#let profil_armee_renvoi(u, lang: "fr") = {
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

      // Table formats
      #v(4pt)
      #table(
        columns: (1.3fr, 1fr, 0.5fr, 0.6fr, 0.6fr, 0.8fr),
        align: (left, left, center, center, center, right),
        stroke: (x, y) => if y == 0 { (bottom: 0.5pt + border) } else { none },
        inset: (x: 4pt, y: 2pt),
        th("Format"), th("Socle"), th("PU"),
        th(txt(data.libelles.stat.at("attaques"), lang)),
        th(txt(data.libelles.stat.at("moral"), lang)),
        th("Coût"),
        ..u.formats.map(f => (
          text(size: 0.8em, weight: "bold")[#txt(f.nom, lang)],
          text(size: 0.8em)[#if f.id == "individuel" { "<40 × 40" } else { f.socle }],
          text(size: 0.8em)[#f.puissance],
          text(size: 0.8em)[#nombre(f.attaques)],
          text(size: 0.8em)[#nombre(f.moral)],
          text(size: 0.8em, weight: "bold")[#f.points pts],
        )).flatten(),
      )

      // Capacités SANS descriptions + renvoi
      #if u.capacites.len() > 0 [
        #v(4pt)
        #text(size: 0.75em)[
          #strong(upper("Capacités")) : #u.capacites.map(c => cap_compact(c, lang)).join(", ")
          #text(fill: muted, style: "italic", size: 0.9em)[
            #h(4pt) (voir chapitre Capacités)
          ]
        ]
      ]

      // Options
      #if u.options.len() > 0 [
        #v(2pt)
        #text(size: 0.75em)[
          #strong(upper("Options")) : #u.options.map(o => opt_compact(o, lang)).join(", ")
        ]
      ]

      // Lore
      #if u.lore != none [
        #v(4pt)
        #line(length: 100%, stroke: (paint: border_soft, thickness: 0.4pt, dash: "dashed"))
        #v(2pt)
        #text(style: "italic", size: 0.75em, fill: muted)[#txt(u.lore, lang)]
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
  #text(size: 16pt, weight: "bold", fill: accent)[Mockup v5 — Armée "complet" vs "renvoi"]
]

#let test_ids = (
  "brigades",
  "brise_lignes",
  "coureurs_cretes",
)

// --------------------------------------------
// Variante A : descriptions complètes
// --------------------------------------------
#v(1cm)
#text(size: 12pt, weight: "bold", fill: accent)[Variante A — descriptions complètes]
#text(size: 9pt, style: "italic", fill: muted)[ — fiche auto-suffisante]
#v(6pt)

#for id in test_ids [
  #profil_armee_complet(data.unites.at(id))
  #v(6pt)
]

#pagebreak()

// --------------------------------------------
// Variante B : renvoi au chapitre Capacités
// --------------------------------------------
#text(size: 12pt, weight: "bold", fill: accent)[Variante B — renvoi au chapitre Capacités]
#text(size: 9pt, style: "italic", fill: muted)[ — pas de duplication, renvoi vers la page des règles]
#v(6pt)

#for id in test_ids [
  #profil_armee_renvoi(data.unites.at(id))
  #v(6pt)
]
