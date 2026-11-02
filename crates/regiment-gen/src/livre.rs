use regiment_model::{Catalogue, Libelles, Noeud, Terme};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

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

pub fn charger_livre(
    racine: &Path,
    _libelles: &Libelles,
    _catalogue: &Catalogue,
    _glossaire: &BTreeMap<String, Terme>,
) -> Result<Livre, Box<dyn std::error::Error>> {
    if !racine.exists() {
        return Ok(Livre::default());
    }

    let manifeste_path = racine.join("livre.toml");
    let ordre: Vec<String> = if manifeste_path.exists() {
        let contenu = std::fs::read_to_string(manifeste_path)?;
        let manifeste: toml::Value = toml::from_str(&contenu)?;
        manifeste["ordre"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    } else {
        vec![]
    };

    let mut chapitres = BTreeMap::new();
    let mut options = comrak::Options::default();
    options.extension.footnotes = true;

    for lang in &["fr", "en"] {
        for id in &ordre {
            let chemin = racine.join(lang).join(format!("{id}.md"));
            if !chemin.exists() {
                continue;
            }

            let contenu = std::fs::read_to_string(&chemin)?;
            let arena = comrak::Arena::new();
            let ast = comrak::parse_document(&arena, &contenu, &options);

            let noeuds = ast
                .children()
                .filter_map(|node| convertir_noeud(node))
                .collect();

            chapitres.insert(
                format!("{lang}/{id}"),
                Chapitre {
                    id: id.clone(),
                    noeuds,
                },
            );
        }
    }

    Ok(Livre { ordre, chapitres })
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

fn convertir_noeud<'a>(node: &'a comrak::nodes::AstNode<'a>) -> Option<Noeud> {
    use comrak::nodes::NodeValue;

    let data = node.data.borrow();
    match &data.value {
        NodeValue::Paragraph => {
            // Détection de la directive {{center}}
            let mut c: Vec<Noeud> = node.children().filter_map(convertir_noeud).collect();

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
                    return Some(Noeud::Centre { c });
                }
            }
            Some(Noeud::Para { c })
        }
        NodeValue::Heading(h) => {
            let texte_brut = collect_text(node);
            // Extraction de l'ID {#intro}
            let (texte, id) = if let Some(idx) = texte_brut.rfind(" {#") {
                let id_brut = &texte_brut[idx + 3..];
                let id = id_brut.trim_end_matches('}').to_string();
                (texte_brut[..idx].to_string(), id)
            } else {
                (texte_brut, String::new())
            };
            Some(Noeud::Titre {
                id,
                niveau: h.level,
                texte,
            })
        }
        NodeValue::Text(t) => Some(Noeud::Texte { v: t.to_string() }),
        NodeValue::Strong => {
            let c = node.children().filter_map(convertir_noeud).collect();
            Some(Noeud::Gras { c })
        }
        NodeValue::Emph => {
            let c = node.children().filter_map(convertir_noeud).collect();
            Some(Noeud::Emph { c })
        }
        NodeValue::BlockQuote => {
            let c = node.children().filter_map(convertir_noeud).collect();
            Some(Noeud::Encadre { c })
        }
        NodeValue::List(list) => {
            let items = node
                .children()
                .map(|item| item.children().filter_map(convertir_noeud).collect())
                .collect();
            Some(Noeud::Liste {
                ordonnee: list.list_type == comrak::nodes::ListType::Ordered,
                items,
            })
        }
        NodeValue::Item(_) => {
            // Géré par la liste
            None
        }
        NodeValue::LineBreak | NodeValue::SoftBreak => Some(Noeud::Texte { v: " ".to_string() }),
        _ => {
            // Pour tout le reste (non géré pour le pilote), on prend le texte brut
            let txt = collect_text(node);
            if txt.is_empty() {
                None
            } else {
                Some(Noeud::Texte { v: txt })
            }
        }
    }
}
