#import "../livre/template.typ": rules_layout, part-page, regiment-version, profil_unite, rendu_noeuds, data, txt, regimentred, date-locale, afficher_fiches_par_type

#let lang = sys.inputs.at("lang", default: "fr")

// Helper pour les libellés du livre
#let lbl(cle) = txt(data.libelles.livre.at(cle), lang)

#show: rules_layout

// --- PAGE DE GARDE ---
#align(center)[
  #v(1fr)
  #line(length: 100%, stroke: 2mm + rgb("990000"))
  #v(0.5cm)
  #text(size: 38pt, weight: "bold", font: "Liberation Sans")[REGIMENT]
  #v(0.2cm)
  #text(size: 14pt, style: "italic")[#lbl("titre_jeu")]
  #v(0.5cm)
  #line(length: 100%, stroke: 1mm + rgb("222222"))
  #v(1.5fr)
  #text(size: 14pt, weight: "bold")[#lbl("version") #regiment-version]
  #v(2fr)
  #text(size: 12pt)[#lbl("auteur_label") : #data.credits.auteur]
  #if data.credits.testeurs.len() > 0 [
    #v(0.4cm)
    #text(size: 10pt, style: "italic", fill: gray)[
      #lbl("testeurs") : #data.credits.testeurs.join(", ")
    ]
  ]
  #v(0.3cm)
  #text(fill: rgb("b8860b"), weight: "bold")[#date-locale(lang)]
  #v(1fr)
  #line(length: 100%, stroke: 2mm + rgb("990000"))
  #v(1fr)
]

#pagebreak()

// --- TABLE DES MATIÈRES ---
#show outline.entry: it => {
  v(0.3em)
  text(fill: rgb("222222"), weight: "medium")[#it]
}

#columns(2, gutter: 20pt)[
  #outline(
    title: text(fill: rgb("990000"), size: 18pt, weight: "bold")[#lbl("table_matieres")],
    depth: 3,
    indent: 1.5em
  )
]

#pagebreak()

// --- FONCTION POUR AFFICHER UN CHAPITRE (AVEC FALLBACK) ---
#let afficher_chapitre(id) = {
  let cle_lang = lang + "/" + id
  let chapitre_existe = cle_lang in data.livre.chapitres

  // Avertissement EN manquant
  if lang == "en" and not chapitre_existe {
    block(
      width: 100%,
      fill: rgb(255, 230, 230),
      stroke: 1pt + rgb(200, 0, 0),
      inset: 10pt,
      radius: 4pt,
      [
        #text(fill: rgb(200, 0, 0), weight: "bold")[#lbl("attention")]
        #text(fill: rgb(200, 0, 0))[#lbl("manquant").replace("{id}", id)]
      ]
    )
    v(1em)
  }

  // Affichage
  let cle = if chapitre_existe { cle_lang } else { "fr/" + id }
  if cle in data.livre.chapitres {
    rendu_noeuds(data.livre.chapitres.at(cle).noeuds, lang: lang)
  }
}

// --- HORS PARTIE (introduction) ---
#for id in data.livre.hors_partie {
  afficher_chapitre(id)
}

// --- PARTIE 1 : LES RÈGLES ---
#part-page(lbl("partie_regles"), lang: lang)

#for id in data.livre.partie_regles {
  afficher_chapitre(id)
}

// --- PARTIE 2 : JEU GÉNÉRIQUE ---
#part-page(lbl("partie_generique"), lang: lang)

// Prose de la partie 2 (contexte, notes de conception, etc.)
#for id in data.livre.partie_generique {
  afficher_chapitre(id)
}

// Fiches génériques
#heading(level: 1, outlined: true)[#lbl("archetypes")]
#afficher_fiches_par_type(data.sommaires.generique, lang: lang)

// --- PARTIE 3 : FACTIONS ---
#part-page(lbl("partie_factions"), lang: lang)

// Prose de la partie 3 (univers, lore d'Amara, etc.)
#for id in data.livre.partie_factions {
  afficher_chapitre(id)
}

// Fiches des factions
#for (faction_id, ids) in data.sommaires.pairs() {
  if faction_id != "generique" {
    let f = data.factions.at(faction_id)
    let nom_faction = txt(f.nom, lang)
    heading(level: 1, outlined: true)[#upper(nom_faction)]
    afficher_fiches_par_type(ids, lang: lang)
  }
}

// --- PAGE DE GLOSSAIRE ---
//#pagebreak()
//#heading(level: 1, outlined: true)[#lbl("glossaire")]
//#v(1em)

//#for (id, terme) in data.glossaire [
//  #let nom = if lang == "en" { terme.en } else { terme.fr }
//  #let definition = txt(terme.def, lang)

//  #block(breakable: false, below: 1.5em)[
//    #text(weight: "bold", fill: regimentred)[#nom] : #definition
//  ]
// ]
