//! Story L.4 — l'exécutant abonné du déploiement consenti (ADR-047 § 4 ;
//! ADR-019 de Kongruenz § 3).
//!
//! Le cas d'usage est joué contre des doubles de ses quatre ports. Chaque
//! double compte ses appels : c'est ce qui prouve qu'un refus a lieu **avant**
//! d'agir, et pas seulement qu'un motif est rendu.

use std::sync::Mutex;

use sluis::application::executant::{Executant, Issue};
use sluis::application::ports::{
    AccuseCompteRendu, LectureDeploiements, Reconciliateur, RenduCompte, VerificateurDepotCible,
};
use sluis::domain::{
    Abstention, AppError, Application, AutorisationLue, CibleDeploiement, CompteRendu,
    EnvironnementDeploiement, EtatChaine, EtatDemande, EtatDepot, HachageEntree,
    IdentifiantDemande, IssueReconciliation, MotifEchec, Revision, Substrat, VerificationChaine,
    VueDeploiement,
};

const DEMANDE: &str = "0193b8a0-0000-7000-8000-000000000003";
const AUTRE_DEMANDE: &str = "0193b8a0-0000-7000-8000-000000000099";
const REVISION: &str = "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39";
const AUTRE_REVISION: &str = "0000000000000000000000000000000000000001";
const HACHAGE: &str = "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";
const AUTRE_HACHAGE: &str = "abababababababababababababababababababababababababababababababab";

fn demande() -> IdentifiantDemande {
    IdentifiantDemande::depuis_texte(DEMANDE).expect("uuid")
}

fn cible(revision: &str, substrat: Substrat) -> CibleDeploiement {
    CibleDeploiement {
        application: Application::Taginy,
        revision: Revision::depuis_texte(revision).expect("révision"),
        environnement: EnvironnementDeploiement::Production,
        substrat,
    }
}

fn autorisation(cible: CibleDeploiement) -> AutorisationLue {
    AutorisationLue::new(
        cible,
        2,
        HachageEntree::depuis_texte(HACHAGE).expect("hachage"),
    )
    .expect("autorisation")
}

/// Une demande autorisée, cible demandée et signée identiques, chaîne intacte.
fn vue_autorisee() -> VueDeploiement {
    vue(
        EtatDemande::Autorisee,
        Some(autorisation(cible(REVISION, Substrat::PosteK3d))),
        EtatChaine::Intacte,
    )
}

fn vue(
    etat: EtatDemande,
    autorisation: Option<AutorisationLue>,
    chaine: EtatChaine,
) -> VueDeploiement {
    let version = match etat {
        EtatDemande::Demandee => 1,
        EtatDemande::Autorisee => 2,
        _ => 3,
    };
    VueDeploiement::new(
        demande(),
        etat,
        version,
        cible(REVISION, Substrat::PosteK3d),
        autorisation,
        chaine,
    )
    .expect("vue")
}

/// Le rejeu cohérent avec [`vue_autorisee`] : deux entrées, la dernière est
/// l'autorisation.
fn rejeu_intact() -> VerificationChaine {
    VerificationChaine {
        flux_id: demande(),
        resultat: EtatChaine::Intacte,
        entrees: 2,
        dernier_hash: Some(HachageEntree::depuis_texte(HACHAGE).expect("hachage")),
    }
}

// ── Doubles ─────────────────────────────────────────────────

struct LectureDouble {
    vue: Result<VueDeploiement, ()>,
    verification: VerificationChaine,
    lectures: Mutex<u32>,
    verifications: Mutex<u32>,
}

impl LectureDouble {
    fn new(vue: VueDeploiement, verification: VerificationChaine) -> Self {
        Self {
            vue: Ok(vue),
            verification,
            lectures: Mutex::new(0),
            verifications: Mutex::new(0),
        }
    }

    fn injoignable() -> Self {
        Self {
            vue: Err(()),
            verification: rejeu_intact(),
            lectures: Mutex::new(0),
            verifications: Mutex::new(0),
        }
    }

    fn verifications(&self) -> u32 {
        *self.verifications.lock().expect("verrou")
    }
}

impl LectureDeploiements for LectureDouble {
    fn lire(&self, _: &IdentifiantDemande) -> Result<VueDeploiement, AppError> {
        *self.lectures.lock().expect("verrou") += 1;
        self.vue.clone().map_err(|()| AppError::ServiceTiers {
            service: "kongruenz".to_string(),
            detail: "injoignable".to_string(),
        })
    }

    fn verifier_chaine(&self, _: &IdentifiantDemande) -> Result<VerificationChaine, AppError> {
        *self.verifications.lock().expect("verrou") += 1;
        Ok(self.verification.clone())
    }
}

struct RenduDouble {
    rendus: Mutex<Vec<CompteRendu>>,
    doublon: bool,
    refuse: bool,
}

impl RenduDouble {
    fn new() -> Self {
        Self {
            rendus: Mutex::new(Vec::new()),
            doublon: false,
            refuse: false,
        }
    }

    fn rendus(&self) -> Vec<CompteRendu> {
        self.rendus.lock().expect("verrou").clone()
    }
}

impl RenduCompte for RenduDouble {
    fn rendre(&self, compte_rendu: &CompteRendu) -> Result<AccuseCompteRendu, AppError> {
        self.rendus
            .lock()
            .expect("verrou")
            .push(compte_rendu.clone());
        if self.refuse {
            return Err(AppError::ServiceTiers {
                service: "kongruenz".to_string(),
                detail: "HTTP 409, refus objet_clos".to_string(),
            });
        }
        Ok(AccuseCompteRendu {
            doublon: self.doublon,
        })
    }
}

struct DepotDouble {
    etat: Result<EtatDepot, ()>,
    jugees: Mutex<Vec<CibleDeploiement>>,
}

impl DepotDouble {
    fn rendant(etat: EtatDepot) -> Self {
        Self {
            etat: Ok(etat),
            jugees: Mutex::new(Vec::new()),
        }
    }

    fn en_erreur() -> Self {
        Self {
            etat: Err(()),
            jugees: Mutex::new(Vec::new()),
        }
    }

    fn jugees(&self) -> Vec<CibleDeploiement> {
        self.jugees.lock().expect("verrou").clone()
    }
}

impl VerificateurDepotCible for DepotDouble {
    fn verifier(&self, cible: &CibleDeploiement) -> Result<EtatDepot, AppError> {
        self.jugees.lock().expect("verrou").push(cible.clone());
        self.etat.map_err(|()| AppError::Configuration {
            detail: "aucun dépôt configuré pour l'application".to_string(),
        })
    }
}

struct ReconciliateurDouble {
    issue: Result<IssueReconciliation, ()>,
    appels: Mutex<Vec<CibleDeploiement>>,
}

impl ReconciliateurDouble {
    fn rendant(issue: IssueReconciliation) -> Self {
        Self {
            issue: Ok(issue),
            appels: Mutex::new(Vec::new()),
        }
    }

    fn en_erreur() -> Self {
        Self {
            issue: Err(()),
            appels: Mutex::new(Vec::new()),
        }
    }

    fn appels(&self) -> Vec<CibleDeploiement> {
        self.appels.lock().expect("verrou").clone()
    }
}

impl Reconciliateur for ReconciliateurDouble {
    fn reconcilier(&self, cible: &CibleDeploiement) -> Result<IssueReconciliation, AppError> {
        self.appels.lock().expect("verrou").push(cible.clone());
        self.issue.map_err(|()| AppError::EngineMissing {
            binaire: "kubectl".to_string(),
        })
    }
}

/// Un banc complet : les quatre doubles, tous favorables par défaut.
struct Banc {
    lecture: LectureDouble,
    rendu: RenduDouble,
    depot: DepotDouble,
    reconciliateur: ReconciliateurDouble,
}

impl Banc {
    fn favorable() -> Self {
        Self::avec(vue_autorisee(), rejeu_intact())
    }

    fn avec(vue: VueDeploiement, verification: VerificationChaine) -> Self {
        Self {
            lecture: LectureDouble::new(vue, verification),
            rendu: RenduDouble::new(),
            depot: DepotDouble::rendant(EtatDepot::Conforme),
            reconciliateur: ReconciliateurDouble::rendant(IssueReconciliation::Appliquee),
        }
    }

    fn traiter(&self) -> Result<Issue, AppError> {
        Executant {
            lecture: &self.lecture,
            rendu: &self.rendu,
            depot: &self.depot,
            reconciliateur: &self.reconciliateur,
            substrat: Substrat::PosteK3d,
        }
        .traiter(&demande())
    }

    /// Traite et rend le motif de l'échec constaté.
    fn motif(&self) -> MotifEchec {
        match self.traiter().expect("issue") {
            Issue::Rendu {
                compte_rendu: CompteRendu::Echec { motif, .. },
                ..
            } => motif,
            autre => panic!("ConstaterEchec attendu, obtenu {autre:?}"),
        }
    }

    fn rien_n_a_ete_fait(&self) {
        assert!(self.rendu.rendus().is_empty(), "aucun compte rendu attendu");
        assert!(self.depot.jugees().is_empty(), "aucun dépôt jugé attendu");
        assert!(
            self.reconciliateur.appels().is_empty(),
            "le réconciliateur ne devait pas être appelé"
        );
    }
}

fn echec(motif: MotifEchec) -> CompteRendu {
    CompteRendu::Echec {
        demande_id: demande(),
        substrat: Substrat::PosteK3d,
        motif,
    }
}

// ═════════════════════════════════════════════════════════════
// @happy
// ═════════════════════════════════════════════════════════════

#[test]
fn happy_une_demande_autorisee_et_verifiee_est_reconciliee_puis_constatee() {
    let banc = Banc::favorable();
    let issue = banc.traiter().expect("issue");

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
    assert_eq!(banc.rendu.rendus(), vec![attendu]);
    assert_eq!(
        banc.reconciliateur.appels(),
        vec![cible(REVISION, Substrat::PosteK3d)]
    );
    assert_eq!(banc.lecture.verifications(), 1);
}

#[test]
fn happy_un_compte_rendu_deja_recu_par_kongruenz_est_un_succes() {
    let mut banc = Banc::favorable();
    banc.rendu.doublon = true;
    assert!(matches!(
        banc.traiter().expect("issue"),
        Issue::Rendu { doublon: true, .. }
    ));
}

// ═════════════════════════════════════════════════════════════
// @negative
// ═════════════════════════════════════════════════════════════

#[test]
fn negative_une_demande_non_autorisee_ne_produit_rien() {
    let banc = Banc::avec(
        vue(EtatDemande::Demandee, None, EtatChaine::Intacte),
        rejeu_intact(),
    );
    assert_eq!(
        banc.traiter().expect("issue"),
        Issue::Abstention(Abstention::NonAutorisee)
    );
    banc.rien_n_a_ete_fait();
    assert_eq!(
        banc.lecture.verifications(),
        0,
        "rien à vérifier avant l'autorisation"
    );
}

#[test]
fn negative_une_demande_non_autorisee_a_chaine_rompue_ne_produit_rien() {
    // attente-l3b L3b-4 de Kongruenz : une autorisation mal signée laisse la
    // demande `demandee`, chaîne rompue. Kongruenz refuserait un constat
    // (`non_autorisee`) : l'exécutant n'en rend pas.
    let banc = Banc::avec(
        vue(EtatDemande::Demandee, None, EtatChaine::Rompue),
        rejeu_intact(),
    );
    assert_eq!(
        banc.traiter().expect("issue"),
        Issue::Abstention(Abstention::NonAutorisee)
    );
    banc.rien_n_a_ete_fait();
}

#[test]
fn negative_un_rejeu_rompu_rend_chaine_rompue_sans_reconcilier() {
    let mut rejeu = rejeu_intact();
    rejeu.resultat = EtatChaine::Rompue;
    let banc = Banc::avec(vue_autorisee(), rejeu);
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
    assert_eq!(banc.rendu.rendus(), vec![echec(MotifEchec::ChaineRompue)]);
    assert!(banc.reconciliateur.appels().is_empty());
    assert!(banc.depot.jugees().is_empty());
}

#[test]
fn negative_une_vue_a_chaine_rompue_rend_chaine_rompue() {
    let banc = Banc::avec(
        vue(
            EtatDemande::Autorisee,
            Some(autorisation(cible(REVISION, Substrat::PosteK3d))),
            EtatChaine::Rompue,
        ),
        rejeu_intact(),
    );
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
    assert!(banc.reconciliateur.appels().is_empty());
}

#[test]
fn negative_un_hachage_d_autorisation_absent_du_rejeu_est_refuse() {
    let mut rejeu = rejeu_intact();
    rejeu.dernier_hash = Some(HachageEntree::depuis_texte(AUTRE_HACHAGE).expect("hachage"));
    let banc = Banc::avec(vue_autorisee(), rejeu);
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
    assert!(banc.reconciliateur.appels().is_empty());
}

#[test]
fn negative_un_rejeu_sans_dernier_hachage_est_refuse() {
    let mut rejeu = rejeu_intact();
    rejeu.dernier_hash = None;
    let banc = Banc::avec(vue_autorisee(), rejeu);
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
}

#[test]
fn negative_un_rejeu_d_une_autre_longueur_que_l_autorisation_est_refuse() {
    // Même dernier hachage, mais trois entrées rejouées : l'autorisation n'est
    // pas la dernière entrée de la chaîne vérifiée.
    let mut rejeu = rejeu_intact();
    rejeu.entrees = 3;
    let banc = Banc::avec(vue_autorisee(), rejeu);
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
}

#[test]
fn negative_une_demande_autorisee_sans_autorisation_lue_est_refusee() {
    let banc = Banc::avec(
        vue(EtatDemande::Autorisee, None, EtatChaine::Intacte),
        rejeu_intact(),
    );
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
    assert!(banc.reconciliateur.appels().is_empty());
}

#[test]
fn negative_un_substrat_different_rend_substrat_different_au_nom_de_l_executant() {
    let banc = Banc::avec(
        vue(
            EtatDemande::Autorisee,
            Some(autorisation(cible(REVISION, Substrat::VpsK3s))),
            EtatChaine::Intacte,
        ),
        rejeu_intact(),
    );
    assert_eq!(banc.motif(), MotifEchec::SubstratDifferent);
    // Le constat nomme le substrat de l'exécutant, pas celui de
    // l'autorisation (attente-l2 L2-4 de Kongruenz).
    assert_eq!(
        banc.rendu.rendus(),
        vec![echec(MotifEchec::SubstratDifferent)]
    );
    assert!(banc.reconciliateur.appels().is_empty());
    assert!(banc.depot.jugees().is_empty());
}

#[test]
fn negative_un_depot_non_conforme_rend_depot_non_conforme() {
    let mut banc = Banc::favorable();
    banc.depot = DepotDouble::rendant(EtatDepot::NonConforme);
    assert_eq!(banc.motif(), MotifEchec::DepotNonConforme);
    assert!(banc.reconciliateur.appels().is_empty());
}

#[test]
fn negative_un_depot_qui_n_est_pas_a_la_revision_rend_revision_introuvable() {
    let mut banc = Banc::favorable();
    banc.depot = DepotDouble::rendant(EtatDepot::RevisionAbsente);
    assert_eq!(banc.motif(), MotifEchec::RevisionIntrouvable);
    assert!(banc.reconciliateur.appels().is_empty());
}

#[test]
fn negative_un_depot_injugeable_rend_depot_non_conforme() {
    let mut banc = Banc::favorable();
    banc.depot = DepotDouble::en_erreur();
    assert_eq!(banc.motif(), MotifEchec::DepotNonConforme);
    assert!(banc.reconciliateur.appels().is_empty());
}

#[test]
fn negative_une_reconciliation_en_echec_rend_reconciliation_echouee() {
    let mut banc = Banc::favorable();
    banc.reconciliateur = ReconciliateurDouble::rendant(IssueReconciliation::Echouee);
    assert_eq!(banc.motif(), MotifEchec::ReconciliationEchouee);
    assert_eq!(banc.reconciliateur.appels().len(), 1, "une seule tentative");
}

#[test]
fn negative_un_reconciliateur_en_erreur_rend_reconciliation_echouee() {
    let mut banc = Banc::favorable();
    banc.reconciliateur = ReconciliateurDouble::en_erreur();
    assert_eq!(banc.motif(), MotifEchec::ReconciliationEchouee);
    assert_eq!(banc.reconciliateur.appels().len(), 1, "une seule tentative");
}

#[test]
fn negative_une_revision_introuvable_chez_flux_rend_revision_introuvable() {
    let mut banc = Banc::favorable();
    banc.reconciliateur = ReconciliateurDouble::rendant(IssueReconciliation::RevisionIntrouvable);
    assert_eq!(banc.motif(), MotifEchec::RevisionIntrouvable);
}

#[test]
fn negative_un_point_irreversible_rend_point_irreversible() {
    let mut banc = Banc::favorable();
    banc.reconciliateur = ReconciliateurDouble::rendant(IssueReconciliation::PointIrreversible);
    assert_eq!(banc.motif(), MotifEchec::PointIrreversible);
}

#[test]
fn negative_un_compte_rendu_refuse_remonte_sans_nouvelle_tentative() {
    let mut banc = Banc::favorable();
    banc.rendu.refuse = true;
    let erreur = banc
        .traiter()
        .expect_err("le refus de Kongruenz doit remonter");
    assert!(erreur.to_string().contains("objet_clos"), "{erreur}");
    assert_eq!(banc.rendu.rendus().len(), 1, "une seule tentative");
}

#[test]
fn negative_kongruenz_injoignable_ne_produit_rien() {
    let mut banc = Banc::favorable();
    banc.lecture = LectureDouble::injoignable();
    assert!(banc.traiter().is_err());
    banc.rien_n_a_ete_fait();
    assert_eq!(banc.lecture.verifications(), 0);
}

// ═════════════════════════════════════════════════════════════
// @edge
// ═════════════════════════════════════════════════════════════

#[test]
fn edge_une_demande_deja_appliquee_n_est_pas_rejouee() {
    let banc = Banc::avec(
        vue(
            EtatDemande::Appliquee,
            Some(autorisation(cible(REVISION, Substrat::PosteK3d))),
            EtatChaine::Intacte,
        ),
        rejeu_intact(),
    );
    assert_eq!(
        banc.traiter().expect("issue"),
        Issue::Abstention(Abstention::DejaClose(EtatDemande::Appliquee))
    );
    banc.rien_n_a_ete_fait();
    assert_eq!(banc.lecture.verifications(), 0);
}

#[test]
fn edge_une_demande_deja_echouee_n_est_pas_rejouee() {
    let banc = Banc::avec(
        vue(
            EtatDemande::Echouee,
            Some(autorisation(cible(REVISION, Substrat::PosteK3d))),
            EtatChaine::Rompue,
        ),
        rejeu_intact(),
    );
    assert_eq!(
        banc.traiter().expect("issue"),
        Issue::Abstention(Abstention::DejaClose(EtatDemande::Echouee))
    );
    banc.rien_n_a_ete_fait();
}

#[test]
fn edge_la_cible_signee_de_l_autorisation_prevaut_sur_la_cible_demandee() {
    // La vue sert les deux cibles côte à côte (attente-l3b L3b-4) : la
    // demandée vaut REVISION, la signée AUTRE_REVISION. Seule la signée compte.
    let banc = Banc::avec(
        vue(
            EtatDemande::Autorisee,
            Some(autorisation(cible(AUTRE_REVISION, Substrat::PosteK3d))),
            EtatChaine::Intacte,
        ),
        rejeu_intact(),
    );
    let issue = banc.traiter().expect("issue");

    let signee = cible(AUTRE_REVISION, Substrat::PosteK3d);
    assert_eq!(banc.depot.jugees(), vec![signee.clone()]);
    assert_eq!(banc.reconciliateur.appels(), vec![signee]);
    assert_eq!(
        issue,
        Issue::Rendu {
            compte_rendu: CompteRendu::Application {
                demande_id: demande(),
                revision: Revision::depuis_texte(AUTRE_REVISION).expect("révision"),
                substrat: Substrat::PosteK3d,
            },
            doublon: false,
        }
    );
}

#[test]
fn edge_une_vue_servie_pour_une_autre_demande_est_ignoree() {
    let autre = VueDeploiement::new(
        IdentifiantDemande::depuis_texte(AUTRE_DEMANDE).expect("uuid"),
        EtatDemande::Autorisee,
        2,
        cible(REVISION, Substrat::PosteK3d),
        Some(autorisation(cible(REVISION, Substrat::PosteK3d))),
        EtatChaine::Intacte,
    )
    .expect("vue");
    let banc = Banc::avec(autre, rejeu_intact());
    assert_eq!(
        banc.traiter().expect("issue"),
        Issue::Abstention(Abstention::AutreDemande)
    );
    banc.rien_n_a_ete_fait();
}

#[test]
fn edge_le_rejeu_d_un_autre_flux_est_refuse() {
    let mut rejeu = rejeu_intact();
    rejeu.flux_id = IdentifiantDemande::depuis_texte(AUTRE_DEMANDE).expect("uuid");
    let banc = Banc::avec(vue_autorisee(), rejeu);
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
    assert!(banc.reconciliateur.appels().is_empty());
}

#[test]
fn edge_le_meme_compte_rendu_porte_toujours_le_meme_identifiant_de_message() {
    let premier = echec(MotifEchec::ChaineRompue).message_id();
    assert_eq!(premier, echec(MotifEchec::ChaineRompue).message_id());
    assert_ne!(premier, echec(MotifEchec::DepotNonConforme).message_id());
    let application = CompteRendu::Application {
        demande_id: demande(),
        revision: Revision::depuis_texte(REVISION).expect("révision"),
        substrat: Substrat::PosteK3d,
    };
    assert_ne!(premier, application.message_id());

    // Forme d'un UUID de version 8, variante RFC 9562.
    assert!(
        IdentifiantDemande::depuis_texte(&premier).is_ok(),
        "{premier}"
    );
    let octets: Vec<char> = premier.chars().collect();
    assert_eq!(octets[14], '8', "version 8 attendue : {premier}");
    assert!(matches!(octets[19], '8' | '9' | 'a' | 'b'), "{premier}");
    assert_eq!(premier, premier.to_ascii_lowercase());
}

#[test]
fn edge_deux_demandes_n_ont_jamais_le_meme_identifiant_de_message() {
    let autre = CompteRendu::Echec {
        demande_id: IdentifiantDemande::depuis_texte(AUTRE_DEMANDE).expect("uuid"),
        substrat: Substrat::PosteK3d,
        motif: MotifEchec::ChaineRompue,
    };
    assert_ne!(
        echec(MotifEchec::ChaineRompue).message_id(),
        autre.message_id()
    );
}

// ═════════════════════════════════════════════════════════════
// @security
// ═════════════════════════════════════════════════════════════

#[test]
fn security_aucun_refus_avant_d_agir_n_appelle_le_reconciliateur() {
    let mut rompu = rejeu_intact();
    rompu.resultat = EtatChaine::Rompue;
    let mut autre_hachage = rejeu_intact();
    autre_hachage.dernier_hash = Some(HachageEntree::depuis_texte(AUTRE_HACHAGE).expect("h"));

    let bancs = [
        Banc::avec(vue_autorisee(), rompu),
        Banc::avec(vue_autorisee(), autre_hachage),
        Banc::avec(
            vue(
                EtatDemande::Autorisee,
                Some(autorisation(cible(REVISION, Substrat::Federation))),
                EtatChaine::Intacte,
            ),
            rejeu_intact(),
        ),
        {
            let mut banc = Banc::favorable();
            banc.depot = DepotDouble::rendant(EtatDepot::NonConforme);
            banc
        },
    ];
    for banc in &bancs {
        let _ = banc.motif();
        assert!(
            banc.reconciliateur.appels().is_empty(),
            "un refus avant d'agir a appelé le réconciliateur"
        );
    }
}

#[test]
fn security_une_chaine_rompue_passe_avant_le_substrat() {
    // Un fait non vérifié ne dit rien de fiable, pas même son substrat.
    let mut rejeu = rejeu_intact();
    rejeu.resultat = EtatChaine::Rompue;
    let banc = Banc::avec(
        vue(
            EtatDemande::Autorisee,
            Some(autorisation(cible(REVISION, Substrat::VpsK3s))),
            EtatChaine::Intacte,
        ),
        rejeu,
    );
    assert_eq!(banc.motif(), MotifEchec::ChaineRompue);
}

#[test]
fn security_le_substrat_est_juge_avant_le_depot() {
    let banc = Banc::avec(
        vue(
            EtatDemande::Autorisee,
            Some(autorisation(cible(REVISION, Substrat::VpsK3s))),
            EtatChaine::Intacte,
        ),
        rejeu_intact(),
    );
    let _ = banc.motif();
    assert!(
        banc.depot.jugees().is_empty(),
        "le dépôt d'un autre substrat n'est pas lu"
    );
}

#[test]
fn security_un_identifiant_de_demande_hors_forme_est_refuse_avant_tout_appel() {
    for texte in [
        "",
        "../../v1/commandes",
        "0193b8a0-0000-7000-8000-00000000000g",
        "0193b8a0000070008000000000000003",
        "0193b8a0-0000-7000-8000-000000000003/verification",
        "0193b8a0-0000-7000-8000-000000000003 ",
    ] {
        assert!(
            IdentifiantDemande::depuis_texte(texte).is_err(),
            "« {texte} » aurait dû être refusé"
        );
    }
}

#[test]
fn security_une_revision_n_est_jamais_une_branche_ni_un_prefixe() {
    for texte in [
        "main",
        "3f2a9c1",
        "3F2A9C1E8B7D6A5F4E3D2C1B0A9F8E7D6C5B4A39",
        "refs/heads/main",
        "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39 ",
    ] {
        assert!(Revision::depuis_texte(texte).is_err(), "« {texte} »");
    }
}
