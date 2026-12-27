# ADR-052 : Sluis Archipel, une petite machine par application et une supervision à part

- **Statut** : Proposé le 2026-12-27, **contresigné le 2026-12-27** par le superviseur : « je valide
  pour les ADR ».
- **Décisions du superviseur du 2026-12-27**, à l'origine de cet ADR :
  - une flotte de petites machines d2 d'OVHcloud plutôt qu'un cluster managé pour ses applications :
    une machine centrale de supervision, une pour un agent de développement, une par application en
    production, « tous déployables par opentofu/ansible et docker ou k3d pour pivot plus tard » ;
  - l'agent propose, le superviseur approuve depuis son mobile, la machine va chercher la version
    approuvée ;
  - l'agent crée les machines après avoir montré le plan et le prix, et reçu l'accord ;
  - disque chiffré, déverrouillé par le superviseur à chaque redémarrage ;
  - reprise de CrowdSec et de la validation des requêtes par le contrat OpenAPI de chaque projet ;
  - le nom : Sluis Archipel.
- **Amende** : ADR-037, point 5, invariant 1, **pour l'Archipel seulement** (point 4
  ci-dessous). L'invariant 2 ne change pas : un agent IA ne voit jamais un secret d'amorce.
- **Ne change pas** : ADR-044, ADR-047, ADR-049 et ADR-051 (correctif de sécurité automatique). L'Archipel est une forme de plus, pas un palier.
- **Irréversible** : non. Chaque machine se reconstruit ; les données se restaurent.

## Contexte

| Configuration | Forme | Pour |
|---|---|---|
| Sluis Lite (ADR-047) | un circuit : l'agent demande, une personne consent, un exécutant applique | mettre en ligne |
| **Sluis Archipel** | des machines séparées, une par application, et une supervision commune | plusieurs petites applications, un superviseur seul |
| Sluis complet | un cluster, des zones | plusieurs clients, exigences d'isolement |

Une machine commune mêle aujourd'hui supervision, sites, agents et leurs tests : un test trop lourd
rend la supervision aveugle.

## Décision

1. **Les îles.** Supervision ; agent ; une par application. Aucune île n'a de clé d'une autre.
2. **Reprise de l'existant.** `infrastructure/sluis` fournit la location (OpenTofu) et les rôles socle,
   chiffrement, Docker, K3s, Traefik, supervision et sauvegarde. L'Archipel les paramètre par une liste
   de machines ; il ne les recopie pas.
3. **Docker d'abord, K3s ensuite.** k3d reste l'outil de répétition (ADR-046). Une île passe à K3s
   quand son application a un paquet Helm qui converge sur k3d.
4. **Qui lance.** L'agent lance OpenTofu et Ansible depuis le poste, sur un plan dont le superviseur a
   approuvé l'empreinte et le prix. Le script lit les jetons, il ne les affiche jamais. La phrase du
   disque et le secret TOTP sont tapés par le superviseur, dans son terminal, hors de toute session
   d'agent. L'île de l'agent, elle, n'a ni jeton OVHcloud ni accès aux autres îles.
5. **Approbation.** L'agent ouvre une demande de fusion sous une identité distincte, sans droit de
   fusion. Le superviseur fusionne. L'île ne prend que l'empreinte d'image inscrite sur la branche
   protégée. Une migration de schéma reste un arrêt. **Exception, ADR-051** : un correctif de sécurité
   critique ou haut qui passe ses garde-fous part sans réponse au terme du délai de veto ; c'est alors
   la chaîne de livraison qui le fait partir, jamais l'agent.
6. **Entrée des îles.** Un CrowdSec central sur l'île de supervision, un agent sur chaque île : une
   adresse bannie sur l'une l'est sur toutes. AppSec valide les requêtes contre le contrat OpenAPI de
   la version déployée, une source par application, sans alerte ni bannissement. Observation d'abord ;
   le blocage est une décision par application. Une île continue de servir si le centre est injoignable.
7. **Données.** Sauvegardes chiffrées par age hors de la région, restauration prouvée avant toute
   bascule.
8. **Public et privé.** Ce dépôt est public : il porte les recettes génériques. Adresses, noms de
   machines, exclusions, seuils et état des défenses restent dans un dépôt privé.
   Trois places, sans copie de l'une à l'autre : les **recettes expliquées**, utiles sans Sluis, vont dans
   `gilmry/securiser-un-vps-libre` (public) ; l'**automatisation** (OpenTofu, Ansible) vit ici ; les
   **valeurs réelles** restent dans le dépôt privé.

## Conséquences

- Un redémarrage coupe l'application de l'île jusqu'au geste du superviseur. Les mises à jour qui
  redémarrent se planifient ; l'alerte « île verrouillée » doit partir du centre, et celle du centre
  d'un témoin extérieur.
- Le durcissement des machines revient au superviseur ; il est identique partout, par Ansible.
- Pas de haute disponibilité : une île perdue se reconstruit.

## Ordre

1. Une machine jetable, pour répéter le socle et le déverrouillage.
2. L'île de supervision, en parallèle de l'existant.
3. L'île de l'agent.
4. Une application en démonstration.
5. Les applications avec de vrais utilisateurs, après une restauration réussie.

Chaque bascule de nom de domaine est faite par le superviseur.

## Points ouverts

- Registre d'images et droits de l'agent : un jeton d'écriture vaudrait une clé de production.
- Gabarits, à mesurer sur la machine jetable.
- AppSec : corriger le cas où une validation de clé refusée par le centre bloque un visiteur, et
  parcourir les opérations avec session, avant tout blocage.
