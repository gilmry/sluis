# Sluis

> L'écluse. Un orchestrateur d'infrastructure OVH exposé comme serveur MCP, qui laisse un agent IA mesurer, proposer, et **demander** une mise en ligne qu'un humain approuve, sans jamais pouvoir nuire.

**État : fabriqué et testé en code, pas encore prouvé contre du réel.** Gate BMAD franchie le 2026-08-29, les cinq livrables sont signés, les cinq sprints planifiés sont livrés en code.

```
Sprint 0  Fondations                    ██████████  5/5
Sprint 1  Inventaire · Autorisation     ██████████  6/6
Sprint 2  Exécution · Transport MCP     ██████████  8/8
Sprint 3  Bac à sable · Capacité        ██████████  7/7
Sprint 4  Tier 1 · Accès distant        ██████████  5/5
```

Livré depuis :

- **2026-09-02** : la campagne de charge de bout en bout, et les deux
  déploiements prévus par l'architecture, un Sluis **public** exposé qui ne
  détient rien et un Sluis **exécutant** sur le réseau interne qui porte
  OpenTofu, k6 (wrk jusqu'au 2026-10-28, #8) et les clés OVH (ADR-010, ADR-011).
- **2026-10-19** : la passerelle Tier 1 câblée dans les binaires (#4, ADR-012).
  Outils `sluis_mise_en_ligne`, `sluis_etat_approbation` et
  `sluis_renouvellement_derogation` sur le public, `sluis_ouvrir_derogation` sur
  l'exécutant. Trois failles de la passerelle corrigées (#12, #13) et
  l'empreinte du plan vérifiée par le job lui-même (#21).

Les tests sont comptés par la CI à chaque push, pas recopiés ici.

**Ce qui n'est pas encore prouvé, et pourquoi :**

- **H1 non levée**, pas de projet OVH dédié aux bacs à sable : l'exécutant n'est
  pas déployé, aucune campagne n'a tourné, et la compatibilité d'OpenTofu avec
  les modules réellement mesurés reste attendue, pas établie.
- **H2 non levée**, aucun environnement GitHub protégé sur un dépôt cible :
  aucun cycle d'approbation Tier 1 n'a eu lieu de bout en bout. La passerelle
  n'est prouvée que par doublure et contre un faux GitHub.
- Aucun dépôt ne déclare encore son `infrastructure/_shared/charge.yaml` : la
  capacité de mesurer n'a pas encore de sujet.
- **Le retour arrière après une mise en ligne n'existe pas** (story 7.2
  `@edge`, #5, prévu après le jalon zéro).
- La fenêtre de dérogation d'ADR-007 expire le **2026-11-27**. La renouveler
  exige H1 et H2.

---

## Le nom

Une écluse fait passer un bateau d'un niveau à l'autre **sans jamais ouvrir les deux portes en même temps**. C'est le pipeline `dev → integration → staging → production`, et c'est le mécanisme d'approbation en deux temps qui gouverne toute mutation dangereuse.

C'est aussi une technologie sobre : mue par la gravité, sans énergie, réparable, en service depuis des siècles.

## Le problème

Piloter une infrastructure avec des agents IA laisse aujourd'hui deux postures, toutes deux mauvaises. Soit on interdit à l'agent toute mutation, et le travail avance à la vitesse de la disponibilité humaine. Soit on lui ouvre les droits, et on désarme les protections qu'on a soi-même posées.

## La réponse

Un point de passage unique, authentifié et journalisé, qui classe chaque action selon le modèle d'autorisation **Tier 1 / Tier 2** déjà en vigueur dans l'écosystème Maury, et qui refuse structurellement ce qu'il n'a pas le droit de faire.

La décision d'architecture centrale : **Sluis ne détient aucun secret de mutation de production.** Ils vivent dans GitHub Actions, derrière un environnement protégé à relecteurs requis. Une action dangereuse suit ce chemin :

```
agent → plan empreinté → workflow_dispatch → job bloqué
                                                 ↓
                                    approbation humaine sur GitHub
                                                 ↓
                                 exécution avec les secrets du job
                                                 ↓
                                        compte rendu à l'agent
```

Conséquence : même compromis, Sluis ne peut pas muter la production. Il ne peut que demander.

**Sur un dépôt privé** (ADR-013), GitHub n'offre pas de relecteurs requis hors offre Enterprise. L'approbation y devient une étiquette git `approuve/<empreinte courte>` signée par la clé du superviseur, sur son poste. Sluis vérifie les gates, résout la référence en commit et rend la commande exacte à signer :

```
git tag -s approuve/<court> <commit> -m "<environnement> <empreinte>"
git push origin approuve/<court>
```

`sluis_etat_approbation` lit ensuite l'étiquette avec un jeton **en lecture seule** : en attente tant qu'elle n'est pas posée, refusée si elle désigne un autre commit, nomme un autre environnement, porte un message mal formé ou une signature que GitHub ne vérifie pas, approuvée sinon, avec pour approbateur l'identité signée (jamais celle du jeton). Sluis ne pousse aucune étiquette et ne détient aucune clé de signature ; la vérification qui fait foi est celle du tireur GitOps de la cible. Elle se choisit par `[github] passerelle = "etiquette-signee"` ; le défaut reste l'environnement protégé. Le renouvellement de la dérogation reste sur l'environnement protégé.

## Les trois niveaux d'autorisation

| Niveau | Portée | Confirmation |
|---|---|---|
| Tier 2 lecture | inventaire, coûts, plans, statuts, diagnostics | aucune |
| Tier 2 écriture bornée | infrastructure éphémère de test, à TTL et plafond | confirmation d'appel côté client MCP, **dans une fenêtre de dérogation ouverte** |
| Tier 1 | toute mutation de production, mise en ligne, renouvellement de la dérogation | environnement GitHub protégé, ou étiquette signée sur un dépôt privé (ADR-013) |

La dérogation du niveau intermédiaire est encadrée par **sept conditions cumulatives**, codées comme invariants de domaine et non comme vérifications de surface.

La septième mérite d'être lue à part : **la dérogation elle-même expire.** Elle est accordée pour une fenêtre limitée, elle est réputée expirée par défaut, et son renouvellement est un acte de Tier 1 qui emprunte la même passerelle qu'un `tofu apply` de production. Autrement dit, l'autorité de déléguer n'est jamais elle-même déléguée, et une dérogation ne peut pas devenir permanente par simple inertie. Voir ADR-007.

## Les deux scénarios cibles

**Campagnes de charge sur infrastructure éphémère.** Louer une infra jetable, prouver sa convergence, dérouler un escalier de charge, collecter des mesures, détruire inconditionnellement, puis produire un rapport qui remplace les constantes supposées du modèle de coût par du mesuré.

**Mise en ligne.** Vérifier les gates du plancher, produire un plan, obtenir l'approbation humaine, déployer, et revenir en arrière si les tests post-déploiement échouent. La sortie n'est jamais un état non vérifié. *Le retour arrière n'est pas encore construit (#5).*

## Conception

Les livrables suivent la pipeline BMAD du framework Foyer. Chacun porte un frontmatter de signature humaine : **un livrable non relu est une faute au sens *répondre-de***.

| # | Livrable | Persona | État |
|---|---|---|---|
| [01](docs/bmad/01-product-brief.md) | Product Brief | Analyste | signé le 2026-08-29 |
| [02](docs/bmad/02-prd.md) | PRD | Product Manager | signé le 2026-08-29 |
| [03](docs/bmad/03-architecture.md) | Architecture + ADR | Architecte | signé le 2026-08-29 |
| [04](docs/bmad/04-epics-stories.md) | Epics & Stories | Scrum Master | signé le 2026-08-29 |
| [05](docs/bmad/05-validation.md) | Validation | Validateur | **PASS**, 100/100, signé le 2026-08-29 |

ADR-006 et ADR-007 sont contresignés depuis le 2026-08-29, ADR-010 à ADR-012 en octobre. Le registre et l'état de chaque ADR : [docs/adr/README.md](docs/adr/README.md).

Le premier passage rendait CONCERNS à 88/100. Les trois incohérences sont closes : deux par rebouclage vers les personas concernés, une par décision du superviseur. Le second passage rend **PASS à 100/100**, avec deux réserves qui n'empêchent pas la sortie : une marge de 7 % sur la target de coût, et deux hypothèses à lever, H1 et H2, toujours ouvertes (voir l'état en tête).

**Périmètre complet, pas de découpage MVP** (décision du superviseur, 2026-08-29) : les 25 exigences et les 11 capacités sont livrées. Les sprints ordonnent la fabrication, ils ne priorisent pas un abandon.

## Utilisation

```sh
# Serveur MCP distant (OAuth 2.1 + PKCE, transport Streamable HTTP)
cargo run --bin sluis-server

# Diagnostic : ce que la machine sait faire, sans rien révéler des identifiants
cargo run --bin sluis -- doctor

# Matrice d'infrastructure d'un dépôt, découverte sans aucune saisie
cargo run --bin sluis -- inventory /chemin/vers/infrastructure

# Serveur MCP, à déclarer dans un .mcp.json
cargo run --bin sluis-mcp
```

Sur une machine à petite racine, passer par un conteneur :
`make ci CARGO=kcargo`.

## Architecture

Rust 2021, hexagonale stricte, archétype **stateful × API-first**.

```
domain/          entités et invariants — zéro dépendance infrastructure
application/     ports (traits) et use cases — un use case par outil MCP
infrastructure/  ovh · process · fs_inventory · github · loadtest · mcp · oauth · audit
```

La pureté du domaine n'est pas une convention mais un job de CI qui échoue.

## Déploiement

Deux modes. En local, un binaire en transport stdio déclaré dans un `.mcp.json`. Sur serveur, un service en transport Streamable HTTP derrière Traefik, avec OAuth 2.1 + PKCE, image construite en CI et tirée depuis GHCR, déploiement GitOps idempotent.

Sur serveur, **deux déploiements du même commit**, et la séparation est la garantie :

| | image | exposé | détient | peut muter |
|---|---|---|---|---|
| Sluis public | `server` | oui, derrière Traefik | rien | non, l'image n'a aucun moteur |
| Sluis exécutant | `executant` | non, réseau interne | les clés du projet bac à sable | oui, dans les bornes d'ADR-007 |

Ce qui est exposé ne détient rien ; ce qui détient n'est pas exposé. Le Sluis public ne pourrait pas provisionner même si on lui donnait des clés, faute d'embarquer `tofu` : c'est une propriété de l'image, pas une règle contournable.

Le mode serveur est décrit pas à pas dans [docs/DEMARRAGE.md](docs/DEMARRAGE.md), vérification et dépannage compris.

Ce que les essais ont appris, mesures et échecs compris : [docs/ENSEIGNEMENTS.md](docs/ENSEIGNEMENTS.md). Essais joués et coût des machines : [docs/essais](docs/essais/README.md).

## Généalogie

Sluis ne part pas de zéro. Il assemble ce qui existe déjà :

- le modèle d'autorisation Tier 1 / Tier 2 de **KoproGo**, repris sans le redéfinir ;
- son corpus de tests de charge et ses modules Terraform OVH ;
- le serveur d'autorisation OAuth 2.1 + PKCE d'**Elevia**, packagé en skill ;
- son extension en écriture par **derniere-chance** ;
- la pipeline BMAD, l'abaque coût/capacité et les gates du framework **Foyer**.

## Licence

MIT. Voir [LICENSE](LICENSE).
