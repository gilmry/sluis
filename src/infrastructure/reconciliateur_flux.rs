//! Réconciliation par Flux de la seule révision nommée (ADR-047 § 4).
//!
//! **Par `kubectl`, pas par la CLI `flux`.** `kubectl` est déjà dans
//! l'allowlist des moteurs (`process::EXECUTABLES_AUTORISES`) ; `flux` n'y
//! est pas, et l'y ajouter élargirait ce que Sluis peut lancer. Ce que fait
//! `flux reconcile` se dit avec `kubectl` : poser l'annotation
//! `reconcile.fluxcd.io/requestedAt`, que les contrôleurs de Flux surveillent.
//!
//! Trois gestes, sur les seuls objets configurés pour l'application :
//!
//! 1. **épingler** le `GitRepository` sur le commit autorisé
//!    (`spec.ref.commit`), et sur rien d'autre ;
//! 2. **demander** la réconciliation de la source puis de la `Kustomization` ;
//! 3. **constater**, dans un délai borné, que la `Kustomization` a appliqué
//!    exactement ce commit (`status.lastAppliedRevision`, de la forme
//!    `<référence>@sha1:<commit>` ou `sha1:<commit>` en Flux 2).
//!
//! `kubectl` est lancé dans un environnement **vidé** : `PATH` fixe et
//! `KUBECONFIG`, rien d'autre. Le kubeconfig est un chemin lu par `kubectl`
//! seul ; Sluis n'en lit ni n'en affiche le contenu (ADR-047 § 5).
//!
//! **Non prouvé contre une grappe** : c'est l'objet de la story L.5. Le
//! terrain de Kongruenz sert ses applications par un `OCIRepository` poussé
//! par `flux push artifact` (ADR-014 de Kongruenz), que cet adaptateur ne
//! sait pas épingler : voir le registre `docs/bmad/attente-l4.md`.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::application::ports::{EnvironnementIsole, Executeur, Reconciliateur, SortieProcessus};
use crate::domain::{
    AppError, Application, CibleDeploiement, GenreSource, IssueReconciliation, ValeurSure,
};
use crate::infrastructure::process::PATH_TOFU;

/// Le seul programme lancé.
const KUBECTL: &str = "kubectl";

/// Annotation qui demande une réconciliation aux contrôleurs de Flux.
const ANNOTATION_RECONCILIATION: &str = "reconcile.fluxcd.io/requestedAt";

/// Intervalle entre deux lectures de l'état.
const INTERVALLE: Duration = Duration::from_secs(5);

/// Les objets Flux d'une application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjetsFlux {
    /// Le genre de la source, déclaré.
    pub genre: GenreSource,
    /// La source : `GitRepository` ou `OCIRepository`.
    pub source: ValeurSure,
    /// La `Kustomization`.
    pub kustomization: ValeurSure,
}

/// Fonction d'attente entre deux lectures, injectée pour les tests.
pub type Pause = Box<dyn Fn(Duration) + Send + Sync>;

/// Horloge en secondes depuis l'époque, injectée pour les tests : elle ne
/// sert qu'à rendre unique la demande de réconciliation.
pub type Instant = Box<dyn Fn() -> u64 + Send + Sync>;

/// Le réconciliateur par `kubectl`.
pub struct ReconciliateurFlux<E: Executeur> {
    executeur: E,
    environnement: EnvironnementIsole,
    espace: ValeurSure,
    objets: BTreeMap<Application, ObjetsFlux>,
    lectures: u32,
    pause: Pause,
    instant: Instant,
}

impl<E: Executeur> ReconciliateurFlux<E> {
    /// Construit le réconciliateur. `delai` borne l'attente du constat ; une
    /// lecture toutes les cinq secondes, une au moins.
    pub fn new(
        executeur: E,
        kubeconfig: String,
        espace: ValeurSure,
        objets: BTreeMap<Application, ObjetsFlux>,
        delai: Duration,
    ) -> Self {
        let lectures = u32::try_from(delai.as_secs() / INTERVALLE.as_secs())
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        Self {
            executeur,
            environnement: EnvironnementIsole {
                variables: vec![
                    ("PATH".to_string(), PATH_TOFU.to_string()),
                    ("KUBECONFIG".to_string(), kubeconfig),
                ],
            },
            espace,
            objets,
            lectures,
            pause: Box::new(std::thread::sleep),
            instant: Box::new(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            }),
        }
    }

    /// Remplace l'horloge (tests).
    pub fn avec_instant(mut self, instant: Instant) -> Self {
        self.instant = instant;
        self
    }

    /// Remplace l'attente (tests).
    pub fn avec_pause(mut self, pause: Pause) -> Self {
        self.pause = pause;
        self
    }

    /// Lance `kubectl --namespace <espace> <arguments>`, isolé.
    fn kubectl(&self, arguments: &[&str]) -> Result<SortieProcessus, AppError> {
        let mut tous = vec!["--namespace".to_string(), self.espace.valeur().to_string()];
        tous.extend(arguments.iter().map(|a| (*a).to_string()));
        self.executeur
            .executer_isole(KUBECTL, &tous, "/", &self.environnement)
    }

    /// Lit un champ de l'état d'un objet, vide si la lecture échoue.
    fn lire_etat(&self, genre: &str, nom: &ValeurSure, chemin: &str) -> Result<String, AppError> {
        let sortie = self.kubectl(&[
            "get",
            genre,
            nom.valeur(),
            "--output",
            &format!("jsonpath={{{chemin}}}"),
        ])?;
        Ok(if sortie.reussi() {
            sortie.sortie.trim().to_string()
        } else {
            String::new()
        })
    }
}

/// Vrai si la révision lue chez Flux est exactement `commit` : seule, ou
/// précédée de `sha1:` (et d'une référence `…@`).
fn est_la_revision(lue: &str, commit: &str) -> bool {
    lue == commit
        || lue
            .strip_suffix(commit)
            .is_some_and(|avant| avant == "sha1:" || avant.ends_with("@sha1:"))
}

impl<E: Executeur> Reconciliateur for ReconciliateurFlux<E> {
    fn reconcilier(&self, cible: &CibleDeploiement) -> Result<IssueReconciliation, AppError> {
        let objets =
            self.objets
                .get(&cible.application)
                .ok_or_else(|| AppError::Configuration {
                    detail: format!(
                        "[executant.applications.{}] : aucun objet Flux déclaré",
                        cible.application
                    ),
                })?;
        if objets.genre == GenreSource::Oci {
            return Ok(IssueReconciliation::Echouee);
        }
        let commit = cible.revision.texte();

        // 1. Épingler la source sur le seul commit autorisé.
        let correctif = serde_json::json!({ "spec": { "ref": { "commit": commit } } }).to_string();
        let epinglage = self.kubectl(&[
            "patch",
            "gitrepository",
            objets.source.valeur(),
            "--type",
            "merge",
            "--patch",
            &correctif,
        ])?;
        if !epinglage.reussi() {
            return Ok(IssueReconciliation::Echouee);
        }

        // 2. Demander la réconciliation, source puis Kustomization.
        let instant = (self.instant)();
        let annotation = format!("{ANNOTATION_RECONCILIATION}={instant}-{commit}");
        for (genre, nom) in [
            ("gitrepository", &objets.source),
            ("kustomization", &objets.kustomization),
        ] {
            let demande =
                self.kubectl(&["annotate", "--overwrite", genre, nom.valeur(), &annotation])?;
            if !demande.reussi() {
                return Ok(IssueReconciliation::Echouee);
            }
        }

        // 3. Constater, dans le délai.
        let mut source_a_la_revision = false;
        for lecture in 0..self.lectures {
            if lecture > 0 {
                (self.pause)(INTERVALLE);
            }
            let appliquee = self.lire_etat(
                "kustomization",
                &objets.kustomization,
                ".status.lastAppliedRevision",
            )?;
            if est_la_revision(&appliquee, commit) {
                return Ok(IssueReconciliation::Appliquee);
            }
            let source =
                self.lire_etat("gitrepository", &objets.source, ".status.artifact.revision")?;
            source_a_la_revision |= est_la_revision(&source, commit);
        }
        Ok(if source_a_la_revision {
            IssueReconciliation::Echouee
        } else {
            IssueReconciliation::RevisionIntrouvable
        })
    }
}
