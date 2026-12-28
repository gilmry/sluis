//! Client HTTP de Kongruenz, côté exécutant (ADR-047 § 4 à § 6 ; ADR-019 de
//! Kongruenz § 3).
//!
//! Trois appels, avec le **jeton machine de l'exécutant** (client Keycloak à
//! compte de service, portée `deploiement:rendre-compte`) :
//!
//! - `GET /v1/deploiements/{demande_id}` : la vue de la demande ;
//! - `GET /v1/audit/deploiement.demande/{demande_id}/verification` : le rejeu
//!   de sa chaîne ;
//! - `POST /v1/commandes` : le compte rendu.
//!
//! **Lecture fermée.** Chaque réponse est lue par un type à champs fermés
//! (`deny_unknown_fields`, `null` refusé là où le contrat ne l'admet pas),
//! puis par les constructeurs du domaine, qui refusent toute valeur hors des
//! listes du contrat. Une réponse hors contrat est une erreur, jamais une
//! valeur devinée.
//!
//! **Rien de la réponse ne remonte dans un message.** Un corps peut porter un
//! texte injecté ou un écho de jeton : une erreur ne dit que le statut HTTP,
//! le code de refus s'il appartient à la liste fermée, ou la position de la
//! faute de lecture.
//!
//! **Le secret du client** ne part que dans le corps du formulaire de la
//! demande de jeton ; le jeton ne part que dans l'en-tête `Authorization` des
//! appels à Kongruenz. Ni l'un ni l'autre n'est affiché, journalisé ou rendu.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};

use crate::application::ports::{AccuseCompteRendu, LectureDeploiements, RenduCompte};
use crate::domain::{
    AppError, Application, AutorisationLue, CibleDeploiement, CompteRendu,
    EnvironnementDeploiement, EtatChaine, EtatDemande, HachageEntree, IdentifiantDemande, Redacted,
    Revision, Substrat, VerificationChaine, VueDeploiement,
};

/// Les codes de refus du contrat (`Refus.code`), dans son ordre.
pub const CODES_REFUS: &[&str] = &[
    "jeton_absent",
    "jeton_invalide",
    "jeton_expire",
    "jeton_revoque",
    "hors_portee",
    "niveau_insuffisant",
    "acteur_non_humain",
    "schema_invalide",
    "type_inconnu",
    "vocabulaire_incompatible",
    "objet_inconnu",
    "objet_clos",
    "conflit_non_escalade",
    "conflit_de_version",
    "signataire_indisponible",
    "flux_inconnu",
    "nature_non_admise",
    "non_autorisee",
    "cible_differente",
    "meme_demandeur",
];

/// Le flux des demandes de déploiement.
pub const FLUX_DEPLOIEMENT: &str = "deploiement.demande";

/// Les types de flux du contrat (`FluxType`).
pub const TYPES_FLUX: &[&str] = &["associe.rfc", "associe.conflit", FLUX_DEPLOIEMENT];

/// Les raisons de rupture d'une chaîne (`Verification.rupture.raison`).
pub const RAISONS_RUPTURE: &[&str] = &[
    "charge",
    "precedent",
    "entree",
    "signature",
    "trou_de_version",
    "cle_inconnue",
];

/// Taille maximale d'une réponse lue : une vue ou un accusé tiennent en
/// quelques centaines d'octets.
const TAILLE_MAXIMALE_REPONSE: u64 = 1024 * 1024;

/// Délai global d'un appel.
const DELAI_APPEL: Duration = Duration::from_secs(30);

/// Version des deux commandes de compte rendu.
const VERSION_COMMANDE: u32 = 1;

/// Une vérification lue, avec son type de flux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationLue {
    /// Type du flux vérifié, l'un de [`TYPES_FLUX`].
    pub flux_type: &'static str,
    /// La vérification.
    pub verification: VerificationChaine,
}

/// Un accusé lu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccuseLu {
    /// Identifiant du message accusé.
    pub message_id: String,
    /// Type du flux.
    pub flux_type: &'static str,
    /// Identifiant du flux.
    pub flux_id: String,
    /// Version du fait.
    pub version: u64,
    /// Vrai si le message avait déjà été traité.
    pub doublon: bool,
}

// ─────────────────────────────────────────────────────────────
// Lecture fermée du fil
// ─────────────────────────────────────────────────────────────

/// Un champ optionnel que le contrat n'admet pas à `null` : absent, il vaut
/// `None` (par `#[serde(default)]`) ; présent, il doit être une valeur.
fn non_nul<'de, D, T>(lecteur: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(lecteur).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CibleFil {
    application: String,
    revision: String,
    environnement: String,
    substrat: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AutorisationFil {
    cible: CibleFil,
    version: u64,
    hash_entree: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChaineFil {
    // Lu pour que sa présence soit exigée ; l'exécutant n'en fait rien.
    #[serde(rename = "derniere_verification")]
    _derniere_verification: String,
    resultat: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VueFil {
    demande_id: String,
    etat: String,
    version: u64,
    cible: CibleFil,
    #[serde(default, deserialize_with = "non_nul")]
    autorisation: Option<AutorisationFil>,
    chaine: ChaineFil,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuptureFil {
    version: u64,
    raison: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VerificationFil {
    flux_type: String,
    flux_id: String,
    resultat: String,
    entrees: u64,
    #[serde(default, deserialize_with = "non_nul")]
    dernier_hash: Option<String>,
    #[serde(default, deserialize_with = "non_nul")]
    rupture: Option<RuptureFil>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AccuseFil {
    message_id: String,
    fait_id: String,
    flux_type: String,
    flux_id: String,
    version: u64,
    hash_entree: String,
    doublon: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefusFil {
    code: String,
}

/// Lit `corps` comme `T`, sans jamais recopier le corps dans l'erreur : seule
/// la position de la faute est rendue.
fn lire_fil<'a, T: Deserialize<'a>>(corps: &'a str, quoi: &str) -> Result<T, AppError> {
    serde_json::from_str(corps).map_err(|e| AppError::Analyse {
        quoi: format!("{quoi} (contrat de Kongruenz)"),
        detail: format!(
            "réponse hors contrat, ligne {} colonne {}",
            e.line(),
            e.column()
        ),
    })
}

/// Une valeur de la liste fermée `liste`, rendue avec sa durée de vie
/// statique, ou un refus.
fn dans_liste(valeur: &str, liste: &[&'static str], quoi: &str) -> Result<&'static str, AppError> {
    liste
        .iter()
        .copied()
        .find(|connu| *connu == valeur)
        .ok_or_else(|| AppError::Analyse {
            quoi: quoi.to_string(),
            detail: "valeur hors de la liste fermée du contrat".to_string(),
        })
}

fn version_positive(version: u64, quoi: &str) -> Result<u64, AppError> {
    if version >= 1 {
        Ok(version)
    } else {
        Err(AppError::Analyse {
            quoi: quoi.to_string(),
            detail: "une version commence à 1".to_string(),
        })
    }
}

impl CibleFil {
    fn en_domaine(&self) -> Result<CibleDeploiement, AppError> {
        Ok(CibleDeploiement {
            application: Application::depuis_nom(&self.application)?,
            revision: Revision::depuis_texte(&self.revision)?,
            environnement: EnvironnementDeploiement::depuis_nom(&self.environnement)?,
            substrat: Substrat::depuis_nom(&self.substrat)?,
        })
    }
}

/// Lit une vue de demande (`Deploiement`).
pub fn lire_vue(corps: &str) -> Result<VueDeploiement, AppError> {
    let fil: VueFil = lire_fil(corps, "vue de la demande")?;
    let autorisation = fil
        .autorisation
        .map(|a| {
            AutorisationLue::new(
                a.cible.en_domaine()?,
                a.version,
                HachageEntree::depuis_texte(&a.hash_entree)?,
            )
        })
        .transpose()?;
    VueDeploiement::new(
        IdentifiantDemande::depuis_texte(&fil.demande_id)?,
        EtatDemande::depuis_nom(&fil.etat)?,
        fil.version,
        fil.cible.en_domaine()?,
        autorisation,
        EtatChaine::depuis_nom(&fil.chaine.resultat)?,
    )
}

/// Lit une vérification de chaîne (`Verification`).
pub fn lire_verification(corps: &str) -> Result<VerificationLue, AppError> {
    let fil: VerificationFil = lire_fil(corps, "vérification de la chaîne")?;
    if let Some(rupture) = &fil.rupture {
        version_positive(rupture.version, "version de la rupture")?;
        dans_liste(&rupture.raison, RAISONS_RUPTURE, "raison de la rupture")?;
    }
    Ok(VerificationLue {
        flux_type: dans_liste(&fil.flux_type, TYPES_FLUX, "type de flux")?,
        verification: VerificationChaine {
            flux_id: IdentifiantDemande::depuis_texte(&fil.flux_id)?,
            resultat: EtatChaine::depuis_nom(&fil.resultat)?,
            entrees: fil.entrees,
            dernier_hash: fil
                .dernier_hash
                .as_deref()
                .map(HachageEntree::depuis_texte)
                .transpose()?,
        },
    })
}

/// Lit un accusé (`Accuse`).
pub fn lire_accuse(corps: &str) -> Result<AccuseLu, AppError> {
    let fil: AccuseFil = lire_fil(corps, "accusé")?;
    IdentifiantDemande::depuis_texte(&fil.fait_id)?;
    HachageEntree::depuis_texte(&fil.hash_entree)?;
    Ok(AccuseLu {
        message_id: IdentifiantDemande::depuis_texte(&fil.message_id)?
            .texte()
            .to_string(),
        flux_type: dans_liste(&fil.flux_type, TYPES_FLUX, "type de flux")?,
        flux_id: IdentifiantDemande::depuis_texte(&fil.flux_id)?
            .texte()
            .to_string(),
        version: version_positive(fil.version, "version de l'accusé")?,
        doublon: fil.doublon,
    })
}

/// Lit un refus (`Refus`) et rend son code, l'un de [`CODES_REFUS`].
pub fn lire_refus(corps: &str) -> Result<&'static str, AppError> {
    let fil: RefusFil = lire_fil(corps, "refus")?;
    dans_liste(&fil.code, CODES_REFUS, "code de refus")
}

/// La commande d'un compte rendu, telle qu'elle part sur le fil.
pub fn commande(compte_rendu: &CompteRendu) -> Value {
    let charge = match compte_rendu {
        CompteRendu::Application {
            demande_id,
            revision,
            substrat,
        } => json!({
            "demande_id": demande_id.texte(),
            "revision": revision.texte(),
            "substrat": substrat.nom(),
        }),
        CompteRendu::Echec {
            demande_id,
            substrat,
            motif,
        } => json!({
            "demande_id": demande_id.texte(),
            "substrat": substrat.nom(),
            "motif": motif.nom(),
        }),
    };
    json!({
        "message_id": compte_rendu.message_id(),
        "type": compte_rendu.type_message(),
        "version": VERSION_COMMANDE,
        "charge": charge,
    })
}

// ─────────────────────────────────────────────────────────────
// Transport
// ─────────────────────────────────────────────────────────────

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(DELAI_APPEL))
        // Un refus porte son code dans le corps : on lit le corps des 4xx.
        .http_status_as_error(false)
        // Aucune redirection suivie : ni le formulaire qui porte le secret,
        // ni l'en-tête qui porte le jeton ne repartent vers une autre adresse.
        .max_redirects(0)
        .build()
        .into()
}

/// Statut et corps d'une réponse, borné en taille.
fn statut_et_corps(
    reponse: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    service: &str,
) -> Result<(u16, String), AppError> {
    let mut reponse = reponse.map_err(|e| AppError::ServiceTiers {
        service: service.to_string(),
        detail: format!("appel impossible : {e}"),
    })?;
    let statut = reponse.status().as_u16();
    let corps = reponse
        .body_mut()
        .with_config()
        .limit(TAILLE_MAXIMALE_REPONSE)
        .read_to_string()
        .map_err(|_| AppError::ServiceTiers {
            service: service.to_string(),
            detail: format!("HTTP {statut}, réponse illisible ou au-delà de 1 Mio"),
        })?;
    Ok((statut, corps))
}

/// Marge avant l'échéance d'un jeton : en deçà, il est renouvelé plutôt que
/// présenté (un appel peut durer quelques secondes).
const MARGE_JETON: Duration = Duration::from_secs(30);

/// Jeton machine de l'exécutant, obtenu par client credentials auprès du
/// royaume, et gardé **jusqu'à son échéance** (`expires_in`, moins une
/// marge). Story L.5 : la réconciliation peut durer plus que la vie d'un
/// jeton (900 s contre 300 s sur poste-k3d) ; le compte rendu qui suit part
/// alors avec un jeton neuf, et non avec celui des lectures, que Kongruenz
/// refuserait (`jeton_expire`).
pub struct JetonClientCredentials {
    url: String,
    client_id: String,
    portee: String,
    secret: Redacted<String>,
    agent: ureq::Agent,
    obtenu: Mutex<Option<(Redacted<String>, Option<Instant>)>>,
}

impl std::fmt::Debug for JetonClientCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JetonClientCredentials")
            .field("url", &self.url)
            .field("client_id", &self.client_id)
            .field("portee", &self.portee)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct ReponseJeton {
    access_token: Redacted<String>,
    /// Durée de vie en secondes (RFC 6749 § 5.1, recommandée). Absente : le
    /// jeton est gardé pour le processus, comme avant L.5.
    #[serde(default)]
    expires_in: Option<u64>,
}

impl JetonClientCredentials {
    /// Construit la source du jeton.
    pub fn new(url: String, client_id: String, portee: String, secret: Redacted<String>) -> Self {
        Self {
            url,
            client_id,
            portee,
            secret,
            agent: agent(),
            obtenu: Mutex::new(None),
        }
    }

    /// Le jeton : celui déjà obtenu tant qu'il n'approche pas de son
    /// échéance, sinon un neuf.
    fn jeton(&self) -> Result<Redacted<String>, AppError> {
        let mut obtenu = self.obtenu.lock().map_err(|_| AppError::Configuration {
            detail: "verrou du jeton empoisonné".to_string(),
        })?;
        if let Some((jeton, echeance)) = obtenu.as_ref() {
            if echeance.is_none_or(|e| Instant::now() < e) {
                return Ok(jeton.clone());
            }
        }
        let demande_a = Instant::now();
        let reponse = self.agent.post(&self.url).send_form([
            ("grant_type", "client_credentials"),
            ("client_id", self.client_id.as_str()),
            ("client_secret", self.secret.exposer().as_str()),
            ("scope", self.portee.as_str()),
        ]);
        let (statut, corps) = statut_et_corps(reponse, "royaume")?;
        let refus_d_authentification = || AppError::Authentification {
            secret: Redacted::new("secret du client de l'exécutant".to_string()),
        };
        match statut {
            200 => {}
            400 | 401 | 403 => return Err(refus_d_authentification()),
            autre => {
                return Err(AppError::ServiceTiers {
                    service: "royaume".to_string(),
                    detail: format!("HTTP {autre} à la demande de jeton"),
                })
            }
        }
        let lu: ReponseJeton = serde_json::from_str(&corps).map_err(|_| AppError::Analyse {
            quoi: "réponse du royaume".to_string(),
            detail: "access_token absent ou illisible".to_string(),
        })?;
        if lu.access_token.exposer().trim().is_empty() {
            return Err(refus_d_authentification());
        }
        let echeance = lu
            .expires_in
            .map(|secondes| demande_a + Duration::from_secs(secondes).saturating_sub(MARGE_JETON));
        *obtenu = Some((lu.access_token.clone(), echeance));
        Ok(lu.access_token)
    }
}

/// Le client de Kongruenz.
pub struct ClientKongruenz {
    base: String,
    jeton: JetonClientCredentials,
    agent: ureq::Agent,
}

impl std::fmt::Debug for ClientKongruenz {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientKongruenz")
            .field("base", &self.base)
            .field("jeton", &self.jeton)
            .finish_non_exhaustive()
    }
}

impl ClientKongruenz {
    /// Construit le client. `base` est l'adresse de Kongruenz, sans `/`
    /// final.
    pub fn new(base: String, jeton: JetonClientCredentials) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            jeton,
            agent: agent(),
        }
    }

    fn autorisation(&self) -> Result<String, AppError> {
        Ok(format!("Bearer {}", self.jeton.jeton()?.exposer()))
    }

    fn lire_route(&self, chemin: &str) -> Result<(u16, String), AppError> {
        let entete = self.autorisation()?;
        let reponse = self
            .agent
            .get(format!("{}{chemin}", self.base))
            .header("Authorization", &entete)
            .header("Accept", "application/json")
            .call();
        statut_et_corps(reponse, "kongruenz")
    }

    /// L'erreur d'une réponse non attendue : le statut, et le code de refus
    /// s'il est dans la liste fermée. Jamais le corps.
    fn refus(statut: u16, corps: &str, demande: &IdentifiantDemande) -> AppError {
        match (statut, lire_refus(corps)) {
            (404, _) => AppError::Introuvable {
                quoi: format!("demande de déploiement {demande} chez Kongruenz"),
            },
            (_, Ok(code)) => AppError::ServiceTiers {
                service: "kongruenz".to_string(),
                detail: format!("HTTP {statut}, refus {code}"),
            },
            (_, Err(_)) => AppError::ServiceTiers {
                service: "kongruenz".to_string(),
                detail: format!("HTTP {statut}, refus hors contrat"),
            },
        }
    }
}

impl LectureDeploiements for ClientKongruenz {
    fn lire(&self, demande: &IdentifiantDemande) -> Result<VueDeploiement, AppError> {
        let (statut, corps) = self.lire_route(&format!("/v1/deploiements/{demande}"))?;
        if statut != 200 {
            return Err(Self::refus(statut, &corps, demande));
        }
        lire_vue(&corps)
    }

    fn verifier_chaine(
        &self,
        demande: &IdentifiantDemande,
    ) -> Result<VerificationChaine, AppError> {
        let (statut, corps) = self.lire_route(&format!(
            "/v1/audit/{FLUX_DEPLOIEMENT}/{demande}/verification"
        ))?;
        if statut != 200 {
            return Err(Self::refus(statut, &corps, demande));
        }
        let lue = lire_verification(&corps)?;
        if lue.flux_type != FLUX_DEPLOIEMENT {
            return Err(AppError::Analyse {
                quoi: "vérification de la chaîne".to_string(),
                detail: format!(
                    "flux {} rendu à la place de {FLUX_DEPLOIEMENT}",
                    lue.flux_type
                ),
            });
        }
        Ok(lue.verification)
    }
}

impl RenduCompte for ClientKongruenz {
    fn rendre(&self, compte_rendu: &CompteRendu) -> Result<AccuseCompteRendu, AppError> {
        let entete = self.autorisation()?;
        let reponse = self
            .agent
            .post(format!("{}/v1/commandes", self.base))
            .header("Authorization", &entete)
            .header("Accept", "application/json")
            .send_json(commande(compte_rendu));
        let (statut, corps) = statut_et_corps(reponse, "kongruenz")?;
        if !matches!(statut, 200 | 202) {
            return Err(Self::refus(statut, &corps, compte_rendu.demande_id()));
        }
        let accuse = lire_accuse(&corps)?;
        let attendu = accuse.message_id == compte_rendu.message_id()
            && accuse.flux_type == FLUX_DEPLOIEMENT
            && accuse.flux_id == compte_rendu.demande_id().texte();
        if !attendu {
            return Err(AppError::Analyse {
                quoi: "accusé de Kongruenz".to_string(),
                detail: "l'accusé ne porte pas sur le compte rendu envoyé".to_string(),
            });
        }
        Ok(AccuseCompteRendu {
            doublon: accuse.doublon,
        })
    }
}
