//! Story L.4b — l'exécutant de bout en bout avec une source OCI et le juge v2
//! (ADR-048 ; ADR-047 § 4).
//!
//! Les adaptateurs réels du dépôt cible (`DepotCibleLocal`, donc le juge de
//! `sluis_verifier_depot`) et de Flux (`ReconciliateurFlux`, genre `oci`)
//! sont composés avec des doubles de Kongruenz et de `kubectl`. Aucune
//! grappe, aucun Kongruenz réel.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sluis::application::executant::{Executant, Issue};
use sluis::application::ports::{
    AccuseCompteRendu, EnvironnementIsole, Executeur, LectureDeploiements, RenduCompte,
    SortieProcessus,
};
use sluis::domain::{
    AppError, Application, AutorisationLue, CibleDeploiement, CompteRendu,
    EnvironnementDeploiement, EtatChaine, EtatDemande, GenreSource, HachageEntree,
    IdentifiantDemande, MotifEchec, Revision, Substrat, ValeurSure, VerificationChaine,
    VueDeploiement,
};
use sluis::infrastructure::depot_cible::DepotCibleLocal;
use sluis::infrastructure::reconciliateur_flux::{ObjetsFlux, ReconciliateurFlux};

const DEMANDE: &str = "0193b8a0-0000-7000-8000-000000000003";
const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";
const HACHAGE: &str = "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";
const EMPREINTE: &str = "sha256:6b0e3f0c1d2e3f405162738495a6b7c8d9e0f1a2b3c4d5e6f708192a3b4c5d6e";

fn demande() -> IdentifiantDemande {
    IdentifiantDemande::depuis_texte(DEMANDE).expect("uuid")
}

fn cible() -> CibleDeploiement {
    CibleDeploiement {
        application: Application::Taginy,
        revision: Revision::depuis_texte(REVISION).expect("révision"),
        environnement: EnvironnementDeploiement::Dev,
        substrat: Substrat::PosteK3d,
    }
}

// ── Kongruenz, doublé ────────────────────────────────────────

struct Kongruenz {
    rendus: Mutex<Vec<CompteRendu>>,
}

impl LectureDeploiements for Kongruenz {
    fn lire(&self, _: &IdentifiantDemande) -> Result<VueDeploiement, AppError> {
        VueDeploiement::new(
            demande(),
            EtatDemande::Autorisee,
            2,
            cible(),
            Some(
                AutorisationLue::new(cible(), 2, HachageEntree::depuis_texte(HACHAGE)?)
                    .expect("autorisation"),
            ),
            EtatChaine::Intacte,
        )
    }

    fn verifier_chaine(&self, _: &IdentifiantDemande) -> Result<VerificationChaine, AppError> {
        Ok(VerificationChaine {
            flux_id: demande(),
            resultat: EtatChaine::Intacte,
            entrees: 2,
            dernier_hash: Some(HachageEntree::depuis_texte(HACHAGE)?),
        })
    }
}

impl RenduCompte for Kongruenz {
    fn rendre(&self, compte_rendu: &CompteRendu) -> Result<AccuseCompteRendu, AppError> {
        self.rendus
            .lock()
            .expect("verrou")
            .push(compte_rendu.clone());
        Ok(AccuseCompteRendu { doublon: false })
    }
}

// ── La grappe, doublée : un OCIRepository à l'artefact du commit ──

#[derive(Clone, Default)]
struct Grappe {
    appels: Arc<Mutex<Vec<Vec<String>>>>,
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
        _: &str,
        arguments: &[String],
        _: &str,
        _: &EnvironnementIsole,
    ) -> Result<SortieProcessus, AppError> {
        let mut appels = self.appels.lock().expect("verrou");
        appels.push(arguments.to_vec());
        let derniere = |genre: &str| {
            appels
                .iter()
                .rev()
                .find(|a| a.contains(&"annotate".to_string()) && a.contains(&genre.to_string()))
                .and_then(|a| a.last())
                .and_then(|a| a.split_once('=').map(|(_, v)| v.to_string()))
                .unwrap_or_default()
        };
        let demande = derniere("ocirepository");
        let a: Vec<&str> = arguments.iter().map(String::as_str).collect();
        let sortie = if a.contains(&"get") && a.contains(&"ocirepository") {
            format!("{demande}|{REVISION}@{EMPREINTE}|main@sha1:{REVISION}")
        } else if a.contains(&"get") && a.contains(&"kustomization") {
            format!(
                "{}|True|{REVISION}@{EMPREINTE}|main@sha1:{REVISION}",
                derniere("kustomization")
            )
        } else {
            String::new()
        };
        Ok(SortieProcessus {
            code: 0,
            sortie,
            erreur: String::new(),
        })
    }
}

// ── Le dépôt cible, sur le disque, rangé selon la v2 ─────────

struct Depot(PathBuf);

impl Depot {
    fn v2(nom: &str) -> Self {
        let racine =
            std::env::temp_dir().join(format!("sluis-executant-oci-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        let depot = Self(racine);
        depot.ecrire("deploiement/versions.env", "FLUX_VERSION=v2.10.2\n");
        depot.ecrire(
            "deploiement/poste-k3d/flux-applications/kustomization.yaml",
            "apiVersion: kustomize.config.k8s.io/v1beta1\nkind: Kustomization\nresources:\n\
- sources.yaml\n- applications.yaml\n",
        );
        depot.ecrire(
            "deploiement/poste-k3d/flux-applications/sources.yaml",
            "apiVersion: source.toolkit.fluxcd.io/v1\nkind: OCIRepository\nmetadata:\n  \
name: applications\n  namespace: flux-system\nspec:\n  url: oci://registre/applications\n  \
ref:\n    tag: dev\n",
        );
        depot.ecrire(
            "deploiement/poste-k3d/flux-applications/applications.yaml",
            "apiVersion: kustomize.toolkit.fluxcd.io/v1\nkind: Kustomization\nmetadata:\n  \
name: application-taginy\n  namespace: flux-system\nspec:\n  \
path: ./applicatif/applications/taginy/poste-k3d-dev\n  sourceRef:\n    \
kind: OCIRepository\n    name: applications\n",
        );
        depot.ecrire(
            "deploiement/applicatif/applications/taginy/poste-k3d-dev/kustomization.yaml",
            "resources: []\n",
        );
        depot.ecrire(".git/HEAD", &format!("{REVISION}\n"));
        depot
    }

    fn ecrire(&self, relatif: &str, contenu: &str) {
        let chemin = self.0.join(relatif);
        std::fs::create_dir_all(chemin.parent().expect("parent")).expect("création");
        std::fs::write(chemin, contenu).expect("écriture");
    }
}

impl Drop for Depot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn traiter(depot: &Depot, grappe: &Grappe) -> (Issue, Vec<CompteRendu>) {
    let kongruenz = Kongruenz {
        rendus: Mutex::new(Vec::new()),
    };
    let juge = DepotCibleLocal::new(
        BTreeMap::from([(Application::Taginy, depot.0.clone())]),
        Vec::new(),
    );
    let reconciliateur = ReconciliateurFlux::new(
        grappe.clone(),
        "/kubeconfig".to_string(),
        ValeurSure::new("flux-system").expect("espace"),
        BTreeMap::from([(
            Application::Taginy,
            ObjetsFlux {
                genre: GenreSource::Oci,
                source: ValeurSure::new("applications").expect("nom"),
                kustomization: ValeurSure::new("application-taginy").expect("nom"),
            },
        )]),
        Duration::from_secs(15),
    )
    .avec_pause(Box::new(|_| {}));
    let issue = Executant {
        lecture: &kongruenz,
        rendu: &kongruenz,
        depot: &juge,
        reconciliateur: &reconciliateur,
        substrat: Substrat::PosteK3d,
    }
    .traiter(&demande())
    .expect("issue");
    let rendus = kongruenz.rendus.lock().expect("verrou").clone();
    (issue, rendus)
}

// ═════════════════════════════════════════════════════════════
// @happy
// ═════════════════════════════════════════════════════════════

#[test]
fn happy_une_demande_consentie_sur_un_depot_v2_epingle_l_artefact_et_rend_l_application() {
    let depot = Depot::v2("happy");
    let grappe = Grappe::default();
    let (issue, rendus) = traiter(&depot, &grappe);
    let attendu = CompteRendu::Application {
        demande_id: demande(),
        revision: Revision::depuis_texte(REVISION).expect("révision"),
        substrat: Substrat::PosteK3d,
    };
    assert_eq!(
        issue,
        Issue::Rendu {
            compte_rendu: attendu.clone(),
            doublon: false
        }
    );
    assert_eq!(rendus, vec![attendu]);
    let appels = grappe.appels.lock().expect("verrou").clone();
    assert!(appels.iter().any(
        |a| a.last().is_some_and(|p| p.contains(EMPREINTE)) && a.contains(&"patch".to_string())
    ));
}

// ═════════════════════════════════════════════════════════════
// @negative
// ═════════════════════════════════════════════════════════════

#[test]
fn negative_un_depot_v2_non_conforme_rend_depot_non_conforme_sans_toucher_la_grappe() {
    let depot = Depot::v2("non-conforme");
    std::fs::remove_file(depot.0.join("deploiement/versions.env")).expect("suppression");
    let grappe = Grappe::default();
    let (_, rendus) = traiter(&depot, &grappe);
    assert_eq!(
        rendus,
        vec![CompteRendu::Echec {
            demande_id: demande(),
            substrat: Substrat::PosteK3d,
            motif: MotifEchec::DepotNonConforme,
        }]
    );
    assert!(grappe.appels.lock().expect("verrou").is_empty());
}

// ═════════════════════════════════════════════════════════════
// @security
// ═════════════════════════════════════════════════════════════

#[test]
fn security_un_depot_qui_porte_les_deux_marqueurs_est_refuse_sans_toucher_la_grappe() {
    let depot = Depot::v2("ambigu");
    depot.ecrire(".github/workflows/tier1-apply.yml", "name: tier1\n");
    let grappe = Grappe::default();
    let (_, rendus) = traiter(&depot, &grappe);
    assert!(matches!(
        rendus.as_slice(),
        [CompteRendu::Echec {
            motif: MotifEchec::DepotNonConforme,
            ..
        }]
    ));
    assert!(grappe.appels.lock().expect("verrou").is_empty());
}
