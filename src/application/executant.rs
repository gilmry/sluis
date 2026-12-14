//! L'exécutant abonné du déploiement consenti (ADR-047 § 4 ; ADR-019 de
//! Kongruenz § 3), story L.4.
//!
//! Pour une demande dont il reçoit l'identifiant, et rien d'autre :
//!
//! 1. il lit la vue de la demande chez Kongruenz ;
//! 2. il s'abstient si elle n'est pas `autorisee` (non autorisée, ou déjà
//!    close : jamais rejouée) ;
//! 3. il fait rejouer la chaîne et confronte le hachage de l'autorisation au
//!    rejeu ;
//! 4. il prend la **cible signée** de l'autorisation, jamais une autre, et
//!    vérifie que le substrat est le sien ;
//! 5. il juge le dépôt cible (ADR-034) ;
//! 6. il fait réconcilier par Flux la seule révision nommée ;
//! 7. il rend compte : `ConstaterApplication` ou `ConstaterEchec`.
//!
//! Un refus avant d'agir (étapes 3 à 5) rend un `ConstaterEchec` et
//! **n'appelle jamais le réconciliateur**. Ce cas d'usage orchestre ; chaque
//! décision est prise par le domaine.

use crate::application::ports::{
    LectureDeploiements, Reconciliateur, RenduCompte, VerificateurDepotCible,
};
use crate::domain::{Abstention, AppError, CompteRendu, IdentifiantDemande, Substrat};

/// Ce que l'exécutant a fait d'une demande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issue {
    /// Rien : ni action, ni compte rendu.
    Abstention(Abstention),
    /// Un compte rendu accepté par Kongruenz.
    Rendu {
        /// Ce qui a été rendu.
        compte_rendu: CompteRendu,
        /// Vrai si Kongruenz l'avait déjà reçu.
        doublon: bool,
    },
}

/// L'exécutant, composé de ses quatre ports et de son substrat.
pub struct Executant<'a> {
    /// Lecture de Kongruenz.
    pub lecture: &'a dyn LectureDeploiements,
    /// Compte rendu à Kongruenz.
    pub rendu: &'a dyn RenduCompte,
    /// Juge du dépôt cible.
    pub depot: &'a dyn VerificateurDepotCible,
    /// Flux.
    pub reconciliateur: &'a dyn Reconciliateur,
    /// Le substrat que cet exécutant sert, et lui seul.
    pub substrat: Substrat,
}

impl Executant<'_> {
    /// Traite une demande.
    ///
    /// Une erreur (Kongruenz injoignable, réponse hors contrat, compte rendu
    /// refusé) ne produit aucune nouvelle tentative : elle remonte.
    pub fn traiter(&self, demande: &IdentifiantDemande) -> Result<Issue, AppError> {
        let _ = demande;
        todo!("story L.4, vert")
    }
}
