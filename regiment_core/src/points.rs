/// Calcule le coût en points brut pour un profil donné.
/// Seul le mouvement est obligatoire. Tout le reste est optionnel.
pub fn calcul_points(
    mouvement: u32,
    tir: Option<u32>,
    combat: Option<u32>,
    defense: Option<u32>,
    attaques: Option<u32>,
    moral: Option<u32>,
    capacites: Option<&[(&str, Option<u32>, Option<&str>)]>,
) -> u32 {
    
    // On extrait les capacités ou on utilise une liste vide par défaut pour éviter les crashs
    let liste_caps = capacites.unwrap_or(&[]);

    // ==========================================
    // 1. FACTEUR DE MOUVEMENT (f_m)
    // ==========================================
    // Le modificateur de base sur la valeur de mouvement, 5% par point de M
    let mut modificateur_mouvement = (mouvement as i32 - 10) as f64 * 0.05;
    
    // Rajout de 10% pour l'Infiltration
    if liste_caps.iter().any(|(nom, _, _)| *nom == "Infiltration") {
        modificateur_mouvement += 0.1;
    }

    // Calcul de f_m
    let f_m = 1.0 + modificateur_mouvement;

    // Si f_m est inférieur ou égal à 0, crash de sécurité
    if f_m <= 0.0 {
        panic!(
            "Erreur fatale : Valeur de Mouvement non possible. Le coût ne peut pas être calculé."
        );
    }

    // ==========================================
    // 2. FACTEUR OFFENSIF (f_o)
    // ==========================================
    
    // --- CHANCE DE TOUCHER ---
    let mut chance_toucher_melee = 0.0;
    let mut chance_toucher_tir = 0.0;

    // Si l'unité possède une valeur de Combat
    if let Some(valeur_combat) = combat {
        if valeur_combat < 2 || valeur_combat > 6 {
            panic!(
                "Erreur fatale : La valeur de Combat dans le fichier ({}+) est invalide. Elle doit être comprise entre 2+ et 6+.",
                valeur_combat
            );
        }
        
        let chance_toucher_melee_brute = (7.0 - valeur_combat as f64) / 6.0;
        
        let a_precision_generale = liste_caps.iter().any(|(nom, _, qual)| {
            *nom == "Précision" && qual.is_none()
        });
        let a_precision_melee = liste_caps.iter().any(|(nom, _, qual)| {
            *nom == "Précision" && qual.map(|q| q == "mêlée").unwrap_or(false)
        });

        let a_precision = a_precision_generale || a_precision_melee;
        let multiplicateur_precision = (7.0 / 6.0).powi(a_precision as i32);

        chance_toucher_melee = chance_toucher_melee_brute * multiplicateur_precision;
    }

    // Si l'unité possède une valeur de Tir
    if let Some(valeur_tir) = tir {
        if valeur_tir < 2 || valeur_tir > 6 {
            panic!(
                "Erreur fatale : La valeur de Tir dans le fichier ({}+) est invalide. Elle doit être comprise entre 2+ et 6+.",
                valeur_tir
            );
        }
        
        let chance_toucher_tir_brute = (7.0 - valeur_tir as f64) / 6.0;
        
        let a_precision_generale = liste_caps.iter().any(|(nom, _, qual)| {
            *nom == "Précision" && qual.is_none()
        });
        let a_precision_tir = liste_caps.iter().any(|(nom, _, qual)| {
            *nom == "Précision" && qual.map(|q| q == "tir").unwrap_or(false)
        });

        let a_precision = a_precision_generale || a_precision_tir;
        let multiplicateur_precision_tir = (7.0 / 6.0).powi(a_precision as i32);

        chance_toucher_tir = chance_toucher_tir_brute * multiplicateur_precision_tir;
    }

    // --- CHANCE DE BLESSER ---
    let mut chance_blesser_melee_moyenne = 0.0;
    let mut chance_blesser_tir_moyenne = 0.0;

    // Extraction unique des forces et impacts pour éviter de boucler deux fois
    let mut valeur_force_melee = 0.0;
    let mut valeur_force_tir = 0.0;
    let mut valeur_impact = 0.0;

    for (nom, valeur, qual) in liste_caps {
        if *nom == "Force" {
            let est_force_valide_melee = qual.is_none() || qual.map(|q| q == "mêlée").unwrap_or(false);
            let est_force_valide_tir = qual.is_none() || qual.map(|q| q == "tir").unwrap_or(false);
            
            if est_force_valide_melee {
                if let Some(val) = valeur {
                    valeur_force_melee = *val as f64;
                }
            }
            if est_force_valide_tir {
                if let Some(val) = valeur {
                    valeur_force_tir = *val as f64;
                }
            }
        }
        
        if *nom == "Impact" {
            if let Some(val) = valeur {
                valeur_impact = *val as f64;
            }
        }
    }

    // Calcul pour la Mêlée si Combat est présent
    if combat.is_some() {
        let modificateur_blessure_melee = valeur_force_melee + (valeur_impact * 0.5);
        let mut somme_chances_blesser_melee = 0.0;

        for def_adverse in 2..=6 {
            let seuil_blesser_melee = (def_adverse as f64 - modificateur_blessure_melee).clamp(2.0, 6.0);
            somme_chances_blesser_melee += (7.0 - seuil_blesser_melee) / 6.0;
        }
        chance_blesser_melee_moyenne = somme_chances_blesser_melee / 5.0;
    }

    // Calcul pour le Tir si Tir est présent
    if tir.is_some() {
        let modificateur_blessure_tir = valeur_force_tir;
        let mut somme_chances_blesser_tir = 0.0;

        for def_adverse in 2..=6 {
            let seuil_blesser_tir = (def_adverse as f64 - modificateur_blessure_tir).clamp(2.0, 6.0);
            somme_chances_blesser_tir += (7.0 - seuil_blesser_tir) / 6.0;
        }
        chance_blesser_tir_moyenne = somme_chances_blesser_tir / 5.0;
    }

    // Calcul de la portée efficace de tir
    let mut multiplicateur_portee_tir = 1.0;

    // On ne calcule la portée que si l'unité a une statistique de Tir
    if tir.is_some() {
        // 1. On récupère la valeur de la capacité "Portée" (P)
        let mut p = 0.0;
        for (nom, valeur, _) in liste_caps {
            if *nom == "Portée" {
                if let Some(val) = valeur {
                    p = *val as f64;
                }
            }
        }

        // On vérifie si l'unité a la capacité "Rechargement"
        let a_rechargement = liste_caps.iter().any(|(nom, _, _)| *nom == "Rechargement");

        // 3. Calcul de la portée efficace de tir selon la mobilité
        let portee_efficace_tir = if a_rechargement {
            p // Pas de mouvement possible
        } else {
            p + (mouvement as f64 / 2.0) // Bouge de M/2
        };

        // Calcul de la portée de référence (Mêlée = M + 1)
        let portee_reference_melee = mouvement as f64 + 1.0;

        // Calcul de l'écart (uniquement si le tir va plus loin que la mêlée)
        let ecart_portee = (portee_efficace_tir - portee_reference_melee).max(0.0);

        // Bonus de +5% par pouce d'écart
        multiplicateur_portee_tir = 1.0 + (ecart_portee * 0.05);
    }

    //extraction attaques
    let nb_attaques = attaques.unwrap_or(0) as f64;

    // Létalité en Mêlée
    let letalite_melee = nb_attaques * chance_toucher_melee * chance_blesser_melee_moyenne;

    // Létalité au Tir
    let letalite_tir = nb_attaques * chance_toucher_tir * chance_blesser_tir_moyenne * multiplicateur_portee_tir;

    //Létalité Etalon
    let etalon_attaques = 16;
    let etalon_combat = 4.0;
    let etalon_chance_toucher = (7.0-etalon_combat)/6.0;
    let mut etalon_somme_blessures = 0.0;
    for def_adverse in 2..=6 {
        let seuil_blesser_etalon = (def_adverse as f64).clamp(2.0, 6.0);
        etalon_somme_blessures += (7.0 - seuil_blesser_etalon) / 6.0;
    }
    let etalon_chance_blesser_moyenne = etalon_somme_blessures / 5.0;
    let letalite_etalon_brute = etalon_attaques * etalon_chance_toucher * etalon_chance_blesser_moyenne;
    let multiplicateur_etalon = 50.0/letalite_etalon_brute;

    // Calcul du Facteur Offensif global (f_o)
    let f_o = (letalite_melee + letalite_tir)*multiplicateur_etalon;

    // ==========================================
    // 3. FACTEUR DÉFENSIF (F_D) - CALCUL & NORMALISATION
    // ==========================================
    let mut f_d = 0.0;
    // Le Facteur Défensif requiert obligatoirement la Défense et le Moral
    if let (Some(valeur_defense), Some(valeur_moral)) = (defense, moral) {
        
        // CRASH DE SÉCURITÉ : Vérification des bornes de la Défense de l'unité
        if valeur_defense < 2 || valeur_defense > 6 {
            panic!(
                "Erreur fatale : La valeur de Défense ({}+) est invalide. Elle doit être entre 2+ et 6+.",
                valeur_defense
            );
        }

        //gestion regles spe
        let mut bonus_defense_capacites = 0.0;
        let mut a_endurant = false;

        if let Some(ref liste_caps) = capacites {
            for cap in liste_caps {
                if cap == "Phalange" {
                    bonus_defense_capacites += 0.5;
                }
                if cap == "Endurant" {
                    a_endurant = true;
                }
            }
        }

        // précalcul de proba des somme des dés médians(4D6)
        // Distribution sur les 1296 combinaisons de 4D6
        let mut occurrences_medians = [0.0; 13];
        for d1 in 1..=6 {
            for d2 in 1..=6 {
                for d3 in 1..=6 {
                    for d4 in 1..=6 {
                        let mut des = [d1, d2, d3, d4];
                        des.sort();
                        let somme_mediane = des[1] + des[2];
                        occurrences_medians[somme_mediane as usize] += 1.0;
                    }
                }
            }
        }

        // résilience d'une unité
        let mut esperance_blessures = 0.0;
        for b in 0..=(valeur_moral as i32+1) {
            let seuil_max_des = valeur_moral as i32 - b;
            let mut chance_survie = 0.0;
            for somme_des in 2..=12 {
                if somme_des <= seuil_max_des {
                    chance_survie += occurrences_medians[somme_des as usize] / 1296.0;
                }
            }
            esperance_blessures += chance_survie;
        }

        // Touches encaissables brutes pour l'unité actuelle
        let def_effective = valeur_defense as f64 + bonus_defense_capacites;
        let mut chance_passer_defense = (7.0 - def_effective as f64) / 6.0;
        if a_endurant {
            let p = chance_passer_defense;
            // Ton équation exacte : P - 1/6 + 1/6*P
            // Le .max(0.01) est une sécurité au cas où l'unité serait théoriquement intouchable
            chance_passer_defense = (p - (1.0 / 6.0) + ((1.0 / 6.0) * p));
        }
        let f_d_brut = esperance_blessures / chance_passer_defense;
        
        
        // normalisation par l'étalon
        let etalon_def = 4.0;
        let etalon_moral = 15;
        
        let mut esperance_blessures_etalon = 0.0;
        for b in 0..=etalon_moral {
            let seuil_max_des = etalon_moral - b;
            let mut chance_survie = 0.0;
            for somme_des in 2..=12 {
                if somme_des <= seuil_max_des {
                    chance_survie += occurrences_medians[somme_des as usize] / 1296.0;
                }
            }
            esperance_blessures_etalon += chance_survie;
        }

        // Touches encaissables brutes pour l'étalon 
        let chance_passer_defense_etalon = (7.0 - etalon_def as f64) / 6.0; 
        let f_d_brut_etalon = esperance_blessures_etalon / chance_passer_defense_etalon;

        // APPLICATION DE LA NORMALISATION À 50 POINTS
        
        f_d = (50.0 / f_d_brut_etalon) * f_d_brut;
        
    }

    // Provisoire pour que le code compile en retournant un u32
    0
}