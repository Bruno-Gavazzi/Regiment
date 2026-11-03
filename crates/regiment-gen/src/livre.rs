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

            let mut noeuds = Vec::new();
            for child in ast.children() {
                noeuds.extend(convertir_noeud(child));
            }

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

/// Découpe un texte en nœuds, en repérant les directives [[terme:...]], [[libelle:...]], etc.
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

fn convertir_noeud<'a>(node: &'a comrak::nodes::AstNode<'a>) -> Vec<Noeud> {
    use comrak::nodes::NodeValue;

    let data = node.data.borrow();
    match &data.value {
        NodeValue::Paragraph => {
            let mut c: Vec<Noeud> = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child));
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
            let (texte, id) = if let Some(idx) = texte_brut.rfind(" {#") {
                let id_brut = &texte_brut[idx + 3..];
                let id = id_brut.trim_end_matches('}').to_string();
                (texte_brut[..idx].to_string(), id)
            } else {
                (texte_brut, String::new())
            };
            vec![Noeud::Titre {
                id,
                niveau: h.level,
                texte,
            }]
        }
        NodeValue::Text(t) => parse_inline(t),
        NodeValue::Strong => {
            let mut c = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child));
            }
            vec![Noeud::Gras { c }]
        }
        NodeValue::Emph => {
            let mut c = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child));
            }
            vec![Noeud::Emph { c }]
        }
        NodeValue::Image(img) => {
            let legende = collect_text(node);
            vec![Noeud::Figure {
                id: String::new(),
                src: img.url.clone(),
                legende,
            }]
        }
        NodeValue::BlockQuote => {
            let mut c = Vec::new();
            for child in node.children() {
                c.extend(convertir_noeud(child));
            }
            vec![Noeud::Encadre { c }]
        }
        NodeValue::List(list) => {
            let items: Vec<Vec<Noeud>> = node
                .children()
                .map(|item| {
                    let mut sub = Vec::new();
                    for child in item.children() {
                        sub.extend(convertir_noeud(child));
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
