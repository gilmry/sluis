# Essais joués, dépenses et leçons

<!-- Page générée par infrastructure/sluis/essais/essais.py publier. Ne pas l'éditer. -->

Sluis s'essaie d'abord sur lui-même. Cette page dit ce qui a été joué, les rouges compris, ce que cela a coûté,
et ce que cela a appris, pour éviter à d'autres de le repayer. Données fictives partout.

**35 essais consignés : 24 verts, 11 rouges.** **15 machines louées puis rendues, 35,0 heures, environ 0,91 € HT.**

Le coût est une estimation : durée de location multipliée par le tarif horaire public, sans les copies S3.
Un essai vert ne vaut ni certification, ni conformité.

## Essais

| Jour | Essai | Saveur | Machines | Verdict | Durée | Leçon |
|---|---|---|---|---|---|---|
| 2026-12-28 | application perdue puis reprise des seuls objets sauvegardés | docker |  | 🟢 vert | 9 min 16 s | L'adresse de l'image en service se sauvegarde avec les données, sinon la reprise ne sait pas quoi démarrer. |
| 2026-12-28 | application reprise depuis un vrai s3 | docker |  | 🟢 vert | 9 min 45 s | Un droit non accordé n'est pas un droit refusé : écrire des refus explicites et jouer l'attaque. |
| 2026-12-28 | relève sur une autre machine louée | docker |  | 🔴 rouge | non relevée | Rien de neuf à reprendre : attendre le journal que l'on vient de fermer avant de couper. |
| 2026-12-28 | relève sur une autre machine louée | docker |  | 🔴 rouge | non relevée | Changer d'espace ou de clé envoyait des suites sans dépôt complet, donc irrécupérables, sans alerte. |
| 2026-12-28 | relève sur une autre machine louée | docker |  | 🔴 rouge | non relevée |  |
| 2026-12-28 | relève sur une autre machine louée | docker |  | 🟢 vert | 6 min 36 s | Une restauration fait revenir les personnes effacées : tenir un journal des effacements et le rejouer. |
| 2026-12-28 | relève avec export et correction des données | docker |  | 🟢 vert | 7 min 05 s | Les effacements sont rejoués, pas les corrections faites après l'instant de reprise. |
| 2026-12-28 | détection et arrêt au noyau | docker |  | 🟢 vert | 2 min 32 s | Montrer d'abord que l'attaque réussit sans la défense : sans ce témoin, un vert ne prouve rien. |
| 2026-12-28 | isolement après intrusion et preuves gardées | docker |  | 🟢 vert | 2 min 17 s | Une application isolée ne se rouvre jamais seule, pas même pour un correctif de sécurité. |
| 2026-12-28 | entrée filtrée vue du dehors | docker |  | 🔴 rouge | non relevée |  |
| 2026-12-28 | entrée filtrée vue du dehors | docker |  | 🟢 vert | 2 min 34 s | Ne journaliser que le nom du champ refusé : le message complet du filtre recopie la valeur saisie. |
| 2026-12-28 | entrée et détection posées par ansible | docker |  | 🔴 rouge | non relevée | Le filtre était en service sans charger le contrat : seule une requête interdite l'a montré. |
| 2026-12-28 | entrée et détection posées par ansible | docker |  | 🟢 vert | 29 min 05 s |  |
| 2026-12-28 | carte des flux comparée à ce qui tourne | docker |  | 🟢 vert | 2 min 55 s |  |
| 2026-12-28 | correctif préparé puis mis en service sans geste | docker |  | 🟢 vert | 75 s |  |
| 2026-12-28 | alerte avec un chemin en panne | docker |  | 🟢 vert | 34 min 35 s | Un gestionnaire d'alertes redémarré oublie ses envois et peut taire la panne suivante : la lui faire redire. |
| 2026-12-28 | supervision perdue puis refaite | docker |  | 🟢 vert | 13 min 27 s | L'historique des mesures est perdu : une alerte sur machine attendue absente n'a pas besoin du passé. |
| 2026-12-28 | journaux relus après la perte de leur machine | docker |  | 🟢 vert | 4 min 44 s | Un dépôt toutes les cinq minutes borne la perte ; ici, 99 secondes. |
| 2026-12-28 | trois zones mises en service | docker |  | 🟢 vert | 7 min 27 s |  |
| 2026-12-28 | trois zones refaites avec une seule clé | docker |  | 🟢 vert | 4 min 07 s | Une copie ne s'ouvre jamais avec une clé ajoutée après elle : prévoir toutes les clés dès le premier jour. |
| 2026-12-28 | coupure nette de la machine fondatrice | k3s | 3xd2-8 | 🔴 rouge | non relevée | Un cluster met environ 50 secondes à déclarer une machine absente : attendre l'état, jamais une durée fixe. |
| 2026-12-28 | coupure nette de la machine fondatrice | k3s | 3xd2-8 | 🟢 vert | 2 min 08 s | Trois machines en supportent une de perdue, pas deux ; une machine redémarrée mais verrouillée compte comme perdue. |
| 2026-12-28 | coupure nette avec un cluster sur deux pays | k3s | 1xd2-8,2xd2-4 | 🟢 vert | 2 min 06 s | 6,7 secondes sans écriture, aucune écriture confirmée perdue. |
| 2026-12-28 | tunnel entre deux clusters | k3s | 2xd2-8 | 🟢 vert | 2 min 14 s | Depuis le poste, un port fermé semblait ouvert : sonder depuis une autre machine, avec un témoin ouvert et un fermé. |
| 2026-12-28 | contrôle complet du kit sur un cluster | k3s | 1xd2-8 | 🔴 rouge | non relevée |  |
| 2026-12-28 | contrôle complet du kit sur un cluster | k3s | 1xd2-8 | 🟢 vert | non relevée | Du cluster vide à la relecture des données depuis le s3 : 290 secondes. |
| 2026-12-28 | contrôle complet du kit sur deux clusters | k3s | 2xd2-8 | 🔴 rouge | non relevée | L'épreuve elle-même contenait l'erreur : un rouge peut venir du test. |
| 2026-12-28 | pose du tunnel sur six machines | k3s | 4xd2-8,2xd2-4 | 🔴 rouge | non relevée | Deux connexions maîtres sur la même prise : l'ancienne, en expirant, coupe la nouvelle. N'en garder qu'une. |
| 2026-12-28 | contrôle complet du kit archipel | docker | 1xd2-8 | 🔴 rouge | non relevée | Un registre d'images peut refuser un hébergeur : garder chez soi une copie de ce dont dépend un correctif. |
| 2026-12-28 | location d'une machine refusée partout | docker |  | 🟢 vert | non relevée | Une création refusée laisse une machine en erreur et son pare-feu : le script les rend, l'inventaire les montre. |
| 2026-12-28 | tunnel entre deux clusters de trois machines posé deux fois | k3s | 4xd2-8,2xd2-4 | 🟢 vert | 18 min 47 s | Poser deux fois : la seconde pose ne change rien, c'est ce qui permet de rejouer sans crainte. |
| 2026-12-28 | contrôle complet de deux clusters second passage | k3s |  | 🔴 rouge | non relevée | Ne rien lancer à la main pendant un contrôle : une purge jouée à côté a faussé sa comparaison des bases. |
| 2026-12-28 | vrais jetons liés à une clé présentés au guichet | k3s |  | 🟢 vert | 78 s | Essayer chaque refus avec un vrai jeton : volé, rejoué, périmé, d'une autre audience, d'un autre fournisseur. |
| 2026-12-28 | contrôle complet du kit archipel rejoué | docker | 1xd2-8 | 🟢 vert | 17 min 01 s | Une image envoyée par sa seule empreinte arrive sans nom : l'envoyer avec son étiquette, puis vérifier l'empreinte. |
| 2026-12-27 | île entière copiée puis perdue machine neuve | docker | 1xposte | 🟢 vert | 7 min 15 s | Verrouillée après un redémarrage, la machine ne copie plus : sa mesure figée doit déclencher une alerte. |

## Dépenses

| Jour | Gabarit | Machines | Heures | € HT estimés |
|---|---|---|---|---|
| 2026-12-28 | d2-2 | 5 | 9,8 | 0,10 |
| 2026-12-28 | d2-4 | 6 | 7,6 | 0,16 |
| 2026-12-28 | d2-8 | 4 | 17,6 | 0,65 |
