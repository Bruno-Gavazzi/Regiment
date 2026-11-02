#import "template.typ": rules_layout, part-page, date-français, regiment-version, profil_unite, data

#let lang = sys.inputs.at("lang", default: "fr")

#show: rules_layout

// Page de garde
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

#outline(title: text(fill: rgb("990000"), size: 18pt, weight: "bold")[Table des Matières], depth: 3, indent: 1.5em)

#pagebreak()

// --- PROSE DÉSACTIVÉE TEMPORAIREMENT (réintégration après validation) ---
 #include "rules/intro.typ"
 #include "rules/core.typ"
 #include "rules/phase_action.typ"
 #include "rules/phase_resolution.typ"
 #include "rules/capacites.typ"
 #include "rules/scenars.typ"
 #include "rules/competition.typ"

// --- PARTIE 2 : FICHES GÉNÉRIQUES DU BUNDLE ---
#part-page("Jeu Générique")
 #include "rules/generique/contexte.typ"
 #include "rules/generique/Notes_conception.typ"


#heading(level: 2, outlined: true)[Archétypes]
#for id in data.sommaires.generique [
  #profil_unite(data.unites.at(id), lang: lang)
  #v(8pt)
]

// --- PARTIE 3 : FICHES FACTIONS DU BUNDLE ---
#part-page("Cadre de Jeu - Listes d'armée")
#include "/rules/univers.typ"

#for (faction, ids) in data.sommaires.pairs() [
  #if faction != "generique" [
    #heading(level: 2, outlined: true)[#upper(faction)]
    #for id in ids [
      #profil_unite(data.unites.at(id), lang: lang)
      #v(8pt)
    ]
  ]
]
