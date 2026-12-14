//! Réconciliation par Flux de la seule révision nommée (ADR-047 § 4).
//!
//! Squelette du rouge, story L.4.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::application::ports::{Executeur, Reconciliateur};
use crate::domain::{AppError, Application, CibleDeploiement, IssueReconciliation, ValeurSure};

/// Les objets Flux d'une application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjetsFlux {
    /// Le `GitRepository`.
    pub source: ValeurSure,
    /// La `Kustomization`.
    pub kustomization: ValeurSure,
}

/// Fonction d'attente entre deux lectures, injectée pour les tests.
pub type Pause = Box<dyn Fn(Duration) + Send + Sync>;

/// Le réconciliateur par `kubectl`.
pub struct ReconciliateurFlux<E: Executeur> {
    _executeur: E,
    _kubeconfig: String,
    _espace: ValeurSure,
    _objets: BTreeMap<Application, ObjetsFlux>,
    _tentatives: u32,
    _intervalle: Duration,
    _pause: Pause,
}

impl<E: Executeur> ReconciliateurFlux<E> {
    /// Construit le réconciliateur.
    pub fn new(
        executeur: E,
        kubeconfig: String,
        espace: ValeurSure,
        objets: BTreeMap<Application, ObjetsFlux>,
        delai: Duration,
    ) -> Self {
        let _ = delai;
        Self {
            _executeur: executeur,
            _kubeconfig: kubeconfig,
            _espace: espace,
            _objets: objets,
            _tentatives: 0,
            _intervalle: Duration::from_secs(5),
            _pause: Box::new(std::thread::sleep),
        }
    }

    /// Remplace l'attente (tests).
    pub fn avec_pause(mut self, pause: Pause) -> Self {
        self._pause = pause;
        self
    }
}

impl<E: Executeur> Reconciliateur for ReconciliateurFlux<E> {
    fn reconcilier(&self, cible: &CibleDeploiement) -> Result<IssueReconciliation, AppError> {
        let _ = cible;
        todo!("story L.4, vert")
    }
}
