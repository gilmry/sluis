//! Le déploiement consenti, vu de l'exécutant (ADR-047 § 4 et § 5 ; ADR-019 de
//! Kongruenz § 3).
//!
//! L'exécutant est un abonné **sans modèle de langage** : il ne lit que des
//! valeurs typées, fermées, et c'est ce module qui décide, à partir d'elles,
//! s'il agit, s'il s'abstient ou s'il refuse, et avec quel motif. Le client
//! HTTP de Kongruenz, le dépôt cible et Flux sont des adaptateurs : ils
//! traduisent, ils ne jugent pas.
//!
//! **Le contrat appartient à Kongruenz** (ADR-047 § 6). Les énumérations
//! ci-dessous en sont la lecture fermée, pas une copie : un test de contrat
//! (`tests/contrat_kongruenz.rs`) les confronte aux schémas du dépôt voisin, et
//! la version lue est épinglée ici seulement, dans
//! [`VERSION_CONTRAT_KONGRUENZ`].

use std::fmt;

use sha2::{Digest, Sha256};

use crate::domain::AppError;

/// Version du contrat de Kongruenz que cet exécutant lit (`info.version` de
/// `docs/contrat/openapi.yaml`). **Seul endroit où elle est écrite.**
pub const VERSION_CONTRAT_KONGRUENZ: &str = "0.4.0";

/// Préfixe de la dérivation des identifiants de message : changer la forme
/// d'un compte rendu change ce préfixe, jamais en silence.
const DERIVATION_MESSAGE: &str = "sluis-executant/compte-rendu/v1";

/// Déclare une énumération fermée lue dans le contrat : ses variantes, leur
/// nom sur le fil, la liste complète et la lecture qui refuse tout le reste.
macro_rules! enumeration_fermee {
    (
        $(#[$doc:meta])*
        $nom:ident, $quoi:literal { $($variante:ident => $texte:literal),+ $(,)? }
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $nom {
            $(
                #[doc = concat!("`", $texte, "`")]
                $variante
            ),+
        }

        impl $nom {
            /// Toutes les valeurs, dans l'ordre du contrat.
            pub const TOUS: &'static [$nom] = &[$($nom::$variante),+];

            /// Le nom sur le fil, celui du contrat.
            pub const fn nom(&self) -> &'static str {
                match self {
                    $($nom::$variante => $texte),+
                }
            }

            /// Lit une valeur fermée ; toute autre chaîne est refusée.
            pub fn depuis_nom(texte: &str) -> Result<Self, AppError> {
                match texte {
                    $($texte => Ok($nom::$variante),)+
                    _ => Err(AppError::Analyse {
                        quoi: $quoi.to_string(),
                        detail: "valeur hors de la liste fermée du contrat".to_string(),
                    }),
                }
            }
        }

        impl fmt::Display for $nom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.nom())
            }
        }
    };
}

enumeration_fermee! {
    /// Application déployable, liste fermée du contrat (`Application`).
    Application, "application" {
        KongruenzTranche => "kongruenz-tranche",
        Taginy => "taginy",
        Carnet => "carnet",
    }
}

enumeration_fermee! {
    /// Environnement visé par un déploiement (`Environnement` du contrat).
    ///
    /// Distinct de [`crate::domain::Environnement`], qui admet `integration`
    /// pour les cellules OpenTofu : le contrat de Kongruenz le refuse.
    EnvironnementDeploiement, "environnement" {
        Dev => "dev",
        Staging => "staging",
        Production => "production",
    }
}

enumeration_fermee! {
    /// Substrat d'exécution (`Substrat` du contrat, ceux d'ADR-018 de
    /// Kongruenz). Un exécutant n'en sert qu'un.
    Substrat, "substrat" {
        PosteK3d => "poste-k3d",
        VpsK3d => "vps-k3d",
        VpsK3s => "vps-k3s",
        GrappeK3s => "grappe-k3s",
        ZonesEclatees => "zones-eclatees",
        Federation => "federation",
    }
}

enumeration_fermee! {
    /// État d'une demande, celui de son dernier fait (`EtatDeploiement`).
    EtatDemande, "état de la demande" {
        Demandee => "demandee",
        Autorisee => "autorisee",
        Appliquee => "appliquee",
        Echouee => "echouee",
    }
}

enumeration_fermee! {
    /// Résultat du rejeu d'une chaîne d'audit.
    EtatChaine, "résultat de la chaîne" {
        Intacte => "intacte",
        Rompue => "rompue",
    }
}

enumeration_fermee! {
    /// Motif d'échec rendu par l'exécutant (`MotifEchec`), jamais un message.
    MotifEchec, "motif d'échec" {
        RevisionIntrouvable => "revision_introuvable",
        ReconciliationEchouee => "reconciliation_echouee",
        PointIrreversible => "point_irreversible",
        SubstratDifferent => "substrat_different",
        ChaineRompue => "chaine_rompue",
        DepotNonConforme => "depot_non_conforme",
    }
}

/// Vrai si `texte` ne compte que des chiffres hexadécimaux minuscules.
fn hexadecimal_minuscule(texte: &str) -> bool {
    texte
        .chars()
        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

/// Identifiant d'une demande : un UUID, forme canonique en minuscules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdentifiantDemande(String);

impl IdentifiantDemande {
    /// Lit un UUID `8-4-4-4-12` hexadécimal. Les majuscules sont ramenées en
    /// minuscules (un UUID est insensible à la casse) ; tout le reste est
    /// refusé, avant le moindre appel réseau.
    pub fn depuis_texte(texte: &str) -> Result<Self, AppError> {
        let minuscule = texte.to_ascii_lowercase();
        let groupes: Vec<&str> = minuscule.split('-').collect();
        let longueurs = [8, 4, 4, 4, 12];
        let valide = groupes.len() == longueurs.len()
            && groupes.iter().zip(longueurs).all(|(groupe, longueur)| {
                groupe.len() == longueur && hexadecimal_minuscule(groupe)
            });
        if valide {
            Ok(Self(minuscule))
        } else {
            Err(AppError::Analyse {
                quoi: "identifiant de demande".to_string(),
                detail: "un UUID 8-4-4-4-12 hexadécimal est attendu".to_string(),
            })
        }
    }

    /// La forme canonique.
    pub fn texte(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IdentifiantDemande {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Une révision Git : un commit complet, 40 hexadécimaux minuscules. Jamais
/// une branche, jamais un préfixe.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Revision(String);

impl Revision {
    /// Lit une révision ; toute autre forme est refusée.
    pub fn depuis_texte(texte: &str) -> Result<Self, AppError> {
        if texte.len() == 40 && hexadecimal_minuscule(texte) {
            Ok(Self(texte.to_string()))
        } else {
            Err(AppError::Analyse {
                quoi: "révision".to_string(),
                detail: "un commit complet de 40 hexadécimaux minuscules est attendu".to_string(),
            })
        }
    }

    /// Le commit.
    pub fn texte(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Un hachage d'entrée d'audit : SHA-256, 64 hexadécimaux minuscules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HachageEntree(String);

impl HachageEntree {
    /// Lit un hachage ; toute autre forme est refusée.
    pub fn depuis_texte(texte: &str) -> Result<Self, AppError> {
        if texte.len() == 64 && hexadecimal_minuscule(texte) {
            Ok(Self(texte.to_string()))
        } else {
            Err(AppError::Analyse {
                quoi: "hachage d'entrée".to_string(),
                detail: "64 hexadécimaux minuscules sont attendus".to_string(),
            })
        }
    }

    /// Le hachage.
    pub fn texte(&self) -> &str {
        &self.0
    }
}

/// Une version de fait dans un flux : un entier strictement positif.
fn version_de_fait(version: u64, quoi: &str) -> Result<u64, AppError> {
    if version >= 1 {
        Ok(version)
    } else {
        Err(AppError::Analyse {
            quoi: quoi.to_string(),
            detail: "une version commence à 1".to_string(),
        })
    }
}

/// La cible d'un déploiement, telle qu'un fait signé la porte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CibleDeploiement {
    /// Application, liste fermée.
    pub application: Application,
    /// Commit complet.
    pub revision: Revision,
    /// Environnement visé.
    pub environnement: EnvironnementDeploiement,
    /// Substrat visé.
    pub substrat: Substrat,
}

/// Le fait `Autorisee` tel que la vue le sert : la cible **lue dans sa propre
/// charge signée**, sa version dans le flux et son hachage d'entrée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutorisationLue {
    cible: CibleDeploiement,
    version: u64,
    hash_entree: HachageEntree,
}

impl AutorisationLue {
    /// Construit l'autorisation lue ; une version nulle est refusée.
    pub fn new(
        cible: CibleDeploiement,
        version: u64,
        hash_entree: HachageEntree,
    ) -> Result<Self, AppError> {
        Ok(Self {
            cible,
            version: version_de_fait(version, "version de l'autorisation")?,
            hash_entree,
        })
    }

    /// La cible signée.
    pub fn cible(&self) -> &CibleDeploiement {
        &self.cible
    }

    /// Version du fait `Autorisee`.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Hachage d'entrée du fait `Autorisee`.
    pub fn hash_entree(&self) -> &HachageEntree {
        &self.hash_entree
    }
}

/// La vue d'une demande (`GET /v1/deploiements/{demande_id}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VueDeploiement {
    demande_id: IdentifiantDemande,
    etat: EtatDemande,
    version: u64,
    cible_demandee: CibleDeploiement,
    autorisation: Option<AutorisationLue>,
    chaine: EtatChaine,
}

impl VueDeploiement {
    /// Construit la vue ; une version nulle est refusée.
    pub fn new(
        demande_id: IdentifiantDemande,
        etat: EtatDemande,
        version: u64,
        cible_demandee: CibleDeploiement,
        autorisation: Option<AutorisationLue>,
        chaine: EtatChaine,
    ) -> Result<Self, AppError> {
        Ok(Self {
            demande_id,
            etat,
            version: version_de_fait(version, "version de la vue")?,
            cible_demandee,
            autorisation,
            chaine,
        })
    }

    /// Identifiant de la demande.
    pub fn demande_id(&self) -> &IdentifiantDemande {
        &self.demande_id
    }

    /// État, celui du dernier fait.
    pub fn etat(&self) -> EtatDemande {
        self.etat
    }

    /// Version du dernier fait.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// La cible **demandée** (charge de `Demandee`). L'exécutant ne s'en sert
    /// jamais pour agir : seule la cible signée de l'autorisation compte.
    pub fn cible_demandee(&self) -> &CibleDeploiement {
        &self.cible_demandee
    }

    /// L'autorisation, présente dès que la demande est autorisée.
    pub fn autorisation(&self) -> Option<&AutorisationLue> {
        self.autorisation.as_ref()
    }

    /// État de la chaîne de la demande, vérifiée à la lecture.
    pub fn chaine(&self) -> EtatChaine {
        self.chaine
    }
}

/// Le rejeu de la chaîne d'une demande
/// (`GET /v1/audit/deploiement.demande/{id}/verification`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationChaine {
    /// Le flux vérifié.
    pub flux_id: IdentifiantDemande,
    /// Intacte ou rompue.
    pub resultat: EtatChaine,
    /// Nombre d'entrées rejouées.
    pub entrees: u64,
    /// Hachage de la dernière entrée, absent d'un flux vide.
    pub dernier_hash: Option<HachageEntree>,
}

/// Pourquoi l'exécutant ne fait rien, et ne rend rien.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abstention {
    /// La demande n'est pas (encore) autorisée : il n'y a rien à faire, et
    /// Kongruenz refuserait un constat (`non_autorisee`).
    NonAutorisee,
    /// La demande est déjà close ; elle n'est jamais rejouée.
    DejaClose(EtatDemande),
    /// La vue servie n'est pas celle de la demande reçue.
    AutreDemande,
}

/// Premier jugement, sur la seule vue : agir ensuite, ou s'abstenir.
///
/// Rend `None` quand la demande est autorisée et que la suite (vérification
/// de la chaîne) doit être jouée.
pub fn juger_etat(vue: &VueDeploiement, demande: &IdentifiantDemande) -> Option<Abstention> {
    if vue.demande_id() != demande {
        return Some(Abstention::AutreDemande);
    }
    match vue.etat() {
        EtatDemande::Autorisee => None,
        EtatDemande::Demandee => Some(Abstention::NonAutorisee),
        close @ (EtatDemande::Appliquee | EtatDemande::Echouee) => {
            Some(Abstention::DejaClose(close))
        }
    }
}

/// Second jugement, avant d'agir : la chaîne, puis le substrat.
///
/// Rend la cible **signée** de l'autorisation, ou le motif du refus.
pub fn juger_autorisation(
    vue: &VueDeploiement,
    verification: &VerificationChaine,
    substrat_local: Substrat,
) -> Result<CibleDeploiement, MotifEchec> {
    // La chaîne d'abord : un fait non vérifié ne dit rien de fiable, pas même
    // son substrat.
    let autorisation = vue.autorisation().ok_or(MotifEchec::ChaineRompue)?;
    let rejeu_de_cette_demande = &verification.flux_id == vue.demande_id();
    let intacte =
        vue.chaine() == EtatChaine::Intacte && verification.resultat == EtatChaine::Intacte;
    // Le rejeu ne rend que le dernier hachage : l'autorisation doit donc être
    // la dernière entrée vérifiée, à la même version que la vue.
    let autorisation_en_tete = verification.dernier_hash.as_ref()
        == Some(autorisation.hash_entree())
        && verification.entrees == autorisation.version()
        && vue.version() == autorisation.version();
    if !(rejeu_de_cette_demande && intacte && autorisation_en_tete) {
        return Err(MotifEchec::ChaineRompue);
    }
    if autorisation.cible().substrat != substrat_local {
        return Err(MotifEchec::SubstratDifferent);
    }
    Ok(autorisation.cible().clone())
}

/// Ce que le dépôt cible dit de lui-même à la révision autorisée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatDepot {
    /// À la révision, conforme au contrat du dépôt cible (ADR-034).
    Conforme,
    /// La copie locale n'est pas à la révision autorisée.
    RevisionAbsente,
    /// À la révision, mais non conforme.
    NonConforme,
}

/// Juge le dépôt : seul `Conforme` laisse passer.
pub fn juger_depot(etat: EtatDepot) -> Result<(), MotifEchec> {
    match etat {
        EtatDepot::Conforme => Ok(()),
        EtatDepot::RevisionAbsente => Err(MotifEchec::RevisionIntrouvable),
        EtatDepot::NonConforme => Err(MotifEchec::DepotNonConforme),
    }
}

/// Ce que Flux a fait de la révision nommée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueReconciliation {
    /// La révision nommée est appliquée.
    Appliquee,
    /// La source ne trouve pas la révision.
    RevisionIntrouvable,
    /// La réconciliation a échoué ou n'a pas abouti dans le délai.
    Echouee,
    /// La réconciliation s'arrête devant un point irréversible.
    PointIrreversible,
}

/// Juge l'issue de la réconciliation.
pub fn juger_reconciliation(issue: IssueReconciliation) -> Result<(), MotifEchec> {
    match issue {
        IssueReconciliation::Appliquee => Ok(()),
        IssueReconciliation::RevisionIntrouvable => Err(MotifEchec::RevisionIntrouvable),
        IssueReconciliation::Echouee => Err(MotifEchec::ReconciliationEchouee),
        IssueReconciliation::PointIrreversible => Err(MotifEchec::PointIrreversible),
    }
}

/// Le compte rendu de l'exécutant à Kongruenz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompteRendu {
    /// `deploiement.demande.ConstaterApplication` : la révision et le
    /// substrat **autorisés**.
    Application {
        /// La demande.
        demande_id: IdentifiantDemande,
        /// La révision réconciliée.
        revision: Revision,
        /// Le substrat de l'exécutant, égal à celui de l'autorisation.
        substrat: Substrat,
    },
    /// `deploiement.demande.ConstaterEchec` : un motif fermé.
    Echec {
        /// La demande.
        demande_id: IdentifiantDemande,
        /// Le substrat **de l'exécutant** (attente-l2 L2-4 de Kongruenz :
        /// c'est ce qui rend `substrat_different` rendable).
        substrat: Substrat,
        /// Le motif.
        motif: MotifEchec,
    },
}

impl CompteRendu {
    /// Le type de la commande sur le bus.
    pub fn type_message(&self) -> &'static str {
        match self {
            CompteRendu::Application { .. } => "deploiement.demande.ConstaterApplication",
            CompteRendu::Echec { .. } => "deploiement.demande.ConstaterEchec",
        }
    }

    /// La demande visée.
    pub fn demande_id(&self) -> &IdentifiantDemande {
        match self {
            CompteRendu::Application { demande_id, .. } | CompteRendu::Echec { demande_id, .. } => {
                demande_id
            }
        }
    }

    /// L'identifiant du message, **dérivé** du compte rendu : le même compte
    /// rendu porte toujours le même identifiant, si bien qu'un exécutant
    /// relancé après une coupure obtient de Kongruenz l'accusé du premier
    /// envoi (`doublon`), sans second fait.
    ///
    /// Un UUID de version 8 (RFC 9562), tiré des 16 premiers octets d'un
    /// SHA-256 du type, de la demande et du contenu fermé du compte rendu.
    pub fn message_id(&self) -> String {
        let contenu = match self {
            CompteRendu::Application {
                revision, substrat, ..
            } => format!("{revision}|{substrat}"),
            CompteRendu::Echec {
                substrat, motif, ..
            } => format!("{motif}|{substrat}"),
        };
        let empreinte = Sha256::digest(format!(
            "{DERIVATION_MESSAGE}|{}|{}|{contenu}",
            self.type_message(),
            self.demande_id()
        ));
        let mut octets = [0u8; 16];
        octets.copy_from_slice(&empreinte[..16]);
        octets[6] = (octets[6] & 0x0f) | 0x80;
        octets[8] = (octets[8] & 0x3f) | 0x80;
        let hex: String = octets.iter().map(|o| format!("{o:02x}")).collect();
        format!(
            "{}-{}-{}-{}-{}",
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..32]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_enumerations_se_relisent() {
        for a in Application::TOUS {
            assert_eq!(Application::depuis_nom(a.nom()).ok(), Some(*a));
        }
        for m in MotifEchec::TOUS {
            assert_eq!(MotifEchec::depuis_nom(m.nom()).ok(), Some(*m));
        }
        assert!(Substrat::depuis_nom("kind").is_err());
        assert!(EnvironnementDeploiement::depuis_nom("integration").is_err());
    }
}
