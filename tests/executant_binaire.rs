//! Story L.4 — `sluis executer-demande`, de bout en bout contre un faux
//! Kongruenz local : configuration, secret, jeton, lectures, compte rendu,
//! codes de sortie (registre attente-l4, L4-11).
//!
//! **Seuls les chemins qui s'arrêtent avant le dépôt et Flux sont joués** :
//! un chemin plus long lancerait le vrai `kubectl` de la machine, ce que la
//! story s'interdit (L.5).

mod commun;

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;

use commun::faux_kongruenz::{lancer, reponse_jeton, FauxKongruenz, Requete, CHEMIN_JETON};
use serde_json::{json, Value};

const DEMANDE: &str = "0193b8a0-0000-7000-8000-000000000003";
const SECRET: &str = "secret-du-client-executant-a-ne-jamais-montrer";
const JETON: &str = "jeton-machine-a-ne-jamais-montrer";
const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";
const HACHAGE: &str = "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";

fn cible(substrat: &str) -> Value {
    json!({
        "application": "taginy",
        "revision": REVISION,
        "environnement": "dev",
        "substrat": substrat
    })
}

/// Une vue : `demandee`, ou `autorisee` pour le substrat donné.
fn vue(etat: &str, substrat_autorise: &str) -> String {
    let mut vue = json!({
        "demande_id": DEMANDE,
        "etat": etat,
        "version": if etat == "demandee" { 1 } else { 2 },
        "cible": cible("poste-k3d"),
        "chaine": {"derniere_verification": "2026-12-14T10:05:00Z", "resultat": "intacte"}
    });
    if etat != "demandee" {
        vue["autorisation"] = json!({
            "cible": cible(substrat_autorise),
            "version": 2,
            "hash_entree": HACHAGE
        });
    }
    vue.to_string()
}

fn verification(resultat: &str) -> String {
    json!({
        "flux_type": "deploiement.demande",
        "flux_id": DEMANDE,
        "resultat": resultat,
        "entrees": 2,
        "dernier_hash": HACHAGE
    })
    .to_string()
}

/// Un faux Kongruenz qui sert `vue` (ou 404) et `verification`, et accuse
/// tout compte rendu, ou le refuse avec `refus`.
fn kongruenz(
    vue: Option<String>,
    verification: String,
    refus: Option<&'static str>,
) -> FauxKongruenz {
    lancer(Arc::new(move |requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            return reponse_jeton(JETON);
        }
        if requete.chemin.starts_with("/v1/deploiements/") {
            return match &vue {
                Some(vue) => (200, vue.clone()),
                None => (404, r#"{"code":"objet_inconnu"}"#.to_string()),
            };
        }
        if requete.chemin.starts_with("/v1/audit/") {
            return (200, verification.clone());
        }
        if requete.chemin == "/v1/commandes" {
            if let Some(code) = refus {
                return (409, format!(r#"{{"code":"{code}"}}"#));
            }
            let message: Value = serde_json::from_str(&requete.corps).expect("JSON");
            return (
                202,
                json!({
                    "message_id": message["message_id"],
                    "fait_id": "0193b8a0-0000-7000-8000-000000000002",
                    "flux_type": "deploiement.demande",
                    "flux_id": DEMANDE,
                    "version": 3,
                    "hash_entree": "ab".repeat(32),
                    "doublon": false
                })
                .to_string(),
            );
        }
        (404, r#"{"code":"objet_inconnu"}"#.to_string())
    }))
}

/// Écrit un `sluis.toml` d'exécutant qui vise `serveur`.
struct Configuration(PathBuf);

impl Configuration {
    fn pour(serveur: &FauxKongruenz, nom: &str) -> Self {
        let chemin = std::env::temp_dir().join(format!(
            "sluis-executant-binaire-{nom}-{}.toml",
            std::process::id()
        ));
        std::fs::write(
            &chemin,
            format!(
                "[executant]\n\
                 substrat = \"poste-k3d\"\n\
                 kongruenz = \"{}\"\n\
                 jeton_url = \"{}\"\n\
                 client_id = \"deploiement-executant\"\n\
                 kubeconfig = \"/inexistant/kubeconfig\"\n\
                 \n\
                 [executant.applications.taginy]\n\
                 depot = \"/inexistant/taginy\"\n\
                 genre_source = \"oci\"\n\
                 source = \"applications\"\n\
                 kustomization = \"application-taginy\"\n",
                serveur.adresse,
                serveur.url_jeton()
            ),
        )
        .expect("écriture");
        Self(chemin)
    }
}

impl Drop for Configuration {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Lance `sluis executer-demande` ; rend la sortie et les commandes reçues.
fn executer(serveur: &FauxKongruenz, nom: &str) -> (Output, Vec<Value>) {
    let configuration = Configuration::pour(serveur, nom);
    let sortie = Command::new(env!("CARGO_BIN_EXE_sluis"))
        .args(["executer-demande", DEMANDE])
        .env("SLUIS_CONFIG", &configuration.0)
        .env("SLUIS_EXECUTANT_SECRET", SECRET)
        .env_remove("SLUIS_EXECUTANT_SECRET_FICHIER")
        .output()
        .expect("lancement");
    let commandes = serveur
        .recues()
        .into_iter()
        .filter(|r| r.chemin == "/v1/commandes")
        .map(|r| serde_json::from_str(&r.corps).expect("JSON"))
        .collect();
    aucun_secret(&sortie);
    (sortie, commandes)
}

fn aucun_secret(sortie: &Output) {
    let tout = format!(
        "{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    assert!(!tout.contains(SECRET), "secret en sortie : {tout}");
    assert!(!tout.contains(JETON), "jeton en sortie : {tout}");
}

fn code(sortie: &Output) -> i32 {
    sortie.status.code().expect("code de sortie")
}

fn texte(octets: &[u8]) -> String {
    String::from_utf8_lossy(octets).to_string()
}

// ── @happy ───────────────────────────────────────────────────

#[test]
fn happy_une_demande_non_autorisee_sort_a_zero_sans_rien_rendre() {
    let serveur = kongruenz(
        Some(vue("demandee", "poste-k3d")),
        verification("intacte"),
        None,
    );
    let (sortie, commandes) = executer(&serveur, "demandee");
    assert_eq!(code(&sortie), 0, "{}", texte(&sortie.stderr));
    assert!(texte(&sortie.stdout).contains("rien à faire"));
    assert!(commandes.is_empty());
}

// ── @negative ────────────────────────────────────────────────

#[test]
fn negative_un_autre_substrat_est_constate_et_sort_a_deux() {
    let serveur = kongruenz(
        Some(vue("autorisee", "vps-k3s")),
        verification("intacte"),
        None,
    );
    let (sortie, commandes) = executer(&serveur, "substrat");
    assert_eq!(code(&sortie), 2, "{}", texte(&sortie.stderr));
    assert!(texte(&sortie.stdout).contains("substrat_different"));
    assert_eq!(commandes.len(), 1);
    assert_eq!(commandes[0]["type"], "deploiement.demande.ConstaterEchec");
    assert_eq!(commandes[0]["charge"]["motif"], "substrat_different");
    assert_eq!(commandes[0]["charge"]["substrat"], "poste-k3d");
}

#[test]
fn negative_une_chaine_rompue_est_constatee_et_sort_a_deux() {
    let serveur = kongruenz(
        Some(vue("autorisee", "poste-k3d")),
        verification("rompue"),
        None,
    );
    let (sortie, commandes) = executer(&serveur, "rompue");
    assert_eq!(code(&sortie), 2, "{}", texte(&sortie.stderr));
    assert_eq!(commandes.len(), 1);
    assert_eq!(commandes[0]["charge"]["motif"], "chaine_rompue");
}

#[test]
fn negative_une_demande_inconnue_sort_a_un_sans_rien_rendre() {
    let serveur = kongruenz(None, verification("intacte"), None);
    let (sortie, commandes) = executer(&serveur, "inconnue");
    assert_eq!(code(&sortie), 1);
    assert!(
        texte(&sortie.stderr).contains("introuvable"),
        "{}",
        texte(&sortie.stderr)
    );
    assert!(commandes.is_empty());
}

#[test]
fn negative_un_compte_rendu_refuse_sort_a_un_avec_le_code_ferme() {
    let serveur = kongruenz(
        Some(vue("autorisee", "vps-k3s")),
        verification("intacte"),
        Some("objet_clos"),
    );
    let (sortie, commandes) = executer(&serveur, "refuse");
    assert_eq!(code(&sortie), 1);
    assert!(
        texte(&sortie.stderr).contains("objet_clos"),
        "{}",
        texte(&sortie.stderr)
    );
    assert_eq!(commandes.len(), 1, "une seule tentative");
}

// ── @security ────────────────────────────────────────────────

#[test]
fn security_le_jeton_part_vers_kongruenz_et_le_secret_vers_le_royaume_seulement() {
    let serveur = kongruenz(
        Some(vue("autorisee", "vps-k3s")),
        verification("intacte"),
        None,
    );
    let _ = executer(&serveur, "secret");
    for requete in serveur.recues() {
        if requete.chemin == CHEMIN_JETON {
            assert!(requete.corps.contains(SECRET));
        } else {
            assert!(!requete.corps.contains(SECRET));
            assert!(!requete.chemin.contains(SECRET));
            assert_eq!(
                requete.entete("authorization"),
                Some(format!("Bearer {JETON}").as_str())
            );
        }
    }
}
