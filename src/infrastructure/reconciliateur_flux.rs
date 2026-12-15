//! Réconciliation par Flux de la seule révision nommée (ADR-047 § 4 ;
//! ADR-048, point 6).
//!
//! **Par `kubectl`, pas par la CLI `flux`.** `kubectl` est déjà dans
//! l'allowlist des moteurs (`process::EXECUTABLES_AUTORISES`) ; `flux` n'y
//! est pas, et l'y ajouter élargirait ce que Sluis peut lancer. Ce que fait
//! `flux reconcile` se dit avec `kubectl` : poser l'annotation
//! `reconcile.fluxcd.io/requestedAt`, que les contrôleurs de Flux surveillent.
//!
//! Le genre de la source est **déclaré** dans la configuration
//! (`genre_source`), jamais deviné. Sur les seuls objets configurés pour
//! l'application :
//!
//! - **`git`** (L.4) : épingler le `GitRepository` sur le commit autorisé
//!   (`spec.ref.commit`), demander la réconciliation de la source puis de la
//!   `Kustomization`, constater dans un délai borné que
//!   `status.lastAppliedRevision` est ce commit (`<référence>@sha1:<commit>`
//!   ou `sha1:<commit>`).
//! - **`oci`** (L.4b, L.4c) : viser l'étiquette du commit autorisé
//!   (`spec.ref.tag`, que le harnais de Kongruenz pousse pour chaque commit
//!   propre) en levant, dans le même geste, un épinglage précédent
//!   (`spec.ref.digest` retiré) : la source ne suit jamais l'étiquette `dev`
//!   (écart à ADR-047 § 4 fermé, décision du PO du 2026-12-15). Demander
//!   la réconciliation, attendre que la source ait **traité cette demande**
//!   (`status.lastHandledReconcileAt`), n'épingler l'empreinte de l'artefact
//!   (`spec.ref.digest`) que si son origine (`org.opencontainers.image.revision`,
//!   écrite par `flux push artifact --revision`) est le commit autorisé, puis
//!   constater que la `Kustomization` a traité la demande, est `Ready`, et a
//!   appliqué cette empreinte et cette origine (`lastHandledReconcileAt`,
//!   `lastAppliedRevision`, `lastAppliedOriginRevision`). Rien
//!   n'est poussé dans un registre : la publication reste au harnais de
//!   Kongruenz.
//!
//! Le délai borne l'ensemble : en `oci`, les lectures de la source et de la
//! `Kustomization` se partagent le même nombre de lectures.
//!
//! `kubectl` est lancé dans un environnement **vidé** : `PATH` fixe et
//! `KUBECONFIG`, rien d'autre. Le kubeconfig est un chemin lu par `kubectl`
//! seul ; Sluis n'en lit ni n'en affiche le contenu (ADR-047 § 5).
//!
//! **Non prouvé contre une grappe** : c'est l'objet de la story L.5. Les
//! formes des révisions viennent de la documentation embarquée de Flux
//! v2.10.2 (`domain::source_flux`) ; registres `docs/bmad/attente-l4.md` et
//! `docs/bmad/attente-l4b.md`.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::application::ports::{EnvironnementIsole, Executeur, Reconciliateur, SortieProcessus};
use crate::domain::{
    artefact_applique, empreinte_de_revision_oci, est_le_commit, AppError, Application,
    CibleDeploiement, GenreSource, IssueReconciliation, ValeurSure,
};
use crate::infrastructure::process::PATH_TOFU;

/// Le seul programme lancé.
const KUBECTL: &str = "kubectl";

/// Annotation qui demande une réconciliation aux contrôleurs de Flux.
const ANNOTATION_RECONCILIATION: &str = "reconcile.fluxcd.io/requestedAt";

/// Ce que l'on lit d'un `OCIRepository`, d'un seul tenant : la dernière
/// demande traitée, la révision de l'artefact et son origine (annotation
/// `org.opencontainers.image.revision`). Les points de l'annotation sont
/// échappés pour jsonpath (à confirmer en grappe, L.5).
const JSONPATH_SOURCE_OCI: &str = r"{.status.lastHandledReconcileAt}|{.status.artifact.revision}|{.status.artifact.metadata.org\.opencontainers\.image\.revision}";

/// Ce que l'on lit d'une `Kustomization` servie par un `OCIRepository`, d'un
/// seul tenant : la dernière demande traitée, la condition `Ready`, la
/// révision appliquée et son origine. Sans la demande traitée, un artefact
/// appliqué avant le consentement passerait pour le constat.
const JSONPATH_APPLIQUEE_OCI: &str = r#"{.status.lastHandledReconcileAt}|{.status.conditions[?(@.type=="Ready")].status}|{.status.lastAppliedRevision}|{.status.lastAppliedOriginRevision}"#;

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
        self.lire_brut(genre, nom, &format!("{{{chemin}}}"))
    }

    /// Lit l'état d'un objet selon un gabarit jsonpath, vide si la lecture
    /// échoue.
    fn lire_brut(&self, genre: &str, nom: &ValeurSure, gabarit: &str) -> Result<String, AppError> {
        let sortie = self.kubectl(&[
            "get",
            genre,
            nom.valeur(),
            "--output",
            &format!("jsonpath={gabarit}"),
        ])?;
        Ok(if sortie.reussi() {
            sortie.sortie.trim().to_string()
        } else {
            String::new()
        })
    }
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
        match objets.genre {
            GenreSource::Git => self.reconcilier_git(objets, cible),
            GenreSource::Oci => self.reconcilier_oci(objets, cible),
        }
    }
}

impl<E: Executeur> ReconciliateurFlux<E> {
    /// `GitRepository` (L.4) : épingler `spec.ref.commit`.
    fn reconcilier_git(
        &self,
        objets: &ObjetsFlux,
        cible: &CibleDeploiement,
    ) -> Result<IssueReconciliation, AppError> {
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
            if est_le_commit(&appliquee, &cible.revision) {
                return Ok(IssueReconciliation::Appliquee);
            }
            let source =
                self.lire_etat("gitrepository", &objets.source, ".status.artifact.revision")?;
            source_a_la_revision |= est_le_commit(&source, &cible.revision);
        }
        Ok(if source_a_la_revision {
            IssueReconciliation::Echouee
        } else {
            IssueReconciliation::RevisionIntrouvable
        })
    }

    /// `OCIRepository` (L.4b, ADR-048 point 6, précision L.4c) : viser
    /// l'étiquette du commit autorisé, puis épingler l'empreinte de
    /// l'artefact dont l'origine est ce commit. Rien n'est poussé :
    /// l'artefact et son étiquette sont publiés par le harnais de Kongruenz.
    fn reconcilier_oci(
        &self,
        objets: &ObjetsFlux,
        cible: &CibleDeploiement,
    ) -> Result<IssueReconciliation, AppError> {
        let commit = &cible.revision;
        let source = &objets.source;

        // 1. Viser l'étiquette du commit autorisé et lever, dans le même
        //    correctif, un épinglage précédent : la source ne revient jamais
        //    à l'étiquette que déclare le dépôt (`dev`). Une étiquette absente
        //    du registre laisse le dernier artefact appliqué en place.
        let visee =
            serde_json::json!({ "spec": { "ref": { "tag": commit.texte(), "digest": null } } })
                .to_string();
        if !self.corriger("ocirepository", source, &visee)? {
            return Ok(IssueReconciliation::Echouee);
        }

        // 2. Demander la réconciliation de la source.
        let demande = format!("{}-{}", (self.instant)(), commit.texte());
        if !self.demander("ocirepository", source, &demande)? {
            return Ok(IssueReconciliation::Echouee);
        }

        // 3. Attendre que la source ait traité cette demande, et lire d'un
        //    seul tenant l'artefact et son origine.
        let mut restantes = self.lectures;
        let mut empreinte = None;
        while restantes > 0 && empreinte.is_none() {
            if restantes < self.lectures {
                (self.pause)(INTERVALLE);
            }
            restantes -= 1;
            let lu = self.lire_brut("ocirepository", source, JSONPATH_SOURCE_OCI)?;
            let mut champs = lu.splitn(3, '|');
            let (traitee, revision, origine) = (
                champs.next().unwrap_or_default(),
                champs.next().unwrap_or_default(),
                champs.next().unwrap_or_default(),
            );
            if traitee != demande || !est_le_commit(origine, commit) {
                continue;
            }
            match empreinte_de_revision_oci(revision) {
                Some(lue) => empreinte = Some(lue),
                None => return Ok(IssueReconciliation::Echouee),
            }
        }
        let Some(empreinte) = empreinte else {
            return Ok(IssueReconciliation::RevisionIntrouvable);
        };

        // 4. Épingler cette empreinte, et rien d'autre.
        let epinglage =
            serde_json::json!({ "spec": { "ref": { "digest": empreinte.texte() } } }).to_string();
        if !self.corriger("ocirepository", source, &epinglage)? {
            return Ok(IssueReconciliation::Echouee);
        }

        // 5. Demander la réconciliation, source puis Kustomization.
        let demande = format!("{demande}-epingle");
        for (genre, nom) in [
            ("ocirepository", source),
            ("kustomization", &objets.kustomization),
        ] {
            if !self.demander(genre, nom, &demande)? {
                return Ok(IssueReconciliation::Echouee);
            }
        }

        // 6. Constater, dans le délai restant (une lecture au moins).
        for lecture in 0..restantes.max(1) {
            if lecture > 0 {
                (self.pause)(INTERVALLE);
            }
            let lu = self.lire_brut(
                "kustomization",
                &objets.kustomization,
                JSONPATH_APPLIQUEE_OCI,
            )?;
            let mut champs = lu.splitn(4, '|');
            let (traitee, prete, appliquee, origine) = (
                champs.next().unwrap_or_default(),
                champs.next().unwrap_or_default(),
                champs.next().unwrap_or_default(),
                champs.next().unwrap_or_default(),
            );
            if traitee == demande
                && prete == "True"
                && artefact_applique(appliquee, origine, &empreinte, commit)
            {
                return Ok(IssueReconciliation::Appliquee);
            }
        }
        Ok(IssueReconciliation::Echouee)
    }

    /// `kubectl patch <genre> <nom> --type merge --patch <correctif>`.
    fn corriger(&self, genre: &str, nom: &ValeurSure, correctif: &str) -> Result<bool, AppError> {
        Ok(self
            .kubectl(&[
                "patch",
                genre,
                nom.valeur(),
                "--type",
                "merge",
                "--patch",
                correctif,
            ])?
            .reussi())
    }

    /// Pose la demande de réconciliation que surveillent les contrôleurs.
    fn demander(&self, genre: &str, nom: &ValeurSure, demande: &str) -> Result<bool, AppError> {
        let annotation = format!("{ANNOTATION_RECONCILIATION}={demande}");
        Ok(self
            .kubectl(&["annotate", "--overwrite", genre, nom.valeur(), &annotation])?
            .reussi())
    }
}
