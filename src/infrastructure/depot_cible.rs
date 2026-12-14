//! Le dépôt cible d'une application, jugé à la révision autorisée (ADR-034 ;
//! ADR-047 § 4).
//!
//! **Le juge est celui de `sluis_verifier_depot`** (`verification_depot`) :
//! celui qui exécute détient la règle qu'il applique (ADR-034), et un verdict
//! qui la réimplémenterait pourrait admettre ce que Sluis refuse ailleurs. Il
//! aiguille entre le contrat v1 et le contrat v2 (ADR-048) sur la structure
//! du dépôt.
//!
//! **La révision est lue, jamais produite.** L'exécutant ne lance pas `git`
//! (un dépôt peut configurer les programmes que `git` exécute) : il lit le
//! commit de `HEAD` comme un fichier (`depot_git`) et refuse une copie qui
//! n'est pas exactement à la révision autorisée. Amener la copie à cette
//! révision est hors de cette story (registre `docs/bmad/attente-l4.md`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::application::ports::VerificateurDepotCible;
use crate::domain::{AppError, Application, CibleDeploiement, EtatDepot};
use crate::infrastructure::depot_git::commit_courant;
use crate::infrastructure::verification_depot::verifier_depot;

/// Les copies locales des dépôts cibles, par application.
pub struct DepotCibleLocal {
    depots: BTreeMap<Application, PathBuf>,
    fournisseurs: Vec<String>,
}

impl DepotCibleLocal {
    /// Construit le juge. `fournisseurs` est la liste blanche OpenTofu du
    /// Sluis (`[tofu] fournisseurs_autorises`), la même que celle de
    /// `sluis_verifier_depot`.
    pub fn new(depots: BTreeMap<Application, PathBuf>, fournisseurs: Vec<String>) -> Self {
        Self {
            depots,
            fournisseurs,
        }
    }
}

impl VerificateurDepotCible for DepotCibleLocal {
    fn verifier(&self, cible: &CibleDeploiement) -> Result<EtatDepot, AppError> {
        let depot = self
            .depots
            .get(&cible.application)
            .ok_or_else(|| AppError::Configuration {
                detail: format!(
                    "[executant.applications.{}] : aucun dépôt cible déclaré",
                    cible.application
                ),
            })?;
        if commit_courant(depot).as_deref() != Some(cible.revision.texte()) {
            return Ok(EtatDepot::RevisionAbsente);
        }
        let verdict = verifier_depot(&depot.to_string_lossy(), &self.fournisseurs)?;
        Ok(if verdict.conforme {
            EtatDepot::Conforme
        } else {
            EtatDepot::NonConforme
        })
    }
}
