//! Lecture d'un sous-ensemble de YAML, aplati en chemins de clés.
//!
//! **Pourquoi pas une bibliothèque YAML complète.** Sluis ne lit du YAML que
//! pour un contrat connu et court : les cinq clés d'un profil de cluster. Une
//! bibliothèque généraliste apporterait ici un arbre de dépendances et une
//! surface d'attaque hors de proportion avec le besoin, ce que la sobriété de
//! la méthode déconseille.
//!
//! **Ce que ce module ne sait pas faire, et l'assume** : ancres et références,
//! documents multiples, blocs littéraux `|` et `>`, listes complexes. Un profil
//! qui en userait serait mal lu — c'est pourquoi les valeurs manquantes sont
//! rendues absentes plutôt que devinées, et pourquoi les listes sont ignorées
//! au lieu d'être approximées.

use std::collections::BTreeMap;

// Les deux aides de lecture sont celles du lecteur de manifestes du domaine
// (`domain::manifestes`) : un seul endroit dit ce qu'est un commentaire et une
// valeur entre guillemets.
use crate::domain::manifestes::{denuder, retirer_commentaire};

/// Aplatit un YAML en chemins pointés, par exemple `global.tls.enabled`.
///
/// Rend une erreur lisible plutôt qu'un résultat partiel silencieux : un profil
/// mal formé doit se voir, sinon Sluis affirmerait un contrat de cluster faux.
pub fn aplatir(contenu: &str) -> Result<BTreeMap<String, String>, String> {
    let mut plat = BTreeMap::new();
    // Pile des (indentation, clé) ouverts.
    let mut pile: Vec<(usize, String)> = Vec::new();

    for (numero, ligne_brute) in contenu.lines().enumerate() {
        let sans_commentaire = retirer_commentaire(ligne_brute);
        if sans_commentaire.trim().is_empty() {
            continue;
        }
        if sans_commentaire.starts_with('\t')
            || sans_commentaire
                .chars()
                .take_while(|c| c.is_whitespace())
                .any(|c| c == '\t')
        {
            return Err(format!(
                "ligne {} : l'indentation par tabulation est interdite en YAML",
                numero + 1
            ));
        }
        let indentation = sans_commentaire.len() - sans_commentaire.trim_start().len();
        let contenu_ligne = sans_commentaire.trim();

        // Les éléments de liste sont hors du sous-ensemble traité.
        if contenu_ligne.starts_with('-') {
            continue;
        }
        // Les séparateurs de document aussi.
        if contenu_ligne == "---" || contenu_ligne == "..." {
            continue;
        }

        let Some((cle, valeur)) = contenu_ligne.split_once(':') else {
            return Err(format!(
                "ligne {} : « {contenu_ligne} » n'est ni une clé ni une valeur",
                numero + 1
            ));
        };
        let cle = cle.trim();
        if cle.is_empty() {
            return Err(format!("ligne {} : clé vide", numero + 1));
        }

        while pile.last().is_some_and(|(i, _)| *i >= indentation) {
            pile.pop();
        }

        let valeur = valeur.trim();
        if valeur.is_empty() {
            pile.push((indentation, cle.to_string()));
        } else {
            let mut chemin: Vec<&str> = pile.iter().map(|(_, c)| c.as_str()).collect();
            chemin.push(cle);
            plat.insert(chemin.join("."), denuder(valeur).to_string());
        }
    }
    Ok(plat)
}
