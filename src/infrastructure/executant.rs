//! Composition de l'exécutant du déploiement consenti (ADR-047 § 4 et § 5).
//!
//! Squelette du rouge, story L.4.

use crate::configuration::SectionExecutant;
use crate::domain::{AppError, Redacted};

/// Variable qui donne le **chemin** du fichier du secret du client.
pub const VARIABLE_SECRET_FICHIER: &str = "SLUIS_EXECUTANT_SECRET_FICHIER";

/// Variable qui donne le secret du client, à défaut du fichier.
pub const VARIABLE_SECRET: &str = "SLUIS_EXECUTANT_SECRET";

/// Lit le secret du client : le fichier d'abord, la variable ensuite. Jamais
/// un argument de la ligne de commande.
pub fn lire_secret(
    lire_env: impl Fn(&str) -> Option<String>,
    lire_fichier: impl Fn(&str) -> Result<String, AppError>,
) -> Result<Redacted<String>, AppError> {
    let _ = (lire_env, lire_fichier);
    todo!("story L.4, vert")
}

/// Vérifie la section et rend le substrat qu'elle déclare, typé.
pub fn valider(section: &SectionExecutant) -> Result<crate::domain::Substrat, AppError> {
    let _ = section;
    todo!("story L.4, vert")
}
