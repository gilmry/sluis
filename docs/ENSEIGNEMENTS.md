# Ce que les essais nous ont appris

Point du 28 décembre 2026. Ces leçons viennent d'essais joués sur des machines louées puis rendues, avec des données
fictives. Chaque essai, son coût et son verdict sont dans le [registre des essais](essais/README.md), rouges compris.

Ce que cette page **ne dit pas** :

- aucun essai n'a tourné sous la charge de vrais utilisateurs, et les bases étaient petites ;
- aucun tiers n'a relu ni attaqué l'ensemble ;
- un essai vert ne vaut ni certification, ni conformité ;
- une partie du code éprouvé est encore en branche ; une leçon est écrite ici pour être utile sans lui.

La version pour un seul petit serveur, sans Sluis, est dans
[securiser-un-vps-libre](https://github.com/gilmry/securiser-un-vps-libre) (partage fixé par
l'[ADR-052](adr/ADR-052-sluis-archipel.md), point 8).

## Ce qui a été mesuré

| Ce qu'on a provoqué | Ce qui a tenu | Mesure |
|---|---|---|
| Deux machines détruites chez l'hébergeur | Tout refait d'un clone neuf, avec une clé sur quatre ; données identiques | 247 s |
| Cluster K3s vidé : bases, volumes, opérateurs | Deux bases reprises du S3 | 290 s |
| Machine fondatrice d'un cluster de trois coupée net | 75 écritures sur 75 confirmées | 1,5 s sans écriture |
| Même coupure, cluster réparti sur deux pays | 74 sur 75 confirmées, aucune écriture confirmée perdue | 6,7 s sans écriture |
| Intrus qui lance un programme interdit | Programme tué par le noyau, application isolée, preuves gardées | coupée en 4 s |
| Supervision détruite | Refaite du dépôt et de sa copie ; l'historique des mesures est perdu | 137 s |
| Machine effacée pendant l'écriture des journaux | 177 lignes relues sans trou jusqu'au dernier dépôt | 99 s perdues |
| Vrais jetons DPoP volés, rejoués, périmés ou étrangers | Tous refusés | 14 refus sur 14 |

Les coupures ont été jouées sur des clusters sans base répliquée. Le contrôle complet du format à deux clusters
n'est **pas encore vert** : seuls le tunnel et le refus des jetons sont acquis.

## Copier et restaurer

**Le verrou « governance » d'un S3 peut céder au simple droit d'effacer.** Constaté chez l'hébergeur testé.
Utiliser le mode strict (« compliance »), essayé un jour avant d'être posé pour trente : un verrou strict ne se
retire plus, même par son propriétaire. À rejouer chez votre fournisseur.

**Un droit non accordé n'est pas un droit refusé.** Le propriétaire de l'espace gardait des droits que la politique
ne mentionnait pas. Écrire des refus explicites, puis jouer l'attaque avec la clé du serveur : lire et effacer
sont refusés ; écraser est accepté, puisque c'est un dépôt, mais la première version doit rester lisible et identique.

**Changer d'espace ou de clé casse la suite des copies, sans alerte.** Les dépôts suivants partaient sans leur
dépôt complet, donc irrécupérables. Tout changement force désormais un dépôt complet.

**Une restauration ramène les personnes effacées.** Tenir hors de la base un journal des effacements et le rejouer
après chaque reprise. Limite connue : il rejoue les suppressions, pas les corrections faites après l'instant de reprise.

**Une copie ne s'ouvre pas avec une clé ajoutée après elle.** Chiffrer dès le premier jour vers toutes les clés, chez
des détenteurs distincts ; une seule suffit pour ouvrir.

**Les données ne suffisent pas à redémarrer.** Il manquait l'adresse de l'image en service et le contrat d'API.
Sauvegarder aussi ce qu'il faut pour relancer, et le prouver en repartant des seuls objets sauvegardés.

**Une copie arrêtée ne fait pas de bruit.** Une machine verrouillée après un redémarrage ne copie plus : alerter sur
l'âge du dernier dépôt, pas seulement sur son échec.

## Livrer, revenir, corriger

**Revenir à l'ancienne image ne suffit pas après une migration.** Rendre ensemble le schéma, les données et l'image.

**Une coupure pendant l'arrêt laissait l'application fermée, sans trace.** Écrire le témoin de livraison avant
d'arrêter ; la livraison suivante commence par lire ce témoin et remettre l'état d'avant.

**« Déjà en service » venait d'un fichier.** Interroger l'application qui tourne, pas ce que l'on a noté d'elle.

**Un correctif de sécurité défectueux ne doit pas ramener la version vulnérable.** L'application passe en maintenance,
données intactes, et une personne reprend.

**Une source unique de vulnérabilités peut arriver trop tard.** Lire aussi la gravité donnée par le mainteneur.

**Un volume oublié ne se découvre qu'à la reprise.** Un contrat par application déclare volumes, flux et sondes ; il
est vérifié avant de livrer.

**Une application propriétaire de sa base peut tout y casser.** Compte limité pour le service, compte séparé pour la
migration, TLS exigé avec vérification du certificat.

**Un registre d'images peut refuser votre hébergeur.** L'un d'eux répondait 403 depuis nos machines louées. Garder
chez soi une copie de ce dont dépend un correctif urgent. Une image envoyée par sa seule empreinte arrive sans nom :
l'envoyer avec son étiquette, puis vérifier l'empreinte.

## Tenir un cluster de trois machines

**Trois machines en supportent une de perdue, pas deux.** Redémarrer une machine à la fois.

**Une machine redémarrée mais verrouillée compte comme perdue.** Quand le disque est chiffré, la déverrouiller avant
de passer à la suivante.

**Le cluster met environ 50 secondes à déclarer une absence.** Un essai qui n'attendait que 50
secondes a échoué sans que rien soit en panne : attendre l'état, jamais une durée.

**Par défaut, le trafic entre les nœuds K3s circule en clair.** Le réseau de pods utilise VXLAN, sans chiffrement.
Poser WireGuard sous le cluster, ou choisir `--flannel-backend=wireguard-native`, puis le vérifier en capturant le trafic.

**La copie S3 intégrée à K3s relit et efface son espace.** Elle est donc incompatible avec une clé en écriture seule :
chiffrer et déposer depuis la machine.

**Trois répliques peuvent se retrouver sur deux machines.** L'opérateur avait placé deux Keycloak sur le même nœud.
Exiger la répartition, et la constater avant de couper quoi que ce soit.

**Sans registre privé, chaque nœud doit avoir l'image.** L'importer partout avant de livrer.

**Rejouer une pose ne doit rien changer.** Le tunnel entre six machines, posé une seconde fois : zéro changement. C'est
ce qui autorise à rejouer sans crainte.

## Louer des machines d'essai

**Une taille de machine peut manquer, région par région.** Prévoir plusieurs régions et une taille de repli. Distinguer
dans les messages le manque de place chez l'hébergeur et son propre quota : les remèdes diffèrent.

**Une création refusée laisse des restes.** Une machine en erreur et son pare-feu restaient au compte. Les rendre
automatiquement, et faire apparaître les pare-feu dans l'inventaire : ils sont gratuits, mais comptés dans un quota.

**Un inventaire copié se périme.** L'un d'eux donnait l'adresse d'une machine déjà rendue. Lire l'état de la location.

## Détecter, isoler, prévenir

**Une application isolée ne se rouvre jamais seule.** Même un correctif de sécurité doit être refusé tant qu'une
personne n'a pas levé l'isolement ; sinon l'automatisme rouvre la porte à l'intrus.

**Un filtre en service n'est pas un filtre qui filtre.** Il tournait sans avoir chargé le contrat d'API. Une requête
interdite, envoyée du dehors, fait maintenant partie de la pose. Il en faut aussi une permise : avec un contrat illisible,
CrowdSec 1.8.3 se disait en bonne santé et refusait tout.

**Une valeur refusée peut rester dans les journaux.** Le message du filtre, le journal d'accès du proxy et la base
d'alertes peuvent chacun la garder. Envoyer une valeur témoin et la chercher partout.

**Un gestionnaire d'alertes redémarré peut taire la panne suivante.** Il avait oublié ses envois. La panne est redite,
et l'essai le vérifie. Garder un second chemin d'alerte, indépendant du premier.

**Une supervision refaite n'a plus de passé.** L'alerte « machine attendue absente » doit partir d'une liste de
machines attendues, pas de l'historique.

## Des machines qui prouvent qui elles sont

**Un jeton au porteur volé sert au voleur.** DPoP (RFC 9449) lie le jeton à la clé de la machine qui le présente.

**Un service qui ne vérifie pas DPoP l'accepte comme un jeton ordinaire.** OpenBao et PostgreSQL ne le vérifient pas :
placer devant eux un composant qui contrôle la preuve.

**Une preuve copiée peut être renvoyée, y compris à une autre réplique.** La mémoire des preuves vues doit être commune
aux répliques. Épreuve : 60 preuves envoyées 20 fois chacune, une seule acceptée à chaque fois.

**Essayer chaque refus avec un vrai jeton.** Volé, rejoué, périmé, pour une autre adresse, une autre méthode, une autre
audience, ou venu d'un autre fournisseur d'identité.

**Un fournisseur d'identité muet bloque plus qu'un fournisseur mort.** Une connexion refusée échoue vite ; un silence
fait attendre. Fixer des délais courts et renouveler le jeton avant sa fin.

**Les dates d'un journal viennent du serveur,** jamais de celui qui appelle.

## Tester sans se tromper soi-même

La plupart de nos faux résultats venaient de l'épreuve, pas du système.

- **Sonder depuis une autre machine,** avec un port témoin ouvert et un fermé. Depuis le poste, un port fermé semblait ouvert.
- **Montrer d'abord que l'attaque réussit sans la défense.** Sans ce témoin, un vert ne prouve rien.
- **Vérifier que le défaut voulu a bien eu lieu.** Notre version « malade » ne démarrait même pas.
- **Se méfier de `commande | grep -q motif` sous `pipefail`.** `grep -q` s'arrête au premier résultat, la commande est
  coupée, et l'échec se lit à l'envers. Écrire la sortie dans un fichier, puis la lire avec `if grep …; then exit 1; fi` : sous `set -e`,
  une commande précédée de `!` n'arrête jamais le script.
- **Garder la sortie.** Un essai annoncé vert sans sortie conservée ne compte pas ; il se rejoue.
- **Ne rien lancer à la main pendant un contrôle.** Une purge jouée à côté a faussé la comparaison des bases.
- **N'ouvrir qu'une connexion SSH maîtresse par prise.** L'ancienne, en expirant, coupait la nouvelle. Notre première
  hypothèse, le pare-feu, était fausse : les journaux ont montré que le poste raccrochait lui-même.
- **Faire relire par quelqu'un qui n'a pas écrit le code.**

## Ce qui reste à prouver

- Le format complet à deux clusters, avec bases, coffre et identités à trois exemplaires, puis la perte d'une machine et de tout.
- L'expiration réelle des copies à la fin de leur verrou.
- La séparation des comptes : deux zones de copie vivent encore chez le même hébergeur.
- Le comportement sous une charge réelle, et le regard d'un tiers.
