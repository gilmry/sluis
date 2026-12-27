# ADR-051 : Correctif de sécurité obligatoire, départ automatique à défaut de validation humaine

- **Statut** : Accepté le 2026-12-17, contresigné par le superviseur (proposé le 2026-12-16).
- **Irréversible** : non. Le correctif part par le chemin de déploiement habituel ; ce qui change,
  c'est qui décide quand l'humain ne répond pas.
- **Décisions du superviseur du 2026-12-16**, à l'origine de cet ADR :
  - un correctif de sécurité obligatoire, à défaut de validation humaine, passe en production si la
    pyramide de tests et les mutants sont verts, **même s'il défigure le produit ou le fait passer
    en mode dégradé** : la sécurité passe avant l'expérience client et le business ;
  - départ automatique **après un délai de veto**, avec garde-fous (option A) ;
  - délai de veto de **5 h pour une faille critique**, ce qui couvre une demi-journée de travail
    salarié jusqu'à la pause ou la sortie, et de **18 h pour une faille haute** ;
  - **tous les projets opérés** sont concernés, y compris ceux qui traitent des données personnelles ;
  - si le produit est dégradé après le départ : **page de maintenance** avec un message explicite ;
  - un **budget API dédié**, séparé de tout abonnement, plafonné à **50 $ par mois**.
- **Amende** : ADR-000 (voir « Amendement d'ADR-000 » ci-dessous).
- **S'articule avec** : `foyer/skills/correctif-securite.md` (amendé en parallèle), `foyer/skills/ADR-mutants-declares.md`,
  ADR-050 (réponse à l'intrusion : l'une contient une attaque, l'autre ferme la faille avant elle).

## Contexte

Le skill `correctif-securite` de Foyer porte le tri, les délais du plan de vulnérabilités et deux
voies de livraison. Une version majeure y est un point d'arbitrage, et la séquence B du déployeur
revient automatiquement à la version précédente si le smoke public est rouge.

Deux trous en production :

1. **L'humain est salarié.** Une faille critique publiée le matin attend la pause de midi ou la
   sortie du travail ; publiée le soir, elle attend le lendemain. Pendant ce temps, le correctif est
   prêt et prouvé, et la faille reste ouverte.
2. **Le retour arrière automatique réinstalle la faille.** Pour un correctif de sécurité, revenir à
   la version d'avant parce que le smoke est rouge, c'est préférer un produit intact et vulnérable à
   un produit dégradé et fermé. C'est l'arbitrage inverse de celui du superviseur.

## Décision

### Périmètre

Un correctif **obligatoire** : faille **critique** ou **haute** après le tri du skill
`correctif-securite` (CVSS, EPSS, catalogue KEV, atteignabilité, grille de veto), avec une version
corrigée publiée. Les failles moyennes et basses gardent la voie humaine et les délais du plan.
Une faille sans correctif publié garde la voie « mitiger et tracer ».

### Délai de veto

Dès que le correctif est prêt et que ses gates sont verts, une notification part sur le canal
d'alerte : projet, gravité, délai, moyen de mettre son veto. Elle ne donne ni le paquet ni l'avis
(le canal peut être public, une faille non corrigée ne se publie pas).

| Gravité retenue | Délai de veto | Raison |
|---|---|---|
| Critique, ou exploitée activement (KEV) | **5 h** | couvre une demi-journée de travail salarié jusqu'à la pause ou la sortie |
| Haute | **18 h** | couvre une soirée et une nuit |

Sans veto au terme du délai, **le silence vaut accord** et le correctif part. Une validation
explicite avant le terme le fait partir aussitôt. Un veto l'arrête et rend la main à la voie humaine.

### Garde-fous : le correctif ne part seul que si tout est vert

1. **Pyramide verte** : unitaires, intégration, bout en bout et BDD du projet, le plancher des gates
   compris.
2. **Mutants verts sur le diff** : le score déclaré par le projet (`ADR-mutants-declares`) tient
   sur les fichiers touchés.
3. **Diff borné** : seules bougent les dépendances nommées par l'avis (GHSA, RUSTSEC) et leurs
   dépendances transitives, plus le code strictement nécessaire pour que la montée compile.
   Toute autre modification renvoie à la voie humaine.
4. **Âge minimal de la version corrigée** : 24 h après sa publication, pour laisser le temps de
   retirer une version piégée. Une faille exploitée activement (KEV) lève ce délai.
5. **Provenance vérifiée** : signature ou attestation de la version quand l'écosystème en offre une,
   empreinte du verrou de dépendances, image construite par la CI et épinglée à son empreinte.
6. **Aucune migration de schéma** : elle reste un arrêt, même en urgence (ADR-000, irréversible).

La régression visuelle et le passage exploratoire d'une montée majeure **s'exécutent mais ne
bloquent pas** : un produit défiguré est accepté, il est signalé dans la revue a posteriori.

### Après le départ : jamais de retour à la version vulnérable

Le smoke public tourne comme dans la séquence B. S'il est rouge, la séquence B ne revient **pas**
en arrière sur ce chemin. Le produit passe en **page de maintenance**, avec ce message :

> Une mise à jour de sécurité, rapportée par nos outils de sécurité, est en cours. Par mesure
> conservatoire, le service a été placé en mode maintenance.

Le message ne dit rien de plus : ni la faille, ni une promesse sur les données. La notification
d'une violation suit ADR-050 et reste humaine. La sortie de maintenance est une décision humaine.

### Revue a posteriori

Chaque départ automatique ouvre une issue de revue, au plus tard le jour ouvré suivant : preuves
des garde-fous, diff, effet sur le produit, régressions visuelles, état du smoke. La revue décide
de garder, corriger ou remplacer. Le départ, le délai écoulé et l'absence de veto sont tracés dans
le registre des changements d'urgence.

### Budget API dédié

L'adaptation du code quand une montée casse la compilation, le tri d'un avis ambigu et la revue
a posteriori peuvent faire appel à un modèle. Ces appels passent par une **clé API dédiée**, dans
un espace séparé de tout abonnement, pour qu'un plafond d'usage atteint ailleurs ne bloque pas un
correctif.

- **Plafond : 50 $ par mois**, alerte à 50 %.
- La chaîne tient son propre compteur depuis l'usage renvoyé par l'API, sans dépendre seulement
  du plafond du fournisseur, et l'expose à la supervision.
- **Budget épuisé : la chaîne continue sans modèle.** Une montée qui compile et passe ses gates
  part quand même ; seule l'adaptation retombe sur la voie humaine, avec une notification.
- La revue a posteriori passe par le traitement par lots, moitié prix, puisqu'elle n'est pas urgente.

Le code d'un projet est envoyé au fournisseur du modèle, jamais ses données. Pour un projet qui
traite des données personnelles, ce sous-traitant est déclaré dans l'annexe de sous-traitance du
contrat client.

## Amendement d'ADR-000

ADR-000 réserve à l'humain la validation de l'irréversible et automatise le reste. Un correctif de
sécurité n'est pas irréversible, mais sa mise en production attendait jusqu'ici une validation.
Cet ADR précise : **pour un correctif de sécurité obligatoire qui passe tous ses garde-fous, le
silence humain au-delà du délai de veto vaut accord.** L'humain garde le veto, la revue et la sortie
de maintenance. L'irréversible (migration de schéma, suppression de données) reste exclu.

## Alternatives écartées

- **Attendre l'humain** (statu quo) : aucun départ sans relecture, mais la faille reste ouverte une
  demi-journée ou une nuit pendant que le correctif attend.
- **Départ immédiat, sans délai de veto** : fermeture la plus rapide, mais aucune chance d'arrêter un
  correctif douteux que les tests ne voient pas. Le délai de veto est le compromis.
- **Retour arrière automatique si le smoke est rouge** : protège l'expérience client, réinstalle la
  faille. Contraire à la décision du superviseur.
- **Mode dégradé silencieux** : le produit reste ouvert mais cassé, sans explication ; la page de
  maintenance dit ce qui se passe et pourquoi.

## Conséquences

- Un client peut voir son produit défiguré ou en maintenance pour une faille qu'il ne connaît pas.
  Le message explicite et la revue a posteriori sont la contrepartie ; les contrats et niveaux de
  service le mentionnent.
- La qualité de la pyramide et des mutants devient la condition d'un départ autonome : un projet
  sans mutants déclarés reste sur la voie humaine.
- Le chemin de déploiement porte deux comportements après un smoke rouge : retour arrière pour un
  changement ordinaire, maintenance pour un correctif de sécurité.
- Un coût récurrent de modèle, plafonné, à mesurer dès le premier mois.

## Mesures CyFun 2025 couvertes

Correctifs installés selon le risque (**PR.PS-02**), plan de gestion des vulnérabilités et son
automatisation (**ID.RA-08**), confinement (**RS.MI**) quand la maintenance est prise. Les
identifiants exacts sont rattachés à la gate review qui ouvre le chemin.

## Points ouverts

- **Plafond par correctif** : 5 $ proposés, pour qu'une seule adaptation n'épuise pas le mois.
- **Modèle** par usage (tri, adaptation, revue) : à mesurer sur une dizaine d'avis réels avant de
  le fixer.
- **Délais du plan de vulnérabilités** (7 jours pour une critique) : à réaligner sur cet ADR dans le
  gabarit du plan.
