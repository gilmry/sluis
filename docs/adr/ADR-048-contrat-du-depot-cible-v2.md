# ADR-048 : Le contrat du dépôt cible, version 2 : cellules Flux et approbation par fait d'audit

- **Statut** : **Accepté par le PO le 2026-12-14** (« tout est accepté »), proposé le même jour. Rédigé par l'agent fabricant de la
  story L.4b, sur la décision du PO du 2026-12-14 qui en valide le principe : « une version 2 du
  contrat du dépôt cible, par un ADR qui amende ADR-034 », et « garder l'`OCIRepository` du terrain
  de Kongruenz ». L'ADR reste une proposition sur une branche locale : il n'est ni poussé ni fusionné.
- **Amende** ADR-034 : il donne leur format aux manifestes Flux que le point 8 réservait, dans une
  version 2 du contrat. **La version 1 reste valable et inchangée** (`contrat/depot-cible.v1.json`,
  octet pour octet) : un dépôt v1 reste jugé v1.
- **Irréversible** : **oui, une fois signé**, pour la forme de la version 2, au même titre
  qu'ADR-034 : des dépôts générés selon elle obligeraient, pour en changer sans version, à reprendre
  chaque dépôt. La proposition, elle, ne l'est pas : rien n'est publié hors de la branche.
- **S'articule avec** : ADR-034 (contrat du dépôt cible, points 1, 5, 7 et 8), ADR-047 (Sluis Lite,
  § 4, § 6 et précision 5), ADR-029 (Flux), ADR-043 (une Kustomization Flux par zone), ADR-046 (un
  seul fichier de versions) ; côté Kongruenz, lus sans y écrire : ADR-014 (`OCIRepository` dans le
  registre local de k3d, révision = commit), ADR-018 (terrain fractal : plomberie Kustomize,
  applicatif Helm, `deploiement/versions.env`), ADR-019 (le fait `deploiement.demande.Autorisee`).
- **Sert la vision (ADR-000)** : règle « aucune brique ne détient tout », parce que Kongruenz consent
  et Sluis juge et applique ; règle « ce qui a des droits ne lit pas de texte libre », parce que le
  juge v2 ne lit qu'un sous-ensemble fermé de manifestes ; principe n°5, parce que la conformité d'un
  dépôt reste un verdict d'outil.

## Contexte

ADR-047, précision 5, constate un écart le 2026-12-12 : `sluis_verifier_depot`, lancé sur
Kongruenz, le juge non conforme au contrat v1. Il n'a ni `.github/workflows/tier1-apply.yml`, ni
`infrastructure/_shared/charge.yaml`, ni cellule `<regroupement>/<topologie>/<environnement>/` sous
`infrastructure/`. Kongruenz range son déploiement sous `deploiement/` (ADR-018 de Kongruenz) :

- la plomberie en Kustomize (`deploiement/plomberie/`) et l'applicatif en Helm
  (`deploiement/applicatif/`) ;
- les versions dans un seul fichier, `deploiement/versions.env` (ADR-046 § 1) ;
- par substrat, des **amorces Flux** : `deploiement/poste-k3d/flux-dev/` et
  `deploiement/poste-k3d/flux-applications/`. Chacune est un `kustomization.yaml` qui liste ses
  sources (`OCIRepository`, `HelmRepository`) et ses `Kustomization` Flux, chemins relatifs à
  `deploiement/`, racine de l'artefact OCI que le harnais pousse (ADR-014 de Kongruenz).

Le contrat v1 suppose une approbation par un environnement GitHub protégé (workflow de Tier 1,
ADR-012 et ADR-013) et une mesure de charge (OpenTofu, k6). Sluis Lite n'a ni l'un ni l'autre
(ADR-047 § 1) : l'approbation y est le fait `deploiement.demande.Autorisee`, signé et chaîné par
Kongruenz, que l'exécutant vérifie avant d'agir (ADR-047 § 3 et § 4). Sans version 2, l'exécutant de
L.4 refuse toute application rangée comme Kongruenz (`depot_non_conforme`), et L.5 ne peut rien
prouver d'autre.

## Décision

1. **Une version 2 du contrat, publiée à côté de la v1.** `contrat/depot-cible.v2.json` est produit
   depuis le code (`make contrat`, domaine `contrat_depot_v2`), comme la v1. Les deux fichiers sont
   publiés ; la v1 ne change pas.

2. **Le juge choisit la version sur la structure du dépôt, sans rien deviner.** Deux marqueurs, lus
   à la racine :
   - le **workflow de Tier 1** `.github/workflows/tier1-apply.yml`, présent sous quelque forme que
     ce soit (fichier ou lien) ;
   - le **dossier `deploiement/`**.

   | workflow de Tier 1 | `deploiement/` | jugé selon |
   |---|---|---|
   | présent | absent | **v1**, inchangé |
   | absent | absent | **v1**, inchangé (ses écarts disent ce qui manque) |
   | absent | présent | **v2** |
   | présent | présent | **refusé** : écart `version`, dépôt ambigu |

   Un dépôt qui ne porte pas `deploiement/` rend donc exactement le verdict d'avant. Le cas ambigu
   est refusé plutôt que jugé v1 : jugé v1, son `deploiement/`, que l'exécutant ferait réconcilier
   par Flux, ne serait lu par personne. Le verdict porte la version appliquée (`version_contrat`).
   Kongruenz n'a pas à déclarer sa version : à `main`, il n'a pas de workflow de Tier 1 et porte
   `deploiement/`.

3. **Ce que la v2 exige**, chaque règle rendant un écart nommé :
   - **`versions`** : `deploiement/versions.env` existe, dans le dépôt, porte au moins une
     affectation, et chaque ligne est vide, un commentaire `#` ou une affectation `NOM=valeur`
     (`NOM` en majuscules, chiffres et `_`). C'est le fichier unique d'ADR-046 § 1.
   - **`cellules`** : au moins une **cellule Flux** `deploiement/<substrat>/<cellule>/kustomization.yaml`,
     `<substrat>` pris dans la liste fermée des substrats (ceux du contrat de Kongruenz, ADR-018 de
     Kongruenz). Une cellule porte au moins une `Kustomization` Flux.
   - **`ressources`** : le `kustomization.yaml` d'une cellule est un
     `kustomize.config.k8s.io/v1beta1` `Kustomization` qui ne porte que `apiVersion`, `kind` et
     `resources`. Chaque ressource est un fichier de la cellule : ni URL, ni chemin absolu, ni `..`,
     ni ressource absente. Un correctif, un générateur ou un composant changerait ce que lit Flux
     sans que le juge le voie : ils sont hors contrat.
   - **`manifestes`** : chaque document d'une ressource se lit dans le sous-ensemble YAML de la v2
     et est d'un genre admis : `source.toolkit.fluxcd.io/v1` `GitRepository`, `OCIRepository`,
     `HelmRepository`, ou `kustomize.toolkit.fluxcd.io/v1` `Kustomization`. Chaque objet nomme son
     `metadata.name` et son `metadata.namespace`. Deux objets de même genre, nom et espace sont
     refusés.
   - **`sources`** : chaque `Kustomization` Flux lit, par `spec.sourceRef`, un `GitRepository` ou un
     `OCIRepository` **déclaré dans la même cellule**, dans le même espace de noms. Une source hors
     du dépôt n'est pas jugeable.
   - **`chemins`** : chaque `Kustomization` Flux porte un `spec.path` relatif (pas de `/` en tête,
     pas de `..`). Le chemin est relatif à la racine de l'artefact, `deploiement/` ; **son absence de
     l'arbre est une remarque, pas un écart** : le harnais de Kongruenz ajoute à l'artefact des
     dossiers qui ne sont pas dans Git (`secrets/dev/zone-*`, secrets chiffrés au moment de la
     poussée).
   - **`approbation`** : aucun objet `image.toolkit.fluxcd.io` (automatisation d'images) dans une
     cellule. Une automatisation écrit elle-même une nouvelle révision : elle avancerait le
     déploiement sans fait autorisé.

4. **Ce qui remplace le workflow de Tier 1** : le fait `deploiement.demande.Autorisee` du contrat
   de Kongruenz (version épinglée par `VERSION_CONTRAT_KONGRUENZ`), vérifié par l'exécutant
   (signature, chaînage, place en tête du rejeu, substrat), puis l'**épinglage par l'exécutant** de
   la source Flux de l'application sur la seule révision autorisée. Le dépôt n'a plus à porter de
   workflow : l'approbation n'est pas un fichier du dépôt, c'est une preuve de l'audit. La règle
   `approbation` ne vérifie que l'absence de ce qui la contournerait de l'intérieur du dépôt.

5. **Ce qui remplace `infrastructure/_shared/charge.yaml`** : rien, dans la v2. La charge déclarée
   sert la mesure de capacité par OpenTofu et k6 (ADR-044), que Sluis Lite ne fait pas (ADR-047
   § 1). Un dépôt qui veut être mesuré par Sluis complet reste un dépôt v1. Les check-runs de la v1
   (`sluis/secrets`, etc.) sont lus chez GitHub, absent du profil : la v2 n'en nomme pas.

6. **L'épinglage de la source, selon son genre, déclaré dans la configuration de l'exécutant**
   (`genre_source = "git"` ou `"oci"`, liste fermée, jamais deviné) :
   - `git` (L.4) : `spec.ref.commit` du `GitRepository` ;
   - `oci` (L.4b) : l'`OCIRepository` reste sur l'étiquette que déclare le dépôt (`dev` chez
     Kongruenz). L'exécutant lève un épinglage précédent (`spec.ref.digest` retiré), fait réconcilier
     la source, attend qu'elle ait traité sa demande (`status.lastHandledReconcileAt`), et
     n'épingle **l'empreinte** de l'artefact (`spec.ref.digest`) que si la révision d'origine de
     cet artefact est exactement le commit autorisé. Cette origine est l'annotation
     `org.opencontainers.image.revision` (CRD de Flux v2.10.2 : `lastAppliedOriginRevision` en
     est la valeur pour une source OCI) ; que `flux push artifact --revision
     <branche>@sha1:<commit>` l'écrive est déduit, **à confirmer en grappe**. Il constate ensuite
     que la `Kustomization` a traité sa demande, est `Ready`, et a appliqué cette empreinte et
     cette origine : un état appliqué avant le consentement ne vaut pas constat.
   - **L'exécutant ne publie rien** : pousser l'artefact reste au harnais de Kongruenz (décision du
     PO du 2026-12-14).

7. **Le juge v2 est pur.** Il vit dans le domaine et lit l'arbre par un port (`LecteurArbre`) ;
   l'adaptateur garde ce que fait la v1 : racine canonisée, aucun lien qui sort du dépôt, taille
   bornée, chaque fichier lu consigné au journal (ADR-034, point 5). `sluis_verifier_depot` et
   l'exécutant passent par la même entrée, qui aiguille entre v1 et v2.

8. **Le sous-ensemble YAML de la v2** élargit celui de la v1, pour les manifestes seulement :
   documents multiples séparés par `---`, listes de scalaires en bloc (`- valeur`). Les éléments de
   liste qui sont des correspondances (`- name: x`) sont sautés en entier, jamais rattachés à la clé
   voisine. Refusés : tabulation d'indentation, ancres, alias, étiquettes YAML, collections en ligne
   autres que `[]` et `{}`. Les blocs littéraux (`|`, `>`) sont sautés.

## Alternatives écartées

- **Un fichier de déclaration de version dans le dépôt** (par exemple `sluis.contrat: 2`) : plus
  explicite, mais Kongruenz devrait l'ajouter. La structure suffit à décider sans ambiguïté, et un
  fichier de déclaration reste possible dans une version 3.
- **Juger v1 un dépôt qui porte les deux marqueurs** : son `deploiement/` ne serait jugé par
  personne, alors que c'est lui que Flux applique.
- **Exiger l'existence de chaque `spec.path`** : rougit sur Kongruenz, dont l'artefact reçoit des
  secrets chiffrés qui ne sont pas dans Git. Le contrôle reste visible, en remarque.
- **Épingler l'`OCIRepository` par une étiquette égale au commit** : le plus simple pour
  l'exécutant, sans fenêtre sur `dev`, mais le harnais de Kongruenz ne pousse que l'étiquette
  `dev` ; il faudrait le modifier. Reste possible si le PO le décide (registre
  `docs/bmad/attente-l4b.md`).
- **Lire le manifeste de l'artefact dans le registre avant d'épingler** : l'empreinte et
  l'annotation d'origine se liraient sans lever l'épinglage. Un client du registre, son adresse vue
  du poste (différente de celle vue de la grappe) et sa configuration en plus : écarté pour cette
  version, à reprendre si l'écart à ADR-047 § 4 n'est pas accepté.
- **Revenir à un `GitRepository`** : ADR-014 de Kongruenz est accepté, et le terrain ne pousse pas
  vers un serveur Git.
- **Ajouter `flux` à l'allowlist des moteurs** : `kubectl` suffit à poser l'épinglage et
  l'annotation de réconciliation, sans élargir ce que Sluis lance.

## Précision du 2026-12-15 (story L.4c) : l'étiquette du commit

**Décision du PO du 2026-12-15** : on ferme l'écart à ADR-047 § 4 par l'étiquette par commit,
l'alternative que cet ADR laissait ouverte. La lecture du manifeste au registre et l'acceptation de
l'écart sont écartées. La forme de la version 2 du contrat ne change pas : c'est le geste de
l'exécutant qui change, pas ce que le dépôt doit contenir.

- **Côté Kongruenz** (`story/L4c-etiquette-commit`) : le harnais pousse une révision propre sous
  l'étiquette de son commit (40 hexadécimaux), puis il étiquette ce même artefact `dev`. Une
  révision `-modifie` n'est poussée que sous `dev`.
- **Côté exécutant** : en `oci`, le premier geste vise l'étiquette du commit autorisé et lève, dans
  le même correctif, un épinglage précédent (`{"spec":{"ref":{"tag":"<commit>","digest":null}}}`).
  La suite est inchangée : attendre la demande traitée, vérifier l'origine, épingler l'empreinte,
  puis constater. La source ne revient jamais à `dev`. Si l'étiquette n'existe pas, l'origine ne
  vaut jamais le commit et l'exécutant rend `revision_introuvable`. Le dernier artefact appliqué
  reste alors en place.
- **Ce qui ne change pas** : un même commit repoussé (secrets régénérés) remplace l'artefact de son
  étiquette. L'annotation d'origine reste déclarée par celui qui pousse, sans `spec.verify`. Une
  source sert toujours plusieurs `Kustomization`. Le point 6 et l'écart des conséquences ci-dessous
  se lisent avec cette précision. **À prouver en grappe (L.5).**

## Conséquences

- **Kongruenz, à `main`, est jugé conforme v2** sans modification ; un test le prouve en lisant le
  dépôt voisin (`make depot-kongruenz`).
- **L.5 peut être joué** : l'exécutant admet le dépôt et épingle l'artefact du commit autorisé.
- **Écart à ADR-047 § 4, à trancher par le PO.** ADR-047 veut que l'exécutant fasse réconcilier
  « la révision nommée, et rien d'autre ». Le premier geste de l'épinglage OCI lève l'empreinte
  précédente **avant** de vérifier l'origine de l'artefact : Flux peut alors appliquer, sur toutes
  les `Kustomization` de la source, ce que l'étiquette `dev` porte à ce moment, consenti ou non. Si
  ce n'est pas le commit autorisé, l'exécutant rend `revision_introuvable` et la source **reste sur
  `dev`**. Deux sorties, hors de cette version : une étiquette par commit poussée par le harnais de
  Kongruenz (l'exécutant épingle alors `spec.ref.tag` sans lever d'empreinte), ou la lecture du
  manifeste de l'artefact dans le registre avant tout geste sur la grappe (registre
  `docs/bmad/attente-l4b.md`, L4b-5).
- **Limites de l'épinglage OCI, assumées par cette version** :
  - tant que la source suit l'étiquette `dev`, Flux applique ce que le harnais y pousse, sans
    consentement ; l'épinglage ne vaut qu'à partir du geste de l'exécutant ;
  - une source épinglée par empreinte ne voit plus l'étiquette suivante : le déploiement suivant lève
    l'empreinte et rouvre cette fenêtre, jusqu'au nouvel épinglage, ou durablement si l'artefact
    de `dev` n'est pas le commit autorisé (écart ci-dessus) ;
  - une source sert plusieurs `Kustomization` : `applications` sert taginy et carnet, `deploiement`
    sert les zones et l'OS. Épingler pour une application déplace les autres ;
  - l'annotation de révision est déclarée par celui qui pousse ; elle n'est pas prouvée. Sans
    vérification de signature de l'artefact par Flux (`spec.verify`), la seconde porte d'ADR-029
    (Flux vérifie la signature) n'existe pas dans le profil.
- **Deux contrats à tenir** : la v1 pour Sluis complet, la v2 pour Sluis Lite. La règle de version
  d'ADR-034 (combien de versions Sluis accepte) reçoit sa première réponse : deux, aiguillées par la
  structure.

## Mesures CyFun 2025 couvertes

Celles d'ADR-034, inchangées pour la v1. Pour la v2 : exécution de configurations non autorisées
empêchée (genres fermés, ressources closes dans la cellule, aucune automatisation d'images) :
PR.PS-05.2 I ; journal des fichiers lus : PR.PS-04.1 ★B.

## Points ouverts

- **Liste fermée des substrats** : celle du contrat de Kongruenz, lue par Sluis (ADR-047 § 6). Un
  substrat nouveau est un changement de ce contrat, donc de la v2.
- **Le lien entre la configuration de l'exécutant et le dépôt** : la v2 ne vérifie pas que la
  source et la `Kustomization` configurées pour une application sont celles que déclare le dépôt.
- **La vérification de signature de l'artefact OCI** par Flux (`spec.verify`, cosign ou notation) :
  la seconde porte d'ADR-029, absente du terrain de Kongruenz.
- **Les places réservées d'ADR-034, point 8**, hors manifestes Flux : `.sops.yaml`, playbooks
  Ansible, CloudNativePG. La v2 ne les juge pas.
- **Ce qui n'est prouvé qu'en grappe** (story L.5) : la forme des révisions rapportées par Flux pour
  un `OCIRepository`, l'effet de `spec.ref.digest`, le délai.
