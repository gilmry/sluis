# ADR-047 : Sluis Lite, un MCP local qui demande, Kongruenz qui consent, Flux qui applique

- **Statut** : Proposé le 2026-12-12, **contresigné le 2026-12-12** par le superviseur : « Signe les
  2 ADR, vas-y, tu peux y aller ». Version contresignée : avec la précision du superviseur et le
  passage en ADM. Rédigé par l'agent superviseur de la tranche
  Kongruenz, à la demande du superviseur : « tu crées dans le dépôt Kongruenz un ADR et dans le dépôt
  Sluis un ADR pour Sluis Lite et on fait converger les deux projets ». Cette demande lève, pour ce
  seul ADR, la règle de la lettre de mission Kongruenz selon laquelle les agents lisent Sluis sans y
  écrire. L'ADR reste une proposition sur une branche locale : il n'est ni poussé ni fusionné.
- **Décision du superviseur du 2026-12-12**, à l'origine de cet ADR : « le MCP en stdio, c'est une
  bonne idée parce que ça évite d'avoir un serveur qui tourne sur Internet ; on pourrait faire une
  version de Sluis Lite qui utilise un MCP local et qui pilote Kongruenz pour déployer les
  applications ».
- **Ne change pas** la cible : ADR-010 (deux déploiements), ADR-012 (mise en ligne demandée par MCP),
  ADR-013 (approbation par étiquette signée) et ADR-044 (paliers) décrivent toujours Sluis complet.
  Sluis Lite est un **profil** de Sluis, au palier le moins cher. Il ne remplace rien.
- **Irréversible** : non. Le profil n'ouvre aucun port et ne touche à aucun compte. Le retirer, c'est
  ne plus le lancer.
- **S'articule avec** :
  - ADR-008 : niveaux d'outils ; un outil de Tier 1 n'est jamais appelé directement ;
  - ADR-012 : « Sluis ne peut que demander » ;
  - ADR-030 : le serveur MCP et son mode stdio ;
  - ADR-034 : contrat du dépôt cible ; celui qui exécute détient la règle qu'il applique ;
  - ADR-043 : zones cohabitantes ;
  - ADR-046 : k3d sur le poste, mêmes manifestes ;
  - côté Kongruenz : ADR-019 (le même choix vu de Kongruenz) et ADR-012 de Kongruenz (droits par
    identifiant de jeton).
- **Sert la vision (ADR-000)** :
  - principe n°4 : aucun serveur exposé ni compte tiers tant qu'aucun revenu ne le justifie ;
  - principe n°3 : l'approbation laisse une preuve signée, chaînée et vérifiable par rejeu ;
  - règle « aucune brique ne détient tout » : l'agent demande, un humain consent, un exécutant sans
    modèle applique.

## Contexte

Sluis complet n'est pas encore prouvé contre du réel. H1 (un projet OVH dédié aux bacs à sable) et H2
(un environnement GitHub protégé sur un dépôt cible) ne sont pas levées. Le Sluis public, joignable
sur Internet, n'expose aujourd'hui que des outils de lecture (`docs/DEMARRAGE.md`). La demande de mise
en ligne (ADR-012) attend une approbation dans un environnement GitHub protégé qui n'existe nulle part.

La tranche Kongruenz a construit ce qu'il manque pour approuver sans GitHub :
- des actes consentis par un humain nommé, avec son propre jeton, revérifié à chaque commande ;
- des faits signés par OpenBao (transit), chaînés, et dont la vérification par rejeu détecte toute
  retouche ;
- un refus des actes porteurs d'un jeton d'agent ;
- un terrain k3d répété selon ADR-046 : Flux, OpenBao, Keycloak, CloudNativePG, Garage, zones
  cloisonnées, refus par défaut.

Le binaire `sluis-mcp` sait déjà servir en stdio : il ne vit que le temps du client qui le lance.

## Décision

1. **Sluis Lite est le binaire `sluis-mcp` en stdio, sur le poste.**
   - Aucun port ouvert, aucun serveur sur Internet.
   - Pas d'OpenTofu, pas de k6, aucune clé OVH : son substrat est la grappe k3d d'ADR-046.
2. **Il expose de la lecture et une seule demande.**
   - En lecture : `sluis_doctor`, `sluis_inventory`, `sluis_cluster_profiles`,
     `sluis_verifier_depot`, plus l'état d'une demande.
   - Une seule demande, de Tier 2 au sens d'ADR-012 : « déployer telle application, à telle révision
     Git (commit complet), sur tel environnement ».
   - Tous les champs sont typés et fermés, aucun n'est en texte libre. Soumettre la demande n'exécute
     rien.
3. **L'approbation de Tier 1 passe par un consentement Kongruenz, pas par GitHub.**
   - La demande devient une commande sur le bus de commandes de Kongruenz, portée par le jeton de
     l'agent. Kongruenz refuse les actes à ce jeton : la commande reste une proposition.
   - Un humain nommé consent avec **son** jeton. Le fait qui en résulte est signé et chaîné dans
     l'audit, et son nom y figure.
   - Le contrôle d'ADR-013 (étiquette signée) devient, pour ce profil, la vérification de ce fait.
4. **L'exécutant est un abonné sans modèle de langage.**
   - Il ne lit que le fait typé de déploiement autorisé.
   - Il vérifie la signature, le chaînage et la conformité du dépôt à ADR-034 (`sluis_verifier_depot`).
   - Il fait ensuite réconcilier par Flux la révision nommée, et rien d'autre.
   - Ce qui lit du texte libre (l'agent) n'a aucun droit d'action. Ce qui agit (l'exécutant) ne lit
     pas de texte libre.
5. **Les clés restent du côté de l'exécutant.**
   - Le kubeconfig, les clés SOPS et le jeton OpenBao sont lus par l'exécutant seul.
   - Ils ne sont jamais renvoyés au client MCP, sur le modèle de `sluis_doctor` qui dit la présence
     d'un identifiant, jamais sa valeur.
6. **Un contrat, deux propriétaires, sur le modèle d'ADR-034.**
   - Le type de la demande et le type du fait appartiennent au contrat de Kongruenz : son bus, ses
     schémas.
   - Ce qui est déployable (contrat du dépôt cible) appartient à Sluis.
   - Chacun lit le contrat de l'autre et ne le recopie pas. Un test de contrat de chaque côté prouve
     qu'ils s'accordent.
7. **Convergence des deux projets.**
   - Les versions de K3s et des briques sont lues dans un seul fichier (ADR-046 § 1), épinglées par
     empreinte (ADR-038). Toute différence entre Sluis et Kongruenz est un écart écrit au registre.
   - Les manifestes de briques répétés par Kongruenz (stories 4.1 à 4.4) sont repris dans Sluis par
     copie, après la preuve de restauration (story 4.6 de Kongruenz). La proposition du 2026-12-12 en
     liste les écarts à trancher : stockage objet, destinataires SOPS, archive CloudNativePG.
   - Kongruenz n'est pas un passage obligé de Sluis complet, ni Sluis de Kongruenz : on déploie
     toujours depuis Git par Flux sans l'un ni l'autre.

## Options écartées

- **Le Sluis public sur Internet comme point d'entrée** : il expose une surface et un secret de
  session pour une capacité dont le poste n'a pas besoin. Il reste la cible des paliers suivants.
- **Garder l'approbation dans un environnement GitHub protégé** : elle dépend de H2, qui n'est pas
  levée, et d'un tiers (ADR-039). Le consentement Kongruenz laisse une preuve que l'on vérifie
  soi-même.
- **Laisser l'agent appeler `kubectl` ou `flux` directement** : l'agent lit du texte libre ; lui
  donner le droit d'agir annulerait ADR-008 et ADR-012.
- **Un Sluis Lite écrit dans Kongruenz** : celui qui exécute doit détenir la règle qu'il applique
  (ADR-034). L'exécutant et le contrat du dépôt cible restent dans Sluis.

## Conséquences

- **Une mise en ligne de bout en bout sans compte tiers** sur le poste : demande, consentement,
  preuve, application par Flux.
- **Deux ADR à garder d'accord** : celui-ci et ADR-019 de Kongruenz. Une révision de l'un se propose
  dans l'autre.
- **Un travail à découper.** Côté Kongruenz : un module de déploiement, ses deux types, son contrat.
  Côté Sluis : la demande typée, l'exécutant abonné, le profil stdio. La lettre de la tranche
  Kongruenz ne les contient pas : ils viennent après sa story 4.5, sur décision du superviseur.

## Points ouverts

- Le transport entre `sluis-mcp` et le bus de Kongruenz : HTTP local vers l'adaptateur de Kongruenz
  (`POST /v1/commandes`), ou bus à broker (ADR-004 de Kongruenz, non choisi).
- L'identité de l'agent : un client Keycloak par agent, avec une portée réduite à la demande.
- L'exécutant comme processus du poste, ou comme Job dans la grappe k3d.
- La conduite d'une demande consentie dont la révision échoue chez Flux : un fait d'échec, jamais une
  nouvelle tentative silencieuse.

## Précision du superviseur, 2026-12-12 (même jour, avant contreseing)

> « À partir du moment où on a séparé la commande, l'exécution et l'événement, […] on a un Sluis en
> stdio, un Kongruenz qui valide l'humain et l'exécutant qui déploie sur OVH aussi, ça change rien. Ce
> qui compte, c'est que ce soit passé par une chaîne d'audit. »

Le circuit ci-dessus ne dépend donc plus du poste.

1. **Trois rôles, un seul circuit, quel que soit le substrat.**
   - **Sluis lecteur** : `sluis-mcp` en stdio, conduit par un agent. Il diagnostique avec les outils
     de lecture et propose avec son jeton d'agent.
   - **L'humain dans Kongruenz** : il consent avec son jeton. Par défaut, c'est l'OS d'associé avec
     une portée `deploiement` par environnement ; un OS opérateur distinct ne se justifie que si
     l'opérateur n'est pas un associé.
   - **Sluis exécutant** : sans modèle de langage, il applique sur **son** substrat.
2. **Le substrat est un paramètre.** Sluis Lite est ce circuit avec un exécutant k3d (ADR-046). Sluis
   complet est le même circuit avec l'exécutant OVH (ADR-010), qui garde toutes ses règles : ADR-034
   pour OpenTofu, clés OVH chez lui seul.
3. **Le consentement nomme la cible** : révision Git, environnement et substrat. Un exécutant refuse
   un fait autorisé pour un autre substrat. Production et dev se consentent séparément.
4. **La chaîne d'audit se vérifie sans l'exécutant.**
   - On la rejoue avec les clés publiques archivées et on la compare au dernier hachage copié en
     zone 3.
   - Le contrôle d'ADR-013 (étiquette signée) devient la vérification de ce fait, pour tous les
     substrats où le circuit est adopté.
5. **Écart constaté le 2026-12-12.** `sluis_verifier_depot`, lancé en stdio sur Kongruenz, le juge non
   conforme au contrat v1 :
   - pas de `tier1-apply.yml` ;
   - pas de `infrastructure/_shared/charge.yaml` ;
   - aucune cellule sous `infrastructure/`.

   Kongruenz range son déploiement sous `deploiement/` (Helm et Kustomize). Il faut une **version 2 du
   contrat du dépôt cible** qui reconnaisse des cellules Flux et Kustomize et l'approbation par fait
   d'audit à la place du workflow GitHub, comme le prévoyait le point 8 d'ADR-034.

## Passage en ADM (TOGAF), pour raccourcir le délai de livraison

> Demande du PO, 2026-12-12 : « explique que ça passe en ADM, TOGAF, pour qu'on puisse raccourcir le
> délai de livraison d'une infrastructure de livraison Sluis ».

Ce changement relève de la gouvernance emboîtée de Foyer (`Gouvernance-emboitee.md`, lu sans y
écrire), sur deux de ses boucles :
- **boucle 2, exploitation vers conception** : un changement qui touche l'architecture relance l'ADM,
  et seulement à la bonne phase ;
- **boucle 3, produit vers réseau** : une dépendance entre deux produits, ici Kongruenz et Sluis,
  remonte à la planification commune.

1. **Entrée par la phase H (gestion du changement), reprise à la phase B.**
   - La vision ne change pas : RFC exosquelette côté Kongruenz, ADR-000 côté Sluis. On ne refait donc
     pas la phase A.
   - L'ADM reprend en **B** (métier) : déployer devient un acte consenti par un humain nommé, avec ses
     types de commande et de fait.
   - Puis en **C** (systèmes d'information) : le contrat de ces types dans Kongruenz et la version 2
     du contrat du dépôt cible dans Sluis.
   - Puis en **D** (technologie) : `sluis-mcp` en stdio, l'exécutant sans modèle de langage, le
     substrat en paramètre.
2. **E et F (solution et plan).**
   - Le découpage en stories L.1 à L.5 (ADR-019 de Kongruenz), avec un jalon par substrat : poste-k3d
     d'abord, OVH ensuite.
   - Chaque jalon est ouvert par un événement, jamais par une date.
3. **G (implémentation) et H (changement)** suivent le cycle habituel : rouge, vert, bleu, gates,
   fusion sur CI verte. Les écarts constatés en exploitation reviennent en H.
4. **Chaque phase se ferme par une revue de gate** signée par le PO. Les agents préparent la preuve ;
   ils ne signent pas.

**Ce qui raccourcit le délai de livraison** (hypothèse à mesurer au premier déploiement consenti, à confirmer) :
- **On ne repart pas de la vision.** Trois phases rejouées (B, C, D) au lieu de huit.
- **On réutilise ce qui est prouvé** : le consentement nommé, l'audit signé et chaîné, le terrain k3d
  avec ses gates. Rien n'est réécrit.
- **On lève deux dépendances qui bloquent Sluis** :
  - H2 (environnement GitHub protégé) est remplacée par la vérification d'un fait d'audit ;
  - H1 (projet OVH) n'est plus un préalable à la première livraison, faite sur poste-k3d.
- **On garde un seul circuit pour tous les substrats.** Passer du poste à OVH change l'exécutant et
  ses règles, pas la conception : pas de nouvel ADM à chaque marche.
