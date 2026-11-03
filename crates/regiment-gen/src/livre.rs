use regiment_model::{Libelles, Noeud, Terme};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Default, Clone, Serialize)]
pub struct Livre {
    pub hors_partie: Vec<String>,
    pub partie_regles: Vec<String>,
    pub partie_generique: Vec<String>,
    pub partie_factions: Vec<String>,
    pub chapitres: BTreeMap<String, Chapitre>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Chapitre {
    pub id: String,
    pub noeuds: Vec<Noeud>,
}

pub fn charger_livre(
    racine: &Path,
    libelles: &Libelles,
    glossaire: &BTreeMap<String, Terme>,
) -> Result<Livre, Box<dyn std::error::Error>> {
    if !racine.exists() {
        return Ok(Livre::default());
    }

    let manifeste_path = racine.join("livre.toml");
    let manifeste: toml::Value = if manifeste_path.exists() {
        toml::from_str(&std::fs::read_to_string(manifeste_path)?)?
    } else {
        toml::Value::Table(toml::map::Map::new())
    };

    let lire_liste = |cle: &str| -> Vec<String> {
        manifeste
            .get(cle)
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };

    let hors_partie = lire_liste("hors_partie");
    let partie_regles = lire_liste("partie_regles");
    let partie_generique = lire_liste("partie_generique");
    let partie_factions = lire_liste("partie_factions");

    // Tous les chapitres à parser
    let tous: Vec<&String> = hors_partie
        .iter()
        .chain(&partie_regles)
        .chain(&partie_generique)
        .chain(&partie_factions)
        .collect();

    let mut chapitres = BTreeMap::new();
    let mut options = comrak::Options::default();
    options.extension.footnotes = true;
    options.extension.table = true;
    options.extension.strikethrough = true;

    for lang in &["fr", "en"] {
        for id in &tous {
            let chemin = racine.join(lang).join(format!("{id}.md"));
            if !chemin.exists() {
                continue;
            }

            let contenu = std::fs::read_to_string(&chemin)?;
            let arena = comrak::Arena::new();
            let ast = comrak::parse_document(&arena, &contenu, &options);

            let mut noeuds = Vec::new();
            for child in ast.children() {
                noeuds.extend(convertir_noeud(child, libelles, glossaire, lang));
            }

            chapitres.insert(
                format!("{lang}/{id}"),
                Chapitre {
                    id: (*id).clone(),
                    noeuds,
                },
            );
        }
    }

    Ok(Livre {
        hors_partie,
        partie_regles,
        partie_generique,
        partie_factions,
        chapitres,
    })
}

fn collect_text<'a>(node: &'a comrak::nodes::AstNode<'a>) -> String {
    let mut res = String::new();
    for child in node.children() {
        let data = child.data.borrow();
        match &data.value {
            comrak::nodes::NodeValue::Text(t) => res.push_str(t),
            comrak::nodes::NodeValue::Code(c) => res.push_str(&c.literal),
            _ => res.push_str(&collect_text(child)),
        }
    }
    res
}

fn parse_inline(text: &str) -> Vec<Noeud> {
    let mut result = Vec::new();
    let mut remaining = text;

    loop {
        if let Some(start) = remaining.find("[[") {
            if let Some(rel_end) = remaining[start + 2..].find("]]") {
                let end = start + 2 + rel_end;
                let pattern = &remaining[start + 2..end];

                if start > 0 {
                    result.push(Noeud::Texte {
                        v: remaining[..start].to_string(),
                    });
                }

                if let Some((kind, id)) = pattern.split_once(':') {
                    let id = id.trim().to_string();
                    match kind.trim() {
                        "terme" => result.push(Noeud::Terme {
                            id: id.clone(),
                            affiche: id,
                        }),
                        "libelle" => result.push(Noeud::Label { cle: id }),
                        "ref" => result.push(Noeud::Ref {
                            cible: id.clone(),
                            affiche: id,
                        }),
                        "unite" => result.push(Noeud::Unite { id }),
                        _ => result.push(Noeud::Texte {
                            v: format!("[[{}]]", pattern),
                        }),
                    }
                } else {
                    result.push(Noeud::Texte {
                        v: format!("[[{}]]", pattern),
                    });
                }

                remaining = &remaining[end + 2..];
            } else {
                break;
            }
        } else {
            break;
        }
    }

    if !remaining.is_empty() {
        result.push(Noeud::Texte {
            v: remaining.to_string(),
        });
    }

    result
}

/// Remplace les [[libelle:X]] et [[terme:X]] par leur valeur textuelle
/// dans une chaîne brute (utile pour les titres qui ne sont pas du contenu riche).
fn resoudre_directives_dans_texte(
    texte: &str,
    libelles: &Libelles,
    glossaire: &BTreeMap<String, Terme>,
    lang: &str,
) -> String {
    let mut result = texte.to_string();

    loop {
        let start = match result.find("[[") {
            Some(s) => s,
            None => break,
        };
        let rel_end = match result[start..].find("]]") {
            Some(e) => e,
            None => break,
        };
        let end = start + rel_end;
        let pattern = &result[start + 2..end];

        let remplacement = if let Some((kind, id)) = pattern.split_once(':') {
            let id = id.trim();
            match kind.trim() {
                "libelle" => libelles
                    .stat
                    .get(id)
                    .map(|t| {
                        if lang == "en" {
                            t.en.clone().unwrap_or_else(|| t.fr.clone())
                        } else {
                            t.fr.clone()
                        }
                    })
                    .unwrap_or_else(|| id.to_string()),
                "terme" => glossaire
                    .get(id)
                    .map(|t| {
                        if lang == "en" {
                            t.en.clone()
                        } else {
                            t.fr.clone()
                        }
                    })
                    .unwrap_or_else(|| id.to_string()),
                _ => format!("[[{}]]", pattern),
            }
        } else {
            format!("[[{}]]", pattern)
        };

        result.replace_range(start..end + 2, &remplacement);
    }

    result
}

fn convertir_noeud<'a>(
    node: &'a comrak::nodes::AstNode<'a>,
    libelles: &Libelles,
    glossaire: &BTreeMap<String, Terme>,
    lang: &str,
) -> Vec<Noeud> {
    use comrak::nodes::NodeValue;

    let data = node.data.borrow();
    match &data.value {
        NodeValue::Paragraph => {
            // Détection de la directive {{capacites}}
            let texte_brut = collect_text(node).trim().to_string();
            if texte_brut == "{{capacites}}" {
                return vec![Noeud::Capacites];
            }
            let mut c: Vec<Noeud> = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child, libelles, glossaire, lang));
            }

            // Détection de la directive {{center}}
            if let Some(Noeud::Texte { v }) = c.first() {
                if v.starts_with("{{center}}") {
                    let txt = v.replace("{{center}}", "").trim().to_string();
                    if txt.is_empty() {
                        c.remove(0);
                    } else {
                        c[0] = Noeud::Texte {
                            v: format!("{} ", txt),
                        };
                    }
                    return vec![Noeud::Centre { c }];
                }
            }
            vec![Noeud::Para { c }]
        }
        NodeValue::Heading(h) => {
            let texte_brut = collect_text(node);
            let texte_resolu =
                resoudre_directives_dans_texte(&texte_brut, libelles, glossaire, lang);
            let (texte, id) = if let Some(idx) = texte_resolu.rfind(" {#") {
                let id_brut = &texte_resolu[idx + 3..];
                let id = id_brut.trim_end_matches('}').to_string();
                (texte_resolu[..idx].to_string(), id)
            } else {
                (texte_resolu, String::new())
            };
            vec![Noeud::Titre {
                id,
                niveau: h.level,
                texte,
            }]
        }
        NodeValue::Table(_) => {
            let mut entetes = Vec::new();
            let mut lignes = Vec::new();

            for (row_idx, row) in node.children().enumerate() {
                let mut cellules: Vec<Vec<Noeud>> = Vec::new();
                for cell in row.children() {
                    let mut contenu = Vec::new();
                    for child in cell.children() {
                        contenu.extend(convertir_noeud(child, libelles, glossaire, lang));
                    }
                    cellules.push(contenu);
                }
                if row_idx == 0 {
                    entetes = cellules;
                } else {
                    lignes.push(cellules);
                }
            }
            vec![Noeud::Tableau { entetes, lignes }]
        }
        NodeValue::Text(t) => parse_inline(t),
        NodeValue::Strong => {
            let mut c = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child, libelles, glossaire, lang));
            }
            vec![Noeud::Gras { c }]
        }
        NodeValue::Emph => {
            let mut c = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child, libelles, glossaire, lang));
            }
            vec![Noeud::Emph { c }]
        }
        NodeValue::BlockQuote => {
            let mut c = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child, libelles, glossaire, lang));
            }
            vec![Noeud::Encadre { c }]
        }
        NodeValue::List(list) => {
            let items: Vec<Vec<Noeud>> = node
                .children()
                .map(|item| {
                    let mut sub = Vec::new();
                    for child in item.children() {
                        sub.extend(convertir_noeud(child, libelles, glossaire, lang));
                    }
                    sub
                })
                .collect();
            vec![Noeud::Liste {
                ordonnee: list.list_type == comrak::nodes::ListType::Ordered,
                items,
            }]
        }
        NodeValue::Item(_) => Vec::new(),
        NodeValue::LineBreak | NodeValue::SoftBreak => vec![Noeud::Texte { v: " ".to_string() }],
        NodeValue::Image(img) => {
            let legende = collect_text(node);
            vec![Noeud::Figure {
                id: String::new(),
                src: img.url.clone(),
                legende,
            }]
        }
        _ => {
            let txt = collect_text(node);
            if txt.is_empty() {
                Vec::new()
            } else {
                parse_inline(&txt)
            }
        }
    }
}
