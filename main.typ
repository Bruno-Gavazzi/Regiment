#import "template.typ": rules_layout, part-page, date-français, regiment-version, profil_unite, rendu_noeuds, data

#let lang = sys.inputs.at("lang", default: "fr")

#show: rules_layout

// --- PAGE DE GARDE ---
#align(center)[
  #v(1fr)
  #line(length: 100%, stroke: 2mm + rgb("990000"))
  #v(0.5cm)
  #text(size: 38pt, weight: "bold", font: "Liberation Sans")[REGIMENT]
  #v(0.2cm)
  #text(size: 14pt, style: "italic")[Le Jeu de Batailles Régimentaires]
  #v(0.5cm)
  #line(length: 100%, stroke: 1mm + rgb("222222"))
  #v(1.5fr)
  #text(size: 14pt, weight: "bold")[Version #regiment-version]
  #v(2fr)
  #text(size: 12pt)[Bruno "BrG" Gavazzi]
  #v(0.3cm)
  #text(fill: rgb("b8860b"), weight: "bold")[#date-français()]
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
    title: text(fill: rgb("990000"), size: 18pt, weight: "bold")[Table des Matières],
    depth: 3,
    indent: 1.5em
  )
]

#pagebreak()

// --- PARTIE 1 : PROSE (depuis le Markdown via le bundle) ---
// Pour l'instant, seul "introduction" est dans le manifeste livre.toml
// Les autres chapitres (core, manoeuvre...) disparaissent temporairement
// tant qu'ils ne sont pas migrés en Markdown.
#for id in data.livre.ordre [
  #let chapitre = data.livre.chapitres.at(lang + "/" + id)
  #rendu_noeuds(chapitre.noeuds)
]

// --- PARTIE 2 : JEU GÉNÉRIQUE ---
#part-page("Jeu Générique")

#heading(level: 2, outlined: true)[Archétypes]
#for id in data.sommaires.generique [
  #profil_unite(data.unites.at(id), lang: lang)
  #v(8pt)
]

// --- PARTIE 3 : FACTIONS ---
#part-page("Cadre de Jeu - Listes d'armée")

#for (faction, ids) in data.sommaires.pairs() [
  #if faction != "generique" [
    #heading(level: 2, outlined: true)[#upper(faction)]
    #for id in ids [
      #profil_unite(data.unites.at(id), lang: lang)
      #v(8pt)
    ]
  ]
]
