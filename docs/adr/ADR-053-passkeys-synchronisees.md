# ADR-053 : Passkeys synchronisées pour le superviseur, sans clé matérielle

- **Statut** : Proposé le 2026-12-27, **contresigné le 2026-12-27** par le superviseur.
- **Décision du superviseur du 2026-12-27**, à l'origine de cet ADR : un gestionnaire de mots de passe
  chiffré et synchronisé « pour tout, pour des raisons économiques et la portabilité ».
- **Amende** :
  - **ADR-042, point 3** : la passkey du superviseur peut être synchronisée ; l'attestation limitée aux
    modèles de YubiKey n'est plus exigée. La vérification de l'utilisateur le reste.
  - **ADR-040** : les trois YubiKeys ne sont plus requises. Station hors ligne, copie papier et partage
    2 sur 3 restent pour la clé GPG maîtresse.
  - **ADR-045, point 4** : clé SSH logicielle et TOTP deviennent le régime durable, pas une attente.
- **Irréversible** : non. Une clé matérielle s'enrôle plus tard comme passkey de plus.

## Contexte

Les YubiKeys n'ont pas été achetées. Une décision jamais appliquée protège moins qu'une mesure tenue.
Une passkey synchronisée résiste à l'hameçonnage comme une clé matérielle, et survit à la perte d'un
appareil. En contrepartie, sa clé privée est copiable par qui prend le compte du gestionnaire : ce
compte devient l'ancre de tout.

## Décision

1. **Accord de mise en production** : passkey avec vérification de l'utilisateur, demandée à **chaque**
   accord et liée à la version approuvée. Une session déjà ouverte ne suffit pas.
   Un correctif parti sans réponse au terme du délai de veto (ADR-051) n'a pas d'accord : il est tracé
   comme tel. Le veto et la sortie de maintenance demandent la passkey.
2. **Le compte du gestionnaire** a un second facteur qui n'est pas rangé dedans, et un kit de
   récupération hors ligne, essayé une fois.
3. **Une seconde passkey indépendante**, native d'un téléphone ou d'un poste, enrôlée sur les comptes
   vitaux : GitHub, Keycloak, hébergeur.
4. **Ce qui n'y va pas seul** : la phrase des disques, la clé qui déchiffre les sauvegardes et la clé GPG
   maîtresse ont chacune une copie hors ligne. Perdre le gestionnaire ne doit pas perdre les données.
5. **Gestes irréversibles** (destruction, suppression de sauvegardes, migration) : même passkey, plus la
   saisie du nom de la cible et un délai pendant lequel l'accord se retire. Le délai est à fixer.

## Conséquences

- Aucun achat ; accord possible depuis le téléphone.
- Le vol du compte du gestionnaire permet d'approuver une mise en production. Compensations : délai du
  point 5, notification de chaque accord sur un autre canal, sauvegardes verrouillées en écriture.
- Déclencheur de révision : un client ou un assureur qui exige une clé matérielle.

## Points ouverts

- Réglage de Keycloak qui redemande la passkey à chaque accord : à prouver en recette.
