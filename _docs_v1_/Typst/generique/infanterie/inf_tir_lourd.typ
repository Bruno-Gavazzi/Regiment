// Fichier généré automatiquement par le moteur de règles REGIMENT
#import "../../template.typ": profil_unite

#profil_unite(
  nom: "Infanterie de Tir Lourd",
  "Infanterie",
  m: "5", t: "4", c: "5", d: "2",
  trp-att: "12", trp-mrl: "6", trp-pts: "125",
  reg-att: "20", reg-mrl: "10", reg-pts: "170",
  capacites: (
    ("Portée", (val: 12)),
    ("Puissant", (val: 1, type: "tir")),
    "Rechargement",
  ),
  options: [
    - Armures lourdes (+1 défense) pour +15/15 pts (Troupe/Régiment)
  ],
  description: "Arbalète lourde (manivelle), fusil, tout ce qui demande du temps à recharger"
)
