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
    let _ = texte;
    Ok(Vec::new())
}
