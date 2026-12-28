# ADR-056 : Un niveau pour chaque recette, du minimum RGPD à CyFun Essential

- **Statut** : Proposé le 2026-12-27, **contresigné le 2026-12-28** par le superviseur.
- **Demande du superviseur du 2026-12-27** : modéliser dans les recettes un « minimum RGPD » et des
  niveaux « aligné CyFun » Basic, Important et Essential.
- **S'articule avec** ADR-054 (saveurs), ADR-055 (durées), `foyer/skills/conformite.md` §2bis à §2quater.
- **Irréversible** : non.

## Décision

1. **Deux axes.** La **saveur** dit où l'application tourne. Le **niveau** dit ce qui est exigé et prouvé.
   Toutes les combinaisons ne se valent pas : l'outil dit ce qui manque à chacune.
2. **Quatre niveaux visés.**

| Niveau | Quand | Règle |
|---|---|---|
| Minimum RGPD | dès la première donnée personnelle | **s'ajoute** à n'importe quel niveau ; ce n'est pas un échelon de CyFun |
| CyFun Basic | toute mise en ligne, démonstration comprise | plancher |
| CyFun Important | un client, ou une donnée dont la perte gêne quelqu'un | Basic compris |
| CyFun Essential | **défaut d'un produit qui garde les données de ses utilisateurs** (Foyer, §2bis) | Basic et Important compris |

3. **Une recette, une preuve.** `infrastructure/sluis/recettes/recettes.toml` porte pour chaque recette :
   niveau, RGPD ou non, couche qui la tient, saveurs, exigences CyFun, état et preuve. L'état
   « prouvée » demande une preuve jouée ; « écrite » ne compte pas comme tenue.
4. **L'outil ne décerne rien.** `recettes.py niveau <niveau> <saveur> [--rgpd]` rend 1 tant qu'une
   recette n'est pas prouvée.
5. **Les mots.** « Visé » : le niveau est choisi. « Aligné » : l'autoévaluation officielle est remplie,
   avec une preuve par réponse, et ses seuils sont atteints. « Conforme » : un organisme accrédité l'a
   dit. Sluis n'écrit jamais « aligné » sur la seule foi de ce catalogue.
6. **Les identifiants CyFun viennent de `conformite.md`**, sans le texte du CCB. Une exigence non encore
   rattachée reste sans identifiant : c'est un travail à faire, pas une case à remplir de mémoire.
7. **L'état par application reste privé.** Le catalogue public dit ce que Sluis sait faire ; ce qui
   manque à une application en ligne est une carte de ses faiblesses.

## Conséquences

- Trois couches sur trois sont nécessaires : la plateforme ne donne ni le registre des traitements, ni
  le contrat avec l'hébergeur, ni les droits des personnes.
- Le niveau visé s'inscrit au registre du projet Foyer et devient un gate de mise en ligne, une fois les
  recettes de la plateforme prouvées.

## Points ouverts

- Classement niveau par niveau à relire contre les livrets CyFun 2025 : le catalogue compte 24
  recettes, le modèle Essential environ 230 exigences.
- Relecture du minimum RGPD par un juriste.
