#import "template.typ": rules_layout, part-page, regle-cle, date-français, regiment-version

// Application du layout global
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


// TABLE DES MATIÈRES
#show outline.entry: it => {
  v(0.3em) // Un petit espacement vertical pour respirer
  text(fill: rgb("222222"), weight: "medium")[#it]
}

//Affichage de la Table des matières sur 2 colonnes
#columns(2, gutter: 20pt)[
  #outline(
    title: text(fill: rgb("990000"), size: 18pt, weight: "bold")[Table des Matières],
    depth: 3, // niveau de titre
    indent: 1.5em
  )
]

#pagebreak()

// Introduction
#include "intro.typ"

// Partie 1 les règles
#part-page("Les Règles du Jeu")
#include "rules/core.typ"
#include "rules/manoeuvre.typ"
#include "rules/resolution.typ"
#include "rules/regles_spe.typ"
#include "rules/scenars.typ"
#include "rules/competition.typ"

//Partie 2 jeu générique/archetypes
#part-page("Jeu Générique")
#include "generique/contexte.typ"
#include "generique/Notes_conception.typ"
#include "generique/archetypes.typ"

//partie 3 Amara la puissance
#part-page("Cadre de Jeu - Listes d'armée")

#include "factions/univers.typ"
//#include "factions/royaumes_nains.typ"
//#include "factions/La_confederation.typ"
