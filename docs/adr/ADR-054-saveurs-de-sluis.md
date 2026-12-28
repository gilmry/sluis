# ADR-054 : Les saveurs de Sluis, un socle commun et une seule source de recettes

- **Statut** : Proposé le 2026-12-27, **contresigné le 2026-12-28** par le superviseur.
- **Demande du superviseur du 2026-12-27** : pousser l'Archipel jusqu'au bout ; étudier de petites
  machines dans un Kubernetes managé ou un K3s qu'il gère ; faire de Sluis « un couteau suisse des
  déploiements avec une centralisation des recettes » ; préférer ce qu'il maîtrise lui-même.
- **S'articule avec** ADR-044, ADR-047, ADR-049, ADR-052 ; ADR-055 pour les sauvegardes.
- **Irréversible** : non. Une application passe d'une saveur à l'autre par sa sauvegarde.

## Faits relevés le 2026-12-27

Prix publics OVHcloud, hors taxes, 730 heures, région de Gravelines sauf mention.

| Machine | Cœurs, mémoire, disque | Par mois |
|---|---|---|
| d2-2 | 1, 2 Go, 25 Go | 7,59 € |
| d2-4 | 2, 4 Go, 50 Go | 15,04 € |
| d2-8 | 4, 8 Go, 50 Go | 27,16 € |

- **Le Kubernetes managé refuse le d2-2** : son catalogue de nœuds commence au d2-4.
- Il réserve 1 590 Mo par nœud (documentation, établie sur les gabarits b2 et b3) : un d2-4 perd environ
  40 % de sa mémoire, un d2-8 environ 20 %.
- Son plan de contrôle est gratuit dans l'offre Free, 0,09 € par heure en Standard. Un répartiteur de
  charge S ajoute 6,06 € par mois, une passerelle S 2,04 € si les nœuds sont privés.
- Le d2-8 n'était pas disponible à Gravelines comme machine ; il l'était à Strasbourg.

Mesuré le 2026-12-27 sur machine virtuelle de même taille (`archipel/repetition.sh`), sans application :

| Moteur | Gabarit simulé | Mémoire utilisée | Verrouillée après redémarrage |
|---|---|---|---|
| Docker | d2-2 | 341 Mo sur 1 974 | moteur arrêté, rien d'écrit en clair |
| K3s | d2-4 | 1 087 Mo sur 3 922 | moteur arrêté, rien d'écrit en clair |

La répétition a trouvé, et fait corriger dans les rôles communs, trois défauts que la relecture n'avait
pas vus : des rechargements perdus quand un passage échouait (sshd restait ouvert à la clé seule), K3s
qui démarrait volume verrouillé, et un essai qui ne voyait pas ce démarrage.

Rejoué le même jour sur une machine louée (d2-2, Docker, 55 minutes, détruite ensuite) : code exigé,
moteur refusé tant que le volume est verrouillé, reprise après le geste du superviseur, zéro dérive.
Elle a montré ce que la simulation cachait : une machine neuve installe d'abord ses correctifs, verrou
d'apt tenu et dbus redémarré. Le socle attend désormais leur fin. Ce dernier ajout n'a pas été rejoué
avec K3s.

## Comparaison, à périmètre égal

Deux applications en production, une supervision **hors** du groupe, sauvegardes S3 (moins de 2 € par
mois pour 100 Go). L'agent reste sur le poste.

| Saveur | Machines | Par mois | Une machine compromise ou saturée touche | Ce que le superviseur entretient |
|---|---|---|---|---|
| **Archipel, Docker, au plus petit** | 3 d2-2 | **23 €** | une application | 3 systèmes |
| K3s, un nœud, au plus petit | 1 d2-4 + 1 d2-2 | 23 € | toutes les applications | 2 systèmes, 1 K3s |
| K3s, un nœud | 1 d2-8 + 1 d2-4 | 42 € | toutes les applications | 2 systèmes, 1 K3s |
| Archipel, Docker | 3 d2-4 | 45 € | une application | 3 systèmes |
| K3s, deux nœuds | 2 d2-4 + 1 d2-4 | 45 € | une partie, sauf le nœud maître | 3 systèmes, 1 K3s |
| Kubernetes managé | 2 d2-4 + 1 d2-4, répartiteur, passerelle | 53 € | une partie | 1 système, les charges du cluster |

**À deux applications, le prix ne tranche pas : au plus petit, il est le même.** L'isolation tranche donc,
en faveur d'une machine par application. Le prix tranche ensuite : la troisième coûte 8 € sur l'Archipel
en d2-2, et rien sur le K3s tant que la mémoire suffit.

## Décision

1. **Un socle, des saveurs.** Location, durcissement, volume chiffré, entrée, supervision et sauvegarde
   sont communs. Une saveur ne choisit que l'endroit où tournent les applications.

| Saveur | Pour |
|---|---|
| Lite (ADR-047) | répéter et démontrer depuis le poste |
| **Archipel, moteur `docker`** (ADR-052) | **la voie par défaut : une d2-2 par application, une pour la supervision** |
| Archipel, moteur `k3s` | trois ou quatre petites applications de même confiance, un espace de noms par zone |
| Kubernetes managé (ADR-049, palier 3) | un contrat qui paie la disponibilité ou le plan de contrôle |

2. **Le K3s est une île.** Le même lanceur le loue, `moteur = "k3s"`. Une application y entre quand le
   nombre le justifie, et garde ou reprend son île si son risque l'exige.
3. **La supervision reste hors du K3s** : elle doit voir ce qui tombe et garder les journaux d'un
   nœud compromis.
4. **Une seule source par recette.** L'automatisation vit ici, l'explication dans
   `securiser-un-vps-libre`, la valeur réelle dans le dépôt privé. Un paquet d'application (kits Foyer)
   est le même partout : il se répète sur k3d, puis sur K3s en machine virtuelle, puis en location.
5. **Toute saveur se répète sans payer** avant d'être louée : `archipel/repetition.sh`.

## Leçons de production reprises

Tirées de deux serveurs exploités depuis l'été 2026 :

| Constat | Règle |
|---|---|
| Une session de travail ouverte sur un serveur a précédé une saturation de mémoire qui a arrêté un service | aucun travail ni build sur une île de production |
| Le seuil « 90 % de mémoire » n'a pas sonné ; la pression (PSI) aurait prévenu 14 minutes avant | alerter sur la pression, limiter chaque conteneur |
| Un résolveur écoutait sur toutes les interfaces (port 5355) | coupé dans le socle, vérifié à chaque répétition |
| Un contrôle d'intégrité par fichiers demande un tri après chaque mise à jour | préférer la dérive Ansible et la reconstruction |
| Une métrique de sécurité n'avait jamais rien mesuré | toute garde a un essai qui la fait échouer |
| Couper un projet sur un signal faible offre un bouton d'arrêt à un attaquant | confinement automatique sur signal sans ambiguïté seulement |

## Ce que cela ne règle pas

- **Gérer soi-même réduit une surface et en ouvre une autre.** Un hébergeur mutualisé compromis expose
  tous ses clients ; une île n'expose qu'elle. Mais les correctifs, l'astreinte et l'erreur de réglage
  reviennent au superviseur, seul. L'hébergeur des machines reste un tiers qui peut être atteint : d'où
  le volume chiffré, dont la clé n'est pas chez lui. Machine allumée, la clé est en mémoire.
- **Aucune saveur n'est « conforme au RGPD » par sa forme.** S3 et supervision séparée aident à la
  sécurité (article 32). Restent le contrat avec l'hébergeur, le registre, les durées (ADR-055) et la
  procédure de violation.
- **K3s à un nœud** : un seul noyau partagé, et tout s'arrête à chaque redémarrage jusqu'au
  déverrouillage.

## Points ouverts

- Mémoire réelle des deux premières applications, et de la supervision, à mesurer
  avant de confirmer la d2-2 ; une d2-4 coûte 7,45 € de plus par mois.
- K3s à plusieurs nœuds : réseau entre machines à écrire (vRack ou WireGuard).
- Région : Gravelines sans d2-8, ou Strasbourg.
