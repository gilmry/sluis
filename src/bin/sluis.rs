//! `sluis` — interface en ligne de commande.
//!
//! Le pendant humain du serveur MCP : les mêmes cas d'usage, rendus lisibles à
//! l'écran. Aucune logique métier n'est réécrite ici, seulement du formatage.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sluis::application::ports::{DepotInventaire, Diagnostic};
use sluis::configuration::Configuration;
use sluis::domain::EtatBinaire;
use sluis::infrastructure::diagnostic::DiagnosticSysteme;
use sluis::infrastructure::fs_inventaire::FsInventaire;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let commande = arguments.first().map(String::as_str).unwrap_or("aide");

    let resultat = match commande {
        "doctor" => doctor(),
        "inventory" => inventaire(arguments.get(1).map(String::as_str)),
        "profiles" => profils(arguments.get(1).map(String::as_str)),
        "contract" => contrat(arguments.get(1).map(String::as_str)),
        "executer-demande" => return executer_demande(&arguments[1..]),
        "aide" | "--help" | "-h" => {
            aide();
            Ok(())
        }
        autre => {
            eprintln!("commande inconnue : {autre}");
            aide();
            return ExitCode::FAILURE;
        }
    };

    match resultat {
        Ok(()) => ExitCode::SUCCESS,
        Err(erreur) => {
            eprintln!("sluis : {erreur}");
            ExitCode::FAILURE
        }
    }
}

fn aide() {
    println!(
        "sluis {} — l'écluse\n\n\
         Commandes :\n  \
           doctor              état des moteurs et des identifiants\n  \
           inventory <racine>  matrice topologies × environnements\n  \
           profiles <racine>   profils de cluster\n  \
           contract [1|2]      schéma du contrat du dépôt cible (ADR-034, ADR-048), en JSON\n  \
           executer-demande <demande_id>\n                      \
         exécutant : applique une demande de déploiement consentie (ADR-047)\n\n\
         Configuration : SLUIS_CONFIG (défaut : sluis.toml)",
        env!("CARGO_PKG_VERSION")
    );
}

/// `sluis executer-demande <demande_id>` : l'exécutant traite une demande et
/// se termine (ADR-047 § 4). Aucune écoute, aucun port.
///
/// Codes de sortie : 0 si la demande est appliquée ou s'il n'y a rien à
/// faire, 2 si un échec est constaté et rendu à Kongruenz, 1 sur erreur
/// (rien n'a été rendu).
fn executer_demande(arguments: &[String]) -> ExitCode {
    match executer_demande_ou_erreur(arguments) {
        Ok(code) => code,
        Err(erreur) => {
            eprintln!("sluis executer-demande : {erreur}");
            ExitCode::FAILURE
        }
    }
}

fn executer_demande_ou_erreur(arguments: &[String]) -> Result<ExitCode, sluis::domain::AppError> {
    use sluis::application::executant::Issue;
    use sluis::domain::{Abstention, AppError, CompteRendu, IdentifiantDemande};
    use sluis::infrastructure::executant::{lire_secret, traiter_demande};

    // Un seul argument : l'identifiant. Le secret n'a pas de place ici.
    let [texte] = arguments else {
        return Err(AppError::Configuration {
            detail: "un seul argument attendu, l'identifiant de la demande ; le secret du \
                     client ne passe jamais en argument"
                .to_string(),
        });
    };
    let demande = IdentifiantDemande::depuis_texte(texte)?;

    let chemin = std::env::var("SLUIS_CONFIG").unwrap_or_else(|_| "sluis.toml".to_string());
    let configuration = Configuration::charger(Some(Path::new(&chemin)))?;
    let section =
        configuration
            .fichier
            .executant
            .as_ref()
            .ok_or_else(|| AppError::Configuration {
                detail: format!("section [executant] absente de {chemin}"),
            })?;
    let secret = lire_secret(
        |nom| std::env::var(nom).ok(),
        |fichier| {
            std::fs::read_to_string(fichier).map_err(|e| AppError::EntreeSortie {
                chemin: fichier.to_string(),
                detail: e.to_string(),
            })
        },
    )?;
    let fournisseurs = configuration.fichier.tofu.fournisseurs_autorises.clone();

    let issue = traiter_demande(section, secret, fournisseurs, &demande)?;
    let deja = |doublon: bool| if doublon { ", déjà reçu" } else { "" };
    Ok(match issue {
        Issue::Abstention(abstention) => {
            let raison = match abstention {
                Abstention::NonAutorisee => "non autorisée".to_string(),
                Abstention::DejaClose(etat) => format!("déjà close ({etat})"),
                Abstention::AutreDemande => "vue d'une autre demande".to_string(),
            };
            println!("demande {demande} : rien à faire, {raison}");
            ExitCode::SUCCESS
        }
        Issue::Rendu {
            compte_rendu:
                CompteRendu::Application {
                    revision, substrat, ..
                },
            doublon,
        } => {
            println!(
                "demande {demande} : appliquée, révision {revision} sur {substrat} \
                 (constat accepté{})",
                deja(doublon)
            );
            ExitCode::SUCCESS
        }
        Issue::Rendu {
            compte_rendu: CompteRendu::Echec { motif, .. },
            doublon,
        } => {
            println!(
                "demande {demande} : échec constaté, motif {motif} (constat accepté{})",
                deja(doublon)
            );
            ExitCode::from(2)
        }
    })
}

/// Imprime le schéma du contrat du dépôt cible. C'est cette sortie, et elle
/// seule, qui produit `contrat/depot-cible.v1.json` et `.v2.json`
/// (`make contrat`).
/// `sluis contract` rend la v1, `sluis contract 2` la v2 (ADR-048) ; toute
/// autre version est refusée.
fn contrat(version: Option<&str>) -> Result<(), sluis::domain::AppError> {
    let schema = match version {
        None | Some("1") => serde_json::to_string_pretty(&sluis::domain::ContratDepot::courant()),
        Some("2") => serde_json::to_string_pretty(&sluis::domain::ContratDepotV2::courant()),
        Some(_) => {
            return Err(sluis::domain::AppError::Configuration {
                detail: "version du contrat du dépôt cible : 1 ou 2".to_string(),
            })
        }
    }
    .map_err(|e| sluis::domain::AppError::Analyse {
        quoi: "contrat du dépôt cible".to_string(),
        detail: e.to_string(),
    })?;
    println!("{schema}");
    Ok(())
}

fn doctor() -> Result<(), sluis::domain::AppError> {
    let rapport = DiagnosticSysteme::depuis_environnement().etablir()?;
    println!("sluis {} — diagnostic\n", rapport.version);

    println!("Moteurs :");
    for moteur in &rapport.moteurs {
        let (marque, detail) = match &moteur.etat {
            EtatBinaire::Disponible { chemin } => ("✓", chemin.clone()),
            EtatBinaire::NonExecutable { chemin } => {
                ("!", format!("{chemin} (présent, non exécutable)"))
            }
            EtatBinaire::Absent => ("✗", "absent".to_string()),
        };
        println!(
            "  {marque} {:<18} {:<38} {}",
            moteur.nom, detail, moteur.role
        );
    }

    println!("\nIdentifiants OVH :");
    for identifiant in &rapport.identifiants {
        println!(
            "  {} {}",
            if identifiant.present { "✓" } else { "✗" },
            identifiant.variable
        );
    }

    let indisponibles = rapport.moteurs_indisponibles().len();
    if indisponibles > 0 {
        println!(
            "\n{indisponibles} moteur(s) indisponible(s). Ce n'est pas une panne : les outils \
             qui en dépendent rendront une erreur nommant le binaire, les autres fonctionnent."
        );
    }
    Ok(())
}

fn racine_ou_defaut(argument: Option<&str>) -> Result<PathBuf, sluis::domain::AppError> {
    match argument {
        Some(chemin) => Ok(PathBuf::from(chemin)),
        None => Err(sluis::domain::AppError::Configuration {
            detail: "chemin de la racine d'infrastructure attendu".to_string(),
        }),
    }
}

fn inventaire(argument: Option<&str>) -> Result<(), sluis::domain::AppError> {
    let racine = racine_ou_defaut(argument)?;
    let matrice = FsInventaire::new().decouvrir_matrice(&racine.display().to_string())?;

    println!("Topologies    : {}", matrice.topologies.len());
    for topologie in &matrice.topologies {
        let environnements: Vec<String> = matrice
            .cellules
            .iter()
            .filter(|c| c.topologie == *topologie)
            .map(|c| c.environnement.to_string())
            .collect();
        println!("  {topologie:<5} → {}", environnements.join(", "));
    }
    println!("Environnements: {}", matrice.environnements.len());
    println!("Profils       : {}", matrice.profils.len());
    println!("Modules        : {}", matrice.modules.len());
    if !matrice.ignores.is_empty() {
        println!(
            "\nNon reconnus (signalés, pas tus) : {}",
            matrice.ignores.join(", ")
        );
    }
    Ok(())
}

fn profils(argument: Option<&str>) -> Result<(), sluis::domain::AppError> {
    let racine = racine_ou_defaut(argument)?;
    let profils = FsInventaire::new().lire_profils(&racine.display().to_string())?;
    let _ = Configuration::charger(Some(Path::new("sluis.toml")));
    for profil in &profils {
        println!(
            "{:<18} stockage={:<26} ingress={:<8} secrets={}",
            profil.nom(),
            profil.classe_stockage().unwrap_or("-"),
            profil.classe_ingress().unwrap_or("-"),
            profil.backend_secrets().unwrap_or("-")
        );
    }
    Ok(())
}
