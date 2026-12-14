//! L'arbre d'un dépôt cible sur le disque, vu par le juge v2 (ADR-048,
//! point 7).
//!
//! Ce que la v1 garantit à ses lecteurs, cet adaptateur le garantit au juge
//! pur : la racine est canonisée, aucun chemin ne sort du dépôt (lien
//! symbolique compris), la taille d'un fichier lu est bornée, et chaque
//! fichier lu est consigné au journal (ADR-034, point 5).

use std::path::{Component, Path, PathBuf};

use crate::domain::LecteurArbre;
use crate::infrastructure::fs_inventaire::FsInventaire;

/// Taille maximale d'un fichier lu par le juge v2.
const TAILLE_MAXIMALE: u64 = 1024 * 1024;

/// Un dépôt sur le disque, sous une racine déjà canonisée.
pub struct ArbreFs {
    racine: PathBuf,
}

impl ArbreFs {
    /// Construit l'arbre. `racine` doit être canonisée
    /// (`FsInventaire::canoniser_racine`).
    pub fn new(racine: PathBuf) -> Self {
        Self { racine }
    }

    /// Le chemin absolu d'un chemin relatif, ou `None` s'il n'est pas
    /// purement descendant (absolu, `..`, vide).
    fn absolu(&self, relatif: &str) -> Option<PathBuf> {
        let chemin = Path::new(relatif);
        let descendant = !relatif.is_empty()
            && chemin
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
        descendant.then(|| self.racine.join(chemin))
    }

    /// Le chemin absolu s'il existe et reste dans le dépôt une fois résolu.
    fn dans_le_depot(&self, relatif: &str) -> Option<PathBuf> {
        self.absolu(relatif)
            .filter(|chemin| FsInventaire::dans_racine(&self.racine, chemin))
    }
}

impl LecteurArbre for ArbreFs {
    fn existe(&self, chemin: &str) -> bool {
        self.absolu(chemin)
            .is_some_and(|absolu| std::fs::symlink_metadata(absolu).is_ok())
    }

    fn est_dossier(&self, chemin: &str) -> bool {
        self.dans_le_depot(chemin).is_some_and(|c| c.is_dir())
    }

    fn est_fichier(&self, chemin: &str) -> bool {
        self.dans_le_depot(chemin).is_some_and(|c| c.is_file())
    }

    fn sous_dossiers(&self, chemin: &str) -> Vec<String> {
        let Some(dossier) = self.dans_le_depot(chemin) else {
            return Vec::new();
        };
        let Ok(entrees) = std::fs::read_dir(&dossier) else {
            return Vec::new();
        };
        let mut noms: Vec<String> = entrees
            .flatten()
            .filter_map(|entree| {
                let nom = entree.file_name().to_str()?.to_string();
                let sous = entree.path();
                (!nom.starts_with('.')
                    && sous.is_dir()
                    && FsInventaire::dans_racine(&self.racine, &sous))
                .then_some(nom)
            })
            .collect();
        noms.sort();
        noms
    }

    fn lire(&self, chemin: &str) -> Result<String, String> {
        let absolu = self
            .absolu(chemin)
            .ok_or_else(|| "chemin hors du dépôt".to_string())?;
        if std::fs::symlink_metadata(&absolu).is_err() {
            return Err("absent".to_string());
        }
        if !FsInventaire::dans_racine(&self.racine, &absolu) {
            return Err("lien qui sort du dépôt".to_string());
        }
        match std::fs::metadata(&absolu) {
            Ok(meta) if meta.is_file() && meta.len() <= TAILLE_MAXIMALE => {}
            Ok(meta) if !meta.is_file() => return Err("n'est pas un fichier".to_string()),
            _ => return Err("illisible ou trop gros".to_string()),
        }
        let contenu = std::fs::read_to_string(&absolu).map_err(|e| format!("illisible : {e}"))?;
        crate::infrastructure::lectures::consigner(&absolu, &contenu);
        Ok(contenu)
    }
}
