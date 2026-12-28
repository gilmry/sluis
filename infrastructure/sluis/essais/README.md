# Registre public des essais

Sluis s'essaie d'abord sur lui-même (dogfooding). Ce dossier fait sortir du poste, et de la conversation avec un agent, ce
qui sert à tous : essais joués, rouges compris, coût des machines et leçons. Résultat : [docs/essais](../../../docs/essais/README.md).

```bash
python3 -I essais.py jouer "coupure nette de la machine fondatrice" k3s --machines 3xd2-8 -- ./exercices/noeud-perdu.sh …
python3 -I essais.py depenses <journal des locations>   # sans nom ni adresse ; les locations en cours attendent leur fin
python3 -I essais.py publier                            # la page se génère, elle ne s'édite pas
```

- **Champs fermés.** Une ligne n'a que des champs connus. Adresse, domaine, nom de machine et suite qui ressemble à un secret
  sont refusés, à l'écriture comme à la lecture. La sortie d'une commande n'entre jamais ici : elle reste dans les preuves privées.
- **L'exercice cité en exemple** et les scripts qu'il appelle sont encore en branche.
- **Rien ne part seul.** L'outil écrit dans le dépôt local ; une personne relit et pousse.
- **Une faille ouverte ne s'écrit pas ici** avant d'être corrigée. L'outil ne sait pas la reconnaître : c'est à la relecture.
- **Limite.** Les essais des 27 et 28 décembre 2026 ont été consignés après coup, à partir des preuves gardées. Une durée non
  relevée est dite comme telle, et une taille de machine non vérifiée est laissée vide.
