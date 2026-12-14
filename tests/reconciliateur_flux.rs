//! Story L.4 — le réconciliateur Flux de l'exécutant (ADR-047 § 4).
//!
//! **Aucune grappe** : `kubectl` est remplacé par un exécuteur double qui
//! répond selon les arguments reçus et garde chaque appel. L'adaptateur réel
//! contre une grappe k3d est l'objet de la story L.5.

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
const KUBECONFIG: &str = "/chemin/du/kubeconfig-de-l-executant";

/// Un appel reçu par le double.
#[derive(Debug, Clone)]
struct Appel {
    programme: String,
    arguments: Vec<String>,
    variables: Vec<(String, String)>,
    isole: bool,
}

type Reponse = Arc<dyn Fn(&[String]) -> SortieProcessus + Send + Sync>;

#[derive(Clone)]
struct ExecuteurDouble {
    reponse: Reponse,
    appels: Arc<Mutex<Vec<Appel>>>,
}

impl ExecuteurDouble {
    fn new(reponse: impl Fn(&[String]) -> SortieProcessus + Send + Sync + 'static) -> Self {
        Self {
            reponse: Arc::new(reponse),
            appels: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn appels(&self) -> Vec<Appel> {
        self.appels.lock().expect("verrou").clone()
    }
}

impl Executeur for ExecuteurDouble {
    fn executer(
        &self,
        programme: &str,
        arguments: &[String],
        _: Option<&str>,
    ) -> Result<SortieProcessus, AppError> {
        self.appels.lock().expect("verrou").push(Appel {
            programme: programme.to_string(),
            arguments: arguments.to_vec(),
            variables: Vec::new(),
            isole: false,
        });
        Ok((self.reponse)(arguments))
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
            isole: true,
        });
        Ok((self.reponse)(arguments))
    }
}

fn sortie(code: i32, texte: &str) -> SortieProcessus {
    SortieProcessus {
        code,
        sortie: texte.to_string(),
        erreur: String::new(),
    }
}

/// Une grappe simulée : la source rend `source`, la Kustomization `appliquee`.
fn grappe(source: &'static str, appliquee: &'static str) -> ExecuteurDouble {
    ExecuteurDouble::new(move |arguments| {
        let a: Vec<&str> = arguments.iter().map(String::as_str).collect();
        if a.contains(&"get") && a.contains(&"gitrepository") {
            sortie(0, source)
        } else if a.contains(&"get") && a.contains(&"kustomization") {
            sortie(0, appliquee)
        } else {
            sortie(0, "")
        }
    })
}

fn cible(application: Application) -> CibleDeploiement {
    CibleDeploiement {
        application,
        revision: Revision::depuis_texte(REVISION).expect("révision"),
        environnement: EnvironnementDeploiement::Dev,
        substrat: Substrat::PosteK3d,
    }
}

fn reconciliateur(
    executeur: ExecuteurDouble,
    pauses: Arc<Mutex<u32>>,
) -> ReconciliateurFlux<ExecuteurDouble> {
    let mut objets = BTreeMap::new();
    objets.insert(
        Application::Taginy,
        ObjetsFlux {
            genre: GenreSource::Git,
            source: ValeurSure::new("taginy").expect("nom"),
            kustomization: ValeurSure::new("application-taginy").expect("nom"),
        },
    );
    ReconciliateurFlux::new(
        executeur,
        KUBECONFIG.to_string(),
        ValeurSure::new("flux-system").expect("espace"),
        objets,
        Duration::from_secs(15),
    )
    .avec_pause(Box::new(move |_| *pauses.lock().expect("verrou") += 1))
}

fn reconcilier(executeur: &ExecuteurDouble) -> Result<IssueReconciliation, AppError> {
    reconciliateur(executeur.clone(), Arc::new(Mutex::new(0)))
        .reconcilier(&cible(Application::Taginy))
}

fn appliquee() -> &'static str {
    // Forme d'une révision de Flux 2 : « <référence>@sha1:<commit> ».
    "main@sha1:3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39"
}

// ═════════════════════════════════════════════════════════════
// @happy
// ═════════════════════════════════════════════════════════════

#[test]
fn happy_la_revision_nommee_est_epinglee_reconciliee_puis_constatee() {
    let executeur = grappe(appliquee(), appliquee());
    assert_eq!(
        reconcilier(&executeur).expect("issue"),
        IssueReconciliation::Appliquee
    );

    let appels = executeur.appels();
    let patch = appels
        .iter()
        .find(|a| a.arguments.contains(&"patch".to_string()))
        .expect("la source est épinglée");
    assert!(patch.arguments.contains(&"gitrepository".to_string()));
    assert!(patch.arguments.contains(&"taginy".to_string()));
    let correctif = patch.arguments.last().expect("correctif");
    let correctif: serde_json::Value = serde_json::from_str(correctif).expect("JSON");
    assert_eq!(correctif["spec"]["ref"]["commit"], REVISION);

    for objet in ["gitrepository", "kustomization"] {
        assert!(
            appels
                .iter()
                .any(|a| a.arguments.contains(&"annotate".to_string())
                    && a.arguments.contains(&objet.to_string())
                    && a.arguments
                        .iter()
                        .any(|x| x.starts_with("reconcile.fluxcd.io/requestedAt="))),
            "réconciliation demandée sur {objet}"
        );
    }
    assert!(appels.iter().all(|a| a
        .arguments
        .windows(2)
        .any(|w| w == ["--namespace", "flux-system"])));
}

#[test]
fn happy_une_revision_sans_reference_est_reconnue() {
    let executeur = grappe(
        "sha1:3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
        "sha1:3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
    );
    assert_eq!(
        reconcilier(&executeur).expect("issue"),
        IssueReconciliation::Appliquee
    );
}

// ═════════════════════════════════════════════════════════════
// @negative
// ═════════════════════════════════════════════════════════════

#[test]
fn negative_un_epinglage_refuse_par_la_grappe_est_un_echec_sans_suite() {
    let executeur = ExecuteurDouble::new(|arguments| {
        if arguments.contains(&"patch".to_string()) {
            sortie(1, "")
        } else {
            sortie(0, appliquee())
        }
    });
    assert_eq!(
        reconcilier(&executeur).expect("issue"),
        IssueReconciliation::Echouee
    );
    assert_eq!(
        executeur.appels().len(),
        1,
        "rien après un épinglage refusé"
    );
}

#[test]
fn negative_une_kustomization_qui_n_applique_pas_la_revision_est_un_echec() {
    let pauses = Arc::new(Mutex::new(0));
    let executeur = grappe(
        appliquee(),
        "main@sha1:0000000000000000000000000000000000000001",
    );
    let issue = reconciliateur(executeur, Arc::clone(&pauses))
        .reconcilier(&cible(Application::Taginy))
        .expect("issue");
    assert_eq!(issue, IssueReconciliation::Echouee);
    assert!(
        *pauses.lock().expect("verrou") >= 1,
        "l'attente est bornée, pas nulle"
    );
}

#[test]
fn negative_une_source_qui_ne_trouve_pas_la_revision_rend_revision_introuvable() {
    let executeur = grappe("main@sha1:0000000000000000000000000000000000000001", "");
    assert_eq!(
        reconcilier(&executeur).expect("issue"),
        IssueReconciliation::RevisionIntrouvable
    );
}

#[test]
fn negative_une_application_sans_objets_flux_est_refusee_avant_tout_appel() {
    let executeur = grappe(appliquee(), appliquee());
    let resultat = reconciliateur(executeur.clone(), Arc::new(Mutex::new(0)))
        .reconcilier(&cible(Application::Carnet));
    assert!(matches!(resultat, Err(AppError::Configuration { .. })));
    assert!(executeur.appels().is_empty());
}

// ═════════════════════════════════════════════════════════════
// @edge
// ═════════════════════════════════════════════════════════════

#[test]
fn edge_l_attente_est_bornee_par_le_delai() {
    let pauses = Arc::new(Mutex::new(0));
    let executeur = grappe(appliquee(), "");
    let _ = reconciliateur(executeur.clone(), Arc::clone(&pauses))
        .reconcilier(&cible(Application::Taginy));
    // 15 s de délai, une lecture toutes les 5 s : quatre lectures au plus.
    let lectures = executeur
        .appels()
        .iter()
        .filter(|a| {
            a.arguments.contains(&"kustomization".to_string())
                && a.arguments.contains(&"get".to_string())
        })
        .count();
    assert!((1..=4).contains(&lectures), "{lectures} lectures");
    assert!(*pauses.lock().expect("verrou") <= 3);
}

#[test]
fn edge_une_revision_qui_ne_fait_que_commencer_par_le_commit_n_est_pas_la_bonne() {
    for lue in [
        "main@sha1:3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39ff",
        "main@sha1:3f2a9c1e",
        "main@3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39x",
        "",
    ] {
        let executeur = ExecuteurDouble::new(move |arguments| {
            if arguments.contains(&"get".to_string()) {
                sortie(0, lue)
            } else {
                sortie(0, "")
            }
        });
        assert_ne!(
            reconcilier(&executeur).expect("issue"),
            IssueReconciliation::Appliquee,
            "« {lue} » n'est pas la révision {REVISION}"
        );
    }
}

// ═════════════════════════════════════════════════════════════
// @security
// ═════════════════════════════════════════════════════════════

#[test]
fn security_kubectl_ne_recoit_que_path_et_le_kubeconfig() {
    let executeur = grappe(appliquee(), appliquee());
    reconcilier(&executeur).expect("issue");
    let appels = executeur.appels();
    assert!(!appels.is_empty());
    for appel in &appels {
        assert_eq!(appel.programme, "kubectl");
        assert!(appel.isole, "kubectl est lancé dans un environnement vidé");
        let noms: Vec<&str> = appel.variables.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(noms, vec!["PATH", "KUBECONFIG"]);
        assert!(
            appel.arguments.iter().all(|a| !a.contains(KUBECONFIG)),
            "le kubeconfig ne passe pas en argument"
        );
    }
}

#[test]
fn security_seule_la_revision_de_la_cible_est_epinglee() {
    let executeur = grappe(appliquee(), appliquee());
    reconcilier(&executeur).expect("issue");
    let patchs: Vec<Appel> = executeur
        .appels()
        .into_iter()
        .filter(|a| a.arguments.contains(&"patch".to_string()))
        .collect();
    assert_eq!(patchs.len(), 1, "un seul épinglage");
    assert!(!patchs[0].arguments.iter().any(|a| a.contains(AUTRE)));
    assert!(patchs[0].arguments.iter().any(|a| a.contains(REVISION)));
}
