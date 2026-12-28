//! Stories L.4b et L.4c — l'épinglage d'un `OCIRepository` sur l'artefact du
//! commit autorisé, visé par l'étiquette de ce commit (ADR-048, point 6 et sa
//! précision du 2026-12-15 ; ADR-014 de Kongruenz).
//!
//! **Aucune grappe** : `kubectl` est remplacé par une grappe simulée qui
//! répond selon les arguments reçus, rend la demande de réconciliation
//! qu'on lui a posée, et garde chaque appel. Les formes des révisions sont
//! celles de la documentation embarquée de Flux v2.10.2 ; leur forme réelle
//! est à confirmer en grappe (L.5).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sluis::application::ports::{EnvironnementIsole, Executeur, Reconciliateur, SortieProcessus};
use sluis::domain::{
    AppError, Application, CibleDeploiement, EnvironnementDeploiement, GenreSource,
    IssueReconciliation, Revision, Substrat, ValeurSure,
};
use sluis::infrastructure::reconciliateur_flux::{ObjetsFlux, ReconciliateurFlux};

const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";
const AUTRE: &str = "0000000000000000000000000000000000000001";
const EMPREINTE: &str = "sha256:6b0e3f0c1d2e3f405162738495a6b7c8d9e0f1a2b3c4d5e6f708192a3b4c5d6e";
const AUTRE_EMPREINTE: &str =
    "sha256:0000000000000000000000000000000000000000000000000000000000000001";
const KUBECONFIG: &str = "/chemin/du/kubeconfig-de-l-executant";
const INSTANT: u64 = 1_765_000_000;

/// Ce que lit l'exécutant sur la source : l'étiquette du commit (L.4c).
fn revision_artefact() -> String {
    format!("{REVISION}@{EMPREINTE}")
}

/// Ce qu'écrit le harnais de Kongruenz : `<branche>@sha1:<commit>`.
fn origine() -> String {
    format!("main@sha1:{REVISION}")
}

/// Un appel reçu par la grappe simulée.
#[derive(Debug, Clone)]
struct Appel {
    programme: String,
    arguments: Vec<String>,
    variables: Vec<(String, String)>,
}

/// La grappe simulée : ce que rendent la source et la Kustomization.
#[derive(Clone)]
struct Grappe {
    revision_source: String,
    origine_source: String,
    revision_appliquee: String,
    origine_appliquee: String,
    /// La source rend-elle la demande de réconciliation qu'on lui a posée ?
    rend_la_demande: bool,
    /// La Kustomization rend-elle la demande qu'on lui a posée ?
    kustomization_rend_la_demande: bool,
    /// La condition `Ready` de la Kustomization.
    prete: &'static str,
    /// Rang (1, 2…) du `patch` que la grappe refuse.
    patch_refuse: Option<usize>,
    appels: Arc<Mutex<Vec<Appel>>>,
}

impl Grappe {
    fn favorable() -> Self {
        Self {
            revision_source: revision_artefact(),
            origine_source: origine(),
            revision_appliquee: revision_artefact(),
            origine_appliquee: origine(),
            rend_la_demande: true,
            kustomization_rend_la_demande: true,
            prete: "True",
            patch_refuse: None,
            appels: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn appels(&self) -> Vec<Appel> {
        self.appels.lock().expect("verrou").clone()
    }

    fn arguments(&self) -> Vec<Vec<String>> {
        self.appels().into_iter().map(|a| a.arguments).collect()
    }

    fn patchs(&self) -> Vec<String> {
        self.arguments()
            .into_iter()
            .filter(|a| a.contains(&"patch".to_string()))
            .map(|a| a.last().cloned().unwrap_or_default())
            .collect()
    }

    /// La dernière demande de réconciliation posée sur un objet de ce genre.
    fn demande(&self, genre: &str) -> String {
        self.arguments()
            .iter()
            .rev()
            .find(|a| a.contains(&"annotate".to_string()) && a.contains(&genre.to_string()))
            .and_then(|a| a.last())
            .and_then(|a| a.split_once('=').map(|(_, v)| v.to_string()))
            .unwrap_or_default()
    }

    fn repondre(&self, arguments: &[String]) -> SortieProcessus {
        let a: Vec<&str> = arguments.iter().map(String::as_str).collect();
        let sortie = |code: i32, texte: String| SortieProcessus {
            code,
            sortie: texte,
            erreur: String::new(),
        };
        if a.contains(&"patch") {
            let rang = self.patchs().len();
            return if self.patch_refuse == Some(rang) {
                sortie(1, String::new())
            } else {
                sortie(0, String::new())
            };
        }
        if a.contains(&"get") && a.contains(&"ocirepository") {
            let demande = if self.rend_la_demande {
                self.demande("ocirepository")
            } else {
                "1700000000-ancienne".to_string()
            };
            return sortie(
                0,
                format!("{demande}|{}|{}", self.revision_source, self.origine_source),
            );
        }
        if a.contains(&"get") && a.contains(&"kustomization") {
            let demande = if self.kustomization_rend_la_demande {
                self.demande("kustomization")
            } else {
                "1700000000-ancienne".to_string()
            };
            return sortie(
                0,
                format!(
                    "{demande}|{}|{}|{}",
                    self.prete, self.revision_appliquee, self.origine_appliquee
                ),
            );
        }
        sortie(0, String::new())
    }
}

impl Executeur for Grappe {
    fn executer(
        &self,
        _: &str,
        _: &[String],
        _: Option<&str>,
    ) -> Result<SortieProcessus, AppError> {
        panic!("kubectl est toujours lancé isolé");
    }

    fn executer_isole(
        &self,
        programme: &str,
        arguments: &[String],
        _: &str,
        environnement: &EnvironnementIsole,
    ) -> Result<SortieProcessus, AppError> {
        self.appels.lock().expect("verrou").push(Appel {
            programme: programme.to_string(),
            arguments: arguments.to_vec(),
            variables: environnement.variables.clone(),
        });
        Ok(self.repondre(arguments))
    }
}

fn cible(revision: &str) -> CibleDeploiement {
    CibleDeploiement {
        application: Application::Taginy,
        revision: Revision::depuis_texte(revision).expect("révision"),
        environnement: EnvironnementDeploiement::Dev,
        substrat: Substrat::PosteK3d,
    }
}

fn reconciliateur(grappe: &Grappe, delai: u64) -> ReconciliateurFlux<Grappe> {
    let mut objets = BTreeMap::new();
    objets.insert(
        Application::Taginy,
        ObjetsFlux {
            genre: GenreSource::Oci,
            source: ValeurSure::new("applications").expect("nom"),
            kustomization: ValeurSure::new("application-taginy").expect("nom"),
        },
    );
    ReconciliateurFlux::new(
        grappe.clone(),
        KUBECONFIG.to_string(),
        ValeurSure::new("flux-system").expect("espace"),
        objets,
        Duration::from_secs(delai),
    )
    .avec_pause(Box::new(|_| {}))
    .avec_instant(Box::new(|| INSTANT))
}

fn reconcilier(grappe: &Grappe) -> IssueReconciliation {
    reconciliateur(grappe, 15)
        .reconcilier(&cible(REVISION))
        .expect("issue")
}

fn v(arguments: &[&str]) -> Vec<String> {
    let mut tous = vec!["--namespace".to_string(), "flux-system".to_string()];
    tous.extend(arguments.iter().map(|a| a.to_string()));
    tous
}

/// Vrai si un `patch` pose une empreinte.
fn epingle(patch: &str) -> bool {
    patch.contains("sha256:")
}

// ═════════════════════════════════════════════════════════════
// @happy
// ═════════════════════════════════════════════════════════════

#[test]
fn happy_l_artefact_du_commit_autorise_est_epingle_par_son_empreinte_puis_constate() {
    let grappe = Grappe::favorable();
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Appliquee);

    let demande = format!("reconcile.fluxcd.io/requestedAt={INSTANT}-{REVISION}");
    let demande_epinglee = format!("reconcile.fluxcd.io/requestedAt={INSTANT}-{REVISION}-epingle");
    let attendus = vec![
        // 1. Viser l'étiquette du commit, en levant un épinglage précédent.
        v(&[
            "patch",
            "ocirepository",
            "applications",
            "--type",
            "merge",
            "--patch",
            &format!(r#"{{"spec":{{"ref":{{"digest":null,"tag":"{REVISION}"}}}}}}"#),
        ]),
        // 2. Demander la réconciliation de la source.
        v(&[
            "annotate",
            "--overwrite",
            "ocirepository",
            "applications",
            &demande,
        ]),
        // 3. Lire, d'un seul tenant, la demande traitée, l'artefact et son
        //    origine.
        v(&[
            "get",
            "ocirepository",
            "applications",
            "--output",
            r"jsonpath={.status.lastHandledReconcileAt}|{.status.artifact.revision}|{.status.artifact.metadata.org\.opencontainers\.image\.revision}",
        ]),
        // 4. Épingler l'empreinte de cet artefact, et rien d'autre.
        v(&[
            "patch",
            "ocirepository",
            "applications",
            "--type",
            "merge",
            "--patch",
            &format!(r#"{{"spec":{{"ref":{{"digest":"{EMPREINTE}"}}}}}}"#),
        ]),
        // 5. Demander la réconciliation, source puis Kustomization.
        v(&[
            "annotate",
            "--overwrite",
            "ocirepository",
            "applications",
            &demande_epinglee,
        ]),
        v(&[
            "annotate",
            "--overwrite",
            "kustomization",
            "application-taginy",
            &demande_epinglee,
        ]),
        // 6. Constater la révision appliquée et son origine.
        v(&[
            "get",
            "kustomization",
            "application-taginy",
            "--output",
            r#"jsonpath={.status.lastHandledReconcileAt}|{.status.conditions[?(@.type=="Ready")].status}|{.status.lastAppliedRevision}|{.status.lastAppliedOriginRevision}"#,
        ]),
    ];
    assert_eq!(grappe.arguments(), attendus);
}

#[test]
fn happy_une_revision_d_artefact_sans_etiquette_est_reconnue() {
    let grappe = Grappe {
        revision_source: EMPREINTE.to_string(),
        revision_appliquee: EMPREINTE.to_string(),
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Appliquee);
}

#[test]
fn happy_une_origine_sans_branche_est_reconnue() {
    let grappe = Grappe {
        origine_source: format!("sha1:{REVISION}"),
        origine_appliquee: format!("sha1:{REVISION}"),
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Appliquee);
}

// ═════════════════════════════════════════════════════════════
// @negative
// ═════════════════════════════════════════════════════════════

#[test]
fn negative_un_artefact_d_un_autre_commit_rend_revision_introuvable_sans_epingler() {
    let grappe = Grappe {
        origine_source: format!("main@sha1:{AUTRE}"),
        ..Grappe::favorable()
    };
    assert_eq!(
        reconcilier(&grappe),
        IssueReconciliation::RevisionIntrouvable
    );
    assert!(
        !grappe.patchs().iter().any(|p| epingle(p)),
        "rien d'épinglé"
    );
    assert!(
        !grappe
            .arguments()
            .iter()
            .any(|a| a.contains(&"kustomization".to_string())),
        "la Kustomization n'est pas sollicitée"
    );
}

#[test]
fn negative_un_artefact_pousse_d_un_arbre_modifie_n_est_pas_le_commit() {
    // Le harnais de Kongruenz suffixe « -modifie » quand deploiement/ n'est
    // pas propre : ce n'est pas le commit autorisé.
    let grappe = Grappe {
        origine_source: format!("main@sha1:{REVISION}-modifie"),
        ..Grappe::favorable()
    };
    assert_eq!(
        reconcilier(&grappe),
        IssueReconciliation::RevisionIntrouvable
    );
    assert!(!grappe.patchs().iter().any(|p| epingle(p)));
}

#[test]
fn negative_une_empreinte_hors_forme_est_refusee_sans_epingler() {
    for revision in [
        "dev@sha256:abc".to_string(),
        "dev@sha512:6b0e3f0c1d2e3f405162738495a6b7c8d9e0f1a2b3c4d5e6f708192a3b4c5d6e".to_string(),
        format!("dev@{}", EMPREINTE.to_uppercase()),
        format!("dev@{EMPREINTE}0"),
        format!("dev@{EMPREINTE}\"}},\"x\":{{\""),
        "dev".to_string(),
        String::new(),
    ] {
        let grappe = Grappe {
            revision_source: revision.clone(),
            ..Grappe::favorable()
        };
        assert_eq!(
            reconcilier(&grappe),
            IssueReconciliation::Echouee,
            "« {revision} »"
        );
        assert!(
            !grappe.patchs().iter().any(|p| epingle(p)),
            "« {revision} » n'est jamais épinglée"
        );
    }
}

#[test]
fn negative_une_kustomization_qui_n_applique_pas_l_empreinte_est_un_echec() {
    let grappe = Grappe {
        revision_appliquee: format!("dev@{AUTRE_EMPREINTE}"),
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Echouee);
}

#[test]
fn negative_une_kustomization_d_une_autre_origine_est_un_echec() {
    let grappe = Grappe {
        origine_appliquee: format!("main@sha1:{AUTRE}"),
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Echouee);
}

#[test]
fn negative_une_visee_de_l_etiquette_du_commit_refusee_est_un_echec_sans_suite() {
    let grappe = Grappe {
        patch_refuse: Some(1),
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Echouee);
    assert_eq!(grappe.appels().len(), 1, "rien après un patch refusé");
}

#[test]
fn negative_un_epinglage_refuse_par_la_grappe_est_un_echec_sans_suite() {
    let grappe = Grappe {
        patch_refuse: Some(2),
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Echouee);
    assert!(
        !grappe
            .arguments()
            .iter()
            .any(|a| a.contains(&"kustomization".to_string())),
        "aucune réconciliation après un épinglage refusé"
    );
}

// ═════════════════════════════════════════════════════════════
// @edge
// ═════════════════════════════════════════════════════════════

#[test]
fn edge_un_etat_de_source_anterieur_a_la_demande_n_est_pas_lu() {
    // La source montre le bon commit, mais n'a pas encore traité la demande
    // de réconciliation : c'est un artefact d'avant, son empreinte n'est pas
    // celle de l'étiquette courante.
    let grappe = Grappe {
        rend_la_demande: false,
        ..Grappe::favorable()
    };
    assert_eq!(
        reconcilier(&grappe),
        IssueReconciliation::RevisionIntrouvable
    );
    assert!(!grappe.patchs().iter().any(|p| epingle(p)));
}

#[test]
fn edge_un_etat_applique_anterieur_a_la_demande_n_est_pas_un_constat() {
    // Sur le terrain de Kongruenz, la source suit `dev` : l'artefact est
    // souvent appliqué avant le consentement. Ce qui compte est que la
    // Kustomization ait traité la demande de l'exécutant, et réussi.
    let grappe = Grappe {
        kustomization_rend_la_demande: false,
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Echouee);
}

#[test]
fn edge_une_kustomization_qui_n_est_pas_prete_n_est_pas_un_constat() {
    for prete in ["False", "Unknown", ""] {
        let grappe = Grappe {
            prete,
            ..Grappe::favorable()
        };
        assert_eq!(
            reconcilier(&grappe),
            IssueReconciliation::Echouee,
            "Ready = « {prete} »"
        );
    }
}

#[test]
fn edge_l_attente_est_bornee_par_le_delai_sur_les_deux_phases() {
    // 15 s de délai, une lecture toutes les 5 s : quatre lectures au plus,
    // source et Kustomization confondues.
    let grappe = Grappe {
        revision_appliquee: String::new(),
        origine_appliquee: String::new(),
        ..Grappe::favorable()
    };
    assert_eq!(reconcilier(&grappe), IssueReconciliation::Echouee);
    let lectures = grappe
        .arguments()
        .iter()
        .filter(|a| a.contains(&"get".to_string()))
        .count();
    assert!((2..=4).contains(&lectures), "{lectures} lectures");
}

#[test]
fn edge_une_source_jamais_a_la_revision_epuise_le_delai_puis_rend_revision_introuvable() {
    let grappe = Grappe {
        origine_source: String::new(),
        ..Grappe::favorable()
    };
    assert_eq!(
        reconcilier(&grappe),
        IssueReconciliation::RevisionIntrouvable
    );
    let lectures = grappe
        .arguments()
        .iter()
        .filter(|a| a.contains(&"get".to_string()))
        .count();
    assert_eq!(lectures, 4);
}

#[test]
fn edge_une_revision_appliquee_qui_ne_fait_que_commencer_par_l_empreinte_n_est_pas_la_bonne() {
    for appliquee in [
        format!("dev@{EMPREINTE}ff"),
        format!("dev@{}", &EMPREINTE[..20]),
        format!("{EMPREINTE}@dev"),
        format!("dev@sha1:{REVISION}"),
    ] {
        let grappe = Grappe {
            revision_appliquee: appliquee.clone(),
            ..Grappe::favorable()
        };
        assert_ne!(
            reconcilier(&grappe),
            IssueReconciliation::Appliquee,
            "« {appliquee} »"
        );
    }
}

// ═════════════════════════════════════════════════════════════
// @security
// ═════════════════════════════════════════════════════════════

#[test]
fn security_kubectl_ne_recoit_que_path_et_le_kubeconfig() {
    let grappe = Grappe::favorable();
    reconcilier(&grappe);
    let appels = grappe.appels();
    assert!(!appels.is_empty());
    for appel in &appels {
        assert_eq!(appel.programme, "kubectl");
        let noms: Vec<&str> = appel.variables.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(noms, vec!["PATH", "KUBECONFIG"]);
        assert!(appel.arguments.iter().all(|a| !a.contains(KUBECONFIG)));
    }
}

#[test]
fn security_une_source_oci_n_est_jamais_traitee_comme_un_gitrepository() {
    let grappe = Grappe::favorable();
    reconcilier(&grappe);
    for arguments in grappe.arguments() {
        assert!(!arguments.contains(&"gitrepository".to_string()));
        assert!(arguments.iter().all(|a| !a.contains("\"commit\"")));
    }
}

#[test]
fn security_seule_l_empreinte_de_l_artefact_du_commit_est_epinglee() {
    let grappe = Grappe::favorable();
    reconcilier(&grappe);
    let epinglages: Vec<String> = grappe.patchs().into_iter().filter(|p| epingle(p)).collect();
    assert_eq!(epinglages.len(), 1, "un seul épinglage");
    let correctif: serde_json::Value = serde_json::from_str(&epinglages[0]).expect("JSON");
    assert_eq!(
        correctif,
        serde_json::json!({ "spec": { "ref": { "digest": EMPREINTE } } })
    );
}

#[test]
fn security_rien_n_est_pousse_dans_un_registre() {
    let grappe = Grappe::favorable();
    reconcilier(&grappe);
    for arguments in grappe.arguments() {
        let verbe = &arguments[2];
        assert!(
            ["patch", "annotate", "get"].contains(&verbe.as_str()),
            "verbe inattendu : {verbe}"
        );
    }
}

#[test]
fn security_la_source_ne_suit_jamais_dev_elle_vise_l_etiquette_du_commit() {
    // Écart à ADR-047 § 4 fermé (L.4c) : aucun geste ne rend la source à
    // l'étiquette du dépôt ; le premier correctif nomme le commit autorisé.
    for grappe in [
        Grappe::favorable(),
        Grappe {
            origine_source: format!("main@sha1:{AUTRE}"),
            ..Grappe::favorable()
        },
    ] {
        reconcilier(&grappe);
        let patchs = grappe.patchs();
        let premier: serde_json::Value = serde_json::from_str(&patchs[0]).expect("JSON");
        assert_eq!(
            premier,
            serde_json::json!({ "spec": { "ref": { "tag": REVISION, "digest": null } } })
        );
        for patch in &patchs {
            let correctif: serde_json::Value = serde_json::from_str(patch).expect("JSON");
            let reference = &correctif["spec"]["ref"];
            assert!(
                reference.get("digest") != Some(&serde_json::Value::Null)
                    || reference.get("tag").is_some(),
                "une empreinte levée sans étiquette de commit rendrait la source à `dev` : {patch}"
            );
            if let Some(etiquette) = reference.get("tag") {
                assert_eq!(etiquette, REVISION);
            }
        }
    }
}
