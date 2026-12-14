//! Story L.4 — configuration et secret de l'exécutant (ADR-047 § 5).
//!
//! Le secret du client Keycloak vient d'un fichier ou d'une variable, jamais
//! d'un argument ni du fichier de configuration, et n'est jamais rendu.

use std::process::Command;

use sluis::configuration::SectionExecutant;
use sluis::domain::{AppError, Substrat};
use sluis::infrastructure::executant::{
    lire_secret, valider, VARIABLE_SECRET, VARIABLE_SECRET_FICHIER,
};

const SECRET: &str = "secret-du-client-executant-a-ne-jamais-montrer";

const SECTION: &str = r#"
substrat = "poste-k3d"
kongruenz = "http://127.0.0.1:8080"
jeton_url = "http://127.0.0.1:8180/realms/kongruenz-tranche/protocol/openid-connect/token"
client_id = "deploiement-executant"
kubeconfig = "/app/donnees/kubeconfig"

[applications.taginy]
depot = "/depots/taginy"
genre_source = "git"
source = "taginy"
kustomization = "application-taginy"
"#;

fn section(texte: &str) -> Result<SectionExecutant, toml::de::Error> {
    toml::from_str(texte)
}

fn aucun_fichier(_: &str) -> Result<String, AppError> {
    Err(AppError::EntreeSortie {
        chemin: "absent".to_string(),
        detail: "introuvable".to_string(),
    })
}

// ── @happy ───────────────────────────────────────────────────

#[test]
fn happy_le_secret_vient_du_fichier_nomme_par_la_variable() {
    let secret = lire_secret(
        |nom| (nom == VARIABLE_SECRET_FICHIER).then(|| "/run/secrets/executant".to_string()),
        |chemin| {
            assert_eq!(chemin, "/run/secrets/executant");
            Ok(format!("{SECRET}\n"))
        },
    )
    .expect("secret");
    assert_eq!(
        secret.exposer(),
        SECRET,
        "le saut de ligne final est retiré"
    );
}

#[test]
fn happy_une_section_complete_est_valide() {
    let section = section(SECTION).expect("TOML");
    assert_eq!(valider(&section).expect("valide"), Substrat::PosteK3d);
    assert_eq!(section.portee, "deploiement:rendre-compte");
    assert_eq!(section.espace_flux, "flux-system");
}

// ── @negative ────────────────────────────────────────────────

#[test]
fn negative_sans_secret_l_erreur_nomme_les_variables() {
    let erreur = lire_secret(|_| None, aucun_fichier).expect_err("absent");
    let message = erreur.to_string();
    assert!(message.contains(VARIABLE_SECRET_FICHIER), "{message}");
    assert!(message.contains(VARIABLE_SECRET), "{message}");
}

#[test]
fn negative_un_secret_vide_est_refuse() {
    assert!(lire_secret(
        |nom| (nom == VARIABLE_SECRET).then(|| "  \n".to_string()),
        aucun_fichier
    )
    .is_err());
}

#[test]
fn negative_un_substrat_hors_liste_est_refuse() {
    let section = section(&SECTION.replace("poste-k3d", "kind")).expect("TOML");
    assert!(valider(&section).is_err());
}

#[test]
fn negative_une_application_hors_liste_est_refusee() {
    let section =
        section(&SECTION.replace("applications.taginy", "applications.autre")).expect("TOML");
    assert!(valider(&section).is_err());
}

#[test]
fn negative_un_nom_d_objet_flux_douteux_est_refuse() {
    let section =
        section(&SECTION.replace("source = \"taginy\"", "source = \"taginy;rm\"")).expect("TOML");
    assert!(valider(&section).is_err());
}

#[test]
fn negative_un_genre_de_source_absent_est_refuse_jamais_devine() {
    let texte = SECTION.replace("genre_source = \"git\"\n", "");
    let erreur = section(&texte).expect_err("genre_source est requis");
    assert!(erreur.to_string().contains("genre_source"), "{erreur}");
}

#[test]
fn negative_un_genre_de_source_hors_liste_est_refuse() {
    for genre in ["GIT", "Oci", "flux", "helm", "", "git "] {
        let texte = SECTION.replace(
            "genre_source = \"git\"",
            &format!("genre_source = \"{genre}\""),
        );
        let erreur = valider(&section(&texte).expect("TOML")).expect_err(genre);
        assert!(
            erreur.to_string().contains("genre_source"),
            "« {genre} » : {erreur}"
        );
    }
}

// ── @edge ────────────────────────────────────────────────────

#[test]
fn edge_les_deux_genres_de_source_sont_admis() {
    for genre in ["git", "oci"] {
        let texte = SECTION.replace(
            "genre_source = \"git\"",
            &format!("genre_source = \"{genre}\""),
        );
        assert!(valider(&section(&texte).expect("TOML")).is_ok(), "{genre}");
    }
}

#[test]
fn edge_le_fichier_l_emporte_sur_la_variable() {
    let secret = lire_secret(
        |nom| match nom {
            VARIABLE_SECRET_FICHIER => Some("/run/secrets/executant".to_string()),
            VARIABLE_SECRET => Some("valeur-de-la-variable".to_string()),
            _ => None,
        },
        |_| Ok(SECRET.to_string()),
    )
    .expect("secret");
    assert_eq!(secret.exposer(), SECRET);
}

#[test]
fn edge_la_variable_sert_a_defaut_de_fichier() {
    let secret = lire_secret(
        |nom| (nom == VARIABLE_SECRET).then(|| SECRET.to_string()),
        aucun_fichier,
    )
    .expect("secret");
    assert_eq!(secret.exposer(), SECRET);
}

#[test]
fn edge_un_fichier_nomme_mais_illisible_ne_retombe_pas_sur_la_variable() {
    // Un fichier désigné qui manque est une erreur de déploiement : la taire
    // en lisant une autre source cacherait laquelle sert.
    let resultat = lire_secret(
        |nom| match nom {
            VARIABLE_SECRET_FICHIER => Some("/run/secrets/absent".to_string()),
            VARIABLE_SECRET => Some(SECRET.to_string()),
            _ => None,
        },
        aucun_fichier,
    );
    assert!(resultat.is_err());
}

// ── @security ────────────────────────────────────────────────

#[test]
fn security_le_fichier_de_configuration_n_a_aucune_place_pour_un_secret() {
    // Une clé `client_secret` à la racine de la section est refusée.
    let texte = SECTION.replacen(
        "kubeconfig = \"/app/donnees/kubeconfig\"",
        &format!("kubeconfig = \"/app/donnees/kubeconfig\"\nclient_secret = \"{SECRET}\""),
        1,
    );
    let erreur = section(&texte).expect_err("clé inconnue refusée");
    assert!(erreur.to_string().contains("client_secret"));
}

#[test]
fn security_le_secret_n_apparait_dans_aucune_erreur() {
    let erreur = lire_secret(
        |nom| (nom == VARIABLE_SECRET_FICHIER).then(|| "/run/secrets/executant".to_string()),
        |_| {
            Err(AppError::EntreeSortie {
                chemin: "/run/secrets/executant".to_string(),
                detail: "permission refusée".to_string(),
            })
        },
    )
    .expect_err("illisible");
    assert!(!format!("{erreur} {erreur:?}").contains(SECRET));

    let secret = lire_secret(
        |nom| (nom == VARIABLE_SECRET).then(|| SECRET.to_string()),
        aucun_fichier,
    )
    .expect("secret");
    assert!(!format!("{secret} {secret:?}").contains(SECRET));
}

#[test]
fn security_la_sous_commande_refuse_tout_argument_en_trop() {
    // Le secret ne passe jamais en argument : il n'y a aucune place pour lui.
    let sortie = Command::new(env!("CARGO_BIN_EXE_sluis"))
        .args([
            "executer-demande",
            "0193b8a0-0000-7000-8000-000000000003",
            SECRET,
        ])
        .env("SLUIS_CONFIG", "/inexistant/sluis.toml")
        .env_remove(VARIABLE_SECRET)
        .env_remove(VARIABLE_SECRET_FICHIER)
        .output()
        .expect("lancement");
    assert!(!sortie.status.success());
    let tout = format!(
        "{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    assert!(!tout.contains(SECRET), "{tout}");
    assert!(tout.contains("argument"), "{tout}");
}

#[test]
fn security_un_identifiant_hors_forme_est_refuse_sans_rien_appeler() {
    let sortie = Command::new(env!("CARGO_BIN_EXE_sluis"))
        .args(["executer-demande", "../../v1/commandes"])
        .env("SLUIS_CONFIG", "/inexistant/sluis.toml")
        .output()
        .expect("lancement");
    assert!(!sortie.status.success());
    assert!(String::from_utf8_lossy(&sortie.stderr).contains("identifiant"));
}

#[test]
fn security_sans_section_executant_la_sous_commande_refuse_de_demarrer() {
    let sortie = Command::new(env!("CARGO_BIN_EXE_sluis"))
        .args(["executer-demande", "0193b8a0-0000-7000-8000-000000000003"])
        .env("SLUIS_CONFIG", "/inexistant/sluis.toml")
        .output()
        .expect("lancement");
    assert!(!sortie.status.success());
    assert!(String::from_utf8_lossy(&sortie.stderr).contains("[executant]"));
}
