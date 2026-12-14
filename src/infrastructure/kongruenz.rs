//! Client HTTP de Kongruenz, côté exécutant (ADR-047 § 4 à § 6).
//!
//! Squelette du rouge, story L.4.

use crate::application::ports::{
    AccuseCompteRendu, LectureDeploiements, RenduCompte,
};
use crate::domain::{
    AppError, CompteRendu, IdentifiantDemande, Redacted, VerificationChaine, VueDeploiement,
};

/// Les codes de refus du contrat, dans son ordre.
pub const CODES_REFUS: &[&str] = &[];

/// Les types de flux du contrat.
pub const TYPES_FLUX: &[&str] = &[];

/// Les raisons de rupture d'une chaîne, dans l'ordre du contrat.
pub const RAISONS_RUPTURE: &[&str] = &[];

/// Une vérification lue, avec son type de flux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationLue {
    /// Type du flux vérifié, l'un de [`TYPES_FLUX`].
    pub flux_type: &'static str,
    /// La vérification.
    pub verification: VerificationChaine,
}

/// Un accusé lu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccuseLu {
    /// Identifiant du message accusé.
    pub message_id: String,
    /// Type du flux.
    pub flux_type: &'static str,
    /// Identifiant du flux.
    pub flux_id: String,
    /// Version du fait.
    pub version: u64,
    /// Vrai si le message avait déjà été traité.
    pub doublon: bool,
}

/// Lit une vue de demande (`Deploiement`).
pub fn lire_vue(corps: &str) -> Result<VueDeploiement, AppError> {
    let _ = corps;
    todo!("story L.4, vert")
}

/// Lit une vérification de chaîne (`Verification`).
pub fn lire_verification(corps: &str) -> Result<VerificationLue, AppError> {
    let _ = corps;
    todo!("story L.4, vert")
}

/// Lit un accusé (`Accuse`).
pub fn lire_accuse(corps: &str) -> Result<AccuseLu, AppError> {
    let _ = corps;
    todo!("story L.4, vert")
}

/// Lit un refus (`Refus`) et rend son code, l'un de [`CODES_REFUS`].
pub fn lire_refus(corps: &str) -> Result<&'static str, AppError> {
    let _ = corps;
    todo!("story L.4, vert")
}

/// La commande d'un compte rendu, telle qu'elle part sur le fil.
pub fn commande(compte_rendu: &CompteRendu) -> serde_json::Value {
    let _ = compte_rendu;
    todo!("story L.4, vert")
}

/// Jeton machine de l'exécutant, obtenu par client credentials.
#[derive(Debug)]
pub struct JetonClientCredentials {
    _url: String,
    _client_id: String,
    _portee: String,
    _secret: Redacted<String>,
}

impl JetonClientCredentials {
    /// Construit la source du jeton.
    pub fn new(url: String, client_id: String, portee: String, secret: Redacted<String>) -> Self {
        Self {
            _url: url,
            _client_id: client_id,
            _portee: portee,
            _secret: secret,
        }
    }
}

/// Le client de Kongruenz.
#[derive(Debug)]
pub struct ClientKongruenz {
    _base: String,
    _jeton: JetonClientCredentials,
}

impl ClientKongruenz {
    /// Construit le client.
    pub fn new(base: String, jeton: JetonClientCredentials) -> Self {
        Self {
            _base: base,
            _jeton: jeton,
        }
    }
}

impl LectureDeploiements for ClientKongruenz {
    fn lire(&self, demande: &IdentifiantDemande) -> Result<VueDeploiement, AppError> {
        let _ = demande;
        todo!("story L.4, vert")
    }

    fn verifier_chaine(
        &self,
        demande: &IdentifiantDemande,
    ) -> Result<VerificationChaine, AppError> {
        let _ = demande;
        todo!("story L.4, vert")
    }
}

impl RenduCompte for ClientKongruenz {
    fn rendre(&self, compte_rendu: &CompteRendu) -> Result<AccuseCompteRendu, AppError> {
        let _ = compte_rendu;
        todo!("story L.4, vert")
    }
}
