# Attente de la story L.4 : l'exécutant abonné, côté Sluis (ADR-047, ADR-019 de Kongruenz)

Ce registre est tenu par le fabricant de la story L.4, au format des registres d'attente de
Kongruenz (`docs/pilotage/attente-l3.md`, `attente-l3b.md`), Sluis n'en ayant pas encore. Chaque
entrée donne le contexte, deux options et l'option appliquée. Aucun agent ne tranche ici : le
superviseur décide, puis l'entrée passe en « décidé », avec sa date. L'option appliquée est la plus
proche d'ADR-047, d'ADR-019 de Kongruenz et du contrat 0.4.0 ; elle est réversible tant que
l'exécutant n'a rendu compte d'aucune demande hors des tests.

**Périmètre de L.4** : le domaine `src/domain/deploiement_consenti.rs` (types fermés lus dans le
contrat, jugements, compte rendu et son identifiant de message), les ports
`src/application/ports/deploiement.rs`, le cas d'usage `src/application/executant.rs`, les
adaptateurs `src/infrastructure/kongruenz.rs` (client HTTP et jeton machine),
`reconciliateur_flux.rs`, `depot_cible.rs`, la composition `executant.rs`, la section
`[executant]` de la configuration et la sous-commande `sluis executer-demande`. **Aucune
dépendance nouvelle** (`ureq`, `serde_json`, `sha2` étaient là). **Le contrat de Kongruenz n'est
pas modifié**, ni le contrat du dépôt cible de Sluis (`contrat/depot-cible.v1.json` inchangé).

## L4-1 — Comment l'exécutant reçoit l'identifiant de la demande · [à confirmer]

**Contexte.** ADR-019, point ouvert : le transport n'est pas choisi (HTTP local ou bus à broker,
ADR-004 de Kongruenz). attente-l3 L3-7 : Kongruenz ne publie pas les faits du déploiement ;
l'exécutant ne peut que lire une demande dont il connaît l'identifiant.

- **Option 1 (appliquée)** : l'identifiant arrive en argument, `sluis executer-demande
  <demande_id>`, un seul argument, validé comme UUID avant tout appel. Le processus traite la
  demande et se termine : aucune écoute, aucun port (ADR-010). Celui qui lance la commande (un
  humain, un minuteur, Sluis Lite après le consentement) n'a aucun pouvoir de plus : l'exécutant
  ne croit que Kongruenz.
- **Option 2** : une file locale (un dossier où l'on dépose un fichier par identifiant) relevée
  par l'exécutant, ou un abonnement au bus quand il existera. Plus proche d'un « abonné », mais un
  processus permanent et un format de file à fixer.

## L4-2 — Le test de contrat entre les deux propriétaires · [à confirmer]

**Contexte.** ADR-047 § 6 : chacun lit le contrat de l'autre et ne le recopie pas ; un test de
contrat de chaque côté prouve qu'ils s'accordent.

- **Option 1 (appliquée)** : `tests/contrat_kongruenz.rs` lit `docs/contrat` **dans le dépôt de
  Kongruenz**, au chemin de la variable `SLUIS_CONTRAT_KONGRUENZ`. Il juge chaque exemple
  `valide-*` et `invalide-*` des types lus (`Deploiement`, `Verification`, `Accuse`, `Refus`),
  confronte les énumérations de Sluis aux schémas, compare les deux commandes rendues aux exemples
  `valide-deploiement-constater-*`, et rejoue l'exécutant contre un faux Kongruenz qui sert les
  exemples. La version lue est épinglée à un seul endroit, `VERSION_CONTRAT_KONGRUENZ` (0.4.0),
  dans `src/domain/deploiement_consenti.rs`. **Sans la variable, le test est sauté** avec un
  message (« NON JOUÉ », écrit sur la sortie d'erreur hors de la capture du harnais, visible
  sans `--nocapture`), et `cargo test` l'affiche « ok » : `make ci` sans la variable ne le joue
  donc pas.
  La cible `make contrat-kongruenz` l'exige et échoue si la variable manque. Aucun chemin
  personnel n'est écrit dans le dépôt.
- **Option 2** : copier les schémas et exemples dans Sluis avec leur empreinte, et faire échouer
  la CI si l'empreinte diverge de celle publiée par Kongruenz (`GET /v1/schemas/...`). Joué
  partout, mais c'est une copie, ce qu'ADR-047 § 6 écarte.

Question au superviseur : la CI de Sluis doit-elle cloner Kongruenz pour jouer
`make contrat-kongruenz` ? Aujourd'hui elle ne le fait pas.

## L4-3 — Confronter l'autorisation au rejeu de la chaîne · [à confirmer]

**Contexte.** `Verification` ne rend que `resultat`, `entrees` et `dernier_hash`, pas la liste
des hachages. attente-l3b L3b-1 de Kongruenz : « même hachage tant qu'aucun constat n'est écrit ».

- **Option 1 (appliquée)** : l'exécutant n'agit que si la vue et le rejeu disent `intacte`, si le
  rejeu porte sur la demande reçue, et si l'autorisation est **la dernière entrée vérifiée** :
  `dernier_hash = autorisation.hash_entree` et `entrees = autorisation.version = version de la
  vue`. Sinon, `ConstaterEchec chaine_rompue`, sans lire le dépôt ni appeler le réconciliateur.
  Une autorisation absente d'une demande `autorisee` rend aussi `chaine_rompue`. La chaîne est
  jugée avant le substrat : un fait non vérifié ne dit rien de fiable.
- **Option 2** : que Kongruenz rende la liste des hachages rejoués, pour vérifier l'appartenance
  à toute position. Change le contrat (version mineure), donc arrêt et décision ; inutile tant
  que l'exécutant n'agit que sur une demande dont l'autorisation est le dernier fait.

## L4-4 — Le constat d'un exécutant d'un autre substrat · [à confirmer]

**Contexte.** ADR-047, précision 3, et ADR-019, précision 2 : un exécutant refuse un fait autorisé
pour un autre substrat. attente-l2 L2-4 de Kongruenz : `ConstaterEchec` n'est pas borné au
substrat autorisé, pour que `substrat_different` reste rendable.

- **Option 1 (appliquée, celle de la mission)** : `ConstaterEchec substrat_different`, avec le
  substrat **de l'exécutant** dans la charge. Conséquence : la demande devient `echouee` et
  l'exécutant du bon substrat, s'il est lancé ensuite, ne l'applique plus. Il faut donc ne lancer
  une demande que sur l'exécutant de son substrat.
- **Option 2** : s'abstenir sans rien rendre (`Abstention`) quand le substrat n'est pas le sien.
  Plusieurs exécutants pourraient alors être notifiés de toutes les demandes ; le motif
  `substrat_different` ne servirait plus.

## L4-5 — Le dépôt cible : contrat v1 et copie à la révision · [à confirmer]

**Contexte.** ADR-047, précision 5 : le contrat v1 du dépôt cible juge Kongruenz non conforme
(pas d'`infrastructure/`, pas de workflow de Tier 1) ; une version 2 qui reconnaît `deploiement/`
et l'approbation par fait d'audit est à écrire. ADR-019, point ouvert : la table des applications
et de leur dépôt est à fixer. L'exécutant ne lance pas `git` (`depot_git.rs`).

- **Option 1 (appliquée)** : le juge est `verification_depot::verifier_depot`, celui de
  `sluis_verifier_depot`, contrat v1 ; le dépôt de chaque application est une copie locale
  déclarée dans `[executant.applications.<nom>]`, et son `HEAD` (lu comme un fichier) doit être
  exactement la révision autorisée, sinon `revision_introuvable`. **Conséquence : tant que le
  contrat v2 n'existe pas, toute application au format `deploiement/` (Kongruenz, et sans doute
  taginy et carnet) rend `depot_non_conforme`** (test
  `security_un_depot_au_format_deploiement_seul_est_non_conforme_au_contrat_v1`). Une application
  sans dépôt déclaré, ou un dépôt illisible, rend aussi `depot_non_conforme`.
- **Option 2** : l'exécutant amène lui-même la copie à la révision (`git fetch` puis un arbre de
  travail détaché), ce qui ajoute `git` à l'allowlist des moteurs et l'expose aux programmes que
  le dépôt configure ; ou il juge l'artefact que Flux a récupéré plutôt qu'une copie locale.

**Préalable à L.5** : le contrat v2 du dépôt cible (ADR-034, point 8 ; ADR-047, précision 5).
Sans lui, L.5 ne peut prouver qu'un `ConstaterEchec depot_non_conforme`. **Suite** : L.4b écrit la
v2 (ADR-048, proposé) ; Kongruenz à `main` y est conforme (`docs/bmad/attente-l4b.md`).

## L4-6 — Deux exemples du contrat de Kongruenz ne décrivent pas la même chaîne · [à confirmer]

**Constat, sans modification du contrat.** `exemples/Deploiement/valide-autorisee.json`
(autorisation en version 2, hachage `cdcd…`) et `exemples/Verification/valide-deploiement.json`
(3 entrées, dernier hachage `abab…`) ne vont pas ensemble : servis bruts, l'exécutant refuse
(`chaine_rompue`), ce que prouve `contrat_les_exemples_servis_bruts_sont_incoherents_et_l_executant_refuse`.
Le chemin heureux dérive en mémoire la vérification cohérente
(`contrat_une_verification_coherente_avec_l_exemple_mene_a_l_application`).

- **Option 1 (appliquée)** : rien n'est changé chez Kongruenz ; l'écart est écrit ici.
- **Option 2** : proposer à Kongruenz un exemple `Verification/valide-deploiement-autorisee.json`
  (2 entrées, dernier hachage `cdcd…`). Ajout d'exemple seul, mais dans le dépôt de Kongruenz :
  décision du superviseur.

## L4-7 — Le réconciliateur : `kubectl` et `GitRepository` · [à confirmer]

**Contexte.** `flux` n'est pas dans l'allowlist des moteurs (`process::EXECUTABLES_AUTORISES`),
`kubectl` y est. Le terrain de Kongruenz sert ses applications par un `OCIRepository` alimenté par
`flux push artifact --revision` (ADR-014 de Kongruenz), et non par un `GitRepository`.

- **Option 1 (appliquée)** : par `kubectl` seul, dans un environnement vidé (`PATH` fixe et
  `KUBECONFIG`) : épingler `spec.ref.commit` du `GitRepository` de l'application, poser
  `reconcile.fluxcd.io/requestedAt` sur la source et la `Kustomization`, puis constater, une
  lecture toutes les 5 s dans le délai configuré (300 s par défaut), que
  `status.lastAppliedRevision` est exactement le commit (`sha1:<commit>` ou `<réf>@sha1:<commit>`).
  Source jamais à la révision : `revision_introuvable` ; sinon `reconciliation_echouee`. Les noms
  des objets sont dans la configuration, validés comme arguments.
- **Option 2** : ajouter `flux` à l'allowlist (`flux reconcile kustomization --with-source`), ou
  viser un `OCIRepository` dont l'étiquette est la révision (qui pousse alors l'artefact ?).

Côté Sluis, ADR-029 nomme déjà un `GitRepository` et laisse ouvert « comment la passerelle désigne
la référence à Flux (champ `spec.ref` du `GitRepository`, ou fichier du dépôt de déploiement) » :
l'option 1 prend `spec.ref.commit`, sans trancher ce point ouvert d'ADR-029. Les appels `kubectl`
n'ont pas de délai propre (`Executeur` n'en porte pas) : seul le constat est borné.

**Non prouvé** : la forme exacte des révisions lues, l'effet de l'épinglage sur une source réelle,
le délai. Tout cela est l'objet de L.5. **Suite** : L.4b ajoute le genre `oci` (épinglage par
empreinte), sur décision du PO du 2026-12-14 (`docs/bmad/attente-l4b.md`, L4b-5).

## L4-8 — Une panne d'un port vaut le motif de son étape · [à confirmer]

**Contexte.** ADR-047, point ouvert : « un fait d'échec, jamais une nouvelle tentative
silencieuse ».

- **Option 1 (appliquée)** : après le consentement vérifié, une erreur du juge du dépôt rend
  `depot_non_conforme`, une erreur du réconciliateur (`kubectl` absent, grappe injoignable) rend
  `reconciliation_echouee` : la demande est close, il faut en déposer une autre. Une erreur
  **avant** (Kongruenz injoignable, réponse hors contrat) ou **pendant le compte rendu** ne rend
  rien et sort en erreur (code 1), sans nouvelle tentative.
- **Option 2** : une panne d'infrastructure de l'exécutant ne rend rien et laisse la demande
  `autorisee`, pour une relance après réparation. Moins de demandes à redéposer, mais une demande
  consentie peut rester ouverte sans trace de l'essai.

## L4-9 — La source reste épinglée après un échec · [à confirmer]

**Contexte.** ADR-047, point ouvert : « un fait d'échec, jamais une nouvelle tentative
silencieuse ». Quand la `Kustomization` n'applique pas la révision dans le délai, l'exécutant rend
`reconciliation_echouee`, mais le `GitRepository` reste épinglé sur ce commit : Flux continue
d'essayer de lui-même, alors que l'audit dit `echouee`.

- **Option 1 (appliquée)** : laisser l'épinglage. L'état de la grappe peut donc diverger de
  l'audit : une application « échouée » peut finir appliquée plus tard, sans constat.
- **Option 2** : rétablir la référence lue avant l'épinglage (lue puis rendue par un second
  `patch`), puis demander une réconciliation. Plus fidèle à l'audit, mais un retour arrière est
  lui-même une mutation, qui peut échouer et qu'il faudrait constater.

À prouver en L.5, quelle que soit l'option.

## L4-10 — L'identifiant du message de compte rendu · [à confirmer]

- **Option 1 (appliquée)** : un UUID de version 8 tiré d'un SHA-256 du préfixe
  `sluis-executant/compte-rendu/v1`, du type, de la demande et du contenu fermé (révision et
  substrat, ou motif et substrat). Le même compte rendu porte toujours le même identifiant :
  relancé après une coupure, l'exécutant reçoit l'accusé `doublon` (attente-l3 L3-4 de Kongruenz),
  sans second fait. L'issue n'entre pas dans la dérivation. Kongruenz n'exige pas de version
  d'UUID (ses exemples sont en version 7).
- **Option 2** : un UUID de version 7 tiré à chaque envoi, gardé dans un fichier local pour être
  rejoué. Il faudrait un état persistant chez l'exécutant.

## L4-11 — Codes de sortie de `sluis executer-demande` · [à confirmer]

- **Option 1 (appliquée)** : 0 si la demande est appliquée ou s'il n'y a rien à faire, 2 si un
  échec est constaté et accepté par Kongruenz, 1 sur erreur (rien n'a été rendu). La sortie
  standard dit l'issue en une ligne, sans secret ni jeton.
- **Option 2** : 0 dès que Kongruenz a accusé un compte rendu, quel qu'il soit.

## L4-12 — Ce que L.4 ne fait pas

**Constat, sans arrêt.**

- **Aucune grappe** : ni k3d, ni `kubectl`, ni `flux` réels. L'adaptateur `ReconciliateurFlux` est
  écrit et testé contre un exécuteur double ; L.5 le prouve en grappe.
- **Aucun Kongruenz réel** : le client est prouvé contre un faux Kongruenz local et les exemples
  du contrat 0.4.0 ; ni Keycloak (client `deploiement-executant`, portée
  `deploiement:rendre-compte`), ni la route des commandes réelle ne sont joués.
- `point_irreversible` est rendu si le réconciliateur le dit, mais l'adaptateur actuel ne le dit
  jamais : la détection d'un point irréversible (migration de schéma, par exemple) est à définir.
- **Mutants** : Sluis n'a pas de catalogue de mutants déclarés (`tests/mutants/catalogue.toml`)
  ni de gate `mutants`. Aucun mutant n'est déclaré par cette story. Trois mutations jouées à la
  main, non commitées, sont tuées : la cible demandée rendue à la place de la signée (1 test
  rouge), la comparaison du hachage d'autorisation retirée (3 tests rouges), les redirections
  suivies par le client (1 test rouge). À déclarer quand Sluis aura un catalogue.
- Pas d'outil MCP : rien de l'exécutant n'est exposé au client MCP (ADR-047 § 5).
- Pas de composition Docker de l'exécutant Sluis Lite (`docker-compose.executant.yml` reste celui
  de Sluis complet).
