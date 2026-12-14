//! Un faux Kongruenz (et son royaume) sur une socket locale.
//!
//! **Aucun appel réseau réel** : le serveur écoute sur 127.0.0.1, port tiré
//! par le système, répond selon un routeur et garde chaque requête reçue
//! (méthode, chemin, en-têtes, corps). C'est ce qui permet de prouver où part
//! un secret, et où il ne part pas.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

/// Une requête reçue.
#[derive(Debug, Clone)]
pub struct Requete {
    pub methode: String,
    pub chemin: String,
    pub entetes: Vec<(String, String)>,
    pub corps: String,
}

impl Requete {
    /// Valeur d'un en-tête, sans égard à la casse du nom.
    pub fn entete(&self, nom: &str) -> Option<&str> {
        self.entetes
            .iter()
            .find(|(cle, _)| cle.eq_ignore_ascii_case(nom))
            .map(|(_, valeur)| valeur.as_str())
    }
}

/// Le routeur : une réponse (statut, corps JSON) par requête.
pub type Routeur = Arc<dyn Fn(&Requete) -> (u16, String) + Send + Sync>;

/// Le serveur lancé.
pub struct FauxKongruenz {
    pub adresse: String,
    recues: Arc<Mutex<Vec<Requete>>>,
}

impl FauxKongruenz {
    /// Les requêtes reçues, dans l'ordre.
    pub fn recues(&self) -> Vec<Requete> {
        self.recues.lock().expect("verrou").clone()
    }

    /// Point d'émission des jetons du royaume simulé.
    pub fn url_jeton(&self) -> String {
        format!("{}{}", self.adresse, CHEMIN_JETON)
    }
}

/// Chemin du point d'émission des jetons, sur le modèle de Keycloak.
pub const CHEMIN_JETON: &str = "/realms/kongruenz-tranche/protocol/openid-connect/token";

/// Où mène toute redirection rendue par le routeur.
pub const CHEMIN_AILLEURS: &str = "/ailleurs";

/// Lance le serveur.
pub fn lancer(routeur: Routeur) -> FauxKongruenz {
    let ecouteur = TcpListener::bind("127.0.0.1:0").expect("écoute");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    let recues = Arc::new(Mutex::new(Vec::new()));
    let journal = Arc::clone(&recues);
    let ici = adresse.clone();

    thread::spawn(move || {
        for flux in ecouteur.incoming() {
            let Ok(mut flux) = flux else { continue };
            let mut lecteur = BufReader::new(flux.try_clone().expect("clone"));
            let mut ligne = String::new();
            if lecteur.read_line(&mut ligne).is_err() {
                continue;
            }
            let mut morceaux = ligne.split_whitespace();
            let methode = morceaux.next().unwrap_or("").to_string();
            let chemin = morceaux.next().unwrap_or("/").to_string();

            let mut entetes = Vec::new();
            let mut longueur = 0usize;
            loop {
                let mut entete = String::new();
                if lecteur.read_line(&mut entete).unwrap_or(0) == 0 || entete.trim().is_empty() {
                    break;
                }
                if let Some((cle, valeur)) = entete.split_once(':') {
                    if cle.trim().eq_ignore_ascii_case("content-length") {
                        longueur = valeur.trim().parse().unwrap_or(0);
                    }
                    entetes.push((cle.trim().to_string(), valeur.trim().to_string()));
                }
            }
            let mut corps_recu = vec![0u8; longueur];
            let _ = lecteur.read_exact(&mut corps_recu);
            let requete = Requete {
                methode,
                chemin,
                entetes,
                corps: String::from_utf8_lossy(&corps_recu).to_string(),
            };
            journal.lock().expect("verrou").push(requete.clone());

            let (code, corps) = routeur(&requete);
            // Une redirection désigne une autre route du même serveur : si
            // le client la suivait, elle apparaîtrait dans les requêtes reçues.
            let renvoi = if (300..400).contains(&code) {
                format!("Location: {ici}{CHEMIN_AILLEURS}\r\n")
            } else {
                String::new()
            };
            let brut = format!(
                "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\n{renvoi}\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{corps}",
                corps.len()
            );
            let _ = flux.write_all(brut.as_bytes());
            let _ = flux.flush();
        }
    });

    FauxKongruenz { adresse, recues }
}

/// Réponse du royaume à une demande de jeton réussie.
pub fn reponse_jeton(jeton: &str) -> (u16, String) {
    (
        200,
        format!(
            r#"{{"access_token":"{jeton}","expires_in":300,"token_type":"Bearer","scope":"deploiement:rendre-compte"}}"#
        ),
    )
}
