//! Story L.4 — le dépôt cible jugé par l'exécutant, à la révision autorisée
//! (ADR-034 ; ADR-047 § 4).
//!
//! Le juge est celui de `sluis_verifier_depot` : un dépôt qu'il dirait
//! conforme est un dépôt que l'exécutant admet, et réciproquement.

use std::collections::BTreeMap;
use std::path::PathBuf;

use sluis::application::ports::VerificateurDepotCible;
use sluis::domain::{
    AppError, Application, CibleDeploiement, EnvironnementDeploiement, EtatDepot, Revision,
    Substrat,
};
use sluis::infrastructure::depot_cible::DepotCibleLocal;

const GABARIT: &str = include_str!("../.github/workflows/tier1-apply.yml.example");
const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";
const AUTRE: &str = "0000000000000000000000000000000000000001";
const AWS: &str = "registry.opentofu.org/hashicorp/aws";

const CHARGE: &str = "topologie: vps\nmodule: monosite/vps/bac-a-sable/terraform\n\
sortie_adresse: vps_ip\nchemin: /api/sante\ncible:\n  requetes_par_seconde: 200\n  \
p99_millisecondes: 300\nbornes:\n  ttl_secondes: 3600\n  plafond_depense: 20\n";

const VERROU: &str = "provider \"registry.opentofu.org/hashicorp/aws\" {\n  \
version     = \"5.0.0\"\n  hashes = [\"h1:abc=\"]\n}\n";

/// Un dépôt cible conforme au contrat v1, à `HEAD` = `REVISION`.
struct Depot(PathBuf);

impl Depot {
    fn conforme(nom: &str) -> Self {
        let racine = std::env::temp_dir().join(format!(
            "sluis-executant-depot-{nom}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&racine);
        let depot = Self(racine);
        depot.ecrire("infrastructure/_shared/charge.yaml", CHARGE);
        depot.ecrire(
            "infrastructure/monosite/vps/staging/main.tf",
            "terraform {}\n",
        );
        depot.ecrire(
            "infrastructure/monosite/vps/staging/.terraform.lock.hcl",
            VERROU,
        );
        depot.ecrire(".github/workflows/tier1-apply.yml", GABARIT);
        depot.ecrire(".git/HEAD", &format!("{REVISION}\n"));
        depot
    }

    fn ecrire(&self, relatif: &str, contenu: &str) {
        let chemin = self.0.join(relatif);
        std::fs::create_dir_all(chemin.parent().expect("parent")).expect("création");
        std::fs::write(chemin, contenu).expect("écriture");
    }

    fn retirer(&self, relatif: &str) {
        std::fs::remove_file(self.0.join(relatif)).expect("suppression");
    }

    fn juge(&self) -> DepotCibleLocal {
        let mut depots = BTreeMap::new();
        depots.insert(Application::Taginy, self.0.clone());
        DepotCibleLocal::new(depots, vec![AWS.to_string()])
    }
}

impl Drop for Depot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cible(application: Application, revision: &str) -> CibleDeploiement {
    CibleDeploiement {
        application,
        revision: Revision::depuis_texte(revision).expect("révision"),
        environnement: EnvironnementDeploiement::Dev,
        substrat: Substrat::PosteK3d,
    }
}

// ── @happy ───────────────────────────────────────────────────

#[test]
fn happy_un_depot_conforme_a_la_revision_autorisee_est_admis() {
    let depot = Depot::conforme("admis");
    assert_eq!(
        depot
            .juge()
            .verifier(&cible(Application::Taginy, REVISION))
            .expect("état"),
        EtatDepot::Conforme
    );
}

#[test]
fn happy_une_branche_qui_pointe_la_revision_est_admise() {
    let depot = Depot::conforme("branche");
    depot.ecrire(".git/HEAD", "ref: refs/heads/main\n");
    depot.ecrire(".git/refs/heads/main", &format!("{REVISION}\n"));
    assert_eq!(
        depot
            .juge()
            .verifier(&cible(Application::Taginy, REVISION))
            .expect("état"),
        EtatDepot::Conforme
    );
}

// ── @negative ────────────────────────────────────────────────

#[test]
fn negative_un_depot_a_une_autre_revision_rend_revision_absente() {
    let depot = Depot::conforme("autre-revision");
    assert_eq!(
        depot
            .juge()
            .verifier(&cible(Application::Taginy, AUTRE))
            .expect("état"),
        EtatDepot::RevisionAbsente
    );
}

#[test]
fn negative_un_depot_sans_charge_declaree_est_non_conforme() {
    let depot = Depot::conforme("sans-charge");
    depot.retirer("infrastructure/_shared/charge.yaml");
    assert_eq!(
        depot
            .juge()
            .verifier(&cible(Application::Taginy, REVISION))
            .expect("état"),
        EtatDepot::NonConforme
    );
}

#[test]
fn negative_une_application_sans_depot_configure_est_une_erreur() {
    let depot = Depot::conforme("non-configuree");
    assert!(matches!(
        depot.juge().verifier(&cible(Application::Carnet, REVISION)),
        Err(AppError::Configuration { .. })
    ));
}

// ── @edge ────────────────────────────────────────────────────

#[test]
fn edge_une_copie_sans_git_n_est_a_aucune_revision() {
    let depot = Depot::conforme("sans-git");
    std::fs::remove_dir_all(depot.0.join(".git")).expect("suppression");
    assert_eq!(
        depot
            .juge()
            .verifier(&cible(Application::Taginy, REVISION))
            .expect("état"),
        EtatDepot::RevisionAbsente
    );
}

// ── @security ────────────────────────────────────────────────

#[test]
fn security_un_depot_au_format_deploiement_incomplet_est_non_conforme_au_contrat_v2() {
    // Le cas constaté le 2026-12-12 (ADR-047, précision 5) : `deploiement/`
    // sans `infrastructure/` ni workflow de Tier 1. Depuis L.4b, un tel dépôt
    // est jugé selon la v2 (ADR-048) ; sans fichier des versions ni cellule
    // Flux, l'exécutant le refuse encore.
    let racine = std::env::temp_dir().join(format!(
        "sluis-executant-depot-format-deploiement-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&racine);
    let depot = Depot(racine);
    depot.ecrire("deploiement/kustomization.yaml", "resources: []\n");
    depot.ecrire(".git/HEAD", &format!("{REVISION}\n"));
    assert_eq!(
        depot
            .juge()
            .verifier(&cible(Application::Taginy, REVISION))
            .expect("état"),
        EtatDepot::NonConforme
    );
}
