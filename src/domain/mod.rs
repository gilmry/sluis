//! Domaine — entités et invariants métier.
//!
//! **Règle de pureté, vérifiée mécaniquement en CI** : aucun module de ce
//! dossier n'importe `reqwest`, `sqlx`, `actix_web` ni `tokio`. Une violation
//! fait échouer le job `purete-domaine`, elle n'est pas laissée à la vigilance.

pub mod audit;
pub mod autorisation;
pub mod bac_a_sable;
pub mod barriere;
pub mod capacite;
pub mod charge_declaree;
pub mod contrat_depot;
pub mod contrat_depot_v2;
pub mod convergence;
pub mod deploiement_consenti;
pub mod diagnostic;
pub mod error;
pub mod etiquette_signee;
pub mod inventaire;
pub mod jeton_acces;
pub mod manifestes;
pub mod module_tofu;
pub mod oauth;
pub mod ovh;
pub mod preuve;
pub mod redacted;
pub mod section_empreinte;
pub mod source_flux;
pub mod temps;
pub mod valeur_sure;
pub mod verdict_depot;

pub use audit::{AuditEntry, Lecture, Tier};
pub use autorisation::{Action, Empreinte, JetonChangement, JetonConsomme, PlanChangement};
pub use bac_a_sable::{
    plan_renouvellement, BailBacASable, CibleEphemere, DemandeBail, DerogationValide,
    FenetreDerogation, FenetreScellee, PlafondDepense,
};
pub use barriere::{
    verifier_noms_uniques, ControleBarriere, ExceptionBarriereVide, VerdictControle,
};
pub use capacite::{
    verifier_coherence_latences, MesureCapacite, Palier, Prior, Provenance, RapportRecalage,
    Recalage,
};
pub use charge_declaree::{CibleCapacite, DeclarationCharge, Verdict, TAUX_ECHEC_TOLERE};
pub use contrat_depot::{ContratDepot, VERSION_CONTRAT_DEPOT};
pub use contrat_depot_v2::{
    discriminer, juger_depot_v2, ContratDepotV2, LecteurArbre, VersionJugee,
    VERSION_CONTRAT_DEPOT_V2,
};
pub use convergence::{etablir as etablir_convergence, PreuveConvergence};
pub use deploiement_consenti::{
    juger_autorisation, juger_depot, juger_etat, juger_reconciliation, Abstention, Application,
    AutorisationLue, CibleDeploiement, CompteRendu, EnvironnementDeploiement, EtatChaine,
    EtatDemande, EtatDepot, HachageEntree, IdentifiantDemande, IssueReconciliation, MotifEchec,
    Revision, Substrat, VerificationChaine, VueDeploiement, VERSION_CONTRAT_KONGRUENZ,
};
pub use diagnostic::{EtatBinaire, Identifiant, Moteur, RapportDiagnostic};
pub use error::AppError;
pub use etiquette_signee::{
    commande_signature, nom_etiquette_approbation, MessageEtiquette, FORMAT_MESSAGE_ETIQUETTE,
    PREFIXE_ETIQUETTE_APPROBATION,
};
pub use inventaire::{
    Cellule, Environnement, MatriceInfrastructure, ModuleTerraform, ProfilCluster, Topologie,
};
pub use jeton_acces::{hmac_sha256, Revendications};
pub use module_tofu::{verifier_module, Construction, FichierModule, ModuleSoumis, Violation};
pub use oauth::{
    base64url_sans_remplissage, empreinte_sha256, verifier_pkce, ClientOAuth, CodeAutorisation,
    DemandeCode, JetonRafraichissement, Portee,
};
pub use ovh::{
    CoutCourant, EnregistrementDns, InstanceOvh, ListeAutorisation, ProjetBacASable, ProjetOvh,
    ProjetProduction,
};
pub use preuve::{verifier_identifiant_cyfun, ElementPreuve, RapportPreuve, SCHEMA_RAPPORT_PREUVE};
pub use redacted::Redacted;
pub use source_flux::{
    artefact_applique, empreinte_de_revision_oci, est_le_commit, EmpreinteOci, GenreSource,
};
pub use temps::{Duree, Horodatage};
pub use valeur_sure::{MutationTerraform, PlanTerraform, StatutArgocd, StatutHelm, ValeurSure};
pub use verdict_depot::{Ecart, VerdictDepot};
