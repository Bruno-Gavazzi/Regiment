// ============================================================
// template.typ — afficheur pur du bundle
// ============================================================

#let data = json("../bundle/regiment.json")
#let regiment-version = data.version_livre

// Couleurs
#let regimentred = rgb("990000")
#let regimentdark = rgb("222222")
#let regimentaccent = rgb("b8860b")
#let regimentgray = rgb(245,245,245)

// Helpers bilingues
#let txt(t, lang) = {
  if t == none { "" }
  else if lang == "en" and t.at("en", default: none) != none { t.en }
  else { t.fr }
}
#let nombre(v) = if v == none { "-" } else { str(v) }
#let seuil(v) = if v == none { "-" } else { str(v) + "+" }

#let date-locale(lang) = {
  let mois_fr = ("janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre")
  let mois_en = ("January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December")
  let mois = if lang == "en" { mois_en } else { mois_fr }

  let d = datetime.today()
  [#d.day() #mois.at(d.month() - 1) #d.year()]
}

// Layout
#let rules_layout(body) = {
  set page(
    paper: "a4",
    margin: (top: 3cm, bottom: 2.5cm, left: 2.5cm, right: 2.5cm),
    header: context {
      if counter(page).get().first() > 2 {
        grid(
          columns: (1fr, 1fr),
          text(9pt, style: "italic", fill: gray)[REGIMENT -- Version #regiment-version],
          align(right, text(9pt, fill: gray)[Livre des Règles])
        )
        v(-4pt)
        line(length: 100%, stroke: 0.5pt + gray)
      }
    },
    footer: context {
      if counter(page).get().first() > 2 {
        align(center, text(10pt, weight: "bold")[#counter(page).get().first()])
      }
    }
  )

  set text(font: "Liberation Sans", size: 11pt, weight: "regular", lang: "fr", fill: regimentdark)
  set par(justify: true, leading: 0.5em, spacing: 0.9em)

  show heading: set block(above: 1.2em, below: 0.6em)
  show heading.where(level: 1): it => { text(fill: regimentred, size: 22pt, weight: "bold")[#it] }
  show heading.where(level: 2): it => { text(fill: regimentdark, size: 18pt, weight: "bold")[#it] }
  show heading.where(level: 3): it => { text(fill: regimentred, size: 14pt, weight: "bold")[#it] }

  body
}

#let regle-cle(corps) = {
  block(width: 100%, stroke: 0.5pt + regimentred, fill: regimentgray, inset: 10pt, radius: 4pt, breakable: false, [#corps])
}

#let part-counter = counter("part")
#let part-page(titre, lang: "fr") = {
  pagebreak()
  set page(header: none, footer: none)
  part-counter.step()

  let mot_partie = txt(data.libelles.livre.at("partie"), lang)

  // Heading caché mais présent dans l'outline (alimente la TOC)
  context {
    let num = part-counter.display()
    place(hide(heading(
      level: 1,
      outlined: true,
      bookmarked: true,
      numbering: none,
    )[#mot_partie #num - #titre]))
  }

  // Contenu visuel de la page de partie
  align(center + horizon)[
    #context text(size: 16pt, weight: "bold", fill: gray)[#mot_partie #part-counter.display()]
    #v(5pt)
    #line(length: 30%, stroke: 1pt + regimentred)
    #v(5pt)
    #text(size: 26pt, weight: "bold", fill: regimentred)[#titre]
  ]
  pagebreak()
}

// ============================================================
// Rendu de la prose (Markdown parsé par Rust)
// ============================================================
#let rendu_noeuds(noeuds, lang: "fr") = {
  for n in noeuds {
    let t = n.at("t")
    if t == "titre" {
      heading(level: n.at("niveau"), outlined: true)[#n.at("texte")]
    } else if t == "para" {
      rendu_noeuds(n.at("c"), lang: lang)
      parbreak()
    } else if t == "texte" {
      n.at("v")
    } else if t == "gras" {
      strong(rendu_noeuds(n.at("c"), lang: lang))
    } else if t == "emph" {
      emph(rendu_noeuds(n.at("c"), lang: lang))
    } else if t == "encadre" {
      regle-cle(rendu_noeuds(n.at("c"), lang: lang))
    } else if t == "centre" {
      align(center, rendu_noeuds(n.at("c"), lang: lang))
    } else if t == "liste" {
      if n.at("ordonnee") {
        enum(..n.at("items").map(item => rendu_noeuds(item, lang: lang)))
      } else {
        list(..n.at("items").map(item => rendu_noeuds(item, lang: lang)))
      }
    } else if t == "terme" {
      let id = n.at("id")
      let terme = data.glossaire.at(id)
      let nom = if lang == "en" { terme.en } else { terme.fr }
      emph(nom)
    } else if t == "label" {
      let cle = n.at("cle")
      let lib = data.libelles.stat.at(cle, default: none)
      if lib != none {
        txt(lib, lang)
      } else {
        cle
      }
    } else if t == "ref" {
      n.at("affiche")
    } else if t == "unite" {
      let uid = n.at("id")
      let u = data.unites.at(uid)
      text(weight: "bold")[#txt(u.nom, lang)]
    } else if t == "figure" {
      let src = n.at("src")
      let legende = n.at("legende")
      figure(
        image("/" + src, width: 80%),
        caption: if legende != "" { legende } else { none }
      )
    } else if t == "capacites" {
      list(..data.capacites.pairs().map(((id, cap)) => {
        let nom = txt(cap.nom, lang)
        let texte_brut = txt(cap.texte, lang)

        // Une capacité "prend une valeur" si son texte contient {val} ou {val_x2}
        let a_val = texte_brut.contains("{val}")
        let a_val_x2 = texte_brut.contains("{val_x2}")
        let prend_val = a_val or a_val_x2

        let nom_affiche = if prend_val { nom + " (X)" } else { nom }

        let texte_cap = texte_brut
          .replace("{val}", "X")
          .replace("{val_x2}", "2X")

        [*#nom_affiche* : #texte_cap]
      }))
    } else if t == "tableau" {
      let entetes = n.at("entetes")
      let lignes = n.at("lignes")

      // Nombre de colonnes = nombre de cellules dans l'en-tête
      let cols = entetes.len()

      // Construire les cellules de l'en-tête (fond gris, gras)
      let cellules_entete = ()
      for cell in entetes {
        cellules_entete.push(table.cell(
          fill: gray.lighten(90%),
          align: center + horizon,
          strong(rendu_noeuds(cell, lang: lang))
        ))
      }

      // Construire les cellules des lignes (contenu simple)
      let cellules_lignes = ()
      for ligne in lignes {
        for cell in ligne {
          cellules_lignes.push(table.cell(
            align: center + horizon,
            rendu_noeuds(cell, lang: lang)
          ))
        }
      }

      align(center, table(
        columns: cols,
        stroke: 0.5pt + gray,
        inset: (x: 6pt, y: 4pt),
        ..cellules_entete,
        ..cellules_lignes,
      ))
    }
  }
}

// ============================================================
// profil_unite — reçoit un dictionnaire du bundle
// ============================================================
#let profil_unite(u, lang: "fr") = {
  let cc-bleu = rgb("#4a6984")
  let cc-gris-cadre = rgb("#d8d8d8")
  let cc-gris-fond = regimentgray

  let stat-cell(icon, label, formatted) = grid(
    columns: (auto, auto, auto), gutter: 3pt, align: center + horizon,
    text(baseline: -1pt)[#icon],
    text(size: 0.75em, fill: gray.darken(30%), weight: "bold")[#label :],
    text(weight: "bold", fill: cc-bleu)[#formatted]
  )

  block(
    width: 100%,
    stroke: 0.8pt + regimentred,
    fill: cc-gris-fond,
    inset: (x: 8pt, y: 6pt),
    radius: 3pt,
    breakable: false,
    [
      #grid(
        columns: (1fr, auto),
        align: (left + horizon, right + horizon),
        [#text(size: 1em, weight: "black", fill: regimentred, tracking: 0.3pt, upper(txt(u.nom, lang)))],
        [#text(size: 0.8em, weight: "bold", fill: gray.darken(30%))[
          #upper(txt(data.libelles.type.at(u.type), lang))
          #if u.taille > 0 [ • TAILLE #u.taille]
        ]]
      )

      #v(2pt)

      #rect(
        width: 100%,
        stroke: 0.5pt + cc-gris-cadre,
        fill: white,
        radius: 2pt,
        inset: (y: 4pt),
        align(center + horizon)[
          #grid(
            columns: (1fr, 1pt, 1fr, 1pt, 1fr, 1pt, 1fr),
            align: center + horizon,
            stat-cell("🏃", "MOUVEMENT", nombre(u.mouvement)),
            line(angle: 90deg, length: 10pt, stroke: 0.5pt + gray.lighten(50%)),
            stat-cell("🎯", "TIR", seuil(u.tir)),
            line(angle: 90deg, length: 10pt, stroke: 0.5pt + gray.lighten(50%)),
            stat-cell("⚔️", "COMBAT", seuil(u.combat)),
            line(angle: 90deg, length: 10pt, stroke: 0.5pt + gray.lighten(50%)),
            stat-cell("🛡️", "DÉFENSE", nombre(u.defense)),
          )
        ]
      )

      #v(-5pt)

      #table(
        columns: (1.2fr, 1fr, 0.7fr, 1fr, 1fr, 1fr),
        align: (x, y) => if x == 0 or x == 1 { left + horizon } else { center + horizon },
        stroke: (x, y) => if y == 0 { (bottom: 0.5pt + regimentred) } else { (bottom: 0.3pt + gray.lighten(70%)) },
        fill: (x, y) => if y == 0 { gray.lighten(95%) } else { none },
        inset: (y: 4pt, x: 2pt),

        text(size: 0.75em, weight: "bold", fill: regimentred)[FORMAT],
        text(size: 0.75em, weight: "bold")[SOCLE],
        text(size: 0.75em, weight: "bold")[PU],
        text(size: 0.75em, weight: "bold")[ATTAQUES],
        text(size: 0.75em, weight: "bold")[MORAL],
        text(size: 0.75em, weight: "bold")[COÛT],

        ..u.formats.map(f => (
          text(weight: "bold", size: 0.85em)[#txt(f.nom, lang)],
          if f.id == "individuel" { "<40 x 40" } else { f.socle },
          str(f.puissance),
          nombre(f.attaques),
          nombre(f.moral),
          text(weight: "bold")[#f.points pts],
        )).flatten(),
      )

      #if u.capacites.len() > 0 [
        #v(-2pt)
        #text(weight: "bold", size: 0.75em, fill: regimentred)[CAPACITÉS]
        #v(-6pt)
        #line(length: 100%, stroke: 0.3pt + regimentred)
        #v(-2pt)

        #grid(
          columns: (1fr),
          row-gutter: 3pt,
          ..u.capacites.map(cap => text(size: 0.85em)[
            • *#txt(cap.nom, lang) :* #text(fill: black.lighten(15%))[#txt(cap.texte, lang)]
          ])
        )
      ]

      #if u.options.len() > 0 [
        #v(1pt)
        #text(weight: "bold", size: 0.75em, fill: regimentred)[OPTIONS]
        #v(-6pt)
        #line(length: 100%, stroke: 0.3pt + regimentred)
        #v(-2pt)

        #grid(
          columns: (1fr),
          row-gutter: 2pt,
          ..u.options.map(opt => {
            let couts = opt.couts.pairs().map(((k, v)) => {
              txt(data.libelles.format.at(k), lang) + " " + if v >= 0 { "+" + str(v) } else { str(v) }
            }).join(" / ")
            text(size: 0.85em)[• *#txt(opt.nom, lang)* (#txt(opt.libelle, lang)) — #couts pts]
          })
        )
      ]

      #if u.lore != none [
        #v(-2pt)
        #line(length: 100%, stroke: (paint: gray.lighten(50%), dash: "dashed", thickness: 0.5pt))
        #v(-2pt)
        #text(style: "italic", fill: gray.darken(20%), size: 0.8em)[#txt(u.lore, lang)]
      ]
    ]
  )
}
