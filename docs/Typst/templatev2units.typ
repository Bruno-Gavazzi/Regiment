#let profil_unite(
  nom: "",
  type, 
  m: "", t: "", c: "", d: "",
  // Paramètres par format (Attaques, Moral, Coût). Tous à 'none' par défaut.
  reg-att: none, reg-mrl: none, reg-pts: none,
  esc-att: none, esc-mrl: none, esc-pts: none,
  lrg-att: none, lrg-mrl: none, lrg-pts: none,
  unq-att: none, unq-mrl: none, unq-pts: none,
  capacites: (),     
  options: [],
  description: ""
) = {
  let cc-rouge = regimentred
  let cc-bleu = rgb("#4a6984")
  let cc-gris-cadre = rgb("#e0e0e0")
  let cc-gris-fond = regimentgray

  // --- Automatisation de la TAILLE selon le TYPE ---
  let affichage-taille = if type.contains("Infanterie Monstrueuse") or type.contains("Cavalerie") { "TAILLE 2" }
    else if type.contains("Cavalerie Monstrueuse") { "TAILLE 3" }
    else if type.contains("Titan") { "TAILLE 4" }
    else if type.contains("Infanterie") or type.contains("Machine") { "TAILLE 1" }
    else { "TAILLE 1" }

  v(0pt)
  block(
    width: 100%,
    stroke: 0.8pt + regimentred,
    fill: cc-gris-fond,
    inset: 10pt,
    radius: 4pt,
    breakable: false,
    [
      // --- EN-TÊTE : NOM (À gauche) & TYPE/TAILLE (À droite) ---
      #grid(
        columns: (1fr, auto),
        align: (left + bottom, right + bottom),
        [
          #text(size: 1.2em, weight: "black", fill: regimentred, tracking: 0.5pt, upper(nom))
        ],
        [
          #text(size: 0.9em, weight: "bold", fill: gray.darken(30%))[
            #upper(type) #h(6pt) • #h(6pt) #affichage-taille
          ]
        ]
      )
      
      #v(5pt)
      
      // --- 4 BLOCS DE CARACTÉRISTIQUES FIXES (Toutes lettres + Émojis) ---
      #grid(
        columns: (1fr, 1fr, 1fr, 1fr),
        gutter: 24pt,
        ..(("Mouvement", "🏃", m), 
           ("Tir", "🎯", t), 
           ("Combat", "⚔️", c), 
           ("Défense", "🛡️", d)).map(item => {
          block(
            width: 100%,
            stroke: 0.5pt + regimentdark.lighten(0%),
            fill: white,
            inset: 10pt,
            radius: 34pt,
            align(center)[
              #text(size: 0.9em, weight: "bold", fill: regimentdark.lighten(20%), upper(item.at(0))) \
              #v(0pt)
              #text(size: 1.4em)[#item.at(1)] #h(10pt) #text(size: 1.4em, weight: "black", fill: cc-bleu)[#item.at(2)]
            ]
          )
        })
      )
      
      #v(0pt)
      
      // --- TABLEAU DES FORMATS (Intégrant Socle, PU, Att, Mrl, Coût) ---
      #table(
        columns: (1.2fr, 1fr, 0.8fr, 1fr, 1fr, 1fr),
        align: (x, y) => if x == 0 { left + horizon } else { center + horizon },
        stroke: (x, y) => if y == 0 { (bottom: 0.5pt + cc-rouge) } else { (bottom: 0.5pt + gray.lighten(60%)) },
        fill: (x, y) => if y == 0 { gray.lighten(95%) } else { none },
        inset: (y: 7pt, x: 4pt),
        
        // En-têtes du tableau
        text(size: 0.8em, weight: "bold", fill: regimentred)[FORMAT],
        [▭ #text(size: 0.8em, weight: "bold")[SOCLE]],
        [⚡ #text(size: 0.8em, weight: "bold")[PU]],
        [🎲 #text(size: 0.8em, weight: "bold")[ATTAQUES]],
        [🏳️ #text(size: 0.8em, weight: "bold")[MORAL]],
        [💰 #text(size: 0.8em, weight: "bold")[COÛT]],
        
        // Ligne Régiment (Optionnelle)
        ..if reg-att != none {(
          text(weight: "bold", fill: regimentdark.lighten(20%), size: 0.9em)[Régiment], "150x100", "4", reg-att, reg-mrl, text(weight: "bold")[#reg-pts pts]
        )} else { () },
        
        // Ligne Escouade (Optionnelle)
        ..if esc-att != none {(
          text(weight: "bold", fill: regimentdark.lighten(20%), size: 0.9em)[Escouade], "150x50", "2", esc-att, esc-mrl, text(weight: "bold")[#esc-pts pts]
        )} else { () },

        // Ligne Large (Optionnelle)
        ..if lrg-att != none {(
          text(weight: "bold", fill: regimentdark.lighten(20%), size: 0.9em)[Large], "100x100", "2", lrg-att, lrg-mrl, text(weight: "bold")[#lrg-pts pts]
        )} else { () },

        // Ligne Unique (Optionnelle)
        ..if unq-att != none {(
          text(weight: "bold", fill: regimentdark.lighten(20%), size: 0.9em)[Unique], "50x50", "1", unq-att, unq-mrl, text(weight: "bold")[#unq-pts pts]
        )} else { () }
      )
      
      #v(0pt)
      
      // --- CAPACITÉS SPÉCIALES DYNAMIQUES (Sécurisées) ---
      #if capacites != () and capacites != none and capacites != "" [
        // On s'assure d'avoir un tableau propre
        #let caps-valides = (() + capacites).filter(c => c != "" and c != "-")

        #if caps-valides.len() > 0 [
          #v(2pt)
          #text(weight: "bold", size: 0.8em, fill: regimentred, tracking: 0.5pt)[CAPACITÉS SPÉCIALES]
          #v(-4pt)
          #line(length: 100%, stroke: 0.5pt + regimentred)
          #v(0pt)
          
          #grid(
            columns: (1fr),
            row-gutter: 6pt,
            ..caps-valides.map(cap => {
              let nom-cap = ""
              let desc-cap = ""
              
              // Si c'est un tableau imbriqué (ex: ("Force", "1"))
              if repr(cap).starts-with("(") or repr(cap).starts-with("array") {
                let cle = cap.at(0)
                let val = cap.at(1)
                nom-cap = cle + " (" + val + ")"
                
                if cle in description-regles {
                  let cible-regle = description-regles.at(cle)
                  // Si la règle est une fonction dans le dictionnaire
                  if repr(cible-regle).contains("=>") or repr(cible-regle).contains("function") {
                    desc-cap = cible-regle(val)
                  } else {
                    desc-cap = cible-regle
                  }
                } else {
                  desc-cap = "Règle inconnue."
                }
              } else {
                // Si c'est une règle simple (ex: "Dévastateur")
                nom-cap = cap
                let cible-regle = description-regles.at(cap, default: "Description manquante.")
                if repr(cible-regle).contains("=>") or repr(cible-regle).contains("function") {
                  desc-cap = cible-regle("") 
                } else {
                  desc-cap = cible-regle
                }
              }
              
              return [
                • *#nom-cap :* #text(fill: black.lighten(15%), size: 0.95em)[#desc-cap]
              ]
            })
          )
        ]
      ]

      // --- OPTIONS ---
      #if options != [] [
        #v(2pt)
        #text(weight: "bold", size: 0.8em, fill: regimentred)[OPTIONS]
        #v(-4pt)
        #line(length: 100%, stroke: 0.5pt + regimentred)
        #v(0pt)
        #text(size: 0.9em, fill: black.lighten(10%))[#options]
      ]
      
      // --- LORE ---
      #if description != "" [
        #v(0pt)
        #rect(
          width: 100%, 
          fill: gray.lighten(96%), 
          stroke: (left: 2pt + cc-bleu.lighten(30%)), 
          inset: (x: 8pt, y: 6pt),
          text(style: "italic", fill: gray.darken(30%), size: 0.85em, description)
        )
      ]
    ]
  )
}