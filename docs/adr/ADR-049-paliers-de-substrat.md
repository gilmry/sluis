# ADR-049 : Paliers de substrat, du poste au Kubernetes managé, RGPD avant l'éclatement, Keycloak et OpenBao partagés en dernier

- **Statut** : Proposé le 2026-12-14, **contresigné le 2026-12-14** par le superviseur : « tout est accepté ».
- **Décision du superviseur du 2026-12-14**, à l'origine de cet ADR : aligner Kongruenz, Sluis Lite
  et Sluis sur une seule feuille de route, « palier K3 fractal (dev, staging, prod), machine dev,
  VPS k3d et VPS k3s, K8s managé toutes zones confondues, puis éclatement des zones, avec un palier
  RGPD, puis Keycloak et puis OpenBao » ; « au lieu de faire un K3s je fais un K8s managé, je n'ai
  plus besoin de durcir les serveurs, c'est fait par OVH » ; proposition d'ordre validée le même
  jour (« tout validé »).
- **Amende** :
  - **ADR-029** (K3s et Flux) : la production cible est un Kubernetes managé d'OVHcloud, réconcilié
    par Flux. K3s reste un substrat, déployé à la demande (palier 2).
  - **ADR-044** (noyau et paliers) : le tableau du point 3 est remplacé par celui du point 2
    ci-dessous. Le noyau, la règle des paliers (déclencheur réel, jamais une date), les mesures
    conservatoires du point 4, le spike du point 5 et le risque du point 6 ne changent pas.
  - **ADR-046** (k3d sur le poste, K3s en production) : un substrat de plus, `k8s-manage`, et un
    écart de distribution nommé (point 4).
- **Ne change pas** : ADR-043 (zones qui cohabitent puis s'éclatent), ADR-047 (Sluis Lite, le
  substrat est un paramètre), ADR-048 (contrat v2 du dépôt cible), ADR-041 et ADR-042 (Keycloak),
  ADR-017 (OpenBao), ADR-026 (CloudNativePG). Ils prennent leur place au palier indiqué.
- **Irréversible** : non. Aucun manifeste n'est réécrit ; un substrat s'ajoute en surcouche.
- **S'articule avec** : côté Kongruenz, ADR-018 (terrain fractal) et son ADR-021 (même décision vue
  de Kongruenz) ; côté Foyer, `skills/ADR-alignement-k3d-k3s.md`.

## Contexte

ADR-044 ouvre le cluster au palier 2 (premier revenu), sous la forme d'un nœud K3s, avec Keycloak et
OpenBao de plateforme dans le même cluster. Trois choses ont changé :

1. **Le premier revenu arrive avec des données personnelles réelles.** Le RGPD (articles 28, 30, 32
   et 33) s'applique dès le premier contrat, alors que l'éclatement des zones n'a pas de déclencheur
   avant un second client. Les garanties RGPD ne peuvent donc pas attendre l'éclatement.
2. **Un Kubernetes managé retire une couche entière au porteur seul.** Plan de contrôle, etcd,
   certificats internes et OS des nœuds sont tenus par l'hébergeur. Le durcissement ne disparaît
   pas : il passe de l'hôte au cluster (RBAC, NetworkPolicies, Pod Security, exposition de l'API).
   Pour un superviseur seul, le risque dominant est la dérive silencieuse d'une couche qu'il tient
   lui-même, plutôt que le manque de contrôle.
3. **Keycloak et OpenBao de plateforme ne sont pas nécessaires au premier contrat.** Un SaaS qui
   authentifie lui-même ses comptes (mot de passe fort et second facteur) et dont les secrets sont
   chiffrés dans Git (SOPS et age) n'en a pas besoin pour être défendable.

## Décision

**1. Le motif fractal tient à chaque palier.** Dev, staging et production sont trois instances des
mêmes charts Helm et des mêmes surcouches Kustomize (ADR-018 de Kongruenz). Monter d'un palier
ajoute un substrat, jamais une autre forme. Un palier s'ouvre sur un événement, jamais sur une date.

**2. Les paliers de substrat.**

| Palier | Substrat | Déclencheur | Ce qu'il apporte | Données |
|---|---|---|---|---|
| **0** | Poste, k3d | maintenant | tout se répète ici d'abord (ADR-046) ; Sluis Lite de bout en bout | fictives |
| **1** | VPS, k3d | Sluis Lite de bout en bout sur le poste | le même paquet hors du poste ; reconstruction depuis Git et restauration | fictives |
| **2** | VPS, K3s, un nœud | un client qui veut son propre serveur | substrat rendu et testé au gate `rendu` dès maintenant, levé seulement à la demande ; durcissement de l'hôte à la charge du superviseur | selon le client |
| **3** | Kubernetes managé, zones regroupées | le premier contrat | plan de contrôle managé ; zones en espaces de noms étiquetés, refus réseau par défaut (ADR-043) ; CloudNativePG, archivage des WAL dans une autre région ; secrets SOPS et age ; journaux hors du cluster ; témoin extérieur | fictives jusqu'au palier 3R |
| **3R** | Palier RGPD, sur le substrat du palier 3 | la première donnée personnelle réelle | contrat de sous-traitance (article 28) ; registre des traitements du sous-traitant (article 30) ; accord de traitement de l'hébergeur ; aide à l'analyse d'impact ; procédure de violation sous 72 heures et registre des violations (article 33) ; restauration prouvée ; conservation des journaux écrite | réelles |
| **4** | Éclatement des zones | un second client ou une exigence d'isolement | une zone sort vers un autre cluster en pointant le même répertoire Git (ADR-043, point 6), après une restauration déchiffrée | réelles |
| **5** | Keycloak de plateforme | des comptes réels partagés entre plusieurs applications | ADR-041 et ADR-042 activés : un Keycloak, un realm par SaaS | réelles |
| **6** | OpenBao de plateforme | le chiffrement par personne retenu (spike du point 5 d'ADR-044) ou des secrets dynamiques | ADR-017 et ADR-018 activés ; OpenBao remplace SOPS et age pour les secrets de plateforme | réelles |
| **7** | Haute disponibilité | un contrat qui la paie | plusieurs zones de disponibilité, PostgreSQL en réplication ou managé ; CyFun 2025 Essential complet | réelles |

**3. Briques d'application et services de plateforme.** Un SaaS dont le domaine **est** une
identité ou une signature (Kongruenz : jetons nommés, faits signés par OpenBao transit) embarque
Keycloak et OpenBao **comme briques de son application**, dans ses propres espaces de noms, à tous
les paliers. Les paliers 5 et 6 ne concernent que leur **mise en commun** pour les autres SaaS. Une
brique d'application n'est jamais réutilisée par un autre SaaS sans passer au palier 5 ou 6.

**4. Le substrat `k8s-manage`.**

1. Il s'ajoute aux substrats d'ADR-018 de Kongruenz, en surcouche Kustomize : contrôleur d'entrée,
   classe de stockage, Load Balancer et restriction de l'API par adresse y sont décrits. Les charts
   Helm ne changent pas.
2. **Écart de distribution, nommé** (ADR-046, point 6) : k3d fait tourner K3s, le Kubernetes managé
   n'est pas K3s. Ce qui converge sur le poste ne converge pas forcément sur le cluster managé.
   Compensation : la version de Kubernetes est alignée dans le fichier de versions, et l'instance
   `staging` tourne sur le cluster managé lui-même, dans son propre espace de noms. Rien ne part en
   `production` sans avoir convergé en `staging` sur le même substrat.
3. La couche cluster (cluster, groupes de nœuds, stockage objet, adresses) est un petit module
   OpenTofu, jamais créée à la main dans la console : la réversibilité suppose de savoir tout
   reconstruire ailleurs, y compris sur le palier 2.
4. **Compensations propres au plan de contrôle managé** : API Kubernetes restreinte aux adresses du
   superviseur et du témoin ; aucun secret sensible en clair dans etcd, qu'administre l'hébergeur
   (clé des sauvegardes hors du cluster, Secrets limités à des identifiants révocables) ; chiffrement
   d'etcd au repos et accès de l'hébergeur au plan de contrôle demandés par écrit avant le palier 3R.

**5. Sluis Lite et Sluis complet sur ces paliers** (ADR-047, précision du 2026-12-12, point 2) :
le circuit reste le même (demande par l'agent, consentement nommé, exécutant sans modèle). Seul
l'exécutant change de substrat : k3d aux paliers 0 et 1, K3s au palier 2, `k8s-manage` à partir du
palier 3. L'exécutant `k8s-manage` détient le kubeconfig du cluster et ne le rend jamais au client
MCP (ADR-047, point 5). Le consentement nomme le substrat ; un exécutant refuse un fait autorisé
pour un autre (ADR-047, précision 3).

**6. Mesures conservatoires d'ADR-044 inchangées**, et deux de plus :

1. un répertoire Git par future zone dès le palier 0 (déjà le point 4.2) ;
2. chaque SaaS parle OIDC derrière un port dès qu'il a des comptes (déjà le point 4.3) : le palier 5
   devient une affaire de configuration ;
3. **nouveau** : chaque SaaS lit ses secrets par un port, adaptateur SOPS au palier 3, adaptateur
   OpenBao au palier 6 ;
4. **nouveau** : le substrat est un paramètre de chaque gate (`rendu`, `terrain`, `reconstruction`),
   pour qu'ajouter `k8s-manage` n'ajoute pas de gate.

## Options écartées

- **Garder K3s au palier du premier revenu (ADR-044 tel quel).** Plus de contrôle (aucun tiers dans
  etcd, API entièrement privée), mais tout le plan de contrôle et l'OS des nœuds à la charge d'un
  superviseur seul. Reste disponible au palier 2.
- **Éclater les zones avant le RGPD.** Coûte des machines sans déclencheur, et retarde les
  garanties que la loi exige dès la première donnée réelle.
- **Keycloak et OpenBao de plateforme dès le premier contrat** (palier 2 d'ADR-044). Deux briques
  lourdes à exploiter avant qu'un besoin réel ne les justifie (principe n°4 d'ADR-000).
- **Un cluster de recette permanent** : écarté par ADR-046 ; le `staging` vit dans le cluster de
  production, sans machine de plus.

## Conséquences

- **ADR-033 et ADR-044** : leurs étapes restent la définition de la cible ; leur déclenchement suit
  le tableau du point 2.
- **ADR-029** : la recette K3s devient le palier 2, à la demande ; le palier 3 réutilise Flux et les
  Kustomizations par zone sans changement.
- **Le noyau ne change pas** : une campagne de charge vise le cluster du palier où l'on est. La
  capacité d'un SaaS à fort trafic se mesure sur le palier 3, pas sur le poste.
- **Stories à ouvrir** (non écrites ici) : surcouche `k8s-manage` dans Kongruenz (rendue au gate
  `rendu`) ; module OpenTofu du cluster ; exécutant `k8s-manage` de Sluis Lite ; checklist du palier
  3R reliée aux modèles d'incident, de registre et de sous-traitants (`socle/modeles/`, PR #113).

## Mesures CyFun 2025 couvertes

Au palier 3R, en plus du palier 0 d'ADR-044 : gestion des fournisseurs et sous-traitants
(**GV.SC**), journaux hors de portée (**DE.CM**), réponse aux incidents et notification
(**RS.MA**, **RS.CO**). Le niveau Essential complet reste visé au palier 7.

## Points ouverts

- Prix du Load Balancer et du stockage objet, à relever à la commande.
- Chiffrement d'etcd au repos sur le cluster managé et accès de l'hébergeur : réponse écrite attendue.
- Détection à l'exécution (Falco, axe S.4 de Kongruenz) sur des nœuds managés : faisabilité à
  vérifier sur l'éphémère.
- Périmètre HDS du Kubernetes managé : sans objet tant qu'aucune donnée de santé n'y entre.
