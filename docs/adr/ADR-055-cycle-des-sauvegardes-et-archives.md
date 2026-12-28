# ADR-055 : Cycle des sauvegardes et des archives, du stockage courant à l'archive froide

- **Statut** : Proposé le 2026-12-27, **contresigné le 2026-12-28** par le superviseur.
- **Demande du superviseur du 2026-12-27** : une stratégie d'archivage S3, accès rare, puis froid.
- **Complète** ADR-027, ADR-035 et ADR-045 (point 5) : lieu, chiffrement et verrou sont inchangés.
- **Irréversible** : oui pour ce qui expire. Une durée se raccourcit par une décision écrite.

## Contexte

`tofu/durable/stockage.tf` crée des compartiments versionnés et verrouillés, à Paris. Rien n'y expire :
une version remplacée reste pour toujours. C'est contraire à la limitation de conservation du RGPD
(article 5) dès la première donnée personnelle.

Prix public OVHcloud relevé le 2026-12-27, Paris (trois zones), hors taxes :

| Classe | 100 Go par mois | Relire 100 Go | Accès |
|---|---|---|---|
| Standard | 1,40 € | gratuit | immédiat |
| Accès rare (`STANDARD_IA`) | 0,95 € | 0,40 € | immédiat |
| Archive active (`GLACIER_IR`) | 0,45 € | 1,80 € | à vérifier |
| Archive froide (`DEEP_ARCHIVE`) | 0,17 € | 0,90 € | après restauration, en heures |

Pour 100 Go, passer du courant au froid économise 1,23 € par mois. **À cette échelle, la classe est un
détail ; la durée et la capacité de restaurer sont le sujet.** L'archive froide n'existe qu'à Paris.

## Décision

1. **Deux natures, jamais mêlées.** Une **sauvegarde** sert à repartir ; elle est courte et reste
   relisible tout de suite. Une **archive** sert à prouver ou à répondre à une obligation ; elle est
   longue, et seule elle va au froid.

| Nature | Contenu | Parcours | Fin |
|---|---|---|---|
| Sauvegarde quotidienne | bases, fichiers, WAL | Standard | 35 jours |
| Sauvegarde mensuelle | une par mois | Standard, accès rare à 30 jours | 12 mois au plus, `[à fixer par application]` |
| Archive légale | pièces à durée légale, journaux de preuve | Standard, froid à 90 jours | la durée légale de la pièce |

2. **Pas de donnée personnelle au froid sans motif écrit** : base légale, durée et date de fin dans le
   registre des traitements de l'application.
3. **Une clé age par application et par année d'archive.** Détruire la clé rend l'archive illisible même
   si un verrou empêche encore de l'effacer. La preuve de destruction suit le skill de fin de vie.
4. **Le verrou ne dépasse jamais la durée de conservation.** 30 jours pour les sauvegardes. Pour une
   archive légale, le mode qui interdit à tous de raccourcir est une décision par compartiment.
5. **Les versions remplacées expirent aussi**, à la fin du verrou, et les envois inachevés à 7 jours.
6. **La restauration est rejouée** : chaque mois pour une sauvegarde, chaque année pour une archive
   froide, avec le délai constaté. Une archive jamais relue n'est pas une archive.
7. **Le cycle se déclare en OpenTofu** (`ovh_cloud_project_storage_object_bucket_lifecycle_configuration`),
   jamais dans la console.

## Conséquences

- Après une demande d'effacement, la donnée peut survivre 35 jours dans les sauvegardes quotidiennes,
  et jusqu'à la fin des mensuelles. L'application rejoue les effacements après toute restauration.
- Un cluster ou une île perdus reviennent d'une copie en accès immédiat, jamais du froid.

## Points ouverts

- Durée minimale facturée de l'accès rare : la documentation OVHcloud donne 30 ou 90 jours selon la
  version de la page ; 180 jours pour le froid. À relever avant d'activer les transitions.
- Le fournisseur OpenTofu gère les compartiments par l'API v2 et le cycle par l'API v1 : à essayer sur
  un compartiment jetable.
- Durées légales par application : à fixer avec le superviseur, et un juriste pour les données sociales.
