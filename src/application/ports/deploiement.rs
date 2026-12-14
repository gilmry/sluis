//! Ports de l'exécutant du déploiement consenti (ADR-047 § 4).
//!
//! Quatre frontières étroites, une par préoccupation : lire Kongruenz, lui
//! rendre compte, juger le dépôt cible, faire réconcilier Flux. Aucune ne
//! décide : le domaine (`deploiement_consenti`) juge à partir de ce qu'elles
//! rendent.

use crate::domain::{
    AppError, CibleDeploiement, CompteRendu, EtatDepot, IdentifiantDemande, IssueReconciliation,
    VerificationChaine, VueDeploiement,
};

/// Lecture des demandes chez Kongruenz, avec le jeton de l'exécutant.
pub trait LectureDeploiements: Send + Sync {
    /// `GET /v1/deploiements/{demande_id}`.
    fn lire(&self, demande: &IdentifiantDemande) -> Result<VueDeploiement, AppError>;

    /// `GET /v1/audit/deploiement.demande/{demande_id}/verification`.
    fn verifier_chaine(&self, demande: &IdentifiantDemande)
        -> Result<VerificationChaine, AppError>;
}

/// L'accusé de Kongruenz pour un compte rendu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccuseCompteRendu {
    /// Vrai si le message avait déjà été traité : le même compte rendu,
    /// rendu deux fois, n'écrit qu'un fait.
    pub doublon: bool,
}

/// Le compte rendu à Kongruenz (`POST /v1/commandes`).
pub trait RenduCompte: Send + Sync {
    /// Dépose le compte rendu. Un refus de Kongruenz est une erreur : il n'y
    /// a pas de nouvelle tentative silencieuse.
    fn rendre(&self, compte_rendu: &CompteRendu) -> Result<AccuseCompteRendu, AppError>;
}

/// Juge le dépôt cible de l'application, à la révision autorisée, avec les
/// règles que Sluis applique lui-même (ADR-034).
pub trait VerificateurDepotCible: Send + Sync {
    /// Rend l'état du dépôt. Une erreur dit que la conformité n'a pas pu être
    /// établie, ce que l'exécutant traite comme une non-conformité.
    fn verifier(&self, cible: &CibleDeploiement) -> Result<EtatDepot, AppError>;
}

/// Fait réconcilier par Flux **la seule révision nommée** de la cible.
pub trait Reconciliateur: Send + Sync {
    /// Réconcilie, puis constate ce qui est appliqué. Une erreur (moteur
    /// absent, grappe injoignable) est un échec de réconciliation, jamais une
    /// nouvelle tentative silencieuse.
    fn reconcilier(&self, cible: &CibleDeploiement) -> Result<IssueReconciliation, AppError>;
}
