/// La structure d'unité
#[derive(Debug, Clone)]
pub struct ProfilInput {
    pub mouvement: u32,
    pub tir: Option<u32>,
    pub combat: Option<u32>,
    pub defense: Option<u32>,
    pub attaques: Option<u32>,
    pub moral: Option<u32>,
    pub capacites: Vec<String>,
    pub options: Vec<String>,
}

/// La fonction de calcul unique
pub fn calculer_points_configuration(stats: &ProfilInput) -> u32 {
    let mut total = 0;

    // 1. Le Mouvement (toujours calculé)
    total += stats.mouvement * 3;

    // 2. Les statistiques de combat (calculées uniquement si présentes)
    if let Some(c) = stats.combat {
        total += (7 - c) * 10;
    }
    if let Some(d) = stats.defense {
        total += (7 - d) * 12;
    }
    if let Some(t) = stats.tir {
        total += (7 - t) * 8;
    }

    // 3. Les statistiques de dimension (calculées uniquement si présentes)
    if let Some(att) = stats.attaques {
        total += att * 5;
    }
    if let Some(mrl) = stats.moral {
        // Plus le moral est bas (ex: 10+), plus c'est fort (20 - 10 = 10)
        total += (20 - mrl) * 8;
    }

    // 4. Logique des capacités et options (Simulée pour l'instant)
    for cap in &stats.capacites {
        if cap == "Force" {
            // Exemple : la Force dépend du nombre d'attaques si elles existent
            let att = stats.attaques.unwrap_or(1);
            total += 10 + (att * 2);
        }
    }

    total
}