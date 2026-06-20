// --- COULEURS ---
#let regimentred = rgb("990000")
#let regimentdark = rgb("222222")
#let regimentaccent = rgb("b8860b") 
#let regimentgray = rgb(245,245,245)

// --- FONCTION POUR LA DATE EN FRANÇAIS ---
#let date-français() = {
  let mois = ("janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre")
  let d = datetime.today()
  [#d.day() #mois.at(d.month() - 1) #d.year()]
}

// --- MISE EN PAGE GLOBALE ---
#let rules_layout(body) = {
  set page(
    paper: "a4",
    margin: (top: 3cm, bottom: 2.5cm, left: 2.5cm, right: 2.5cm),
    header: context {
      // Masquer sur la page de garde (1), la table des matières (2) et les pages de transition de partie
      if counter(page).get().first() > 2 {
        grid(
          columns: (1fr, 1fr),
          text(9pt, style: "italic", fill: gray)[REGIMENT -- Version 0.1.3],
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

  // Configuration du texte
  set text(font: "roboto", size: 11pt, weight: "regular", lang: "fr", fill: regimentdark)
  set par(
    justify: true,
    leading: 0.5em,
    spacing: 0.9em
  ) // Espacement des lignes optimal pour éviter le débordement

  // indentation des lists
  show terms: set block(inset: (left: 1.5em))
  show terms.item: it => {
    v(0.4em)
    [#text(weight: "bold", fill: regimentred)[#it.term] : #it.description]
  }


  
  // Gestion des titres 
  show heading: set block(above: 1.2em, below: 0.6em)
  show heading.where(level: 1): it => {
    text(fill: regimentred, size: 22pt, weight: "bold")[#it]
  }
  show heading.where(level: 2): it => {
    text(fill: regimentdark, size: 18pt, weight: "bold")[#it]
  }
  show heading.where(level: 3): it => {
    text(fill: regimentred, size: 14pt, weight: "bold")[#it]
  }

  body
}

// --- ENCADRÉ TYPE TCOLORBOX PREMIUM ---
#let regle-cle(corps) = {
  block(
    width: 100%,
    stroke: 0.5pt + regimentred,
    fill: regimentgray,
    inset: 10pt,
    radius: 4pt,
    breakable: false,
    [
      #text()[#corps]
    ]
  )
}

// --- PAGES DE TRANSITION ---
#let part-counter = counter("part")

#let part-page(titre) = {
  pagebreak()
  set page(header: none, footer: none)
  part-counter.step()

  align(center + horizon)[
    #context text(size: 16pt, weight: "bold", fill: gray)[PARTIE #part-counter.display()]
    #v(5pt)
    #line(length: 30%, stroke: 1pt + regimentred)
    #v(5pt)
    #text(size: 26pt, weight: "bold", fill: regimentred)[#titre]
  ]
  pagebreak()
}


// ==========================================
// 1. BASE DE DONNÉES DES RÈGLES SPÉCIALES
// ==========================================
#let description-regles = (
  // --- RÈGLES FIXES  ---
  "Dévastateur": "Ignore le malus lié aux couverts et aux terrains (pas de Couvert au tir et/ou pas de malus au mouvement).",
  "Endurant": "Relance de tous les 6 naturels pour blesser cette unité, le nouveau résultat est conservé.",
  "Phalange": "Annulation de l'Impact des adversaires engageant de face.",
  "Rechargement": "Ne peut utiliser sa capacité de Tir que si et seulement si l'unité est restée immobile.",
  "Infiltration": "Peut se déployer après la phase de déploiement initiale, n'importe où sur la table, à plus de 12\" de toute unité ennemie.",
  
  // --- RÈGLES À OPTIONS ---
  "Portée": (opts) => [Peut faire une attaque à distance jusqu'à #opts.at("max") pouces, avec un malus de -1 pour toucher si la distance est supérieure à #opts.at("eff") pouces.],
  
  "Précision": (opts) => [Relance de tous les 1 naturels pour toucher#if opts.at("type", default: none) != none [ (#opts.at("type") seulement)] else [], le nouveau résultat est conservé.],
  
  "Force": (opts) => [
    Bonus de #opts.at("val") aux dés lors du jet pour blesser les adversaires#if opts.at("type", default: none) != none [ lors des attaques de #opts.at("type")].
  ],
  
  "Impact": (opts) => [Bonus de #opts.at("val") aux dés lors du jet pour blesser les adversaires. Annulé si l'unité est dans un terrain difficile ou a débuté son tour engagée.],
  
  "Inspiration": (opts) => [
    #let cible = opts.at("cible", default: none)
    #if cible == "soi-même" [
      Pour chaque test de moral contre cette unité, retenez les deux dés les plus bas à la place des dés médians
    ] else [
    Pour chaque test de moral contre les unités à #opts.at("val")\" et moins, retenez les deux dés les plus bas à la place des dés médians]
  ],
)

// ==========================================
// 2. DÉFINITION DE LA FONCTION DU PROFIL
// ==========================================
#let profil_unite(
  nom: "",
  type, 
  m: "", t: "", c: "", d: "",
  reg-att: none, reg-mrl: none, reg-pts: none,
  esc-att: none, esc-mrl: none, esc-pts: none,
  lrg-att: none, lrg-mrl: none, lrg-pts: none,
  unq-att: none, unq-mrl: none, unq-pts: none,
  ind-pts: none,
  capacites: (),     
  options: [],
  description: ""
) = {
  let cc-rouge = regimentred
  let cc-bleu = rgb("#4a6984")
  let cc-gris-cadre = rgb("#d8d8d8")
  let cc-gris-fond = regimentgray

  let affichage-taille = if type.contains("Cavalerie Monstrueuse") { "TAILLE 3" }
    else if type.contains("Infanterie Monstrueuse") or type.contains("Cavalerie") { "TAILLE 2" }
    else if type.contains("Titan") { "TAILLE 4" }
    else if type.contains("Infanterie") or type.contains("Machine") { "TAILLE 1" }
    else if type.contains("Individuel") {""}
    else { "TAILLE 1" }

  v(0pt) // Réduit l'espace avant le bloc
  block(
    width: 100%,
    stroke: 0.8pt + regimentred,
    fill: cc-gris-fond,
    inset: (x: 8pt, y: 6pt), // Inset très compact
    radius: 3pt,
    breakable: false,
    [
      // --- EN-TÊTE : NOM & TYPE/TAILLE ---
      #grid(
        columns: (1fr, auto),
        align: (left + horizon, right + horizon),
        [#text(size: 1em, weight: "black", fill: regimentred, tracking: 0.3pt, upper(nom))],
        [#text(size: 0.8em, weight: "bold", fill: gray.darken(30%))[#upper(type) • #affichage-taille]]
      )
      
      #v(2pt)
      
      // --- 4 CARACTÉRISTIQUES FIXES COMPACTES (En ligne horizontale) ---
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
            
            // MOUVEMENT
            grid(
              columns: (auto, auto, auto),
              gutter: 3pt,
              align: center + horizon,
              text(baseline: -1pt)[🏃],
              text(size: 0.75em, fill: gray.darken(30%), weight: "medium")[*MOUVEMENT :*],
              text(weight: "bold", fill: cc-bleu)[#m]
            ),
            line(angle: 90deg, length: 10pt, stroke: 0.5pt + gray.lighten(50%)),
            
            // TIR
            grid(
              columns: (auto, auto, auto),
              gutter: 3pt,
              align: center + horizon,
              text(baseline: -1pt)[🎯],
              text(size: 0.75em, fill: gray.darken(30%), weight: "medium")[*TIR :*],
              text(weight: "bold", fill: cc-bleu)[#t]
            ),
            line(angle: 90deg, length: 10pt, stroke: 0.5pt + gray.lighten(50%)),
            
            // COMBAT
            grid(
              columns: (auto, auto, auto),
              gutter: 3pt,
              align: center + horizon,
              text(baseline: -1pt)[⚔️],
              text(size: 0.75em, fill: gray.darken(30%), weight: "medium")[*COMBAT :*],
              text(weight: "bold", fill: cc-bleu)[#c]
            ),
            line(angle: 90deg, length: 10pt, stroke: 0.5pt + gray.lighten(50%)),
            
            // DÉFENSE
            grid(
              columns: (auto, auto, auto),
              gutter: 3pt,
              align: center + horizon,
              text(baseline: -1pt)[🛡️],
              text(size: 0.75em, fill: gray.darken(30%), weight: "medium")[*DÉFENSE :*],
              text(weight: "bold", fill: cc-bleu)[#d]
            )
          )
        ]
      )
      
      #v(-5pt)
      
      // --- TABLEAU DES FORMATS COMPACT ---
      #table(
        columns: (1.2fr, 1fr, 0.7fr, 1fr, 1fr, 1fr),
        align: (x, y) => if x == 0 { left + horizon } else { center + horizon },
        stroke: (x, y) => if y == 0 { (bottom: 0.5pt + cc-rouge) } else { (bottom: 0.3pt + gray.lighten(70%)) },
        fill: (x, y) => if y == 0 { gray.lighten(95%) } else { none },
        inset: (y: 4pt, x: 2pt), // Cellules plus serrées
        
        // En-têtes du tableau
        text(size: 0.75em, weight: "bold", fill: regimentred)[FORMAT],
        [▭ #text(size: 0.75em, weight: "bold")[SOCLE]],
        [⚡ #text(size: 0.75em, weight: "bold")[PU]],
        [🎲 #text(size: 0.75em, weight: "bold")[ATTAQUES]],
        [🏳️ #text(size: 0.75em, weight: "bold")[MORAL]],
        [💰 #text(size: 0.75em, weight: "bold")[COÛT]],
        
        ..if ind-pts != none {(text(weight: "bold", size: 0.85em)[Individuel], "<40x40", "", "", "", text(weight: "bold")[#ind-pts pts])} else { () },
        ..if reg-att != none {(text(weight: "bold", size: 0.85em)[Régiment], "150x100", "4", reg-att, reg-mrl, text(weight: "bold")[#reg-pts pts])} else { () },
        ..if esc-att != none {(text(weight: "bold", size: 0.85em)[Escouade], "150x50", "2", esc-att, esc-mrl, text(weight: "bold")[#esc-pts pts])} else { () },
        ..if lrg-att != none {(text(weight: "bold", size: 0.85em)[Large], "100x100", "2", lrg-att, lrg-mrl, text(weight: "bold")[#lrg-pts pts])} else { () },
        ..if unq-att != none {(text(weight: "bold", size: 0.85em)[Unique], "50x50", "1", unq-att, unq-mrl, text(weight: "bold")[#unq-pts pts])} else { () }
      )
      
      // --- CAPACITÉS SPÉCIALES COMPACTES (CORRECTION FINALE) ---
      #if capacites != () and capacites != none and capacites != "" [
        #let caps-valides = (() + capacites).filter(c => c != "" and c != "-")

        #if caps-valides.len() > 0 [
          #v(-2pt)
          #text(weight: "bold", size: 0.75em, fill: regimentred)[CAPACITÉS SPÉCIALES]
          #v(-6pt)
          #line(length: 100%, stroke: 0.3pt + regimentred)
          #v(-2pt)
          
          #grid(
            columns: (1fr),
            row-gutter: 3pt,
            ..caps-valides.map(cap => {
              let nom-cap = ""
              let desc-cap = ""
              
              // Analyse de la structure par sa représentation brute
              let cap-str = repr(cap)
              if cap-str.starts-with("(") or cap-str.starts-with("array") {
                let cle = cap.at(0)
                let opts = cap.at(1)
                
                if cle in description-regles {
                  let cible-regle = description-regles.at(cle)
                  let est-fonction = repr(cible-regle).starts-with("(") or repr(cible-regle).contains("=>") or repr(cible-regle).contains("function")
                  
                  let opts-str = repr(opts)
                  if opts-str.starts-with("(") or opts-str.starts-with("dictionary") {
                    // 1. Gestion dynamique du titre
                    let v-eff = opts.at("eff", default: none)
                    let v-max = opts.at("max", default: none)
                    let v-type = opts.at("type", default: none)
                    let v-val = opts.at("val", default: none)
                    let v-cible = opts.at("cible", default: none)
                    
                    if v-cible == "soi-même"{
                      nom-cap = cle + " (" + str(v-cible) + ")"
                    }
                    else if v-eff != none and v-max != none {
                      nom-cap = cle + " (" + str(v-eff) + "/" + str(v-max) + ")"
                    } else if v-type != none and v-val != none {
                      nom-cap = cle + " (" + str(v-val) + " - " + str(v-type) + ")"
                    } else if v-val != none {
                      nom-cap = cle + " (" + str(v-val) + ")"
                    } else {
                      nom-cap = cle
                    }
                    
                    // 2. Gestion de la description
                    if est-fonction {
                      desc-cap = cible-regle(opts)
                    } else {
                      desc-cap = cible-regle
                    }
                  } else {
                    nom-cap = cle + " (" + str(opts) + ")"
                    desc-cap = "Format dictionnaire attendu."
                  }
                } else {
                  nom-cap = cle
                  desc-cap = "Règle inconnue."
                }
              } else {
                // Règle simple sans option (ex: "Dévastateur")
                nom-cap = cap
                let cible-regle = description-regles.at(cap, default: "Description manquante.")
                let est-fonction = repr(cible-regle).starts-with("(") or repr(cible-regle).contains("=>") or repr(cible-regle).contains("function")
                
                if est-fonction {
                  desc-cap = cible-regle((val: "", eff: "", max: "", type: none)) 
                } else { 
                  desc-cap = cible-regle 
                }
              }
              
              return text(size: 0.85em)[
                • *#nom-cap :* #text(fill: black.lighten(15%))[#desc-cap]
              ]
            })
          )
        ]
      ]

      // --- OPTIONS COMPACTES ---
      #if options != [] [
        #v(1pt)
        #text(weight: "bold", size: 0.75em, fill: regimentred)[OPTIONS]
        #v(-6pt)
        #line(length: 100%, stroke: 0.3pt + regimentred)
        #v(-2pt)
        #text(size: 0.85em, fill: black.lighten(10%))[#options]
      ]
      
      // --- LORE COMPACT (Fait corps avec le bloc sans fioriture) ---
      #if description != "" [
        #v(-2pt)
        #line(length: 100%, stroke: (paint: gray.lighten(50%), dash: "dashed", thickness: 0.5pt))
        #v(-2pt)
        #text(style: "italic", fill: gray.darken(20%), size: 0.8em)[#description]
      ]
    ]
  )
}


