//! Composition de l'exécutant du déploiement consenti (ADR-047 § 4 et § 5).
//!
//! Lit la section `[executant]`, le secret du client Keycloak, et assemble
//! les quatre adaptateurs du cas d'usage. **Aucun port n'est ouvert** : la
//! sous-commande `sluis executer-demande` traite une demande et se termine
//! (ADR-010 : ce qui détient n'est pas exposé).
//!
//! Le secret vient de `SLUIS_EXECUTANT_SECRET_FICHIER` (le chemin d'un
//! fichier, monté en lecture seule) ou, à défaut, de `SLUIS_EXECUTANT_SECRET`.
//! Jamais d'un argument, qui se lit dans la table des processus ; jamais du
//! fichier de configuration, qui finit dans un dépôt.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use crate::application::executant::{Executant, Issue};
use crate::configuration::SectionExecutant;
use crate::domain::{
    AppError, Application, GenreSource, IdentifiantDemande, Redacted, Substrat, ValeurSure,
};
use crate::infrastructure::depot_cible::DepotCibleLocal;
use crate::infrastructure::kongruenz::{ClientKongruenz, JetonClientCredentials};
use crate::infrastructure::process::ExecuteurSysteme;
use crate::infrastructure::reconciliateur_flux::{ObjetsFlux, ReconciliateurFlux};

/// Variable qui donne le **chemin** du fichier du secret du client.
pub const VARIABLE_SECRET_FICHIER: &str = "SLUIS_EXECUTANT_SECRET_FICHIER";

/// Variable qui donne le secret du client, à défaut du fichier.
pub const VARIABLE_SECRET: &str = "SLUIS_EXECUTANT_SECRET";

/// Lit le secret du client : le fichier d'abord, la variable ensuite. Jamais
/// un argument de la ligne de commande.
///
/// Un fichier désigné mais illisible est une erreur : retomber sur la
/// variable cacherait quelle source sert.
pub fn lire_secret(
    lire_env: impl Fn(&str) -> Option<String>,
    lire_fichier: impl Fn(&str) -> Result<String, AppError>,
) -> Result<Redacted<String>, AppError> {
    let brut = match lire_env(VARIABLE_SECRET_FICHIER).filter(|c| !c.trim().is_empty()) {
        Some(chemin) => lire_fichier(chemin.trim()).map_err(|_| AppError::Configuration {
            detail: format!("{VARIABLE_SECRET_FICHIER} désigne un fichier illisible"),
        })?,
        None => lire_env(VARIABLE_SECRET).unwrap_or_default(),
    };
    let secret = brut.trim();
    if secret.is_empty() {
        return Err(AppError::Configuration {
            detail: format!(
                "secret du client de l'exécutant absent : posez {VARIABLE_SECRET_FICHIER} \
                 (chemin d'un fichier) ou {VARIABLE_SECRET}"
            ),
        });
    }
    Ok(Redacted::new(secret.to_string()))
}

fn requis(valeur: &str, cle: &str) -> Result<(), AppError> {
    if valeur.trim().is_empty() {
        return Err(AppError::Configuration {
            detail: format!("[executant] : `{cle}` est vide"),
        });
    }
    Ok(())
}

/// Les applications servies, typées : la liste fermée du contrat, et des
/// noms d'objets Flux admissibles comme arguments.
fn applications(
    section: &SectionExecutant,
) -> Result<BTreeMap<Application, (PathBuf, ObjetsFlux)>, AppError> {
    section
        .applications
        .iter()
        .map(|(nom, application)| {
            let application_typee =
                Application::depuis_nom(nom).map_err(|_| AppError::Configuration {
                    detail: format!(
                        "[executant.applications.{nom}] : application hors de la liste fermée"
                    ),
                })?;
            requis(&application.depot, "depot")?;
            Ok((
                application_typee,
                (
                    PathBuf::from(&application.depot),
                    ObjetsFlux {
                        genre: GenreSource::depuis_nom(&application.genre_source).map_err(
                            |_| AppError::Configuration {
                                detail: format!(
                                    "[executant.applications.{nom}] : `genre_source` vaut \
                                     `git` ou `oci`"
                                ),
                            },
                        )?,
                        source: ValeurSure::new(application.source.clone())?,
                        kustomization: ValeurSure::new(application.kustomization.clone())?,
                    },
                ),
            ))
        })
        .collect()
}

/// Vérifie la section et rend le substrat qu'elle déclare, typé.
pub fn valider(section: &SectionExecutant) -> Result<Substrat, AppError> {
    let substrat =
        Substrat::depuis_nom(&section.substrat).map_err(|_| AppError::Configuration {
            detail: "[executant] : `substrat` hors de la liste fermée du contrat".to_string(),
        })?;
    for (valeur, cle) in [
        (&section.kongruenz, "kongruenz"),
        (&section.jeton_url, "jeton_url"),
        (&section.client_id, "client_id"),
        (&section.portee, "portee"),
        (&section.kubeconfig, "kubeconfig"),
    ] {
        requis(valeur, cle)?;
    }
    ValeurSure::new(section.espace_flux.clone())?;
    applications(section)?;
    Ok(substrat)
}

/// Traite une demande avec les adaptateurs réels.
///
/// `fournisseurs` est la liste blanche OpenTofu du Sluis, celle de
/// `sluis_verifier_depot`.
pub fn traiter_demande(
    section: &SectionExecutant,
    secret: Redacted<String>,
    fournisseurs: Vec<String>,
    demande: &IdentifiantDemande,
) -> Result<Issue, AppError> {
    let substrat = valider(section)?;
    let applications = applications(section)?;
    let client = ClientKongruenz::new(
        section.kongruenz.clone(),
        JetonClientCredentials::new(
            section.jeton_url.clone(),
            section.client_id.clone(),
            section.portee.clone(),
            secret,
        ),
    );
    let depot = DepotCibleLocal::new(
        applications
            .iter()
            .map(|(a, (chemin, _))| (*a, chemin.clone()))
            .collect(),
        fournisseurs,
    );
    let reconciliateur = ReconciliateurFlux::new(
        ExecuteurSysteme,
        section.kubeconfig.clone(),
        ValeurSure::new(section.espace_flux.clone())?,
        applications
            .into_iter()
            .map(|(a, (_, objets))| (a, objets))
            .collect(),
        Duration::from_secs(section.delai_reconciliation_secondes),
    );
    Executant {
        lecture: &client,
        rendu: &client,
        depot: &depot,
        reconciliateur: &reconciliateur,
        substrat,
    }
    .traiter(demande)
}
