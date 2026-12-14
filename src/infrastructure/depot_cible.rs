//! Le dépôt cible d'une application, jugé à la révision autorisée (ADR-034,
//! ADR-047 § 4).
//!
//! Squelette du rouge, story L.4.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::application::ports::VerificateurDepotCible;
use crate::domain::{AppError, Application, CibleDeploiement, EtatDepot};

/// Les copies locales des dépôts cibles, par application.
pub struct DepotCibleLocal {
    _depots: BTreeMap<Application, PathBuf>,
    _fournisseurs: Vec<String>,
}

impl DepotCibleLocal {
    /// Construit le juge.
    pub fn new(depots: BTreeMap<Application, PathBuf>, fournisseurs: Vec<String>) -> Self {
        Self {
            _depots: depots,
            _fournisseurs: fournisseurs,
        }
    }
}

impl VerificateurDepotCible for DepotCibleLocal {
    fn verifier(&self, cible: &CibleDeploiement) -> Result<EtatDepot, AppError> {
        let _ = cible;
        todo!("story L.4, vert")
    }
}
