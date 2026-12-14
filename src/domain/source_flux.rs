//! La source Flux d'une application et les révisions que Flux rapporte
//! (ADR-047 § 4 ; ADR-048, point 6).
//!
//! Le genre de la source est **déclaré** dans la configuration de
//! l'exécutant, liste fermée, jamais deviné. Les révisions lues chez Flux sont
//! jugées ici, par des fonctions pures : l'adaptateur `kubectl` lit, il ne
//! juge pas.
//!
//! Formes attendues, lues dans la documentation embarquée de Flux v2.10.2
//! (CRD `ocirepositories.source.toolkit.fluxcd.io/v1` et
//! `kustomizations.kustomize.toolkit.fluxcd.io/v1`, `flux install --export`)
//! et dans `flux push artifact --help` :
//!
//! - `GitRepository` : `<référence>@sha1:<commit>` (ou `sha1:<commit>`) ;
//! - `OCIRepository` : la révision de l'artefact est `<étiquette>@sha256:<empreinte>`
//!   **(à confirmer en grappe, L.5)** ; son origine est l'annotation
//!   `org.opencontainers.image.revision`, que `flux push artifact --revision`
//!   écrit, et que la `Kustomization` rapporte dans
//!   `status.lastAppliedOriginRevision`.

use std::fmt;

use crate::domain::{AppError, Revision};

/// Annotation OCI qui porte la révision d'origine d'un artefact.
pub const ANNOTATION_REVISION_OCI: &str = "org.opencontainers.image.revision";

/// Le genre de la source Flux d'une application, liste fermée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GenreSource {
    /// `GitRepository`, épinglé par `spec.ref.commit` (L.4).
    Git,
    /// `OCIRepository`, épinglé par `spec.ref.digest` (L.4b).
    Oci,
}

impl GenreSource {
    /// Toutes les valeurs.
    pub const TOUS: &'static [GenreSource] = &[GenreSource::Git, GenreSource::Oci];

    /// Le nom dans la configuration.
    pub const fn nom(&self) -> &'static str {
        match self {
            GenreSource::Git => "git",
            GenreSource::Oci => "oci",
        }
    }

    /// Le nom de la ressource pour `kubectl`.
    pub const fn ressource_kubectl(&self) -> &'static str {
        match self {
            GenreSource::Git => "gitrepository",
            GenreSource::Oci => "ocirepository",
        }
    }

    /// Lit un genre ; toute autre chaîne, casse comprise, est refusée.
    pub fn depuis_nom(texte: &str) -> Result<Self, AppError> {
        GenreSource::TOUS
            .iter()
            .copied()
            .find(|genre| genre.nom() == texte)
            .ok_or_else(|| AppError::Analyse {
                quoi: "genre de source".to_string(),
                detail: "`git` ou `oci` est attendu".to_string(),
            })
    }
}

impl fmt::Display for GenreSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.nom())
    }
}

/// L'empreinte d'un artefact OCI : `sha256:` suivi de 64 hexadécimaux
/// minuscules. Toute autre forme est refusée.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EmpreinteOci(String);

impl EmpreinteOci {
    /// Lit une empreinte.
    pub fn depuis_texte(texte: &str) -> Result<Self, AppError> {
        let valide = texte.strip_prefix("sha256:").is_some_and(|hex| {
            hex.len() == 64
                && hex
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        });
        if valide {
            Ok(Self(texte.to_string()))
        } else {
            Err(AppError::Analyse {
                quoi: "empreinte OCI".to_string(),
                detail: "`sha256:` suivi de 64 hexadécimaux minuscules est attendu".to_string(),
            })
        }
    }

    /// L'empreinte, `sha256:<hex>`.
    pub fn texte(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EmpreinteOci {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Vrai si la révision lue chez Flux désigne exactement `commit` : le commit
/// seul, `sha1:<commit>` ou `<référence>@sha1:<commit>`.
pub fn est_le_commit(lue: &str, commit: &Revision) -> bool {
    let commit = commit.texte();
    lue == commit
        || lue
            .strip_suffix(commit)
            .is_some_and(|avant| avant == "sha1:" || avant.ends_with("@sha1:"))
}

/// L'empreinte d'une révision d'artefact OCI : `sha256:<hex>` ou
/// `<étiquette>@sha256:<hex>`. `None` pour toute autre forme.
pub fn empreinte_de_revision_oci(lue: &str) -> Option<EmpreinteOci> {
    let empreinte = match lue.split_once('@') {
        Some((etiquette, empreinte)) if !etiquette.is_empty() => empreinte,
        Some(_) => return None,
        None => lue,
    };
    EmpreinteOci::depuis_texte(empreinte).ok()
}

/// Vrai si la `Kustomization` a appliqué exactement l'artefact épinglé :
/// sa révision appliquée porte l'empreinte épinglée, et son origine est le
/// commit autorisé.
pub fn artefact_applique(
    revision_appliquee: &str,
    origine_appliquee: &str,
    empreinte: &EmpreinteOci,
    commit: &Revision,
) -> bool {
    empreinte_de_revision_oci(revision_appliquee).as_ref() == Some(empreinte)
        && est_le_commit(origine_appliquee, commit)
}
