# Architecture Decision Records

ADR-001 à ADR-009 vivent dans le livrable de l'Architecte,
[`../bmad/03-architecture.md`](../bmad/03-architecture.md), section *ADR*.
Ils n'y sont pas dupliqués ici : une décision recopiée à deux endroits
finit par diverger.

Tous les autres vivent chacun dans **son propre fichier** (`ADR-0NN-titre.md`,
ce dossier), et ce tableau en reste l'index : depuis le 2026-10-21 pour les
nouveaux, et pour ADR-010 à ADR-013, sortis de cet index le même jour (revue
des ADR, décision 7), comme l'amendement d'ADR-006. ADR-000 pose la
vision dont chacun se réclame. ADR-014 à ADR-033 décrivent l'architecture de
plateforme et de sécurité visée (alignement CyFun 2025 Essential) ; ADR-033 en
donne l'ordre de construction. ADR-034 fixe le contrat entre la skill Foyer qui
génère un dépôt et Sluis qui l'exécute. Aucun ADR antérieur n'est supprimé ni remplacé :
ceux qui sont amendés le disent dans leur ligne.

| # | Décision | Irréversible | Statut |
|---|---|---|---|
| [ADR-000](ADR-000-vision.md) | Vision, l'humain lit les alertes et valide l'irréversible | non | proposée le 2026-10-21, **contresignée le 2026-10-28** |
| ADR-001 | Hexagonale + SOLID | non | acceptée |
| ADR-002 | TDD + BDD + Documentation Vivante | non | acceptée |
| ADR-003 | DDD ubiquitous language → mapping code | non | acceptée |
| ADR-004 | Rust plutôt que le défaut BMAD Python + FastAPI | non | acceptée, écart méthodologique assumé |
| ADR-005 | Le contrat MCP est matérialisé, pas décrit | **oui** | acceptée |
| ADR-006 | Persistance CQRS SQL pur, pas d'ORM | **oui** | contresignée le 2026-08-29 · **amendée à la fabrication** : [dépôt fichier](ADR-006-amendement-depot-fichier.md), amendement contresigné le 2026-10-18 |
| ADR-007 | Dérogation Tier 2 bornée **et à durée limitée** pour les bacs à sable | **oui** | **contresignée le 2026-08-29** · fenêtre ouverte jusqu'au **2026-11-27** |
| ADR-008 | Passerelle d'approbation = environnement GitHub protégé | **oui** | acceptée · **amendée** pour les dépôts privés par ADR-013 et ADR-031 (proposées) |
| ADR-009 | Mapping branche → environnement | **oui** | acceptée |
| [ADR-010](ADR-010-deux-deploiements-opentofu.md) | Deux déploiements, et OpenTofu comme moteur | **oui** | **contresignée le 2026-10-18** · **amendée le 2026-10-21** : l'exécutant tourne sur un VPS séparé, hors de la machine de confiance (contresigné le 2026-10-28) |
| [ADR-011](ADR-011-gate-de-scan-differencie.md) | Gate de scan différencié par image | non | **contresignée le 2026-10-18** |
| [ADR-012](ADR-012-mise-en-ligne-par-mcp.md) | La mise en ligne se demande par un outil MCP du Sluis public · amende ADR-010 | **oui** | **contresignée le 2026-10-19** · relance d'un run approuvé à vérifier au premier essai (#4, 4.5) |
| [ADR-013](ADR-013-approbation-par-etiquette-signee.md) | Pour un dépôt privé, l'approbation est une étiquette signée par le superviseur, vérifiée par le tireur GitOps de la cible · amende ADR-008 | **oui** | **contresignée le 2026-10-21** · **amendée le 2026-10-21** : l'étiquette nomme son environnement (contresigné le 2026-10-21) ; format du message signé fixé le 2026-10-23 |
| [ADR-014](ADR-014-trois-zones.md) | Trois zones, la production, la confiance, le hors-ligne | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : le Sluis exécutant quitte la machine de confiance ; identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-015](ADR-015-identites.md) | Identités, des YubiKeys pour les humains, step-ca pour les machines · **point 3 remplacé par ADR-042** (proposé) | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) · **amendée le 2026-10-22 par ADR-040** : trois YubiKeys au lieu de deux ; destinataire SOPS humain = sous-clé GPG (contresigné le 2026-10-23) |
| [ADR-016](ADR-016-secrets-de-deploiement.md) | Secrets de déploiement chiffrés dans Git avec SOPS et age | non | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) · **amendée le 2026-10-23 par ADR-040** : destinataire SOPS humain = sous-clé GPG (contresigné le 2026-10-23) |
| [ADR-017](ADR-017-openbao-hors-cluster.md) | OpenBao hors du cluster, gardien de la seule clé maîtresse | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : déverrouillage automatique par le KMS d'OVHcloud ; identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-018](ADR-018-chiffrement-applicatif.md) | Chiffrement applicatif par enveloppe, une clé par personne | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : renvoi à ADR-020 mis en cohérence ; identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-019](ADR-019-base-de-cles-et-effacement.md) | Base de clés séparée et effacement cryptographique | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : la base de clés est restaurée avec la seconde production éphémère, et sa restauration testée chaque nuit ; identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-020](ADR-020-staging-nocturne.md) | Une seconde production éphémère, restaurée chaque nuit depuis la sauvegarde hors site | non | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : remplace le staging pseudonymisé ; échantillon déchiffré chaque nuit (contresigné le 2026-10-28) |
| [ADR-021](ADR-021-barriere-de-deploiement.md) | Barrière de déploiement, des contrôles déterministes qui bloquent | non | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : barrière rejouée après l'approbation ; identifiants CyFun complétés (contresigné le 2026-10-28) · **amendée le 2026-10-29** : exception datée pour une barrière vide, mentionnée dans le plan (contresigné le 2026-10-29) ; barrière rejouée dans le job de la passerelle approuvée, images signées par cosign avec clé (non contresigné) |
| [ADR-022](ADR-022-preuves-cyfun.md) | Preuves CyFun, un rapport daté par déploiement, conservé hors du serveur | non | proposée le 2026-10-21, **contresignée le 2026-10-28** |
| [ADR-023](ADR-023-supervision.md) | Supervision sur la machine de confiance, surveillée de l'extérieur | non | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-024](ADR-024-agent-ia.md) | L'agent IA d'exploitation collecte, propose, et n'agit jamais seul | non | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-025](ADR-025-automatisation-exploitation.md) | Toute tâche d'exploitation récurrente est automatisée et signale son succès | non | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : test de restauration de la base de clés (contresigné le 2026-10-28) |
| [ADR-026](ADR-026-base-de-donnees-cloudnativepg.md) | Les bases des SaaS tournent sous CloudNativePG, archivées en continu hors région | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-027](ADR-027-stockage-des-fichiers.md) | Les fichiers vivent dans un fork communautaire de MinIO, chiffrés avant envoi | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : bucket de la seconde production éphémère (contresigné le 2026-10-28) |
| [ADR-028](ADR-028-front-end-statique.md) | Le front-end est un site statique sur un stockage objet européen | non | proposée le 2026-10-21, **contresignée le 2026-10-28** |
| [ADR-029](ADR-029-recettes-vps-et-k3s.md) | Une seule pile, K3s et Flux, d'un nœud à trois, derrière les mêmes outils MCP | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) · **amendée le 2026-10-29** : Flux vérifie la signature SSH en plus de la passerelle, SQLite puis etcd (contresigné le 2026-10-29) |
| [ADR-030](ADR-030-serveur-mcp.md) | Le serveur MCP lit ou demande, il n'exécute jamais | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-031](ADR-031-pipeline-foyer-production.md) | Du staging à la production, par l'une des deux passerelles d'approbation | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : l'étiquette nomme son environnement ; répétition sur la seconde production éphémère ; barrière rejouée avant l'exécution (contresigné le 2026-10-28) |
| [ADR-032](ADR-032-outil-de-convergence-ansible.md) | Ansible configure le socle, OpenTofu loue, Flux réconcilie le cluster | **oui** | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : identifiants CyFun complétés (contresigné le 2026-10-28) |
| [ADR-033](ADR-033-feuille-de-route.md) | Feuille de route, huit étapes utilisables seules | non | proposée le 2026-10-21, **contresignée le 2026-10-28** · **amendée le 2026-10-21** : un VPS de plus à l'étape 2 ; étape 6 renommée (contresigné le 2026-10-28) · **amendée le 2026-10-22** : étapes 3a à 3d (miroir, exercices, double registre, identités) après les trois premières (contresigné le 2026-10-23) |
| [ADR-034](ADR-034-contrat-du-depot-cible.md) | Le contrat du dépôt cible : une skill Foyer génère, Sluis valide puis exécute | **oui** | **contresignée le 2026-10-21** |
| [ADR-035](ADR-035-reconstruction-zone-2.md) | Sauvegarde et reconstruction des briques communes de la zone de confiance : Git reconstruit, la sauvegarde restaure l'état unique | **oui**, en partie (stockage verrouillé, identités qui déchiffrent) | proposée le 2026-10-22, **contresignée le 2026-10-23** |
| [ADR-036](ADR-036-exercices-de-reprise.md) | Exercices de reprise trimestriels, la plateforme se reconstruit et quelqu'un d'autre sait le faire | non | proposée le 2026-10-22, **contresignée le 2026-10-23** |
| [ADR-037](ADR-037-amorce.md) | Le problème de l'amorce : les secrets d'avant le coffre, créés une fois à la main par le superviseur, puis tournés | en partie | proposée le 2026-10-22, **contresignée le 2026-10-23** |
| [ADR-038](ADR-038-double-registre-images.md) | Double registre d'images : OVHcloud en principal, GHCR en secours, images référencées par empreinte et signées | non | proposée le 2026-10-22, **contresignée le 2026-10-23** · identité de signature tranchée le 2026-10-29 : clé cosign gérée |
| [ADR-039](ADR-039-dependance-github.md) | Dépendance à GitHub : inventaire, et miroir automatique des dépôts vers Codeberg | non (probablement) | proposée le 2026-10-22, **contresignée le 2026-10-23** |
| [ADR-040](ADR-040-cles-materielles.md) | Gestion des clés matérielles : trois YubiKeys, une copie papier scellée, une station hors ligne · amende ADR-015 | en partie (**oui** pour les ancres, ADR-015) | proposée le 2026-10-22, **contresignée le 2026-10-23** |
| [ADR-041](ADR-041-federation-identites.md) | Fédération des identités, Keycloak fournisseur d'identité commun des utilisateurs des SaaS | **oui** | proposée le 2026-10-22, **contresignée le 2026-10-23** |
| [ADR-042](ADR-042-identites-sans-pki.md) | Identités sans PKI : Keycloak de plateforme, FIDO2 sans mot de passe pour les humains, assertions fédérées et jetons courts pour les machines, WireGuard entre zones · amende ADR-015, 014, 017, 025, 029, 032, 033, 035, 036, 037, 040, 041 | **oui** (réversible à faible coût avant tout enrôlement) | proposée le 2026-11-13, **contresignée le 2026-11-14** |
| [ADR-043](ADR-043-cohabitation-des-zones.md) | Cohabitation des zones au démarrage : un cluster pour les zones 1 et 2, Sluis public et exécutant sur un petit VPS, supervision sur le serveur actuel ; éclatement dès le premier revenu · dérogation bornée, amende ADR-010, 014, 017 | non | proposée le 2026-11-13, **contresignée le 2026-11-14** |
| [ADR-044](ADR-044-noyau-et-paliers.md) | Le noyau de Sluis (charge et demande de mise en production) séparé de la plateforme commune, atteinte par paliers du moins cher au plus complet · amende ADR-033 | non | proposée le 2026-11-14, **contresignée le 2026-11-14** |
| [ADR-045](ADR-045-socle-securite-palier-1.md) | Le socle sécurité commun entre au palier 1, en rôles Ansible publiés par Sluis · amende ADR-044, ADR-040 ; répond au point ouvert d'ADR-026 | en partie | proposée le 2026-11-16, **contresignée le 2026-12-14** |
| [ADR-046](ADR-046-alignement-k3d-k3s.md) | Une seule pile, deux substrats : k3d sur le poste à la version épinglée de la production, K3s chez OVHcloud ; ce qui ne converge pas sur le poste ne part pas | non | proposée et **acceptée le 2026-11-29** |
| [ADR-047](ADR-047-sluis-lite.md) | Sluis Lite : `sluis-mcp` en stdio sur le poste demande, Kongruenz consent par un acte signé et chaîné, un exécutant sans modèle fait appliquer par Flux ; aucun port ouvert, aucun compte tiers · contresigné le 2026-12-12 |
| [ADR-048](ADR-048-contrat-du-depot-cible-v2.md) | Contrat du dépôt cible, version 2 : cellules Flux et Kustomize sous `deploiement/`, approbation par le fait d'audit `deploiement.demande.Autorisee` à la place du workflow de Tier 1, épinglage de l'`OCIRepository` sur l'artefact du commit autorisé · amende ADR-034 (la v1 reste inchangée) | **oui**, une fois signé | proposé et **accepté le 2026-12-14** |
| [ADR-049](ADR-049-paliers-de-substrat.md) | Paliers de substrat : poste k3d, VPS k3d, VPS K3s à la demande, Kubernetes managé zones regroupées, palier RGPD, éclatement des zones, puis Keycloak et OpenBao de plateforme · amende ADR-029, ADR-044, ADR-046 | non | proposée le 2026-12-14, **contresignée le 2026-12-14** |
| [ADR-050](ADR-050-reponse-automatique-a-l-intrusion.md) | Réponse automatique à l'intrusion : détection Falco et Tetragon, isolation réseau par Tetragon, gel forensique par l'API Checkpoint du kubelet, signalement préparé, runbooks et dossier de diligence générés en CI · complète ADR-023 et ADR-049 | non | proposée le 2026-12-16, **contresignée le 2026-12-16** |
| [ADR-051](ADR-051-correctif-de-securite-automatique.md) | Correctif de sécurité obligatoire : départ automatique après un délai de veto (5 h critique, 18 h haute), pyramide et mutants verts, page de maintenance plutôt que retour à la version vulnérable, budget API dédié de 50 $ par mois · amende ADR-000 | non | acceptée le 2026-12-17 |
| [ADR-052](ADR-052-sluis-archipel.md) | Sluis Archipel : une petite machine par application, une supervision à part, l'agent sans clé de production · amende ADR-037 pour l'Archipel seulement | non | proposée le 2026-12-27, **contresignée le 2026-12-27** |
| [ADR-053](ADR-053-passkeys-synchronisees.md) | Passkeys synchronisées pour le superviseur, sans clé matérielle · amende ADR-040, ADR-042 et ADR-045 | non | proposée le 2026-12-27, **contresignée le 2026-12-27** |
| [ADR-054](ADR-054-saveurs-de-sluis.md) | Saveurs de Sluis : un catalogue de recettes, plusieurs endroits où les poser | non | proposée le 2026-12-27, **contresignée le 2026-12-28** |
| [ADR-055](ADR-055-cycle-des-sauvegardes-et-archives.md) | Cycle des sauvegardes et des archives : classes S3, durées, expiration | non | proposée le 2026-12-27, **contresignée le 2026-12-28** |
| [ADR-056](ADR-056-niveaux-de-recettes.md) | Un niveau pour chaque recette, du minimum RGPD à CyFun Essential | non | proposée le 2026-12-27, **contresignée le 2026-12-28** |

Tout point marqué irréversible exige une validation humaine explicite
avant d'être mis en œuvre. ADR-007 est le seul du lot qui assouplit un
garde-fou existant : il mérite une signature écrite, pas un accord oral.

C'est aussi le seul qui **s'auto-limite dans le temps**. Sa septième
condition fait expirer la dérogation par défaut et rend son
renouvellement dépendant du gate Tier 1 qu'elle relâche.

> ⏳ **Première fenêtre : 2026-08-29 → 2026-11-27 (90 jours).**
> Passé cette date et sans renouvellement Tier 1, tout bail de bac à
> sable est refusé. C'est voulu : le silence ne reconduit rien.
>
> 🔁 **Renouvellement décidé le 2026-11-14** par le superviseur (ADR-044,
> palier 0) : seconde fenêtre de 90 jours, du **2026-11-27** au
> **2027-02-25**. La décision ne vaut pas renouvellement : celui-ci reste un
> acte de Tier 1, demandé par `sluis_renouvellement_derogation`, approuvé dans
> l'environnement protégé, puis ouvert par `sluis_ouvrir_derogation`, avant le
> 2026-11-27.


## Contresignature

- **Jusqu'à la première release en production**, les ADR sont acceptés en
  session par le superviseur, et la date est portée dans la colonne *Statut*.
- **À partir de la première release en production**, chaque contresignature
  est une **étiquette Git signée par la clé SSH de signature du superviseur**
  (celle d'ADR-013), posée sur le commit de l'ADR.
- **Le jour de cette release**, les ADR qui touchent la production sont
  contresignés par ce mécanisme **avant** la mise en ligne.
- **Le 2026-10-28**, après la gate review du 2026-10-27, le superviseur a
  contresigné **en bloc**, en session, tous les ADR et amendements encore
  proposés ce jour-là. Les points ouverts qu'ils listent restent ouverts : la
  contresignature accepte la décision, pas les questions qu'elle laisse.
- **Rappel** : la fenêtre d'ADR-007 se ferme le **2026-11-27** ; son
  renouvellement passe par la voie Tier 1.

## Validation au fil de la feuille de route

Les ADR sont validés au fur et à mesure de la feuille de route (ADR-033),
étape par étape. **ADR-000 et ADR-033 se valident dès l'étape 1.**

| Étape | Contenu | ADR à valider | Construction (avec IA) | Observation |
|---|---|---|---|---|
| 1 | Identités et clés : deux YubiKeys, GPG, age | 015, 016 | 1 à 2 jours | aucune ; délai de livraison des YubiKeys |
| 2 | Machine de confiance : step-ca, OpenBao (déverrouillage par le KMS d'OVHcloud), supervision, témoin externe ; Sluis exécutant sur un VPS séparé | 014, 015, 017, 023 | 3 à 5 jours | 1 à 2 semaines |
| 3 | Recette VPS : Ansible, K3s à un nœud et Flux | 029, 031, 032, 034 | 3 à 5 jours | 1 semaine |
| 4 | CloudNativePG et archivage des WAL | 026 | 2 à 3 jours | 1 semaine |
| 5 | Backend chiffré, une clé par personne | 018, 019 | 1 à 2 semaines | migration validée projet par projet |
| 6 | Seconde production éphémère restaurée chaque nuit | 020, 027 | 2 à 3 jours | 1 semaine |
| 7 | Barrière rejouée après approbation, preuves CyFun | 021, 022, 025 | 2 à 3 jours | quelques déploiements |
| 8 | Recette K3s, trois nœuds | 026, 027, 029, 032 | 1 semaine | quand la croissance le justifie |

Les étapes 1 à 3 tiennent en 3 à 4 semaines ; l'observation d'une étape peut
chevaucher la construction de la suivante. Estimations de première passe, à
réviser en gate review. Les étapes 1 à 3 suffisent pour une première
production ; les étapes 4 à 7 la rendent défendable au niveau Essential.
