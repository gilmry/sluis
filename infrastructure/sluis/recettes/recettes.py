#!/usr/bin/env python3
"""Ce qui manque à une saveur pour un niveau (ADR-056).

recettes.py verifier                              cohérence du catalogue
recettes.py niveau <niveau> <saveur> [--rgpd]     code 0 si tout est prouvé, 1 sinon
Niveaux cumulatifs : basic < important < essential. `rgpd` seul est aussi un niveau.
"""
import pathlib
import re
import sys
import tomllib

NIVEAUX = ["basic", "important", "essential"]
SAVEURS = ["docker", "k3s", "managee"]
COUCHES = ["plateforme", "application", "organisation"]
ETATS = ["prouvee", "ecrite", "absente"]
CATALOGUE = pathlib.Path(__file__).with_name("recettes.toml")


def lire(texte):
    return tomllib.loads(texte)["recette"]


def defauts(recettes):
    vus, d = set(), []
    for r in recettes:
        i = r.get("id", "?")
        if i in vus:
            d.append(f"{i} : en double")
        vus.add(i)
        for champ, admis in (("niveau", NIVEAUX), ("couche", COUCHES), ("etat", ETATS)):
            if r.get(champ) not in admis:
                d.append(f"{i} : {champ} « {r.get(champ)} »")
        d += [f"{i} : saveur « {s} »" for s in r.get("saveurs", []) if s not in SAVEURS]
        d += [f"{i} : exigence « {e} »" for e in r.get("exigences", []) if not re.fullmatch(r"[A-Z]{2}\.[A-Z]{2}-\d{2}\.\d", e)]
        if r.get("etat") == "prouvee" and not r.get("preuve"):
            d.append(f"{i} : prouvée sans preuve")
        inconnus = set(r) - {"id", "titre", "niveau", "rgpd", "couche", "saveurs", "exigences", "etat", "preuve"}
        d += [f"{i} : champ inconnu {c}" for c in sorted(inconnus)]
    return d


def exigees(recettes, niveau, saveur, rgpd=False):
    rang = -1 if niveau == "rgpd" else NIVEAUX.index(niveau)
    rgpd = rgpd or niveau == "rgpd"
    return [r for r in recettes if saveur in r.get("saveurs", SAVEURS)
            and (NIVEAUX.index(r["niveau"]) <= rang or (rgpd and r.get("rgpd")))]


def main(args):
    recettes = lire(CATALOGUE.read_text())
    d = defauts(recettes)
    if d:
        print("recettes: 🔴 " + " ; ".join(d))
        return 1
    if args == ["verifier"]:
        print(f"recettes: 🟢 {len(recettes)} recettes cohérentes")
        return 0
    rgpd = "--rgpd" in args
    args = [a for a in args if a != "--rgpd"]
    if len(args) != 3 or args[0] != "niveau" or args[1] not in ["rgpd", *NIVEAUX] or args[2] not in SAVEURS:
        print(__doc__)
        return 2
    voulues = exigees(recettes, args[1], args[2], rgpd)
    for etat, signe in (("absente", "🔴"), ("ecrite", "🟠"), ("prouvee", "🟢")):
        for r in voulues:
            if r["etat"] == etat:
                print(f"  {signe} {r['titre']} ({r['couche']})")
    n = {e: sum(r["etat"] == e for r in voulues) for e in ETATS}
    print(f"{args[1]}{' + rgpd' if rgpd else ''}, {args[2]} : {n['prouvee']} prouvées, {n['ecrite']} écrites, "
          f"{n['absente']} absentes sur {len(voulues)}")
    print("Ce compte porte sur les recettes de Sluis. Il ne vaut ni autoévaluation CyFun, ni conformité.")
    return 0 if n["prouvee"] == len(voulues) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
