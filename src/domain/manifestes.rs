//! Lecture des manifestes d'une cellule Flux, sous-ensemble YAML de la
//! version 2 du contrat du dépôt cible (ADR-048, point 8).
//!
//! **Pourquoi pas une bibliothèque YAML.** Même raison qu'à
//! `infrastructure::yaml_plat` : un besoin court et connu, une dépendance et
//! une surface hors de proportion. Ce lecteur élargit le sous-ensemble de la
//! v1 pour les seuls manifestes : documents multiples et listes de scalaires.
//!
//! **Ce qu'il refuse plutôt que d'approximer** : tabulation d'indentation,
//! ancres, alias, étiquettes YAML, collections en ligne autres que `[]` et
//! `{}`. **Ce qu'il saute en entier** : les éléments de liste qui sont des
//! correspondances (`- name: x` et ses lignes suivantes) et les blocs
//! littéraux (`|`, `>`). Rien de sauté n'est rattaché à une clé voisine.

use std::collections::{BTreeMap, BTreeSet};

/// Un document lu : ses valeurs scalaires par chemin pointé, ses listes de
/// scalaires par chemin, et ses clés de premier niveau.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    valeurs: BTreeMap<String, String>,
    listes: BTreeMap<String, Vec<String>>,
    racines: BTreeSet<String>,
}

impl Document {
    /// La valeur scalaire au chemin pointé, par exemple `spec.sourceRef.kind`.
    pub fn valeur(&self, chemin: &str) -> Option<&str> {
        self.valeurs.get(chemin).map(String::as_str)
    }

    /// La liste de scalaires au chemin pointé.
    pub fn liste(&self, chemin: &str) -> Option<&[String]> {
        self.listes.get(chemin).map(Vec::as_slice)
    }

    /// Les clés de premier niveau, quelle que soit leur valeur.
    pub fn racines(&self) -> &BTreeSet<String> {
        &self.racines
    }

    /// Vrai si le document ne porte aucune clé.
    pub fn est_vide(&self) -> bool {
        self.racines.is_empty()
    }
}

/// Lit les documents d'un fichier. Rend une erreur lisible plutôt qu'un
/// résultat partiel : un manifeste mal lu ferait juger autre chose que ce que
/// Flux applique.
pub fn lire_documents(texte: &str) -> Result<Vec<Document>, String> {
    let mut lecteur = Lecteur::default();
    for (index, brute) in texte.lines().enumerate() {
        lecteur.ligne(index + 1, brute)?;
    }
    lecteur.clore_document();
    Ok(lecteur.documents)
}

/// L'état de la lecture.
#[derive(Default)]
struct Lecteur {
    documents: Vec<Document>,
    courant: Document,
    /// Clés ouvertes (sans valeur), avec leur indentation.
    pile: Vec<(usize, String)>,
    /// Indentation au-delà de laquelle les lignes sont sautées : contenu d'un
    /// élément de liste ou d'un bloc littéral.
    saut: Option<usize>,
}

impl Lecteur {
    fn clore_document(&mut self) {
        let document = std::mem::take(&mut self.courant);
        if !document.est_vide() {
            self.documents.push(document);
        }
        self.pile.clear();
        self.saut = None;
    }

    fn chemin(&self, cle: Option<&str>) -> String {
        self.pile
            .iter()
            .map(|(_, c)| c.as_str())
            .chain(cle)
            .collect::<Vec<_>>()
            .join(".")
    }

    fn ligne(&mut self, numero: usize, brute: &str) -> Result<(), String> {
        let ligne = retirer_commentaire(brute).trim_end();
        if ligne.trim().is_empty() {
            return Ok(());
        }
        let contenu = ligne.trim_start();
        let blancs = &ligne[..ligne.len() - contenu.len()];
        if blancs.contains('\t') {
            return Err(format!(
                "ligne {numero} : l'indentation par tabulation est interdite"
            ));
        }
        let indentation = blancs.len();

        if indentation == 0 && (contenu == "---" || contenu == "...") {
            self.clore_document();
            return Ok(());
        }
        if let Some(limite) = self.saut {
            if indentation > limite {
                return Ok(());
            }
            self.saut = None;
        }

        if let Some(element) = element_de_liste(contenu) {
            return self.element(numero, indentation, element);
        }

        let (cle, valeur) = separer(contenu).ok_or_else(|| {
            format!("ligne {numero} : « {contenu} » n'est ni une clé ni une valeur")
        })?;
        let cle = denuder(cle.trim());
        if cle.is_empty() || cle.starts_with("<<") || cle.starts_with('?') {
            return Err(format!("ligne {numero} : clé hors du sous-ensemble"));
        }
        while self.pile.last().is_some_and(|(i, _)| *i >= indentation) {
            self.pile.pop();
        }
        if self.pile.is_empty() {
            self.courant.racines.insert(cle.to_string());
        }
        let valeur = valeur.trim();
        if valeur.is_empty() {
            self.pile.push((indentation, cle.to_string()));
            return Ok(());
        }
        if valeur.starts_with('|') || valeur.starts_with('>') {
            self.saut = Some(indentation);
            return Ok(());
        }
        refuser_hors_sous_ensemble(numero, valeur)?;
        let chemin = self.chemin(Some(cle));
        match valeur {
            "[]" => {
                self.courant.listes.entry(chemin).or_default();
            }
            "{}" => {}
            _ => {
                self.courant
                    .valeurs
                    .insert(chemin, denuder(valeur).to_string());
            }
        }
        Ok(())
    }

    /// Un élément de liste : un scalaire est rangé sous la clé ouverte ; une
    /// correspondance est sautée en entier, lignes suivantes comprises.
    fn element(&mut self, numero: usize, indentation: usize, element: &str) -> Result<(), String> {
        while self.pile.last().is_some_and(|(i, _)| *i > indentation) {
            self.pile.pop();
        }
        self.saut = Some(indentation);
        if element.is_empty() || est_correspondance(element) {
            return Ok(());
        }
        refuser_hors_sous_ensemble(numero, element)?;
        if self.pile.is_empty() {
            return Err(format!("ligne {numero} : élément de liste sans clé"));
        }
        let chemin = self.chemin(None);
        self.courant
            .listes
            .entry(chemin)
            .or_default()
            .push(denuder(element).to_string());
        Ok(())
    }
}

/// Le contenu d'un élément de liste (`- x` ou `-` seul), ou `None`.
fn element_de_liste(contenu: &str) -> Option<&str> {
    let reste = contenu.strip_prefix('-')?;
    (reste.is_empty() || reste.starts_with(' ')).then(|| reste.trim())
}

/// Sépare `clé: valeur` au premier `:` suivi d'un blanc ou de la fin.
fn separer(contenu: &str) -> Option<(&str, &str)> {
    if let Some(cle) = contenu.strip_suffix(':') {
        if !cle.contains(": ") {
            return Some((cle, ""));
        }
    }
    contenu.split_once(": ")
}

/// Vrai si un élément de liste est une correspondance (`name: x`).
fn est_correspondance(element: &str) -> bool {
    !element.starts_with('"')
        && !element.starts_with('\'')
        && (element.contains(": ") || element.ends_with(':'))
}

/// Refuse ce qui ne se lit pas sans approximer : ancres, alias, étiquettes,
/// collections en ligne non vides.
fn refuser_hors_sous_ensemble(numero: usize, valeur: &str) -> Result<(), String> {
    let refus = match valeur.chars().next() {
        Some('&') => Some("ancre"),
        Some('*') => Some("alias"),
        Some('!') => Some("étiquette YAML"),
        Some('[') if valeur != "[]" => Some("collection en ligne"),
        Some('{') if valeur != "{}" => Some("collection en ligne"),
        _ => None,
    };
    match refus {
        Some(quoi) => Err(format!("ligne {numero} : {quoi} hors du sous-ensemble")),
        None => Ok(()),
    }
}

/// Retire un commentaire de fin de ligne, sans casser une valeur entre
/// guillemets. Un `#` collé à du texte ne commence pas un commentaire.
pub(crate) fn retirer_commentaire(ligne: &str) -> &str {
    let mut dans_guillemets = false;
    let mut quote = '"';
    for (index, caractere) in ligne.char_indices() {
        match caractere {
            '"' | '\'' if !dans_guillemets => {
                dans_guillemets = true;
                quote = caractere;
            }
            c if dans_guillemets && c == quote => dans_guillemets = false,
            '#' if !dans_guillemets
                && (index == 0 || ligne[..index].ends_with(char::is_whitespace)) =>
            {
                return &ligne[..index];
            }
            _ => {}
        }
    }
    ligne
}

/// Retire les guillemets encadrants d'une valeur scalaire.
pub(crate) fn denuder(valeur: &str) -> &str {
    let octets = valeur.as_bytes();
    if valeur.len() >= 2
        && ((octets[0] == b'"' && octets[valeur.len() - 1] == b'"')
            || (octets[0] == b'\'' && octets[valeur.len() - 1] == b'\''))
    {
        &valeur[1..valeur.len() - 1]
    } else {
        valeur
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn des_documents_multiples_ne_s_ecrasent_pas() {
        let documents =
            lire_documents("kind: A\nmetadata:\n  name: a\n---\nkind: B\nmetadata:\n  name: b\n")
                .expect("lu");
        assert_eq!(documents.len(), 2);
        assert_eq!(documents[0].valeur("metadata.name"), Some("a"));
        assert_eq!(documents[1].valeur("metadata.name"), Some("b"));
    }

    #[test]
    fn une_liste_de_scalaires_est_lue_et_une_liste_de_correspondances_sautee() {
        let document = &lire_documents(
            "resources:\n- a.yaml\n- 'b.yaml'\nspec:\n  dependsOn:\n  - name: x\n    path: /faux\n  path: ./vrai\n",
        )
        .expect("lu")[0];
        assert_eq!(
            document.liste("resources"),
            Some(&["a.yaml".to_string(), "b.yaml".to_string()][..])
        );
        assert_eq!(document.valeur("spec.path"), Some("./vrai"));
        assert_eq!(document.valeur("spec.dependsOn.path"), None);
        assert_eq!(
            document.liste("spec.dependsOn"),
            None,
            "un élément-correspondance n'est pas un scalaire"
        );
        assert_eq!(
            document.racines().iter().cloned().collect::<Vec<_>>(),
            vec!["resources".to_string(), "spec".to_string()]
        );
    }

    #[test]
    fn une_valeur_avec_deux_points_reste_une_valeur() {
        let document = &lire_documents("spec:\n  url: oci://registre:5000/depot # commentaire\n")
            .expect("lu")[0];
        assert_eq!(
            document.valeur("spec.url"),
            Some("oci://registre:5000/depot")
        );
    }
}
