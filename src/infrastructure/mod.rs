//! Infrastructure — adaptateurs.
//!
//! Tout ce qui touche au monde extérieur vit ici : système de fichiers, réseau,
//! processus. Le domaine n'en connaît rien, et un test de CI le prouve.

pub mod arbre_depot;
pub mod audit;
pub mod bac_a_sable;
pub mod barriere_systeme;
pub mod charge;
pub mod composition;
pub mod depot_cible;
pub mod depot_git;
pub mod derogation_depot;
pub mod diagnostic;
pub mod etiquette_signee;
pub mod executant;
pub mod fs_charge;
pub mod fs_inventaire;
pub mod fs_module_tofu;
pub mod gates_github;
pub mod github;
pub mod kongruenz;
pub mod lectures;
pub mod mcp;
pub mod oauth_depot;
pub mod ovh;
pub mod process;
pub mod reconciliateur_flux;
pub mod renouvellements_depot;
pub mod serveur_http;
pub mod verification_depot;
pub mod yaml_plat;
