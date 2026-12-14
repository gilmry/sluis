//! Story L.4b — le schéma versionné du contrat du dépôt cible, version 2
//! (ADR-048).
//!
//! Comme la v1 (`tests/contrat_depot.rs`) : le fichier publié est celui que
//! produit le code, et ce qu'il annonce est ce que le juge applique. La v1
//! n'a pas bougé : c'est `tests/contrat_depot.rs` qui le prouve, octet pour
//! octet ; ici on vérifie seulement que la v2 ne la remplace pas.

use std::collections::BTreeSet;

use sluis::domain::contrat_depot_v2::{regles, GENRES_ADMIS, SOURCES_APPLIQUEES};
use sluis::domain::{
    ContratDepotV2, Substrat, VERSION_CONTRAT_DEPOT, VERSION_CONTRAT_DEPOT_V2,
    VERSION_CONTRAT_KONGRUENZ,
};

const SCHEMA_V2: &str = include_str!("../contrat/depot-cible.v2.json");
const SCHEMA_V1: &str = include_str!("../contrat/depot-cible.v1.json");

fn publie() -> serde_json::Value {
    serde_json::from_str(SCHEMA_V2).expect("JSON valide")
}

// ── @happy ───────────────────────────────────────────────────

#[test]
fn happy_le_schema_v2_publie_est_celui_du_code() {
    let genere = serde_json::to_string_pretty(&ContratDepotV2::courant()).expect("sérialisation");
    assert_eq!(
        SCHEMA_V2.trim_end(),
        genere,
        "contrat/depot-cible.v2.json a dérivé du code : le régénérer avec `make contrat`"
    );
}

#[test]
fn happy_le_fichier_v2_porte_la_version_2() {
    assert_eq!(publie()["version"], VERSION_CONTRAT_DEPOT_V2);
    assert_eq!(VERSION_CONTRAT_DEPOT_V2, 2);
}

// ── @negative ────────────────────────────────────────────────

#[test]
fn negative_la_v2_ne_remplace_pas_la_v1() {
    let v1: serde_json::Value = serde_json::from_str(SCHEMA_V1).expect("JSON valide");
    assert_eq!(v1["version"], VERSION_CONTRAT_DEPOT);
    assert_eq!(VERSION_CONTRAT_DEPOT, 1, "la v1 garde son numéro");
    assert_ne!(SCHEMA_V1.trim_end(), SCHEMA_V2.trim_end());
}

// ── @edge ────────────────────────────────────────────────────

#[test]
fn edge_les_substrats_sont_exactement_ceux_du_contrat_de_kongruenz() {
    let publies: Vec<String> = publie()["substrats"]
        .as_array()
        .expect("liste")
        .iter()
        .map(|s| s.as_str().expect("texte").to_string())
        .collect();
    let lus: Vec<String> = Substrat::TOUS.iter().map(|s| s.nom().to_string()).collect();
    assert_eq!(publies, lus);
}

#[test]
fn edge_les_regles_publiees_sont_celles_du_juge() {
    let publiees: BTreeSet<String> = publie()["regles"]
        .as_array()
        .expect("liste")
        .iter()
        .map(|s| s.as_str().expect("texte").to_string())
        .collect();
    let juge: BTreeSet<String> = regles::TOUTES.iter().map(|r| r.to_string()).collect();
    assert_eq!(publiees, juge);
}

// ── @security ────────────────────────────────────────────────

#[test]
fn security_l_approbation_est_le_fait_d_audit_de_kongruenz() {
    let approbation = &publie()["approbation"];
    assert_eq!(approbation["fait"], "deploiement.demande.Autorisee");
    assert_eq!(
        approbation["contrat"],
        format!("kongruenz {VERSION_CONTRAT_KONGRUENZ}")
    );
    assert_eq!(approbation["remplace"], ".github/workflows/tier1-apply.yml");
    assert_eq!(
        approbation["groupes_refuses"],
        serde_json::json!(["image.toolkit.fluxcd.io"])
    );
}

#[test]
fn security_les_genres_admis_sont_fermes_et_les_sources_appliquees_sont_git_ou_oci() {
    assert_eq!(SOURCES_APPLIQUEES, &["GitRepository", "OCIRepository"]);
    let genres: Vec<(String, String)> = publie()["genres_admis"]
        .as_array()
        .expect("liste")
        .iter()
        .map(|g| {
            (
                g["api_version"].as_str().expect("texte").to_string(),
                g["kind"].as_str().expect("texte").to_string(),
            )
        })
        .collect();
    let attendus: Vec<(String, String)> = GENRES_ADMIS
        .iter()
        .map(|(a, k)| (a.to_string(), k.to_string()))
        .collect();
    assert_eq!(genres, attendus);
    assert!(
        genres.iter().all(|(a, _)| a.ends_with("/v1")),
        "aucune bêta"
    );
}

#[test]
fn security_le_schema_v2_ne_porte_aucune_valeur_de_deploiement() {
    for interdit in [
        "k3d-kongruenz-registre",
        "flux-system",
        "127.0.0.1",
        "password",
        "token",
    ] {
        assert!(
            !SCHEMA_V2.contains(interdit),
            "le schéma publie « {interdit} »"
        );
    }
}
