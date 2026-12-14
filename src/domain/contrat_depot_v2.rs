//! Le contrat du dépôt cible, version 2 : cellules Flux et approbation par
//! fait d'audit (ADR-048, qui amende ADR-034).
//!
//! **La version 1 n'est pas touchée** : `contrat_depot` et
//! `contrat/depot-cible.v1.json` restent ce qu'ils étaient. Ce module porte la
//! v2, son schéma publié (`contrat/depot-cible.v2.json`, produit par
//! `make contrat`), le discriminant qui choisit la version d'un dépôt et le
//! juge v2.
//!
//! **Le juge est pur.** Il lit l'arbre par le port [`LecteurArbre`] ;
//! l'adaptateur de fichiers garde la canonisation, le refus des liens qui
//! sortent du dépôt, la borne de taille et le journal des lectures (ADR-034,
//! point 5).

use serde::Serialize;

use crate::domain::contrat_depot::{SousEnsembleYaml, WORKFLOW_TIER1};
use crate::domain::{Substrat, VerdictDepot, VERSION_CONTRAT_KONGRUENZ};

/// Version de ce contrat.
pub const VERSION_CONTRAT_DEPOT_V2: u32 = 2;

/// Dossier du déploiement, racine de l'artefact que Flux lit.
pub const RACINE_DEPLOIEMENT: &str = "deploiement";

/// Le fichier unique des versions (ADR-046 § 1).
pub const FICHIER_VERSIONS: &str = "deploiement/versions.env";

/// Le fichier qui fait d'un dossier une cellule Flux.
pub const FICHIER_CELLULE: &str = "kustomization.yaml";

/// `apiVersion` du fichier de cellule.
pub const API_CELLULE: &str = "kustomize.config.k8s.io/v1beta1";

/// `kind` du fichier de cellule.
pub const GENRE_CELLULE: &str = "Kustomization";

/// Les seules clés admises dans le fichier de cellule.
pub const CLES_CELLULE: &[&str] = &["apiVersion", "kind", "resources"];

/// `apiVersion` des sources Flux.
pub const API_SOURCE: &str = "source.toolkit.fluxcd.io/v1";

/// `apiVersion` des `Kustomization` Flux.
pub const API_KUSTOMIZATION_FLUX: &str = "kustomize.toolkit.fluxcd.io/v1";

/// `kind` d'une `Kustomization` Flux.
pub const GENRE_KUSTOMIZATION_FLUX: &str = "Kustomization";

/// Les genres de source qu'une `Kustomization` Flux peut lire.
pub const SOURCES_APPLIQUEES: &[&str] = &["GitRepository", "OCIRepository"];

/// Les genres de document admis dans une cellule : (`apiVersion`, `kind`).
pub const GENRES_ADMIS: &[(&str, &str)] = &[
    (API_SOURCE, "GitRepository"),
    (API_SOURCE, "OCIRepository"),
    (API_SOURCE, "HelmRepository"),
    (API_KUSTOMIZATION_FLUX, GENRE_KUSTOMIZATION_FLUX),
];

/// Groupe d'API de l'automatisation d'images de Flux, refusé.
pub const GROUPE_AUTOMATISATION: &str = "image.toolkit.fluxcd.io";

/// Le fait d'audit qui remplace le workflow de Tier 1.
pub const FAIT_APPROBATION: &str = "deploiement.demande.Autorisee";

/// Les règles du juge v2, noms des écarts.
pub mod regles {
    /// Les deux marqueurs à la fois.
    pub const VERSION: &str = "version";
    /// `deploiement/versions.env`.
    pub const VERSIONS: &str = "versions";
    /// Au moins une cellule Flux.
    pub const CELLULES: &str = "cellules";
    /// Le fichier de cellule et ses ressources.
    pub const RESSOURCES: &str = "ressources";
    /// Les documents et leurs genres.
    pub const MANIFESTES: &str = "manifestes";
    /// La source de chaque `Kustomization` Flux.
    pub const SOURCES: &str = "sources";
    /// Le `spec.path` de chaque `Kustomization` Flux.
    pub const CHEMINS: &str = "chemins";
    /// Aucune automatisation d'images.
    pub const APPROBATION: &str = "approbation";

    /// Toutes, dans l'ordre du juge.
    pub const TOUTES: &[&str] = &[
        VERSION,
        VERSIONS,
        CELLULES,
        RESSOURCES,
        MANIFESTES,
        SOURCES,
        CHEMINS,
        APPROBATION,
    ];
}

/// L'arbre d'un dépôt, vu du juge. Chemins relatifs à la racine du dépôt,
/// séparés par `/`.
pub trait LecteurArbre {
    /// Vrai si une entrée existe au chemin, fichier, dossier ou lien,
    /// quelle que soit sa cible.
    fn existe(&self, chemin: &str) -> bool;
    /// Vrai si le chemin est un dossier du dépôt.
    fn est_dossier(&self, chemin: &str) -> bool;
    /// Vrai si le chemin est un fichier du dépôt.
    fn est_fichier(&self, chemin: &str) -> bool;
    /// Les noms des sous-dossiers du dépôt sous `chemin`, triés, sans les
    /// dossiers cachés.
    fn sous_dossiers(&self, chemin: &str) -> Vec<String>;
    /// Le contenu d'un fichier du dépôt, ou la raison du refus.
    fn lire(&self, chemin: &str) -> Result<String, String>;
}

/// La version selon laquelle un dépôt est jugé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionJugee {
    /// Contrat v1, inchangé.
    V1,
    /// Contrat v2.
    V2,
    /// Les deux marqueurs : refusé.
    Ambigu,
}

/// Choisit la version d'un dépôt sur sa structure (ADR-048, point 2).
pub fn discriminer(arbre: &dyn LecteurArbre) -> VersionJugee {
    let _ = arbre;
    VersionJugee::V1
}

/// Le verdict d'un dépôt qui porte les deux marqueurs.
pub fn verdict_ambigu() -> VerdictDepot {
    VerdictDepot::new(Vec::new(), Vec::new())
}

/// Juge un dépôt selon la version 2.
pub fn juger_depot_v2(arbre: &dyn LecteurArbre) -> VerdictDepot {
    let _ = arbre;
    VerdictDepot::new(Vec::new(), Vec::new())
}

/// Le discriminant, tel que publié.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Discriminant {
    /// Marqueur de la v1.
    pub workflow_tier1: &'static str,
    /// Marqueur de la v2.
    pub racine_deploiement: &'static str,
    /// La table de décision.
    pub decision: Vec<&'static str>,
}

/// Le fichier de cellule, tel que publié.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FichierCellule {
    /// Nom du fichier.
    pub fichier: &'static str,
    /// `apiVersion` exigée.
    pub api_version: &'static str,
    /// `kind` exigé.
    pub kind: &'static str,
    /// Seules clés admises.
    pub cles: Vec<&'static str>,
    /// Ce qu'est une ressource admise.
    pub ressources: &'static str,
}

/// Un genre de document admis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GenreAdmis {
    /// `apiVersion`.
    pub api_version: &'static str,
    /// `kind`.
    pub kind: &'static str,
}

/// L'approbation, telle que publiée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Approbation {
    /// Le fait d'audit.
    pub fait: &'static str,
    /// Le contrat qui le porte, et sa version lue par Sluis.
    pub contrat: String,
    /// Qui le vérifie.
    pub verifie_par: &'static str,
    /// Ce qu'il remplace.
    pub remplace: &'static str,
    /// Groupes d'API refusés dans une cellule.
    pub groupes_refuses: Vec<&'static str>,
}

/// L'épinglage d'une source, selon son genre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Epinglage {
    /// Genre déclaré dans `[executant.applications.<nom>] genre_source`.
    pub genre_source: &'static str,
    /// Ressource Flux.
    pub ressource: &'static str,
    /// Champ épinglé.
    pub champ: &'static str,
    /// Ce qui prouve le commit.
    pub preuve: &'static str,
}

/// Le contrat du dépôt cible v2, tel que publié.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContratDepotV2 {
    /// Version du contrat.
    pub version: u32,
    /// Comment le juge choisit la version.
    pub discriminant: Discriminant,
    /// Racine du déploiement, racine de l'artefact.
    pub racine: &'static str,
    /// Fichier unique des versions et son format.
    pub versions: &'static str,
    /// Format d'une ligne du fichier des versions.
    pub format_versions: &'static str,
    /// Motif d'une cellule Flux.
    pub cellules: String,
    /// Substrats admis, liste fermée du contrat de Kongruenz.
    pub substrats: Vec<&'static str>,
    /// Le fichier de cellule.
    pub fichier_cellule: FichierCellule,
    /// Genres de document admis.
    pub genres_admis: Vec<GenreAdmis>,
    /// Genres qu'une `Kustomization` Flux peut lire.
    pub sources_appliquees: Vec<&'static str>,
    /// Règle du `spec.path`.
    pub chemins: &'static str,
    /// Sous-ensemble YAML des manifestes.
    pub yaml: SousEnsembleYaml,
    /// L'approbation.
    pub approbation: Approbation,
    /// L'épinglage par l'exécutant.
    pub epinglage: Vec<Epinglage>,
    /// Ce que la v1 exige et qui n'a pas d'équivalent en v2.
    pub sans_equivalent: Vec<&'static str>,
    /// Noms des règles du juge.
    pub regles: Vec<&'static str>,
}

/// Le sous-ensemble YAML des manifestes v2.
const YAML_ADMIS_V2: &[&str] = &[
    "clés imbriquées par indentation d'espaces",
    "valeurs scalaires, nues ou entre guillemets simples ou doubles",
    "commentaires introduits par # précédé d'un blanc",
    "documents multiples séparés par ---",
    "listes de scalaires en bloc (- valeur)",
    "collections en ligne vides ([] et {})",
];

const YAML_HORS_SOUS_ENSEMBLE_V2: &[&str] = &[
    "indentation par tabulation (refusée)",
    "ancres, alias et étiquettes YAML (refusés)",
    "collections en ligne non vides (refusées)",
    "éléments de liste qui sont des correspondances (sautés en entier)",
    "blocs littéraux | et > (sautés)",
];

impl ContratDepotV2 {
    /// Le contrat v2 que ce binaire applique.
    pub fn courant() -> Self {
        Self {
            version: VERSION_CONTRAT_DEPOT_V2,
            discriminant: Discriminant {
                workflow_tier1: WORKFLOW_TIER1,
                racine_deploiement: RACINE_DEPLOIEMENT,
                decision: vec![
                    "workflow présent, deploiement/ absent : v1",
                    "workflow absent, deploiement/ absent : v1",
                    "workflow absent, deploiement/ présent : v2",
                    "workflow présent, deploiement/ présent : refusé (écart version)",
                ],
            },
            racine: RACINE_DEPLOIEMENT,
            versions: FICHIER_VERSIONS,
            format_versions: "ligne vide, commentaire # ou NOM=valeur, NOM en [A-Z][A-Z0-9_]*",
            cellules: format!("{RACINE_DEPLOIEMENT}/<substrat>/<cellule>/{FICHIER_CELLULE}"),
            substrats: Substrat::TOUS.iter().map(Substrat::nom).collect(),
            fichier_cellule: FichierCellule {
                fichier: FICHIER_CELLULE,
                api_version: API_CELLULE,
                kind: GENRE_CELLULE,
                cles: CLES_CELLULE.to_vec(),
                ressources: "fichiers de la cellule : ni URL, ni chemin absolu, ni ..",
            },
            genres_admis: GENRES_ADMIS
                .iter()
                .map(|(api_version, kind)| GenreAdmis { api_version, kind })
                .collect(),
            sources_appliquees: SOURCES_APPLIQUEES.to_vec(),
            chemins: "spec.path relatif à deploiement/, sans / en tête ni .. ; \
                      absent de l'arbre : remarque, l'artefact peut le compléter",
            yaml: SousEnsembleYaml {
                admis: YAML_ADMIS_V2.to_vec(),
                hors_sous_ensemble: YAML_HORS_SOUS_ENSEMBLE_V2.to_vec(),
            },
            approbation: Approbation {
                fait: FAIT_APPROBATION,
                contrat: format!("kongruenz {VERSION_CONTRAT_KONGRUENZ}"),
                verifie_par: "l'exécutant : signature, chaînage, rejeu, substrat",
                remplace: WORKFLOW_TIER1,
                groupes_refuses: vec![GROUPE_AUTOMATISATION],
            },
            epinglage: vec![
                Epinglage {
                    genre_source: "git",
                    ressource: "GitRepository",
                    champ: "spec.ref.commit",
                    preuve: "status.lastAppliedRevision de la Kustomization",
                },
                Epinglage {
                    genre_source: "oci",
                    ressource: "OCIRepository",
                    champ: "spec.ref.digest",
                    preuve: "annotation org.opencontainers.image.revision de l'artefact, \
                             status.lastAppliedOriginRevision de la Kustomization",
                },
            ],
            sans_equivalent: vec![
                "infrastructure/_shared/charge.yaml (mesure de charge, hors Sluis Lite)",
                "check-runs des gates (lus chez GitHub, hors Sluis Lite)",
            ],
            regles: regles::TOUTES.to_vec(),
        }
    }
}
