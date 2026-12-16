# ADR-050 : Réponse automatique à l'intrusion, de la détection au dossier de diligence

- **Statut** : Proposé le 2026-12-16, **contresigné le 2026-12-16** par le superviseur : « tout validé ».
- **Décisions du superviseur du 2026-12-16**, à l'origine de cet ADR :
  - la roadmap de Foyer, Sluis et Kongruenz porte une chaîne de réponse **générée
    automatiquement** : détection et isolation d'un conteneur qui a une faille applicative ou un
    reverse shell « malgré un distroless », gel forensique automatique pour l'investigation
    (autorités de contrôle, assurances, clients), réaction très tôt, signalement aux autorités et
    aux assureurs, runbooks et dossier de « diligence maximale » générés en CI ;
  - **Tetragon pour l'isolation du réseau** ;
  - **l'API Kubernetes pour le gel**, précisément l'**API Checkpoint** du kubelet.
- **Complète** : ADR-023 (supervision ; son point ouvert « procédure de notification d'incident »
  trouve ici sa chaîne technique), ADR-049 (son point ouvert sur Falco devient l'étape 0 ci-dessous).
- **N'amende pas** ADR-042 : SPIFFE/SPIRE y reste écarté tant que Keycloak le garde en preview
  (décision du superviseur du 2026-12-16, foyer#99 D2) ; réexamen quand Keycloak le sort de preview.
- **Pendant** : Kongruenz, feuille de route, axe S (S.4, S.6, S.7, S.9 étendus, S.10 et S.11
  ajoutés, PR Kongruenz#3).

## Contexte

Une image distroless retire le shell et les outils, pas la faille applicative : un attaquant qui
exécute du code dans le processus peut encore ouvrir une connexion sortante, écrire puis lancer un
binaire, lire le jeton du compte de service. La supervision d'ADR-023 détecte des symptômes ; rien
n'isole le conteneur, rien ne fige les preuves avant qu'un redémarrage ou l'attaquant ne les efface,
et le reporting d'incident déclenché par alerte est un angle mort nommé.

Trois destinataires attendent la même investigation, chacun avec son délai : l'autorité de contrôle
(NIS2 : alerte précoce sous 24 h, notification sous 72 h, rapport final sous un mois ; RGPD,
article 33 : 72 h), l'assureur (délai du contrat), le client (contrat de sous-traitance). Ils ne
croient que des preuves qu'un attaquant n'a pas pu modifier.

## Décision

Une chaîne en six maillons, chacun généré depuis le dépôt et prouvé sur l'éphémère avant d'entrer
dans un palier. Elle vise le Kubernetes managé d'ADR-049 ; sur les paliers k3d et K3s, elle
s'applique telle quelle.

0. **Faisabilité d'abord.** Falco, Tetragon et l'API Checkpoint demandent l'eBPF, un DaemonSet
   privilégié, un runtime qui sait faire un point de contrôle (containerd 2.x ou CRI-O, avec CRIU
   sur le nœud) et l'accès au kubelet. Rien de cela n'est garanti sur des nœuds tenus par
   l'hébergeur. Chaque brique est prouvée sur l'éphémère managé, ou son repli est écrit : sans
   point de contrôle, le gel garde instantanés, journaux et image, sans la mémoire.

1. **Détecter.** Falco porte les règles, Tetragon l'observation des processus et du réseau au
   niveau du noyau. Signatures sans ambiguïté dans une image distroless : exécution d'un shell ou
   de tout binaire hors du point d'entrée, binaire écrit puis exécuté, connexion sortante hors de
   la liste déclarée, reverse shell (processus dont l'entrée et la sortie sont une socket), lecture
   du jeton de compte de service par un processus inattendu.

2. **Isoler le réseau par Tetragon.** Sur une signature sans ambiguïté, un répondeur pose le label
   de quarantaine sur le pod. Une `TracingPolicyNamespaced` préchargée, sélectionnée par ce label,
   refuse ses appels `connect` et tue le processus fautif. Tuer le processus ferme aussi une
   session déjà ouverte, qu'un simple refus de `connect` laisserait vivre. Les autres signaux
   alertent sans isoler.

3. **Geler par l'API Kubernetes, sans entrer dans le conteneur.** Le répondeur, compte de service
   dédié aux droits minimaux, enchaîne :
   - point de contrôle du conteneur par l'**API Checkpoint** du kubelet (`ContainerCheckpoint`,
     droit `nodes/checkpoint` seul), mémoire comprise, sans arrêter le conteneur ;
   - pod détaché de son contrôleur en retirant les labels du sélecteur : un remplaçant sain repart
     depuis l'image signée, le Service ne route plus vers le pod gelé, qui reste disponible pour
     l'analyse ;
   - instantané des volumes (`VolumeSnapshot`), journaux du conteneur, événements, manifeste,
     empreinte d'image, extrait du journal d'audit de l'API ;
   - le tout horodaté, haché (SHA-256), signé, **chiffré** (la mémoire contient des secrets et des
     données personnelles) et expédié en ajout seul hors de la grappe (ADR-020, journaux hors de
     portée). Chaque accès à l'archive est journalisé.

4. **Préparer le signalement.** À la qualification, les échéances démarrent ; les formulaires (CCB,
   APD, assureur, client) sont préremplis depuis l'archive de gel et le registre des violations ;
   une relance sonne sur le canal d'alerte avant chaque échéance. Un humain qualifie l'incident et
   envoie en un clic (décision du superviseur du 2026-12-16, foyer#99 D1), comme le veut ADR-000
   pour l'irréversible.

5. **Générer runbooks et dossier.** La CI génère un runbook par règle de détection et de réponse
   (symptôme, gestes automatiques déjà faits, gestes humains, preuves gardées, qui décide,
   échéances), et le dossier de diligence maximale : chaque mesure des référentiels retenus
   (décision du 2026-12-16, foyer#99 D3 : CyFun 2025, ISO 27001 A.5.24 à A.5.28, NIS2 art. 21 et 23,
   RGPD art. 32 à 34, clauses de notification de l'assureur) reliée à ses preuves (ADR, gates, journaux, exercices, gels). Un gate rougit si une règle n'a pas de
   runbook, si un runbook décrit un geste que la chaîne ne fait plus, ou si une mesure n'a pas de
   preuve. Pour chaque incident, un dossier post-mortem est généré depuis l'archive de gel.

## Alternatives écartées

- **Tuer le pod à la détection** : réaction immédiate, mais la mémoire et l'état de l'attaque
  disparaissent ; l'investigation ne repose plus que sur des journaux. Le gel passe avant.
- **NetworkPolicy seule pour isoler** : dépend du plugin réseau du cluster managé et ne coupe pas
  une connexion déjà établie dans tous les cas ; Tetragon agit au niveau du processus.
- **Collecte forensique par `kubectl exec` dans le conteneur** : impossible dans une image
  distroless, et elle modifierait la scène ; le point de contrôle copie sans toucher.
- **Signalement envoyé sans humain dès la détection** : aucun délai manqué, mais l'article 33 du
  RGPD demande d'évaluer le risque pour les personnes, et un faux positif reste chez l'autorité et
  l'assureur. Écarté par la décision D1 du 2026-12-16.

## Conséquences

- Un DaemonSet privilégié de plus par nœud (Falco ou Tetragon, idéalement un seul agent eBPF si la
  faisabilité le permet) : mémoire et surface d'attaque à mesurer à l'étape 0.
- Le répondeur devient un composant critique : compte de service minimal, image signée, ses propres
  règles de détection, et sa panne alerte.
- L'archive de gel est une donnée sensible : chiffrement, accès journalisé, rétention écrite,
  destruction prouvée à l'échéance.
- Un faux positif sur une signature « sans ambiguïté » coupe un pod : le remplaçant sain limite
  l'effet, et chaque faux positif devient une révision de règle tracée.

## Mesures CyFun 2025 couvertes

Visées, prouvées quand chaque maillon passe son exercice : détection d'événements anormaux
(**DE.AE**) et surveillance continue (**DE.CM**), gestion des incidents (**RS.MA**), analyse et
préservation des preuves (**RS.AN**), notification des parties prenantes (**RS.CO**), confinement
(**RS.MI**). Les identifiants exacts sont rattachés à la gate review qui ouvre chaque maillon.

## Points ouverts

- **Contrat d'assurance cyber** : délais et canal de notification de l'assureur, à relever dans le
  contrat ou l'offre pour préremplir le formulaire et caler l'échéance.
- **SPIFFE/SPIRE** : réexamen quand Keycloak le sort de preview (ADR-042).
- **Étape 0 sur le Kubernetes managé** : eBPF, DaemonSet privilégié, CRIU, accès au kubelet ;
  réponse écrite de l'hébergeur si l'éphémère ne tranche pas.
- **Un seul agent eBPF ou deux** : Tetragon peut-il porter seul les règles de Falco, à mesurer.
- **Palier d'entrée** : la chaîne entre au palier du Kubernetes managé (ADR-049), avec les
  premières données réelles au plus tard.
