//! Story L.4b — le juge du contrat du dépôt cible v2 (ADR-048).
//!
//! Deux étages. Le juge pur du domaine, sur un arbre en mémoire : un dépôt
//! conforme rangé comme Kongruenz, puis chaque exigence retirée une à une,
//! qui doit rougir sous sa règle. Puis l'aiguillage réel, sur le disque, par
//! `sluis_verifier_depot` : un dépôt v1 reste jugé v1, un dépôt ambigu est
//! refusé, un lien qui sort du dépôt n'est jamais lu.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::{json, Value};
use sluis::domain::contrat_depot_v2::regles;
use sluis::domain::{
    discriminer, juger_depot_v2, LecteurArbre, VerdictDepot, VersionJugee, VERSION_CONTRAT_DEPOT,
    VERSION_CONTRAT_DEPOT_V2,
};
use sluis::infrastructure::mcp::outils_lecture::OutilVerifierDepot;
use sluis::infrastructure::mcp::Outil;

// ── L'arbre en mémoire ───────────────────────────────────────

#[derive(Clone, Default)]
struct Arbre {
    fichiers: BTreeMap<String, String>,
    /// Entrées qui existent mais que l'adaptateur refuse (lien sortant).
    refuses: BTreeSet<String>,
}

impl Arbre {
    fn avec(mut self, chemin: &str, contenu: &str) -> Self {
        self.fichiers
            .insert(chemin.to_string(), contenu.to_string());
        self
    }

    fn sans(mut self, chemin: &str) -> Self {
        assert!(
            self.fichiers.remove(chemin).is_some(),
            "{chemin} absent de l'arbre de test"
        );
        self
    }

    fn dossiers(&self) -> BTreeSet<String> {
        let mut dossiers = BTreeSet::new();
        for chemin in self.fichiers.keys() {
            let mut parties: Vec<&str> = chemin.split('/').collect();
            parties.pop();
            while !parties.is_empty() {
                dossiers.insert(parties.join("/"));
                parties.pop();
            }
        }
        dossiers
    }
}

impl LecteurArbre for Arbre {
    fn existe(&self, chemin: &str) -> bool {
        self.fichiers.contains_key(chemin)
            || self.dossiers().contains(chemin)
            || self.refuses.contains(chemin)
    }
    fn est_dossier(&self, chemin: &str) -> bool {
        self.dossiers().contains(chemin)
    }
    fn est_fichier(&self, chemin: &str) -> bool {
        self.fichiers.contains_key(chemin)
    }
    fn sous_dossiers(&self, chemin: &str) -> Vec<String> {
        let prefixe = format!("{chemin}/");
        let mut noms: Vec<String> = self
            .dossiers()
            .into_iter()
            .filter_map(|d| d.strip_prefix(&prefixe).map(str::to_string))
            .filter(|reste| !reste.contains('/') && !reste.starts_with('.'))
            .collect();
        noms.sort();
        noms
    }
    fn lire(&self, chemin: &str) -> Result<String, String> {
        if self.refuses.contains(chemin) {
            return Err("lien qui sort du dépôt".to_string());
        }
        self.fichiers
            .get(chemin)
            .cloned()
            .ok_or_else(|| "absent".to_string())
    }
}

// ── Un dépôt conforme, rangé comme Kongruenz ─────────────────

const CELLULE: &str = "deploiement/poste-k3d/flux-applications";

const VERSIONS: &str = "# Versions épinglées (ADR-046 § 1).\n\
K3D_VERSION=v5.9.0\n\
\n\
FLUX_VERSION=v2.10.2\n\
FLUX_COMPOSANTS=source-controller,kustomize-controller\n";

const KUSTOMIZATION: &str = "# Amorce Flux des applications.\n\
apiVersion: kustomize.config.k8s.io/v1beta1\n\
kind: Kustomization\n\
resources:\n\
- sources.yaml\n\
- applications.yaml\n";

const SOURCES: &str = "# Sources des applications.\n\
apiVersion: source.toolkit.fluxcd.io/v1\n\
kind: OCIRepository\n\
metadata:\n\
\x20 name: applications\n\
\x20 namespace: flux-system\n\
spec:\n\
\x20 interval: 1m\n\
\x20 url: oci://k3d-kongruenz-registre:5000/kongruenz/applications\n\
\x20 ref:\n\
\x20   tag: dev\n\
\x20 insecure: true\n\
---\n\
apiVersion: source.toolkit.fluxcd.io/v1\n\
kind: HelmRepository\n\
metadata:\n\
\x20 name: charts-applications\n\
\x20 namespace: flux-system\n\
spec:\n\
\x20 type: oci\n\
\x20 url: oci://k3d-kongruenz-registre:5000/applications/charts\n";

/// Deux Kustomizations Flux, `dependsOn` en liste de correspondances.
fn applications(source_kind: &str, source_name: &str, chemin_carnet: &str) -> String {
    format!(
        "apiVersion: kustomize.toolkit.fluxcd.io/v1\n\
kind: Kustomization\n\
metadata:\n\
\x20 name: application-taginy\n\
\x20 namespace: flux-system\n\
spec:\n\
\x20 dependsOn:\n\
\x20 - name: techniques\n\
\x20 - name: briques-zone-1\n\
\x20 interval: 10m\n\
\x20 path: ./applicatif/applications/taginy/poste-k3d-dev\n\
\x20 prune: true\n\
\x20 sourceRef:\n\
\x20   kind: {source_kind}\n\
\x20   name: {source_name}\n\
\x20 decryption:\n\
\x20   provider: sops\n\
\x20   secretRef:\n\
\x20     name: sops-age-zone-1\n\
---\n\
apiVersion: kustomize.toolkit.fluxcd.io/v1\n\
kind: Kustomization\n\
metadata:\n\
\x20 name: application-carnet\n\
\x20 namespace: flux-system\n\
spec:\n\
\x20 path: {chemin_carnet}\n\
\x20 prune: true\n\
\x20 sourceRef:\n\
\x20   kind: OCIRepository\n\
\x20   name: applications\n"
    )
}

fn conforme() -> Arbre {
    Arbre::default()
        .avec("deploiement/versions.env", VERSIONS)
        .avec(&format!("{CELLULE}/kustomization.yaml"), KUSTOMIZATION)
        .avec(&format!("{CELLULE}/sources.yaml"), SOURCES)
        .avec(
            &format!("{CELLULE}/applications.yaml"),
            &applications(
                "OCIRepository",
                "applications",
                "./applicatif/applications/carnet/poste-k3d-dev",
            ),
        )
        .avec(
            "deploiement/applicatif/applications/taginy/poste-k3d-dev/kustomization.yaml",
            "resources: []\n",
        )
        .avec(
            "deploiement/applicatif/applications/carnet/poste-k3d-dev/kustomization.yaml",
            "resources: []\n",
        )
        .avec(
            "deploiement/plomberie/base/kustomization.yaml",
            "resources: []\n",
        )
}

fn verdict(arbre: &Arbre) -> VerdictDepot {
    juger_depot_v2(arbre)
}

/// Les règles en écart, sans doublon.
fn regles_en_ecart(verdict: &VerdictDepot) -> BTreeSet<&'static str> {
    verdict.ecarts.iter().map(|e| e.regle).collect()
}

/// Le verdict rougit, et seulement sous `regle`.
fn rougit_sous(arbre: &Arbre, regle: &str, cas: &str) {
    let verdict = verdict(arbre);
    assert!(!verdict.conforme, "{cas} : jugé conforme");
    assert_eq!(verdict.version_contrat, VERSION_CONTRAT_DEPOT_V2, "{cas}");
    assert_eq!(
        regles_en_ecart(&verdict),
        BTreeSet::from([regle]),
        "{cas} : {:?}",
        verdict.ecarts
    );
}

fn cellule(fichier: &str) -> String {
    format!("{CELLULE}/{fichier}")
}

// ═════════════════════════════════════════════════════════════
// @happy
// ═════════════════════════════════════════════════════════════

#[test]
fn happy_un_depot_range_comme_kongruenz_est_conforme_v2() {
    let arbre = conforme();
    assert_eq!(discriminer(&arbre), VersionJugee::V2);
    let verdict = verdict(&arbre);
    assert!(verdict.conforme, "{:?}", verdict.ecarts);
    assert_eq!(verdict.version_contrat, VERSION_CONTRAT_DEPOT_V2);
    assert!(verdict.remarques.is_empty(), "{:?}", verdict.remarques);
}

#[test]
fn happy_une_source_git_est_admise() {
    let arbre = conforme()
        .avec(
            &cellule("sources.yaml"),
            &SOURCES.replace("OCIRepository", "GitRepository"),
        )
        .avec(
            &cellule("applications.yaml"),
            &applications(
                "GitRepository",
                "applications",
                "./applicatif/applications/carnet/poste-k3d-dev",
            )
            .replace("kind: OCIRepository", "kind: GitRepository"),
        );
    let verdict = verdict(&arbre);
    assert!(verdict.conforme, "{:?}", verdict.ecarts);
}

// ═════════════════════════════════════════════════════════════
// @negative — chaque exigence retirée une à une
// ═════════════════════════════════════════════════════════════

#[test]
fn negative_sans_fichier_des_versions() {
    rougit_sous(
        &conforme().sans("deploiement/versions.env"),
        regles::VERSIONS,
        "versions.env absent",
    );
}

#[test]
fn negative_un_fichier_des_versions_hors_forme() {
    for ligne in [
        "flux_version=v2",
        "export FLUX=v2",
        "FLUX",
        "=v2",
        "1FLUX=v2",
    ] {
        rougit_sous(
            &conforme().avec("deploiement/versions.env", &format!("{VERSIONS}{ligne}\n")),
            regles::VERSIONS,
            ligne,
        );
    }
}

#[test]
fn negative_sans_cellule_flux() {
    let arbre = conforme()
        .sans(&cellule("kustomization.yaml"))
        .sans(&cellule("sources.yaml"))
        .sans(&cellule("applications.yaml"));
    rougit_sous(&arbre, regles::CELLULES, "aucune cellule");
}

#[test]
fn negative_une_cellule_hors_des_substrats_ne_compte_pas() {
    let mut arbre = conforme();
    for fichier in ["kustomization.yaml", "sources.yaml", "applications.yaml"] {
        let contenu = arbre.fichiers.remove(&cellule(fichier)).expect("fichier");
        arbre = arbre.avec(&format!("deploiement/kind/flux/{fichier}"), &contenu);
    }
    rougit_sous(&arbre, regles::CELLULES, "substrat « kind »");
}

#[test]
fn negative_une_cellule_sans_kustomization_flux() {
    let arbre = conforme()
        .avec(
            &cellule("kustomization.yaml"),
            &KUSTOMIZATION.replace("- applications.yaml\n", ""),
        )
        .sans(&cellule("applications.yaml"));
    rougit_sous(&arbre, regles::CELLULES, "cellule sans Kustomization Flux");
}

#[test]
fn negative_un_fichier_de_cellule_d_un_autre_genre() {
    for (avant, apres) in [
        (
            "kustomize.config.k8s.io/v1beta1",
            "kustomize.config.k8s.io/v1",
        ),
        ("kind: Kustomization", "kind: Component"),
    ] {
        rougit_sous(
            &conforme().avec(
                &cellule("kustomization.yaml"),
                &KUSTOMIZATION.replace(avant, apres),
            ),
            regles::RESSOURCES,
            apres,
        );
    }
}

#[test]
fn negative_une_ressource_absente() {
    rougit_sous(
        &conforme().avec(
            &cellule("kustomization.yaml"),
            &format!("{KUSTOMIZATION}- absente.yaml\n"),
        ),
        regles::RESSOURCES,
        "absente.yaml listée, absente",
    );
    // Retirer une ressource qui déclarait la source laisse aussi ses
    // Kustomizations sans source : les deux se voient.
    let verdict = verdict(&conforme().sans(&cellule("sources.yaml")));
    assert_eq!(
        regles_en_ecart(&verdict),
        BTreeSet::from([regles::RESSOURCES, regles::SOURCES])
    );
}

#[test]
fn negative_un_document_d_un_genre_hors_contrat() {
    let helmrelease = "---\napiVersion: helm.toolkit.fluxcd.io/v2\nkind: HelmRelease\n\
metadata:\n  name: x\n  namespace: flux-system\n";
    let v1beta2 = SOURCES.replace(
        "apiVersion: source.toolkit.fluxcd.io/v1\nkind: OCIRepository",
        "apiVersion: source.toolkit.fluxcd.io/v1beta2\nkind: OCIRepository",
    );
    let configmap =
        "---\napiVersion: v1\nkind: ConfigMap\nmetadata:\n  name: x\n  namespace: flux-system\n";
    for (cas, sources) in [
        ("HelmRelease", format!("{SOURCES}{helmrelease}")),
        ("ConfigMap", format!("{SOURCES}{configmap}")),
        ("v1beta2", v1beta2),
    ] {
        let verdict = verdict(&conforme().avec(&cellule("sources.yaml"), &sources));
        assert!(!verdict.conforme, "{cas}");
        assert!(
            regles_en_ecart(&verdict).contains(regles::MANIFESTES),
            "{cas} : {:?}",
            verdict.ecarts
        );
    }
}

#[test]
fn negative_un_objet_sans_espace_de_noms() {
    rougit_sous(
        &conforme().avec(
            &cellule("sources.yaml"),
            &SOURCES.replace(
                "  name: charts-applications\n  namespace: flux-system\n",
                "  name: charts-applications\n",
            ),
        ),
        regles::MANIFESTES,
        "HelmRepository sans espace de noms",
    );
}

#[test]
fn negative_deux_objets_de_meme_genre_nom_et_espace() {
    let doublon = SOURCES
        .split("---\n")
        .next()
        .expect("premier document")
        .to_string();
    rougit_sous(
        &conforme().avec(
            &cellule("sources.yaml"),
            &format!("{SOURCES}---\n{doublon}"),
        ),
        regles::MANIFESTES,
        "OCIRepository en double",
    );
}

#[test]
fn negative_une_source_non_declaree_dans_la_cellule() {
    rougit_sous(
        &conforme().avec(
            &cellule("applications.yaml"),
            &applications(
                "OCIRepository",
                "deploiement",
                "./applicatif/applications/carnet/poste-k3d-dev",
            ),
        ),
        regles::SOURCES,
        "sourceRef vers une source absente",
    );
}

#[test]
fn negative_une_source_d_un_genre_que_flux_n_applique_pas_ici() {
    for genre in ["HelmRepository", "Bucket", "GitRepository"] {
        let nom = if genre == "HelmRepository" {
            "charts-applications"
        } else {
            "applications"
        };
        rougit_sous(
            &conforme().avec(
                &cellule("applications.yaml"),
                &applications(genre, nom, "./applicatif/applications/carnet/poste-k3d-dev"),
            ),
            regles::SOURCES,
            genre,
        );
    }
}

#[test]
fn negative_une_source_dans_un_autre_espace_de_noms() {
    let applis = applications(
        "OCIRepository",
        "applications",
        "./applicatif/applications/carnet/poste-k3d-dev",
    )
    .replacen(
        "    name: applications\n",
        "    name: applications\n    namespace: autre\n",
        1,
    );
    rougit_sous(
        &conforme().avec(&cellule("applications.yaml"), &applis),
        regles::SOURCES,
        "sourceRef.namespace différent",
    );
}

#[test]
fn negative_un_chemin_absent_absolu_ou_remontant() {
    for chemin in ["/etc/kubernetes", "./../hors", "applicatif/../../hors", ""] {
        let applis = applications("OCIRepository", "applications", chemin);
        let applis = if chemin.is_empty() {
            applis.replace("  path: \n", "")
        } else {
            applis
        };
        rougit_sous(
            &conforme().avec(&cellule("applications.yaml"), &applis),
            regles::CHEMINS,
            &format!("path « {chemin} »"),
        );
    }
}

#[test]
fn negative_une_automatisation_d_images() {
    let automatisation =
        "---\napiVersion: image.toolkit.fluxcd.io/v1\nkind: ImageUpdateAutomation\n\
metadata:\n  name: avancer\n  namespace: flux-system\n";
    rougit_sous(
        &conforme().avec(
            &cellule("sources.yaml"),
            &format!("{SOURCES}{automatisation}"),
        ),
        regles::APPROBATION,
        "ImageUpdateAutomation",
    );
}

// ═════════════════════════════════════════════════════════════
// @edge
// ═════════════════════════════════════════════════════════════

#[test]
fn edge_un_chemin_absent_de_l_arbre_est_une_remarque() {
    // Le harnais de Kongruenz ajoute à l'artefact des dossiers hors de Git
    // (secrets chiffrés) : un chemin absent ne rougit pas, il se voit.
    let arbre = conforme().avec(
        &cellule("applications.yaml"),
        &applications("OCIRepository", "applications", "./secrets/dev/zone-1"),
    );
    let verdict = verdict(&arbre);
    assert!(verdict.conforme, "{:?}", verdict.ecarts);
    assert!(
        verdict
            .remarques
            .iter()
            .any(|r| r.contains("secrets/dev/zone-1")),
        "{:?}",
        verdict.remarques
    );
}

#[test]
fn edge_une_cle_d_un_element_de_liste_n_est_jamais_rattachee_a_sa_voisine() {
    // `path` n'existe que dans un élément de `dependsOn` : la Kustomization
    // n'a pas de `spec.path`, et le lecteur ne doit pas en inventer un.
    let applis = applications(
        "OCIRepository",
        "applications",
        "./applicatif/applications/carnet/poste-k3d-dev",
    )
    .replace(
        "  - name: briques-zone-1\n",
        "  - name: briques-zone-1\n    path: ./applicatif/applications/taginy/poste-k3d-dev\n",
    )
    .replace(
        "  path: ./applicatif/applications/taginy/poste-k3d-dev\n  prune",
        "  prune",
    );
    rougit_sous(
        &conforme().avec(&cellule("applications.yaml"), &applis),
        regles::CHEMINS,
        "path seulement dans un élément de liste",
    );
}

#[test]
fn edge_un_bloc_litteral_est_saute() {
    let bloc = "  description: |\n    kind: ImageUpdateAutomation\n    apiVersion: image.toolkit.fluxcd.io/v1\n";
    let sources = SOURCES.replacen(
        "  insecure: true\n",
        &format!("  insecure: true\n{bloc}"),
        1,
    );
    let verdict = verdict(&conforme().avec(&cellule("sources.yaml"), &sources));
    assert!(verdict.conforme, "{:?}", verdict.ecarts);
}

#[test]
fn edge_des_documents_vides_sont_ignores() {
    let sources = format!("---\n# rien\n---\n{SOURCES}---\n");
    let verdict = verdict(&conforme().avec(&cellule("sources.yaml"), &sources));
    assert!(verdict.conforme, "{:?}", verdict.ecarts);
}

#[test]
fn edge_une_cellule_par_substrat_est_jugee() {
    let mut arbre = conforme();
    for fichier in ["kustomization.yaml", "sources.yaml", "applications.yaml"] {
        let contenu = arbre
            .fichiers
            .get(&cellule(fichier))
            .expect("fichier")
            .clone();
        arbre = arbre.avec(
            &format!("deploiement/vps-k3s/flux-production/{fichier}"),
            &contenu,
        );
    }
    assert!(verdict(&arbre).conforme);
    let arbre = arbre.avec(
        "deploiement/vps-k3s/flux-production/sources.yaml",
        "apiVersion: source.toolkit.fluxcd.io/v1\nkind: Bucket\nmetadata:\n  name: b\n  namespace: flux-system\n",
    );
    assert!(
        !verdict(&arbre).conforme,
        "la seconde cellule est jugée aussi"
    );
}

// ═════════════════════════════════════════════════════════════
// @security
// ═════════════════════════════════════════════════════════════

#[test]
fn security_une_ressource_hors_de_la_cellule_est_refusee() {
    for ressource in [
        "https://example.org/sources.yaml",
        "github.com/org/depot//config?ref=main",
        "../flux-dev/sources.yaml",
        "/etc/passwd",
        "sous/../../sources.yaml",
    ] {
        rougit_sous(
            &conforme().avec(
                &cellule("kustomization.yaml"),
                &format!("{KUSTOMIZATION}- {ressource}\n"),
            ),
            regles::RESSOURCES,
            ressource,
        );
    }
}

#[test]
fn security_un_correctif_ou_un_generateur_dans_la_cellule_est_refuse() {
    for cle in [
        "patches:\n- path: correctif.yaml\n",
        "components:\n- ../composant\n",
        "configMapGenerator:\n- name: x\n",
        "images:\n- name: x\n  newTag: y\n",
    ] {
        rougit_sous(
            &conforme().avec(
                &cellule("kustomization.yaml"),
                &format!("{KUSTOMIZATION}{cle}"),
            ),
            regles::RESSOURCES,
            cle,
        );
    }
}

#[test]
fn security_un_yaml_hors_sous_ensemble_est_refuse_plutot_qu_approxime() {
    for (cas, sources) in [
        (
            "ancre",
            SOURCES.replacen("  interval: 1m\n", "  interval: &i 1m\n", 1),
        ),
        (
            "alias",
            SOURCES.replacen("  interval: 1m\n", "  interval: *i\n", 1),
        ),
        (
            "étiquette",
            SOURCES.replacen("  interval: 1m\n", "  interval: !!str 1m\n", 1),
        ),
        (
            "tabulation",
            SOURCES.replacen("  interval: 1m\n", "\tinterval: 1m\n", 1),
        ),
        (
            "collection en ligne",
            SOURCES.replacen("  ref:\n    tag: dev\n", "  ref: {tag: dev}\n", 1),
        ),
    ] {
        let verdict = verdict(&conforme().avec(&cellule("sources.yaml"), &sources));
        assert!(!verdict.conforme, "{cas}");
        assert!(
            regles_en_ecart(&verdict).contains(regles::MANIFESTES),
            "{cas} : {:?}",
            verdict.ecarts
        );
    }
}

#[test]
fn security_une_ressource_que_l_adaptateur_refuse_rougit() {
    let mut arbre = conforme();
    arbre.refuses.insert(cellule("sources.yaml"));
    arbre.fichiers.remove(&cellule("sources.yaml"));
    let verdict = verdict(&arbre);
    assert!(!verdict.conforme);
    assert!(regles_en_ecart(&verdict).contains(regles::RESSOURCES));
}

// ═════════════════════════════════════════════════════════════
// L'aiguillage réel, sur le disque
// ═════════════════════════════════════════════════════════════

const GABARIT: &str = include_str!("../.github/workflows/tier1-apply.yml.example");

const CHARGE: &str = "topologie: vps\nmodule: monosite/vps/bac-a-sable/terraform\n\
sortie_adresse: vps_ip\nchemin: /api/sante\ncible:\n  requetes_par_seconde: 200\n  \
p99_millisecondes: 300\nbornes:\n  ttl_secondes: 3600\n  plafond_depense: 20\n";

const AWS: &str = "registry.opentofu.org/hashicorp/aws";

const VERROU: &str = "provider \"registry.opentofu.org/hashicorp/aws\" {\n  \
version     = \"5.0.0\"\n  hashes = [\"h1:abc=\"]\n}\n";

struct Disque(PathBuf);

impl Disque {
    fn vide(nom: &str) -> Self {
        let racine = std::env::temp_dir().join(format!("sluis-v2-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        std::fs::create_dir_all(&racine).expect("racine");
        Self(racine)
    }

    fn v1(nom: &str) -> Self {
        let disque = Self::vide(nom);
        disque.ecrire("infrastructure/_shared/charge.yaml", CHARGE);
        disque.ecrire(
            "infrastructure/monosite/vps/staging/main.tf",
            "terraform {}\n",
        );
        disque.ecrire(
            "infrastructure/monosite/vps/staging/.terraform.lock.hcl",
            VERROU,
        );
        disque.ecrire(".github/workflows/tier1-apply.yml", GABARIT);
        disque
    }

    fn v2(nom: &str) -> Self {
        let disque = Self::vide(nom);
        for (chemin, contenu) in conforme().fichiers {
            disque.ecrire(&chemin, &contenu);
        }
        disque
    }

    fn ecrire(&self, relatif: &str, contenu: &str) {
        let chemin = self.0.join(relatif);
        std::fs::create_dir_all(chemin.parent().expect("parent")).expect("création");
        std::fs::write(chemin, contenu).expect("écriture");
    }

    fn lien(&self, relatif: &str, cible: &std::path::Path) {
        let chemin = self.0.join(relatif);
        std::fs::create_dir_all(chemin.parent().expect("parent")).expect("création");
        let _ = std::fs::remove_file(&chemin);
        std::os::unix::fs::symlink(cible, chemin).expect("lien");
    }

    fn verdict(&self) -> Value {
        OutilVerifierDepot::new(vec![AWS.to_string()])
            .appeler(&json!({ "racine": self.0.to_str().expect("chemin") }))
            .expect("verdict")
    }
}

impl Drop for Disque {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn regles_json(verdict: &Value) -> BTreeSet<String> {
    verdict["ecarts"]
        .as_array()
        .expect("écarts")
        .iter()
        .map(|e| e["regle"].as_str().expect("règle").to_string())
        .collect()
}

#[test]
fn happy_sluis_verifier_depot_juge_un_depot_v2_selon_la_v2() {
    let disque = Disque::v2("happy");
    let verdict = disque.verdict();
    assert_eq!(verdict["conforme"], true, "{verdict}");
    assert_eq!(verdict["version_contrat"], VERSION_CONTRAT_DEPOT_V2);
}

#[test]
fn happy_un_depot_v1_reste_juge_v1() {
    let disque = Disque::v1("v1");
    let verdict = disque.verdict();
    assert_eq!(verdict["conforme"], true, "{verdict}");
    assert_eq!(verdict["version_contrat"], VERSION_CONTRAT_DEPOT);
}

#[test]
fn negative_un_depot_ni_v1_ni_v2_est_juge_v1_comme_avant() {
    let disque = Disque::vide("ni-l-un-ni-l-autre");
    disque.ecrire("README.md", "rien\n");
    let verdict = disque.verdict();
    assert_eq!(verdict["conforme"], false);
    assert_eq!(verdict["version_contrat"], VERSION_CONTRAT_DEPOT);
    assert_eq!(
        regles_json(&verdict),
        BTreeSet::from(["workflow-tier1".to_string(), "arborescence".to_string()])
    );
}

#[test]
fn negative_un_depot_v1_qui_porte_aussi_deploiement_est_refuse_comme_ambigu() {
    let disque = Disque::v1("ambigu");
    disque.ecrire("deploiement/versions.env", VERSIONS);
    let verdict = disque.verdict();
    assert_eq!(verdict["conforme"], false, "{verdict}");
    assert_eq!(
        regles_json(&verdict),
        BTreeSet::from([regles::VERSION.to_string()])
    );
}

#[test]
fn security_un_workflow_de_tier1_en_lien_suffit_a_marquer_la_v1() {
    // Un lien, même cassé, à la place du workflow : le dépôt n'échappe pas à
    // la v1 en le rendant illisible.
    let disque = Disque::v2("tier1-lien");
    disque.lien(
        ".github/workflows/tier1-apply.yml",
        std::path::Path::new("/inexistant/tier1-apply.yml"),
    );
    let verdict = disque.verdict();
    assert_eq!(verdict["conforme"], false);
    assert_eq!(
        regles_json(&verdict),
        BTreeSet::from([regles::VERSION.to_string()])
    );
}

#[test]
fn security_un_lien_qui_sort_du_depot_n_est_jamais_lu() {
    let dehors = Disque::vide("dehors");
    dehors.ecrire("sources.yaml", SOURCES);
    dehors.ecrire("versions.env", VERSIONS);

    let disque = Disque::v2("lien-ressource");
    disque.lien(&cellule("sources.yaml"), &dehors.0.join("sources.yaml"));
    let verdict = disque.verdict();
    assert_eq!(verdict["conforme"], false, "{verdict}");
    assert!(
        regles_json(&verdict).contains(regles::RESSOURCES),
        "{verdict}"
    );

    let disque = Disque::v2("lien-versions");
    disque.lien("deploiement/versions.env", &dehors.0.join("versions.env"));
    let verdict = disque.verdict();
    assert_eq!(verdict["conforme"], false, "{verdict}");
    assert!(
        regles_json(&verdict).contains(regles::VERSIONS),
        "{verdict}"
    );
}
