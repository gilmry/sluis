# ADR-046 : Une seule pile, deux substrats, k3d sur le poste et K3s en production

- **Statut** : Proposée et acceptée par le superviseur le 2026-11-29.
- **Décision du superviseur du 2026-11-29**, à l'origine de cet ADR : l'alignement « k3d sur WSL, K3s chez OVHcloud », proposé dans Foyer, est validé ; Foyer le trace de son côté (`skills/ADR-alignement-k3d-k3s.md`).
- **Ne change pas** la cible : ADR-029 (K3s et Flux), ADR-026 (CloudNativePG), ADR-017 (OpenBao), ADR-041 et ADR-042 (Keycloak), ADR-043 (zones) restent la production. Cet ADR dit seulement comment on la **répète** sur le poste.
- **Irréversible** : non. Changer d'outil de poste ne touche ni aux manifestes ni à la production.
- **S'articule avec** : ADR-043 (éclatement des zones, qu'on répète ici d'abord), ADR-044 (paliers : le poste ne coûte rien et sert à tous), ADR-038 (images par empreinte, les mêmes des deux côtés).

## Contexte

La production est un K3s chez OVHcloud, réconcilié par Flux, découpé en zones (ADR-043). Le poste de travail est un WSL. Les kits Foyer montent déjà un cluster k3d jetable pour leur gate `k8s`, mais rien ne fixait que le poste fait tourner **la même distribution** que la production, ni que ce qui ne converge pas sur le poste ne part pas.

## Décision

1. **K3s par k3d sur le poste, à la version épinglée de la production.** Les versions de K3s et des briques (CloudNativePG, OpenBao, Keycloak, Flux) sont les mêmes des deux côtés, lues dans un seul fichier.
2. **Mêmes manifestes, mêmes Kustomizations par zone.** Un dépôt est réconcilié sur k3d avant de l'être en production ; ce qui ne converge pas sur le poste ne part pas.
3. **Vrais adaptateurs, secrets jetables.** Vrai OpenBao, vrai Keycloak, clés age et de déverrouillage temporaires. Jamais de clé de production ni de donnée réelle sur le poste.
4. **L'éclatement se répète d'abord sur le poste** : trois nœuds, sortie de la zone 2 vers un second cluster, restauration déchiffrée (ADR-035), sur plusieurs clusters k3d.
5. **Ce que le poste ne prouve pas** : durcissement de l'hôte, chiffrement du disque, déverrouillage par le KMS, archivage dans une autre région, latence, capacité. La capacité se mesure par le noyau (test de charge), jamais en extrapolant depuis le poste.
6. **Un écart de version entre poste et production est un écart**, écrit au registre du projet et visible avant la promotion.
7. **Sobriété** : le cluster k3d est créé pour répéter et détruit à la fin.

## Options écartées

- **kind ou minikube** : autres distributions que K3s (entrée, stockage local, réseau) ; ce qui y passe ne passe pas forcément sur K3s.
- **Un cluster de recette permanent chez l'hébergeur** : coûte en continu (ADR-044, principe n°4) et n'est jamais neuf.

## Conséquences

- Le gate `k8s` d'un SaaS est la répétition de son déploiement sur Sluis.
- Écart actuel, nommé : le gate `k8s` du kit Actix applique les zones par `kustomize` et `kubectl`, pas encore par Flux. Tant que ce n'est pas fait, la réconciliation par Flux sur le poste reste non prouvée.
