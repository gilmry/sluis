//! Story L.4 — le client HTTP de Kongruenz, côté exécutant.
//!
//! Joué contre un faux Kongruenz local (`tests/commun`), qui sert des corps à
//! la forme des exemples du contrat 0.4.0. Les exemples eux-mêmes sont jugés
//! par `tests/contrat_kongruenz.rs`, qui lit le dépôt voisin.

mod commun;

use std::sync::Arc;

use commun::faux_kongruenz::{lancer, reponse_jeton, FauxKongruenz, Requete, CHEMIN_JETON};
use sluis::application::ports::{LectureDeploiements, RenduCompte};
use sluis::domain::{
    AppError, Application, CompteRendu, EtatChaine, EtatDemande, IdentifiantDemande, MotifEchec,
    Redacted, Revision, Substrat,
};
use sluis::infrastructure::kongruenz::{commande, ClientKongruenz, JetonClientCredentials};

const DEMANDE: &str = "0193b8a0-0000-7000-8000-000000000003";
const SECRET: &str = "secret-du-client-executant-a-ne-jamais-montrer";
const JETON: &str = "jeton-machine-a-ne-jamais-montrer";

const VUE_AUTORISEE: &str = r#"{
  "demande_id": "0193b8a0-0000-7000-8000-000000000003",
  "etat": "autorisee",
  "version": 2,
  "cible": {"application": "taginy", "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
            "environnement": "production", "substrat": "poste-k3d"},
  "chaine": {"derniere_verification": "2026-12-14T10:05:00Z", "resultat": "intacte"},
  "autorisation": {
    "cible": {"application": "taginy", "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
              "environnement": "production", "substrat": "poste-k3d"},
    "version": 2,
    "hash_entree": "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd"
  }
}"#;

const VERIFICATION: &str = r#"{
  "flux_type": "deploiement.demande",
  "flux_id": "0193b8a0-0000-7000-8000-000000000003",
  "resultat": "intacte",
  "entrees": 2,
  "dernier_hash": "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd"
}"#;

fn demande() -> IdentifiantDemande {
    IdentifiantDemande::depuis_texte(DEMANDE).expect("uuid")
}

fn echec() -> CompteRendu {
    CompteRendu::Echec {
        demande_id: demande(),
        substrat: Substrat::PosteK3d,
        motif: MotifEchec::ReconciliationEchouee,
    }
}

/// L'accusé que Kongruenz rend pour `compte_rendu`.
fn accuse(compte_rendu: &CompteRendu, doublon: bool) -> String {
    format!(
        r#"{{"message_id":"{}","fait_id":"0193b8a0-0000-7000-8000-000000000002",
        "flux_type":"deploiement.demande","flux_id":"{DEMANDE}","version":3,
        "hash_entree":"abababababababababababababababababababababababababababababababab",
        "doublon":{doublon}}}"#,
        compte_rendu.message_id()
    )
}

/// Un Kongruenz nominal : jeton, vue, vérification, et un accusé pour tout
/// compte rendu.
fn nominal() -> FauxKongruenz {
    routeur(|requete| {
        if requete.methode == "POST" && requete.chemin == "/v1/commandes" {
            let message: serde_json::Value =
                serde_json::from_str(&requete.corps).expect("commande JSON");
            let id = message["message_id"].as_str().expect("message_id");
            return (
                202,
                format!(
                    r#"{{"message_id":"{id}","fait_id":"0193b8a0-0000-7000-8000-000000000002",
                    "flux_type":"deploiement.demande","flux_id":"{DEMANDE}","version":3,
                    "hash_entree":"abababababababababababababababababababababababababababababababab",
                    "doublon":false}}"#
                ),
            );
        }
        (404, r#"{"code":"objet_inconnu"}"#.to_string())
    })
}

/// Un Kongruenz dont le jeton et les deux lectures sont nominaux, et dont le
/// reste passe par `autre`.
fn routeur(autre: impl Fn(&Requete) -> (u16, String) + Send + Sync + 'static) -> FauxKongruenz {
    lancer(Arc::new(move |requete: &Requete| {
        if requete.methode == "POST" && requete.chemin == CHEMIN_JETON {
            reponse_jeton(JETON)
        } else if requete.methode == "GET"
            && requete.chemin == format!("/v1/deploiements/{DEMANDE}")
        {
            (200, VUE_AUTORISEE.to_string())
        } else if requete.methode == "GET"
            && requete.chemin == format!("/v1/audit/deploiement.demande/{DEMANDE}/verification")
        {
            (200, VERIFICATION.to_string())
        } else {
            autre(requete)
        }
    }))
}

fn client(serveur: &FauxKongruenz) -> ClientKongruenz {
    ClientKongruenz::new(
        serveur.adresse.clone(),
        JetonClientCredentials::new(
            serveur.url_jeton(),
            "deploiement-executant".to_string(),
            "deploiement:rendre-compte".to_string(),
            Redacted::new(SECRET.to_string()),
        ),
    )
}

fn requetes_kongruenz(serveur: &FauxKongruenz) -> Vec<Requete> {
    serveur
        .recues()
        .into_iter()
        .filter(|r| r.chemin != CHEMIN_JETON)
        .collect()
}

// ═════════════════════════════════════════════════════════════
// @happy
// ═════════════════════════════════════════════════════════════

#[test]
fn happy_le_client_lit_la_vue_d_une_demande() {
    let serveur = nominal();
    let vue = client(&serveur).lire(&demande()).expect("vue");
    assert_eq!(vue.demande_id(), &demande());
    assert_eq!(vue.etat(), EtatDemande::Autorisee);
    assert_eq!(vue.version(), 2);
    assert_eq!(vue.chaine(), EtatChaine::Intacte);
    let autorisation = vue.autorisation().expect("autorisation");
    assert_eq!(autorisation.cible().application, Application::Taginy);
    assert_eq!(autorisation.version(), 2);
}

#[test]
fn happy_le_client_lit_la_verification_de_la_chaine() {
    let serveur = nominal();
    let verification = client(&serveur)
        .verifier_chaine(&demande())
        .expect("vérification");
    assert_eq!(verification.flux_id, demande());
    assert_eq!(verification.resultat, EtatChaine::Intacte);
    assert_eq!(verification.entrees, 2);
    assert!(verification.dernier_hash.is_some());
}

#[test]
fn happy_le_compte_rendu_part_sur_la_route_des_commandes_avec_le_jeton_machine() {
    let serveur = nominal();
    let accuse = client(&serveur).rendre(&echec()).expect("accusé");
    assert!(!accuse.doublon);

    let envois: Vec<Requete> = serveur
        .recues()
        .into_iter()
        .filter(|r| r.chemin == "/v1/commandes")
        .collect();
    assert_eq!(envois.len(), 1);
    let envoi = &envois[0];
    assert_eq!(envoi.methode, "POST");
    assert_eq!(
        envoi.entete("authorization"),
        Some(format!("Bearer {JETON}").as_str())
    );
    let corps: serde_json::Value = serde_json::from_str(&envoi.corps).expect("JSON");
    assert_eq!(corps, commande(&echec()));
    assert_eq!(corps["type"], "deploiement.demande.ConstaterEchec");
    assert_eq!(corps["charge"]["motif"], "reconciliation_echouee");
}

#[test]
fn happy_la_commande_d_application_nomme_la_revision_et_le_substrat() {
    let application = CompteRendu::Application {
        demande_id: demande(),
        revision: Revision::depuis_texte("3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39")
            .expect("révision"),
        substrat: Substrat::PosteK3d,
    };
    let attendu = serde_json::json!({
        "message_id": application.message_id(),
        "type": "deploiement.demande.ConstaterApplication",
        "version": 1,
        "charge": {
            "demande_id": DEMANDE,
            "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
            "substrat": "poste-k3d"
        }
    });
    assert_eq!(commande(&application), attendu);
}

#[test]
fn happy_le_jeton_est_obtenu_par_client_credentials_avec_la_portee_de_l_executant() {
    let serveur = nominal();
    client(&serveur).lire(&demande()).expect("vue");
    let demandes: Vec<Requete> = serveur
        .recues()
        .into_iter()
        .filter(|r| r.chemin == CHEMIN_JETON)
        .collect();
    assert_eq!(demandes.len(), 1);
    let formulaire = &demandes[0].corps;
    assert_eq!(demandes[0].methode, "POST");
    assert!(
        formulaire.contains("grant_type=client_credentials"),
        "{formulaire}"
    );
    assert!(
        formulaire.contains("client_id=deploiement-executant"),
        "{formulaire}"
    );
    assert!(
        formulaire.contains("scope=deploiement%3Arendre-compte"),
        "{formulaire}"
    );
}

// ═════════════════════════════════════════════════════════════
// @negative
// ═════════════════════════════════════════════════════════════

#[test]
fn negative_un_refus_de_kongruenz_remonte_avec_son_code_ferme() {
    let serveur = routeur(|_| (409, r#"{"code":"objet_clos"}"#.to_string()));
    let erreur = client(&serveur).rendre(&echec()).expect_err("refus");
    let message = erreur.to_string();
    assert!(message.contains("objet_clos"), "{message}");
    assert!(message.contains("409"), "{message}");
}

#[test]
fn negative_un_refus_hors_contrat_ne_remonte_jamais_son_texte() {
    let serveur = routeur(|_| {
        (
            422,
            r#"{"code":"objet_clos","message":"texte libre injecté"}"#.to_string(),
        )
    });
    let message = client(&serveur)
        .rendre(&echec())
        .expect_err("refus")
        .to_string();
    assert!(!message.contains("texte libre"), "{message}");
    assert!(message.contains("422"), "{message}");
}

#[test]
fn negative_une_vue_hors_contrat_est_refusee() {
    let serveur = lancer(Arc::new(|requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            reponse_jeton(JETON)
        } else {
            (
                200,
                VUE_AUTORISEE.replacen('{', r#"{"acteur":"une-personne","#, 1),
            )
        }
    }));
    assert!(matches!(
        client(&serveur).lire(&demande()),
        Err(AppError::Analyse { .. })
    ));
}

#[test]
fn negative_une_demande_inconnue_est_introuvable() {
    let serveur = lancer(Arc::new(|requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            reponse_jeton(JETON)
        } else {
            (404, r#"{"code":"objet_inconnu"}"#.to_string())
        }
    }));
    let erreur = client(&serveur).lire(&demande()).expect_err("404");
    assert!(matches!(erreur, AppError::Introuvable { .. }), "{erreur}");
}

#[test]
fn negative_un_jeton_refuse_par_le_royaume_est_une_erreur_d_authentification() {
    let serveur = lancer(Arc::new(|_: &Requete| {
        (401, r#"{"error":"unauthorized_client"}"#.to_string())
    }));
    let erreur = client(&serveur).lire(&demande()).expect_err("401");
    assert!(
        matches!(erreur, AppError::Authentification { .. }),
        "{erreur}"
    );
    assert!(
        serveur.recues().iter().all(|r| r.chemin == CHEMIN_JETON),
        "sans jeton, Kongruenz n'est pas appelé"
    );
}

#[test]
fn negative_un_accuse_d_un_autre_message_est_refuse() {
    let serveur = routeur(|_| {
        let autre = CompteRendu::Echec {
            demande_id: IdentifiantDemande::depuis_texte(DEMANDE).expect("uuid"),
            substrat: Substrat::PosteK3d,
            motif: MotifEchec::ChaineRompue,
        };
        (202, accuse(&autre, false))
    });
    assert!(client(&serveur).rendre(&echec()).is_err());
}

#[test]
fn negative_une_verification_d_un_autre_type_de_flux_est_refusee() {
    let serveur = lancer(Arc::new(|requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            reponse_jeton(JETON)
        } else {
            (
                200,
                VERIFICATION.replace("deploiement.demande", "associe.rfc"),
            )
        }
    }));
    assert!(client(&serveur).verifier_chaine(&demande()).is_err());
}

// ═════════════════════════════════════════════════════════════
// @edge
// ═════════════════════════════════════════════════════════════

#[test]
fn edge_un_seul_jeton_pour_une_demande_entiere() {
    let serveur = nominal();
    let client = client(&serveur);
    client.lire(&demande()).expect("vue");
    client.verifier_chaine(&demande()).expect("vérification");
    client.rendre(&echec()).expect("accusé");
    let jetons = serveur
        .recues()
        .iter()
        .filter(|r| r.chemin == CHEMIN_JETON)
        .count();
    assert_eq!(jetons, 1);
}

/// Story L.5 (constaté en grappe le 2026-12-16) : les jetons du royaume vivent
/// 300 s, la réconciliation peut en durer 900. Un jeton échu n'est pas réutilisé :
/// le compte rendu part avec un jeton neuf, sinon Kongruenz le refuse
/// (`jeton_expire`) et rien n'est rendu.
#[test]
fn edge_un_jeton_echu_est_renouvele_avant_le_compte_rendu() {
    let emis = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let compteur = Arc::clone(&emis);
    let serveur = lancer(Arc::new(move |requete: &Requete| {
        if requete.methode == "POST" && requete.chemin == CHEMIN_JETON {
            let n = compteur.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            // Échu dès son émission : aucune marge ne le rend réutilisable.
            return (
                200,
                format!(r#"{{"access_token":"{JETON}-{n}","expires_in":1,"token_type":"Bearer"}}"#),
            );
        }
        if requete.methode == "GET" && requete.chemin == format!("/v1/deploiements/{DEMANDE}") {
            return (200, VUE_AUTORISEE.to_string());
        }
        (202, accuse(&echec(), false))
    }));
    let client = client(&serveur);
    client.lire(&demande()).expect("vue");
    client.rendre(&echec()).expect("accusé");
    let envoi = serveur
        .recues()
        .into_iter()
        .find(|r| r.chemin == "/v1/commandes")
        .expect("compte rendu envoyé");
    assert_eq!(
        envoi.entete("authorization"),
        Some(format!("Bearer {JETON}-2").as_str()),
        "le compte rendu porte le jeton renouvelé, pas celui de la lecture"
    );
}

#[test]
fn edge_un_doublon_est_lu_comme_tel() {
    let serveur = routeur(|_| (202, accuse(&echec(), true)));
    assert!(client(&serveur).rendre(&echec()).expect("accusé").doublon);
}

#[test]
fn edge_une_reponse_demesuree_est_refusee() {
    let serveur = lancer(Arc::new(|requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            reponse_jeton(JETON)
        } else {
            (
                200,
                format!("{{\"x\":\"{}\"}}", "a".repeat(2 * 1024 * 1024)),
            )
        }
    }));
    assert!(client(&serveur).lire(&demande()).is_err());
}

// ═════════════════════════════════════════════════════════════
// @security
// ═════════════════════════════════════════════════════════════

#[test]
fn security_le_secret_ne_part_que_dans_le_corps_de_la_demande_de_jeton() {
    let serveur = nominal();
    let client = client(&serveur);
    client.lire(&demande()).expect("vue");
    client.verifier_chaine(&demande()).expect("vérification");
    client.rendre(&echec()).expect("accusé");

    for requete in serveur.recues() {
        assert!(!requete.chemin.contains(SECRET), "secret dans l'URL");
        for (nom, valeur) in &requete.entetes {
            assert!(!valeur.contains(SECRET), "secret dans l'en-tête {nom}");
        }
        if requete.chemin != CHEMIN_JETON {
            assert!(!requete.corps.contains(SECRET), "secret envoyé à Kongruenz");
            assert_eq!(
                requete.entete("authorization"),
                Some(format!("Bearer {JETON}").as_str()),
                "chaque appel à Kongruenz porte le jeton de l'exécutant"
            );
        }
    }
    let demande_jeton = serveur
        .recues()
        .into_iter()
        .find(|r| r.chemin == CHEMIN_JETON)
        .expect("demande de jeton");
    assert!(
        demande_jeton.corps.contains(SECRET),
        "le secret part dans le formulaire"
    );
}

#[test]
fn security_ni_le_secret_ni_le_jeton_n_apparaissent_dans_les_erreurs_ni_le_debug() {
    // Un royaume qui renverrait le secret dans son message d'erreur.
    let royaume_bavard = lancer(Arc::new(|_: &Requete| {
        (
            400,
            format!(r#"{{"error":"invalid_client","detail":"{SECRET}"}}"#),
        )
    }));
    let erreur = client(&royaume_bavard).lire(&demande()).expect_err("400");
    for texte in [erreur.to_string(), format!("{erreur:?}")] {
        assert!(!texte.contains(SECRET), "{texte}");
    }

    // Un Kongruenz qui renverrait le jeton dans un refus.
    let kongruenz_bavard = routeur(|_| {
        (
            403,
            format!(r#"{{"code":"hors_portee","jeton":"{JETON}"}}"#),
        )
    });
    let client = client(&kongruenz_bavard);
    let erreur = client.rendre(&echec()).expect_err("403");
    for texte in [
        erreur.to_string(),
        format!("{erreur:?}"),
        format!("{client:?}"),
    ] {
        assert!(!texte.contains(SECRET), "{texte}");
        assert!(!texte.contains(JETON), "{texte}");
    }
}

#[test]
fn security_seule_la_route_de_la_demande_valide_est_appelee() {
    let serveur = nominal();
    let client = client(&serveur);
    client.lire(&demande()).expect("vue");
    client.verifier_chaine(&demande()).expect("vérification");
    let chemins: Vec<String> = requetes_kongruenz(&serveur)
        .into_iter()
        .map(|r| r.chemin)
        .collect();
    assert_eq!(
        chemins,
        vec![
            format!("/v1/deploiements/{DEMANDE}"),
            format!("/v1/audit/deploiement.demande/{DEMANDE}/verification"),
        ]
    );
}

#[test]
fn security_aucune_redirection_n_est_suivie_ni_pour_le_jeton_ni_pour_kongruenz() {
    // Un royaume qui redirigerait la demande de jeton ailleurs : le
    // formulaire, qui porte le secret, ne doit pas repartir.
    let royaume = lancer(Arc::new(|requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            (307, String::new())
        } else {
            reponse_jeton(JETON)
        }
    }));
    assert!(client(&royaume).lire(&demande()).is_err());
    assert!(
        royaume.recues().iter().all(|r| r.chemin == CHEMIN_JETON),
        "la redirection du royaume a été suivie"
    );
    assert_eq!(royaume.recues().len(), 1);

    // Un Kongruenz qui redirigerait la lecture : le jeton ne repart pas.
    let kongruenz = lancer(Arc::new(|requete: &Requete| {
        if requete.chemin == CHEMIN_JETON {
            reponse_jeton(JETON)
        } else {
            (307, String::new())
        }
    }));
    assert!(client(&kongruenz).lire(&demande()).is_err());
    assert_eq!(
        requetes_kongruenz(&kongruenz).len(),
        1,
        "la redirection a été suivie"
    );
}
