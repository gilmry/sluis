#!/usr/bin/env python3
"""Lectures de l'API OVHcloud pour archipel.sh : GET seulement, aucune écriture.

inventaire      ce que le projet contient de facturable, et ce que l'Archipel y a nommé
                (code 3 s'il reste quelque chose)
console <nom>   empreintes SSH écrites au premier démarrage, lues dans le journal de la machine par
                l'API (TLS, compte OVHcloud) et non par le réseau de la machine
prix <gabarit>  prix horaire public, hors taxes
Les identifiants viennent de l'environnement et ne sont jamais affichés.
"""
import hashlib
import json
import os
import re
import sys
import urllib.error
import urllib.request

BASE = "https://eu.api.ovh.com/1.0"
BASE_V2 = "https://eu.api.ovh.com/v2"


def ouvrir(chemin, entetes=None, base=BASE):
    try:
        with urllib.request.urlopen(urllib.request.Request(base + chemin, headers=entetes or {}), timeout=30) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        # Le chemin porte l'identifiant du projet : seule sa fin est dite.
        sys.exit(f"API OVH : refus {e.code} sur {'/'.join(chemin.split('/')[4:]) or 'le projet'}")
    except urllib.error.URLError as e:
        sys.exit(f"API OVH injoignable : {e.reason}")


def lire(chemin, base=BASE):
    env = os.environ
    heure = str(ouvrir("/auth/time"))
    brut = "+".join([env["OVH_APPLICATION_SECRET"], env["OVH_CONSUMER_KEY"], "GET", base + chemin, "", heure])
    return ouvrir(chemin, {
        "X-Ovh-Application": env["OVH_APPLICATION_KEY"],
        "X-Ovh-Consumer": env["OVH_CONSUMER_KEY"],
        "X-Ovh-Timestamp": heure,
        "X-Ovh-Signature": "$1$" + hashlib.sha1(brut.encode()).hexdigest()}, base)


def inventaire():
    p = "/cloud/project/" + os.environ["OVH_CLOUD_PROJECT_SERVICE"]
    factures = [("machine", x["name"]) for x in lire(p + "/instance")]
    factures += [("volume", x["name"]) for x in lire(p + "/volume")]
    factures += [("cluster", x["name"]) for x in map(lambda k: lire(f"{p}/kube/{k}"), lire(p + "/kube"))]
    gratuits = [("clé SSH", x["name"]) for x in lire(p + "/sshkey") if x["name"].startswith("archipel-")]
    for genre, nom in factures + gratuits:
        print(f"  {genre} : {nom}")
    print(f"{len(factures)} ressource(s) facturable(s), {len(gratuits)} clé(s) de l'Archipel")
    return 3 if factures or gratuits else 0


def console(nom):
    p = f"/publicCloud/project/{os.environ['OVH_CLOUD_PROJECT_SERVICE']}/compute/instance"
    ids = [x["id"] for x in lire(p, BASE_V2) if (x.get("currentState") or x.get("targetSpec") or x).get("name") == nom]
    if len(ids) != 1:
        sys.exit(f"{len(ids)} machine(s) nommée(s) {nom}")
    texte = json.dumps(lire(f"{p}/{ids[0]}/consoleOutput", BASE_V2))
    vues = sorted(set(re.findall(r"SHA256:[A-Za-z0-9+/]{43}(?= [^()]{0,80}\(ED25519\))", texte)))
    if len(vues) != 1:
        sys.exit(f"{len(vues)} empreinte(s) ED25519 dans le journal de démarrage")
    print(vues[0])
    return 0


def prix(gabarit):
    catalogue = ouvrir("/order/catalog/public/cloud?ovhSubsidiary=FR")
    for a in catalogue["addons"]:
        if a["planCode"] == f"{gabarit}.consumption":
            h = a["pricings"][0]["price"] / 1e8
            print(f"{gabarit} : {h:.4f} € HT par heure, {h * 730:.2f} € HT pour un mois entier")
            return 0
    sys.exit(f"prix horaire introuvable pour {gabarit}")


if __name__ == "__main__":
    if sys.argv[1:] == ["inventaire"]:
        sys.exit(inventaire())
    if len(sys.argv) == 3 and sys.argv[1] == "console":
        sys.exit(console(sys.argv[2]))
    if len(sys.argv) == 3 and sys.argv[1] == "prix":
        sys.exit(prix(sys.argv[2]))
    sys.exit(__doc__)
