//! Story L.4 — test de contrat entre l'exécutant et Kongruenz (ADR-047 § 6).
//!
//! **Un contrat, deux propriétaires.** Les types de la demande et du fait
//! appartiennent à Kongruenz ; Sluis les lit, il ne les recopie pas. Ce test
//! lit donc le contrat **dans le dépôt de Kongruenz**, au chemin donné par
//! `SLUIS_CONTRAT_KONGRUENZ` (le dossier `docs/contrat`), et prouve que :
//!
//! 1. la version lue est celle qu'épingle `VERSION_CONTRAT_KONGRUENZ` ;
//! 2. chaque exemple `valide-*` se lit, chaque `invalide-*` est refusé ;
//! 3. les énumérations fermées de Sluis égalent celles des schémas ;
//! 4. les commandes rendues égalent les exemples du contrat ;
//! 5. l'exécutant, contre un faux Kongruenz qui sert ces exemples, rend le
//!    bon compte rendu.
//!
//! **Sans la variable, le test est sauté** avec un message, et `cargo test`
//! l'affiche « ok » : la cible `make contrat-kongruenz` l'exige, elle, et
//! échoue si la variable manque. Une variable posée qui ne désigne pas le
//! contrat est une erreur, jamais un saut.

mod commun;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use commun::faux_kongruenz::{lancer, reponse_jeton, Requete, CHEMIN_JETON};
use serde_json::Value;
use sluis::application::executant::{Executant, Issue};
use sluis::application::ports::{Reconciliateur, VerificateurDepotCible};
use sluis::domain::{
    AppError, Application, CibleDeploiement, CompteRendu, EnvironnementDeploiement, EtatDemande,
    EtatDepot, IdentifiantDemande, IssueReconciliation, MotifEchec, Redacted, Revision, Substrat,
    VERSION_CONTRAT_KONGRUENZ,
};
use sluis::infrastructure::kongruenz::{
    commande, lire_accuse, lire_refus, lire_verification, lire_vue, ClientKongruenz,
    JetonClientCredentials, CODES_REFUS, RAISONS_RUPTURE, TYPES_FLUX,
};

const VARIABLE: &str = "SLUIS_CONTRAT_KONGRUENZ";

/// Le dossier `docs/contrat` de Kongruenz, ou `None` si la variable est
/// absente (test sauté, avec un message).
fn contrat() -> Option<PathBuf> {
    let Some(chemin) = std::env::var_os(VARIABLE) else {
        // Écrit sur la sortie d'erreur elle-même, et non par `eprintln!`, que
        // le harnais de test capture : le saut doit se voir sans --nocapture.
        let _ = writeln!(
            std::io::stderr(),
            "contrat de Kongruenz NON JOUÉ : {VARIABLE} absente. Posez-la sur le dossier \
             docs/contrat du dépôt Kongruenz, ou jouez `make contrat-kongruenz`."
        );
        return None;
    };
    let chemin = PathBuf::from(chemin);
    assert!(
        chemin.join("openapi.yaml").is_file(),
        "{VARIABLE} = {} ne désigne pas le dossier docs/contrat de Kongruenz",
        chemin.display()
    );
    Some(chemin)
}

fn lire(chemin: &Path) -> String {
    std::fs::read_to_string(chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()))
}

fn json(chemin: &Path) -> Value {
    serde_json::from_str(&lire(chemin)).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()))
}

/// Les exemples d'un type, triés : (nom, texte).
fn exemples(contrat: &Path, type_: &str, prefixe: &str) -> Vec<(String, String)> {
    let dossier = contrat.join("exemples").join(type_);
    let mut trouves: Vec<(String, String)> = std::fs::read_dir(&dossier)
        .unwrap_or_else(|e| panic!("{} : {e}", dossier.display()))
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefixe) && n.ends_with(".json"))
        })
        .map(|p| {
            (
                p.file_name().expect("nom").to_string_lossy().to_string(),
                lire(&p),
            )
        })
        .collect();
    trouves.sort();
    assert!(
        !trouves.is_empty(),
        "aucun exemple {prefixe}* sous {} : le test serait vert sans rien juger",
        dossier.display()
    );
    trouves
}

/// Juge tous les exemples d'un type par `lecteur`.
fn juger_exemples<T>(contrat: &Path, type_: &str, lecteur: impl Fn(&str) -> Result<T, AppError>) {
    for (nom, texte) in exemples(contrat, type_, "valide-") {
        if let Err(e) = lecteur(&texte) {
            panic!("{type_}/{nom} est valide au contrat, Sluis le refuse : {e}");
        }
    }
    for (nom, texte) in exemples(contrat, type_, "invalide-") {
        assert!(
            lecteur(&texte).is_err(),
            "{type_}/{nom} est invalide au contrat, Sluis l'accepte"
        );
    }
}

fn enumeration(valeur: &Value) -> Vec<String> {
    valeur["enum"]
        .as_array()
        .unwrap_or_else(|| panic!("pas d'énumération : {valeur}"))
        .iter()
        .map(|v| v.as_str().expect("chaîne").to_string())
        .collect()
}

fn noms<T: Copy>(tous: &[T], nom: impl Fn(T) -> &'static str) -> Vec<String> {
    tous.iter().map(|v| nom(*v).to_string()).collect()
}

// ═════════════════════════════════════════════════════════════
// Version, exemples, énumérations
// ═════════════════════════════════════════════════════════════

#[test]
fn contrat_la_version_lue_est_celle_qu_epingle_sluis() {
    let Some(contrat) = contrat() else { return };
    let openapi = lire(&contrat.join("openapi.yaml"));
    let mut dans_info = false;
    let mut version = None;
    for ligne in openapi.lines() {
        if ligne.starts_with("info:") {
            dans_info = true;
        } else if dans_info && !ligne.starts_with(' ') {
            break;
        } else if dans_info {
            if let Some(valeur) = ligne.trim().strip_prefix("version:") {
                version = Some(
                    valeur
                        .trim()
                        .trim_matches(|c| c == '"' || c == '\'')
                        .to_string(),
                );
                break;
            }
        }
    }
    assert_eq!(
        version.as_deref(),
        Some(VERSION_CONTRAT_KONGRUENZ),
        "le contrat de Kongruenz a changé de version : relire ses notes, puis \
         changer VERSION_CONTRAT_KONGRUENZ"
    );
}

#[test]
fn contrat_les_exemples_de_la_vue_d_une_demande() {
    let Some(contrat) = contrat() else { return };
    juger_exemples(&contrat, "Deploiement", lire_vue);
}

#[test]
fn contrat_les_exemples_de_la_verification() {
    let Some(contrat) = contrat() else { return };
    juger_exemples(&contrat, "Verification", lire_verification);
}

#[test]
fn contrat_les_exemples_de_l_accuse() {
    let Some(contrat) = contrat() else { return };
    juger_exemples(&contrat, "Accuse", lire_accuse);
}

#[test]
fn contrat_les_exemples_du_refus() {
    let Some(contrat) = contrat() else { return };
    juger_exemples(&contrat, "Refus", lire_refus);
}

#[test]
fn contrat_les_enumerations_de_sluis_egalent_celles_des_schemas() {
    let Some(contrat) = contrat() else { return };
    let deploiement = json(&contrat.join("schemas/Deploiement.1.json"));
    let commande_schema = json(&contrat.join("schemas/Commande.1.json"));
    let verification = json(&contrat.join("schemas/Verification.1.json"));
    let refus = json(&contrat.join("schemas/Refus.1.json"));
    let defs = &deploiement["$defs"];

    assert_eq!(
        noms(Application::TOUS, |v| v.nom()),
        enumeration(&defs["Application"])
    );
    assert_eq!(
        noms(EnvironnementDeploiement::TOUS, |v| v.nom()),
        enumeration(&defs["Environnement"])
    );
    assert_eq!(
        noms(Substrat::TOUS, |v| v.nom()),
        enumeration(&defs["Substrat"])
    );
    assert_eq!(
        noms(EtatDemande::TOUS, |v| v.nom()),
        enumeration(&defs["EtatDeploiement"])
    );
    assert_eq!(
        noms(MotifEchec::TOUS, |v| v.nom()),
        enumeration(&commande_schema["$defs"]["MotifEchec"])
    );
    assert_eq!(
        TYPES_FLUX.to_vec(),
        enumeration(&verification["$defs"]["FluxType"])
    );
    assert_eq!(
        RAISONS_RUPTURE.to_vec(),
        enumeration(&verification["properties"]["rupture"]["properties"]["raison"])
    );
    assert_eq!(
        CODES_REFUS.to_vec(),
        enumeration(&refus["properties"]["code"])
    );

    let types = enumeration(&commande_schema["$defs"]["TypeMessage"]);
    for compte_rendu in [
        "deploiement.demande.ConstaterApplication",
        "deploiement.demande.ConstaterEchec",
    ] {
        assert!(types.iter().any(|t| t == compte_rendu), "{compte_rendu}");
    }
}

/// Le compte rendu que porte un exemple de commande, relu champ à champ.
fn compte_rendu_de(exemple: &Value) -> CompteRendu {
    let charge = &exemple["charge"];
    let demande_id =
        IdentifiantDemande::depuis_texte(charge["demande_id"].as_str().expect("id")).expect("uuid");
    let substrat = Substrat::depuis_nom(charge["substrat"].as_str().expect("substrat")).expect("s");
    match exemple["type"].as_str().expect("type") {
        "deploiement.demande.ConstaterApplication" => CompteRendu::Application {
            demande_id,
            revision: Revision::depuis_texte(charge["revision"].as_str().expect("r")).expect("r"),
            substrat,
        },
        "deploiement.demande.ConstaterEchec" => CompteRendu::Echec {
            demande_id,
            substrat,
            motif: MotifEchec::depuis_nom(charge["motif"].as_str().expect("m")).expect("m"),
        },
        autre => panic!("type inattendu : {autre}"),
    }
}

#[test]
fn contrat_les_commandes_rendues_egalent_les_exemples() {
    let Some(contrat) = contrat() else { return };
    for nom in [
        "valide-deploiement-constater-application.json",
        "valide-deploiement-constater-echec.json",
    ] {
        let mut exemple = json(&contrat.join("exemples/Commande").join(nom));
        let compte_rendu = compte_rendu_de(&exemple);
        // L'identifiant du message est dérivé par l'exécutant : seul champ
        // que l'exemple ne peut pas fixer.
        exemple["message_id"] = Value::String(compte_rendu.message_id());
        assert_eq!(commande(&compte_rendu), exemple, "{nom}");
    }
}

// ═════════════════════════════════════════════════════════════
// L'exécutant contre un faux Kongruenz qui sert les exemples
// ═════════════════════════════════════════════════════════════

struct DepotConforme;

impl VerificateurDepotCible for DepotConforme {
    fn verifier(&self, _: &CibleDeploiement) -> Result<EtatDepot, AppError> {
        Ok(EtatDepot::Conforme)
    }
}

#[derive(Default)]
struct FluxDouble(Mutex<Vec<CibleDeploiement>>);

impl Reconciliateur for FluxDouble {
    fn reconcilier(&self, cible: &CibleDeploiement) -> Result<IssueReconciliation, AppError> {
        self.0.lock().expect("verrou").push(cible.clone());
        Ok(IssueReconciliation::Appliquee)
    }
}

/// Lance un faux Kongruenz qui sert `vue` et `verification`, et accuse tout
/// compte rendu ; rend les commandes reçues.
fn jouer(vue: String, verification: String) -> (Result<Issue, AppError>, Vec<Value>, usize) {
    let serveur = lancer(Arc::new(move |requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            reponse_jeton("jeton-essai")
        } else if requete.chemin.starts_with("/v1/deploiements/") {
            (200, vue.clone())
        } else if requete.chemin.starts_with("/v1/audit/deploiement.demande/") {
            (200, verification.clone())
        } else if requete.chemin == "/v1/commandes" {
            let message: Value = serde_json::from_str(&requete.corps).expect("JSON");
            (
                202,
                serde_json::json!({
                    "message_id": message["message_id"],
                    "fait_id": "0193b8a0-0000-7000-8000-000000000002",
                    "flux_type": "deploiement.demande",
                    "flux_id": message["charge"]["demande_id"],
                    "version": 3,
                    "hash_entree": "ab".repeat(32),
                    "doublon": false
                })
                .to_string(),
            )
        } else {
            (404, r#"{"code":"objet_inconnu"}"#.to_string())
        }
    }));
    let client = ClientKongruenz::new(
        serveur.adresse.clone(),
        JetonClientCredentials::new(
            serveur.url_jeton(),
            "deploiement-executant".to_string(),
            "deploiement:rendre-compte".to_string(),
            Redacted::new("secret-essai".to_string()),
        ),
    );
    let flux = FluxDouble::default();
    let demande =
        IdentifiantDemande::depuis_texte("0193b8a0-0000-7000-8000-000000000003").expect("id");
    let issue = Executant {
        lecture: &client,
        rendu: &client,
        depot: &DepotConforme,
        reconciliateur: &flux,
        substrat: Substrat::PosteK3d,
    }
    .traiter(&demande);
    let commandes = serveur
        .recues()
        .into_iter()
        .filter(|r| r.chemin == "/v1/commandes")
        .map(|r| serde_json::from_str(&r.corps).expect("JSON"))
        .collect();
    let reconciliations = flux.0.lock().expect("verrou").len();
    (issue, commandes, reconciliations)
}

#[test]
fn contrat_les_exemples_servis_bruts_sont_incoherents_et_l_executant_refuse() {
    // `Deploiement/valide-autorisee` (autorisation version 2, hachage cdcd…)
    // et `Verification/valide-deploiement` (3 entrées, dernier hachage
    // abab…) ne décrivent pas la même chaîne : l'autorisation n'est pas la
    // dernière entrée vérifiée. L'exécutant doit refuser, sans réconcilier.
    let Some(contrat) = contrat() else { return };
    let vue = lire(&contrat.join("exemples/Deploiement/valide-autorisee.json"));
    let verification = lire(&contrat.join("exemples/Verification/valide-deploiement.json"));
    let (issue, commandes, reconciliations) = jouer(vue, verification);

    assert!(matches!(
        issue.expect("issue"),
        Issue::Rendu {
            compte_rendu: CompteRendu::Echec {
                motif: MotifEchec::ChaineRompue,
                ..
            },
            ..
        }
    ));
    assert_eq!(reconciliations, 0);
    assert_eq!(commandes.len(), 1);
    assert_eq!(commandes[0]["type"], "deploiement.demande.ConstaterEchec");
    assert_eq!(commandes[0]["charge"]["motif"], "chaine_rompue");
}

#[test]
fn contrat_une_verification_coherente_avec_l_exemple_mene_a_l_application() {
    // Le contrat n'a pas d'exemple de vérification qui accompagne
    // `valide-autorisee` : on dérive, en mémoire, la vérification que
    // Kongruenz rendrait pour cette vue (deux entrées, la dernière étant
    // l'autorisation). Signalé au registre d'attente (L4-6).
    let Some(contrat) = contrat() else { return };
    let vue_texte = lire(&contrat.join("exemples/Deploiement/valide-autorisee.json"));
    let vue: Value = serde_json::from_str(&vue_texte).expect("JSON");
    let mut verification = json(&contrat.join("exemples/Verification/valide-deploiement.json"));
    verification["entrees"] = vue["autorisation"]["version"].clone();
    verification["dernier_hash"] = vue["autorisation"]["hash_entree"].clone();
    verification["flux_id"] = vue["demande_id"].clone();

    let (issue, commandes, reconciliations) = jouer(vue_texte, verification.to_string());
    assert!(matches!(
        issue.expect("issue"),
        Issue::Rendu {
            compte_rendu: CompteRendu::Application { .. },
            doublon: false
        }
    ));
    assert_eq!(reconciliations, 1);
    assert_eq!(commandes.len(), 1);

    // Même forme que l'exemple du contrat : mêmes clés, mêmes valeurs
    // fermées, la révision et le substrat **autorisés**.
    let exemple =
        json(&contrat.join("exemples/Commande/valide-deploiement-constater-application.json"));
    let cles = |v: &Value| -> Vec<String> {
        let mut k: Vec<String> = v.as_object().expect("objet").keys().cloned().collect();
        k.sort();
        k
    };
    assert_eq!(cles(&commandes[0]), cles(&exemple));
    assert_eq!(cles(&commandes[0]["charge"]), cles(&exemple["charge"]));
    assert_eq!(
        commandes[0]["charge"]["revision"],
        vue["autorisation"]["cible"]["revision"]
    );
    assert_eq!(
        commandes[0]["charge"]["substrat"],
        vue["autorisation"]["cible"]["substrat"]
    );
}
