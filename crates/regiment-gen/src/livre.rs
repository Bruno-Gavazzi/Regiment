//! Prose du livre (§4.5) : content/ -> arbre de Noeud par langue.
//! Étape 6 : comrak + directives. Point de branchement pour l'instant.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use regiment_model::{Catalogue, Libelles, Noeud, Terme};

#[derive(Debug, Default, Clone, Serialize)]
pub struct Livre {
    pub ordre: Vec<String>,
    pub chapitres: BTreeMap<String, Chapitre>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Chapitre {
    pub id: String,
    pub noeuds: Vec<Noeud>,
}

#[derive(Debug)]
pub enum ErreurLivre {
    Etape6 { chemin: String },
}

impl std::fmt::Display for ErreurLivre {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Etape6 { chemin } => write!(
                f,
                "content/ existe à {chemin} mais le pipeline prose n'est pas encore implémenté (étape 6, §4.5).\n  → relancer avec `--skip-prose` pour la migration, ou renommer temporairement `content/` en `_content/`."
            ),
        }
    }
}

impl std::error::Error for ErreurLivre {}

pub fn charger_livre(
    racine: &Path,
    _libelles: &Libelles,
    _catalogue: &Catalogue,
    _glossaire: &BTreeMap<String, Terme>,
) -> Result<Livre, ErreurLivre> {
    if !racine.exists() {
        println!("ℹ️  content/ absent : bundle sans prose");
        return Ok(Livre::default());
    }
    Err(ErreurLivre::Etape6 {
        chemin: racine.display().to_string(),
    })
}
