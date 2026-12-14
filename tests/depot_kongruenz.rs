//! Story L.4b — le dépôt Kongruenz réel est conforme au contrat v2 du dépôt
//! cible (ADR-048 ; ADR-047, précision 5).
//!
//! **Le dépôt se juge en place, il ne se recopie pas** (ADR-047 § 6). Le test
//! lit la racine du dépôt Kongruenz au chemin de `SLUIS_DEPOT_KONGRUENZ`, par
//! `sluis_verifier_depot`, le juge même de l'exécutant. Il lit la copie de
//! travail : le commit lu est écrit sur la sortie d'erreur, pour que la
//! preuve dise à quel état de Kongruenz elle s'applique.
//!
//! **Sans la variable, le test est sauté** avec un message visible sans
//! `--nocapture`, et `cargo test` l'affiche « ok » : la cible
//! `make depot-kongruenz` l'exige, elle. Une variable posée qui ne désigne
//! pas le dépôt est une erreur, jamais un saut.

use std::io::Write;
use std::path::PathBuf;

use serde_json::json;
use sluis::domain::{discriminer, VersionJugee, VERSION_CONTRAT_DEPOT_V2};
use sluis::infrastructure::arbre_depot::ArbreFs;
use sluis::infrastructure::depot_git::commit_courant;
use sluis::infrastructure::mcp::outils_lecture::OutilVerifierDepot;
use sluis::infrastructure::mcp::Outil;

const VARIABLE: &str = "SLUIS_DEPOT_KONGRUENZ";

fn depot() -> Option<PathBuf> {
    let Some(chemin) = std::env::var_os(VARIABLE) else {
        let _ = writeln!(
            std::io::stderr(),
            "dépôt Kongruenz NON JOUÉ : {VARIABLE} absente. Posez-la sur la racine du dépôt \
             Kongruenz, ou jouez `make depot-kongruenz`."
        );
        return None;
    };
    let chemin = PathBuf::from(chemin);
    assert!(
        chemin.join("deploiement").is_dir() && chemin.join("docs/contrat").is_dir(),
        "{VARIABLE} = {} ne désigne pas la racine du dépôt Kongruenz",
        chemin.display()
    );
    Some(chemin)
}

#[test]
fn contrat_le_depot_kongruenz_reel_est_conforme_au_contrat_v2() {
    let Some(racine) = depot() else {
        return;
    };
    let commit = commit_courant(&racine).unwrap_or_else(|| "inconnu".to_string());
    let _ = writeln!(
        std::io::stderr(),
        "dépôt Kongruenz jugé à la copie de travail, HEAD = {commit}"
    );

    let canonique = racine.canonicalize().expect("racine");
    assert_eq!(
        discriminer(&ArbreFs::new(canonique)),
        VersionJugee::V2,
        "Kongruenz porte deploiement/ et pas de workflow de Tier 1"
    );

    let verdict = OutilVerifierDepot::new(Vec::new())
        .appeler(&json!({ "racine": racine.to_str().expect("chemin") }))
        .expect("verdict");
    let _ = writeln!(
        std::io::stderr(),
        "verdict : {}",
        serde_json::to_string_pretty(&verdict).expect("JSON")
    );
    assert_eq!(verdict["version_contrat"], VERSION_CONTRAT_DEPOT_V2);
    assert_eq!(verdict["conforme"], true, "{verdict}");
    assert_eq!(verdict["ecarts"], json!([]));
}
