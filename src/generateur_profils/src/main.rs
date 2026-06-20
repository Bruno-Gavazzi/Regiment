use serde::Deserialize;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

// On importe la fonction de calcul officielle depuis regiment_core
use regiment_core::points::calcul_points;

// =====================================================================
// STRUCTURES DE PARSING UNIVERSELLES
// =====================================================================
#[derive(Debug, Deserialize, Clone)]
pub struct FicheUnite {
    pub nom: String,
    pub type_unite: String, 
    pub mouvement: String,
    pub tir: String,
    pub combat: String,
    pub defense: String,
    pub description: String,
    pub capacites: Vec<String>,
    pub options: Vec<String>,
    pub formats: Vec<String>,
    
    // Formats configurables (Boutons ON/OFF)
    pub troupe_attaques: Option<String>,
    pub troupe_moral: Option<String>,
    
    pub regiment_attaques: Option<String>,
    pub regiment_moral: Option<String>,
    
    pub large_attaques: Option<String>,
    pub large_moral: Option<String>,
    
    pub unique_attaques: Option<String>,
    pub unique_moral: Option<String>,
    
    pub individuel_attaques: Option<String>,
    pub individuel_moral: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RacineUniteToml {
    pub unite: FicheUnite,
}

// =====================================================================
// FONCTIONS UTILITAIRES DE CONVERSION
// =====================================================================

// Transforme du texte ("5", "4+", etc.) ou du vide/tiret en Option<u32> attendu par le core
fn extraire_option_u32(valeur: &str) -> Option<u32> {
    let nettoye = valeur.trim().replace("+", "").replace("-", "");
    if nettoye.is_empty() {
        None
    } else {
        nettoye.parse::<u32>().ok()
    }
}

// Analyse une chaîne de capacité (ex: "Force (4)" ou "Précision (mêlée)") 
// pour créer le tuple : (Nom, Valeur, Qualificatif) requis par regiment_core
fn interpreter_capacites(liste_brute: &[String]) -> Vec<(String, Option<u32>, Option<String>)> {
    let mut liste_interpretee = Vec::new();

    for cap in liste_brute {
        let cap_trim = cap.trim();
        
        // Si la capacité contient des parenthèses, on extrait ce qu'il y a dedans
        if let (Some(idx_ouvrir), Some(idx_fermer)) = (cap_trim.find('('), cap_trim.find(')')) {
            let nom = cap_trim[..idx_ouvrir].trim().to_string();
            let contenu_parenthese = cap_trim[idx_ouvrir + 1..idx_fermer].trim();

            // On regarde si c'est un chiffre (ex: "4") ou du texte (ex: "mêlée")
            if let Ok(chiffre) = contenu_parenthese.parse::<u32>() {
                liste_interpretee.push((nom, Some(chiffre), None));
            } else {
                liste_interpretee.push((nom, None, Some(contenu_parenthese.to_string())));
            }
        } else {
            // Capacité simple sans paramètre (ex: "Endurant", "Phalange")
            liste_interpretee.push((cap_trim.to_string(), None, None));
        }
    }

    liste_interpretee
}

// =====================================================================
// FONCTION DE SCAN ET CHARGEMENT DYNAMIQUE (DÉFINIE UNE SEULE FOIS)
// =====================================================================
fn charger_toutes_les_unites<P: AsRef<Path>>(dossier_racine: P) -> Vec<FicheUnite> {
    let mut liste_unites = Vec::new();
    println!("🔍 Scan du dossier : {:?}", dossier_racine.as_ref());

    for entree in WalkDir::new(dossier_racine).into_iter().filter_map(|e| e.ok()) {
        let chemin = entree.path();
        if chemin.is_file() && chemin.extension().map_or(false, |ext| ext == "toml") {
            if let Ok(contenu_toml) = fs::read_to_string(chemin) {
                match toml::from_str::<RacineUniteToml>(&contenu_toml) {
                    Ok(racine) => {
                        liste_unites.push(racine.unite);
                    }
                    Err(erreur) => {
                        eprintln!("  ❌ Erreur dans le fichier {:?} : {}", chemin, erreur);
                    }
                }
            }
        }
    }
    liste_unites
}

// =====================================================================
// MAIN & INTEGRATION DU CALCULATEUR
// =====================================================================
fn main() {
    let toutes_les_unites = charger_toutes_les_unites("data");

    println!("\n=======================================================");
    println!("GÉNÉRATION ET CALCUL DES POINTS VIA REGIMENT_CORE");
    println!("=======================================================");

    for unite in toutes_les_unites.iter() {
        println!("\nUnité : {} [{}]", unite.nom, unite.type_unite);

        // 1. Conversion des caractéristiques de base obligatoires / optionnelles
        let mvt = extraire_option_u32(&unite.mouvement).unwrap_or(0); // Mouvement requis
        let tir = extraire_option_u32(&unite.tir);
        let cbt = extraire_option_u32(&unite.combat);
        let dfn = extraire_option_u32(&unite.defense);

        // 2. Traitement et structuration des capacités lues dans le TOML
        let caps_intermediaires = interpreter_capacites(&unite.capacites);
        
        // On convertit le Vec de Strings/Owneurs en Vec de références de tuples de &str 
        // pour correspondre à la signature attendue par points.rs
        let caps_pour_calculateur: Vec<(&str, Option<u32>, Option<&str>)> = caps_intermediaires
            .iter()
            .map(|(nom, val, qual)| (nom.as_str(), *val, qual.as_deref()))
            .collect();

        // 3. Identification des formats actifs
        let mut formats_actifs = Vec::new();

        if let Some(att) = &unite.troupe_attaques {
            let mrl = unite.troupe_moral.as_deref().unwrap_or("");
            formats_actifs.push(("Troupe", extraire_option_u32(att), extraire_option_u32(mrl)));
        }
        if let Some(att) = &unite.regiment_attaques {
            let mrl = unite.regiment_moral.as_deref().unwrap_or("");
            formats_actifs.push(("Régiment", extraire_option_u32(att), extraire_option_u32(mrl)));
        }
        if let Some(att) = &unite.large_attaques {
            let mrl = unite.large_moral.as_deref().unwrap_or("");
            formats_actifs.push(("Large", extraire_option_u32(att), extraire_option_u32(mrl)));
        }
        if let Some(att) = &unite.unique_attaques {
            let mrl = unite.unique_moral.as_deref().unwrap_or("");
            formats_actifs.push(("Unique", extraire_option_u32(att), extraire_option_u32(mrl)));
        }
        if let Some(att) = &unite.individuel_attaques {
            let mrl = unite.individuel_moral.as_deref().unwrap_or("");
            formats_actifs.push(("Individuel", extraire_option_u32(att), extraire_option_u32(mrl)));
        }

        // 4. Lancement du vrai calcul pour chaque format configuré
        for (nom_format, att, mrl) in formats_actifs {
            
            // Appel de la fonction de calcul
            let cout_points = calcul_points(
                mvt,
                tir,
                cbt,
                dfn,
                att,
                mrl,
                Some(&caps_pour_calculateur[..]),
            );

            // Petit nettoyage visuel pour l'affichage console
            let affichage_att = att.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string());
            let affichage_mrl = mrl.map(|v| format!("{}+", v)).unwrap_or_else(|| "-".to_string());
            let affichage_tir = tir.map(|v| format!("{}+", v)).unwrap_or_else(|| "-".to_string());
            let affichage_cbt = cbt.map(|v| format!("{}+", v)).unwrap_or_else(|| "-".to_string());
            let affichage_dfn = dfn.map(|v| format!("{}+", v)).unwrap_or_else(|| "-".to_string());

            println!(
                "  -> Format {:<10} | Mvt: {}, Tir: {:>2}, Cbt: {:>2}, Dfn: {:>2}, Att: {:>2}, Mrl: {:>3} => Coût : \x1b[1;32m{} pts\x1b[0m",
                nom_format, mvt, affichage_tir, affichage_cbt, affichage_dfn, affichage_att, affichage_mrl, cout_points
            );
        }
    }
}