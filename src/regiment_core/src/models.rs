use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Capacite {
    pub nom: String,
    pub valeur: Option<u32>,
    pub qualificatif: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Unit {
    pub nom: String,
    pub type_unite: String,
    
    // Caractéristiques de base 
    pub mouvement: u32,
        //en option car individuel n'a pas
        pub tir: Option<u32>,       
        pub combat: Option<u32>,
        pub defense: Option<u32>,

    // Les formats de combat disponibles (Régiment, Escouade...)
    pub formats: Formats,
    
    // "serde(default)" : si absent du TOML, Rust crée une liste vide [] automatiquement
    #[serde(default)]
    pub capacites: Vec<Capacite>, 
    
    #[serde(default)]
    pub options: Vec<String>,
    
    pub description: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Formats {
    pub regiment: Option<FormatStats>,
    pub escouade: Option<FormatStats>,
    pub large: Option<FormatStats>,
    pub unique: Option<FormatStats>,
    pub individuel: Option<FormatStats>, // Stats spécifiques au format individuel (ex: PV, Moral...)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FormatStats {
    pub attaques: Option<u32>,
    pub moral: Option<u32>,
}