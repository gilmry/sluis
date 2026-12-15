# Attente de la story L.4b : contrat du dépôt cible v2 et épinglage OCI (ADR-048)

Ce registre est tenu par le fabricant de la story L.4b, au format de `attente-l4.md`. Chaque entrée
donne le contexte, deux options et l'option appliquée. Aucun agent ne tranche ici : le PO décide,
puis l'entrée passe en « décidé », avec sa date. L'option appliquée est la plus proche d'ADR-034,
d'ADR-047, d'ADR-048 (proposé) et d'ADR-014 de Kongruenz ; elle est réversible tant qu'ADR-048 n'est
pas signé et qu'aucun dépôt n'a été généré selon la v2.

**Décision d'origine** (PO, 2026-12-14) : une version 2 du contrat du dépôt cible par un ADR qui
amende ADR-034 ; garder l'`OCIRepository` du terrain de Kongruenz, l'exécutant épinglant l'artefact
du commit autorisé, la publication restant au harnais de Kongruenz.

**Périmètre de L.4b** : ADR-048 (proposé) ; le domaine `contrat_depot_v2` (discriminant, juge v2,
schéma publié), `manifestes` (lecteur YAML des cellules), `source_flux` (genre de source, empreinte,
révisions lues chez Flux) ; l'adaptateur `arbre_depot` ; l'aiguillage de `verification_depot` ; le
genre `oci` du réconciliateur ; la clé `genre_source` de `[executant.applications.<nom>]` ;
`contrat/depot-cible.v2.json` ; la cible `make depot-kongruenz`. **Aucune dépendance nouvelle.**
**Kongruenz n'est pas modifié. La v1 est inchangée** (`contrat/depot-cible.v1.json` octet pour
octet ; le verdict d'un dépôt sans `deploiement/` est celui d'avant).

**Verdict sur Kongruenz réel** (`main`, `7574192`, copie de travail) : **conforme v2**, 0 écart,
2 remarques (`./secrets/dev/zone-1` et `zone-2`, ajoutés à l'artefact par le harnais, absents de
Git). Test `tests/depot_kongruenz.rs`, `make depot-kongruenz SLUIS_DEPOT_KONGRUENZ=<kongruenz>`.

## L4b-1 — Comment le juge choisit la version d'un dépôt · [à confirmer]

**Contexte.** ADR-034 laisse ouverte la règle de version. Kongruenz n'a aucun fichier qui déclare
une version, et ne doit pas être modifié.

- **Option 1 (appliquée)** : la structure. Workflow de Tier 1 présent (même en lien cassé) sans
  `deploiement/` : v1. Ni l'un ni l'autre : v1, verdict inchangé. `deploiement/` sans workflow : v2.
  **Les deux : refusé**, écart `version`. Raison du refus : jugé v1, le `deploiement/` que
  l'exécutant fait réconcilier par Flux ne serait lu par personne. **Seule exception à « la v1
  inchangée »** : un dépôt v1 conforme qui porterait aussi un `deploiement/` passe de conforme à
  refusé. Aucun n'est connu ; c'est un choix à valider.
- **Option 2** : un fichier de déclaration à la racine (`sluis.contrat: 2`). Plus explicite, mais
  Kongruenz devrait l'ajouter : arrêt et décision. Possible dans une v3.

## L4b-2 — Un `spec.path` absent de l'arbre · [à confirmer]

**Contexte.** Le harnais de Kongruenz ajoute à l'artefact OCI des dossiers absents de Git
(`secrets/dev/zone-*`, secrets chiffrés au moment de la poussée ; `image.yaml` et `os-pg.yaml` sont
eux réécrits dans des dossiers existants).

- **Option 1 (appliquée)** : `spec.path` doit être relatif et descendant (sinon écart `chemins`) ;
  son absence de l'arbre est une **remarque** qui nomme le chemin.
- **Option 2** : exiger l'existence, avec une liste de chemins « complétés à la publication »
  déclarée dans le dépôt. Plus strict, mais Kongruenz devrait la déclarer.

## L4b-3 — Ce que peut contenir le fichier de cellule · [à confirmer]

- **Option 1 (appliquée)** : seulement `apiVersion`, `kind` et `resources`, chaque ressource un
  fichier de la cellule (ni URL, ni chemin absolu, ni `..`, ni `?`). Un `patches`, un générateur,
  un `components` ou `images` changerait ce que Flux applique sans que le juge le voie.
- **Option 2** : admettre les correctifs et composants et les rendre comme `kustomize build`. Il
  faudrait embarquer Kustomize ou le lancer (allowlist des moteurs) : hors de proportion ici.

## L4b-4 — Les genres admis · [à confirmer]

- **Option 1 (appliquée)** : liste fermée, API `v1` seulement : `GitRepository`, `OCIRepository`,
  `HelmRepository` (déclarable, jamais source d'une `Kustomization`), `Kustomization` Flux. Tout
  autre document (`HelmRelease`, `ConfigMap`, versions bêta) est un écart `manifestes` ; un objet
  `image.toolkit.fluxcd.io` est un écart `approbation`. Chaque objet nomme son espace de noms ; une
  `Kustomization` ne lit qu'une source de sa cellule, de son espace.
- **Option 2** : admettre tout genre hors des cellules et ne juger que les objets Flux. Plus
  souple, mais l'amorce pourrait porter des objets que personne ne relit.

## L4b-5 — Épingler l'`OCIRepository` par l'empreinte, pas par l'étiquette · [à confirmer]

**Contexte.** `OCIRepository.spec.ref` n'a que `tag`, `semver`, `semverFilter` et `digest` (CRD de
Flux v2.10.2, `flux install --export`, lu sans grappe) ; pas de `commit`. Le harnais de Kongruenz
pousse toujours `kongruenz/applications:dev` (`harness/livrer-applications.sh`) et
`kongruenz/deploiement:dev` (`harness/terrain-lever.sh`) ; le commit n'est que dans
`--revision "<branche>@sha1:<commit>"`. `livrer-applications.sh` le suffixe de `-modifie` quand
`deploiement/` n'est pas propre ; `terrain-lever.sh` ne le fait pas, et réécrit des fichiers de
l'artefact avant de pousser. `flux push artifact --help` dit seulement « the source revision in the
format '<branch|tag>@sha1:<commit-sha>' » ; que cette révision soit l'annotation
`org.opencontainers.image.revision` est **déduit** du CRD de la `Kustomization`
(`lastAppliedOriginRevision` : « for OCI it's the value associated with the key
org.opencontainers.image.revision ») : à confirmer en grappe.

- **Option 1 (appliquée)** : lever l'empreinte précédente (`{"spec":{"ref":{"digest":null}}}`),
  demander la réconciliation, attendre que la source l'ait traitée, n'épingler
  `spec.ref.digest` que si l'origine de l'artefact est **exactement** le commit autorisé
  (`-modifie` refusé), puis constater `lastAppliedRevision` (même empreinte) et
  `lastAppliedOriginRevision` (même commit). Aucun changement de Kongruenz.
- **Option 2** : épingler `spec.ref.tag: <commit>`. Le plus simple, sans lever d'empreinte, mais le
  harnais devrait pousser aussi une étiquette par commit : **modification de Kongruenz, arrêt et
  décision du PO**.
- **Option 3, notée** : lire le manifeste de l'artefact dans le registre (empreinte, annotation)
  avant tout geste sur la grappe. Un client du registre et sa configuration en plus.

**Écart à ADR-047 § 4, à trancher** (« la révision nommée, et rien d'autre ») : le premier geste de
l'option 1 lève l'empreinte **avant** de vérifier l'origine. Flux peut alors appliquer, sur toutes
les `Kustomization` de la source, ce que `dev` porte à ce moment ; si ce n'est pas le commit
autorisé, l'exécutant rend `revision_introuvable` et la source reste sur `dev`. Les options 2 et 3
ferment cet écart.

**Limites de l'option 1**, écrites dans ADR-048 :
- tant que la source suit `dev`, Flux applique ce que le harnais y pousse, sans consentement ;
- le déploiement suivant lève l'empreinte : la fenêtre se rouvre jusqu'au nouvel épinglage, ou
  durablement si `dev` ne porte pas le commit autorisé ;
- l'annotation de révision est déclarée par celui qui pousse, pas prouvée (pas de `spec.verify`) ;
- si le même commit est repoussé sous `dev` avec un autre contenu (secrets régénérés), c'est
  l'artefact courant de l'étiquette qui est épinglé.

**Tranché le 2026-12-15 par le PO : option 2** (étiquette par commit, story L.4c). Le harnais de
Kongruenz pousse l'étiquette du commit, et l'exécutant la vise en levant l'empreinte dans le même
correctif : l'écart à ADR-047 § 4 est fermé (ADR-048, précision du 2026-12-15).

## L4b-6 — Lire la source seulement après la demande traitée · [à confirmer]

- **Option 1 (appliquée)** : la source est lue d'un seul tenant
  (`{.status.lastHandledReconcileAt}|{.status.artifact.revision}|{…revision}`), et seulement
  retenue quand `lastHandledReconcileAt` vaut la demande posée (`<instant>-<commit>`) : un artefact
  d'avant la levée de l'empreinte n'est jamais épinglé.
- **Option 2** : lire l'artefact sans attendre la demande traitée, comme le genre `git` de L.4.
  Plus court, mais pourrait épingler l'empreinte d'avant.

Le genre `git` de L.4 n'a pas été changé : il ne lit pas `lastHandledReconcileAt`.

## L4b-7 — Un seul délai pour les deux attentes · [à confirmer]

- **Option 1 (appliquée)** : `delai_reconciliation_secondes` borne l'ensemble ; les lectures de la
  source et de la `Kustomization` se partagent le même nombre (une toutes les 5 s), la
  `Kustomization` en a au moins une. Source jamais au commit : `revision_introuvable` ; empreinte
  hors forme ou `Kustomization` qui n'applique pas : `reconciliation_echouee`.
- **Option 2** : un délai par attente. Plus de marge, mais le délai configuré ne borne plus la
  commande.

Attention en L.5 : `application-taginy` et `application-carnet` déclarent `timeout: 15m` chez
Kongruenz, contre 300 s de délai par défaut ici. Un délai trop court rend un faux
`reconciliation_echouee` : régler `delai_reconciliation_secondes` au moins au `timeout` de la
`Kustomization`.

## L4b-7b — Le constat d'une `Kustomization` servie par une source OCI · [à confirmer]

**Contexte (trouvaille de relecture).** La source suit `dev` à une minute : l'artefact est souvent
appliqué **avant** le consentement. Lire `lastAppliedRevision` seul constaterait un état antérieur à
la demande de l'exécutant, même `Kustomization` suspendue ou en échec depuis.

- **Option 1 (appliquée)** : lire d'un seul tenant `lastHandledReconcileAt`, la condition `Ready`,
  `lastAppliedRevision` et `lastAppliedOriginRevision` ; n'admettre le constat que si la demande
  traitée est celle de l'exécutant, `Ready` vaut `True`, l'empreinte et l'origine sont les bonnes.
- **Option 2** : ne lire que la révision appliquée, comme le genre `git` de L.4. Plus simple, mais
  L.5 ne prouverait pas que l'application suit le consentement.

À confirmer en grappe : que `lastHandledReconcileAt` soit écrit à la fin de la réconciliation, avec
la condition `Ready` de cette réconciliation, et la forme du filtre jsonpath
`{.status.conditions[?(@.type=="Ready")].status}` chez `kubectl`.

## L4b-8 — `genre_source` requis, sans défaut · [à confirmer]

- **Option 1 (appliquée)** : `genre_source = "git"` ou `"oci"` est requis dans chaque
  `[executant.applications.<nom>]` ; absent, la configuration ne se lit pas ; toute autre valeur,
  casse comprise, est refusée. Les configurations de L.4 doivent l'ajouter.
- **Option 2** : `git` par défaut, pour ne pas toucher aux configurations de L.4. Mais un genre par
  défaut est un genre deviné.

## L4b-9 — L4-9 en OCI : la source reste épinglée après un échec · [à confirmer]

**Comportement de L.4 gardé.** Après `reconciliation_echouee`, l'`OCIRepository` reste épinglé sur
l'empreinte : Flux continue d'essayer, l'état de la grappe peut diverger de l'audit. Après
`revision_introuvable`, l'empreinte précédente a été levée : la source suit l'étiquette du dépôt
(`dev`), donc ce que le harnais y pousse. L'option 2 de L4-9 (rétablir l'état d'avant) reste
ouverte. À prouver en L.5.

## L4b-10 — Une source sert plusieurs applications · [à confirmer]

**Constat, sans arrêt.** Chez Kongruenz, `applications` sert `application-taginy` et
`application-carnet` ; `deploiement` sert les neuf `Kustomization` des zones et de l'OS. Épingler
pour une application déplace les autres.

- **Option 1 (appliquée)** : épingler la source configurée, et le dire (ADR-048, conséquences).
- **Option 2** : une source par application dans le dépôt cible. Modification de Kongruenz : arrêt
  et décision.

## L4b-11 — La preuve sur le dépôt voisin · [à confirmer]

- **Option 1 (appliquée)** : `tests/depot_kongruenz.rs` lit la racine du dépôt Kongruenz au chemin
  de `SLUIS_DEPOT_KONGRUENZ`, par `sluis_verifier_depot`. Sans la variable : « NON JOUÉ » sur la
  sortie d'erreur, et `make ci` ne le joue pas ; `make depot-kongruenz` l'exige. Le commit lu est
  écrit à la sortie. Il juge la **copie de travail** (le dossier `deploiement/poste-k3d/local/`,
  ignoré par Git, n'est pas une cellule).
- **Option 2** : dériver le chemin de `SLUIS_CONTRAT_KONGRUENZ` (`../..`). Une variable de moins,
  mais un couplage implicite entre deux preuves distinctes.

Même question qu'en L4-2 : la CI de Sluis doit-elle cloner Kongruenz ?

## L4b-12 — Ce que la v2 ne vérifie pas

**Constat, sans arrêt.**
- Le lien entre `[executant.applications.<nom>]` (source, `Kustomization`, genre) et ce que déclare
  le dépôt : un exécutant mal configuré peut épingler une source que le dépôt ne décrit pas.
- `.sops.yaml`, playbooks Ansible, CloudNativePG (places réservées d'ADR-034, point 8).
- Le contenu de `versions.env` au-delà de sa forme (ADR-046 § 6 : un écart de version est un écart
  écrit au registre, pas un refus).

## L4b-13 — Ce que L.4b ne prouve pas (L.5)

- **Aucune grappe** : ni k3d, ni `kubectl`, ni `flux` réels. `flux install --export` et
  `flux push artifact --help` (CLI v2.10.2, contrôleurs source et kustomize v1.10.3) ont été lus
  sans contacter de grappe.
- **À confirmer en grappe** : la forme de `status.artifact.revision` d'un `OCIRepository`
  (`<étiquette>@sha256:<empreinte>`, ou `sha256:<empreinte>` une fois épinglé par empreinte) ; que
  `spec.ref.digest` accepte cette empreinte ; la présence de l'annotation dans
  `status.artifact.metadata` ; l'échappement `org\.opencontainers\.image\.revision` dans le jsonpath
  de `kubectl` ; `lastHandledReconcileAt` rendu tel quel ; `lastAppliedOriginRevision` renseigné
  pour une source OCI ; qu'une levée `digest: null` par correctif de fusion revient bien à
  l'étiquette.
- **Mutants** : toujours pas de catalogue dans Sluis. Aucun mutant déclaré par cette story. Quatre
  mutations jouées à la main, non commitées : la demande traitée non vérifiée
  (`traitee != demande` retiré, 1 test rouge), le cas ambigu jugé v1 (2 tests rouges), `..` admis
  dans un chemin (1 test rouge), un élément-correspondance rangé comme scalaire (survivant d'abord,
  tué par un test unitaire de `manifestes` ajouté au bleu) ; puis, après L4b-7b, la demande
  traitée par la `Kustomization` non vérifiée (1 test rouge) et `Ready` non vérifié (1 test
  rouge). À déclarer quand Sluis aura un catalogue.
