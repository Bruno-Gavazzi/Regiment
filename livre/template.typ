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

// Ajouts pour les fiches
#let muted       = rgb("#666666")
#let border      = rgb("#b0b0b0")
#let border_soft = rgb("#e0e0e0")

// Helpers bilingues
#let txt(t, lang) = {
  if t == none { "" }
  else if lang == "en" and t.at("en", default: none) != none { t.en }
  else { t.fr }
}
#let nombre(v) = if v == none { "-" } else { str(v) }
#let seuil(v) = if v == none { "-" } else { str(v) + "+" }


// Helpers pour les fiches d'unité
#let th(label) = text(size: 0.6em, weight: "medium", fill: muted)[#upper(label)]

#let cap_compact(cap, lang) = {
  let nom = txt(cap.nom, lang)
  let parts = ()

  // Ajoute la valeur (ex: 1)
  if cap.val != none { parts.push(str(cap.val)) }

  // Ajoute la qualification (ex: Mêlée)
  if cap.qual != none {
    let q = if cap.qual == "melee" { "Mêlée" } else if cap.qual == "tir" { "Tir" } else { cap.qual }
    parts.push(q)
  }

  if parts.len() > 0 { nom + " (" + parts.join(", ") + ")" } else { nom }
}

#let option_couts(opt, lang) = {
  opt.couts.pairs().map(((k, v)) =>
    txt(data.libelles.format.at(k), lang) + " " + if v >= 0 { "+" + str(v) } else { str(v) }
  ).join(" / ")
}

#let section_header(label) = grid(
  columns: (auto, 1fr),
  column-gutter: 8pt,
  align: (left + horizon, right + horizon),
  text(size: 0.65em, weight: "bold", fill: regimentred, tracking: 0.5pt)[#upper(label)],
  line(length: 100%, stroke: (paint: border_soft, thickness: 0.4pt)),
)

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
        let texte = txt(cap.texte, lang)
        let note = cap.at("note", default: none)

        let contenu = [*#nom* : #texte]

        // On ajoute juste la note à la suite
        if note != none {
          contenu += [ #txt(note, lang)]
        }

        contenu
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
// nouvelle version ============================================================
#let option_couts_str(opt, lang) = {
  opt.couts.pairs()
    .map(((k, v)) =>
      txt(data.libelles.format.at(k), lang) + " " + if v >= 0 { "+" + str(v) } else { str(v) }
    )
    .join(" / ") + " pts"
}

#let option_inline(opt, lang) = {
  let nom = txt(opt.nom, lang)
  let libelle = txt(opt.libelle, lang)
  let exclut = opt.at("exclut", default: ())
  let descr = if exclut.len() > 0 {
    libelle + ", exclut " + exclut.map(e => txt(e, lang)).join(", ")
  } else {
    libelle
  }
  [#text(size: 0.75em)[*#nom* (#descr) — #option_couts_str(opt, lang)]]
}

#let option_puce(opt, lang) = {
  block(above: 0pt, below: 3pt)[
    #set par(hanging-indent: 10pt, justify: false)
    • #option_inline(opt, lang)
  ]
}

#let option_ou(opt, lang) = {
  block(above: 0pt, below: 3pt, inset: (left: 10pt))[
    #set par(justify: false)
    ou #option_inline(opt, lang)
  ]
}

// Construit les blocs à afficher dans l'ordre original :
// un bloc par option libre, un bloc par groupe (avec toutes ses options).
#let construire_blocs_options(options) = {
  let blocs = ()
  let groupes_vus = ()
  for opt in options {
    let groupe = opt.at("groupe", default: none)
    if groupe == none {
      blocs.push(("libre", (opt,)))
    } else if groupe not in groupes_vus {
      groupes_vus.push(groupe)
      let opts_groupe = options.filter(o => o.at("groupe", default: none) == groupe)
      blocs.push(("groupe", opts_groupe))
    }
  }
  blocs
}

//
#let profil_unite(u, lang: "fr") = {
  // Alias locaux (le reste du code utilise ces noms courts)
  let accent = regimentred
  let text_c = regimentdark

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
        #let blocs = construire_blocs_options(u.options)
        #for (type, opts) in blocs {
          if type == "libre" {
            option_puce(opts.at(0), lang)
          } else {
            option_puce(opts.at(0), lang)
            for i in range(1, opts.len()) {
              option_ou(opts.at(i), lang)
            }
          }
        }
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
// Afficher les fiches groupées par type
// ============================================================
#let afficher_fiches_par_type(ids, lang: "fr") = {
  // 1. Grouper les IDs par type
  let par_type = (:)
  for id in ids {
    let u = data.unites.at(id)
    if u.type not in par_type {
      par_type.insert(u.type, ())
    }
    par_type.at(u.type).push(id)
  }

  // 2. Ordre canonique des types
  let ordre_types = (
    "infanterie",
    "infanterie_monstrueuse",
    "cavalerie",
    "cavalerie_monstrueuse",
    "titan",
    "machine_de_guerre",
    "individuel",
  )

  // 3. Afficher dans l'ordre
  for type_id in ordre_types {
    if type_id in par_type {
      let nom_type = txt(data.libelles.type.at(type_id), lang)
      heading(level: 2, outlined: false)[#upper(nom_type)]
      v(4pt)
      for id in par_type.at(type_id) [
        #profil_unite(data.unites.at(id), lang: lang)
        #v(8pt)
      ]
    }
  }
}
