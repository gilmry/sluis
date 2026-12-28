#!/usr/bin/env python3
"""Registre public des essais : ce qu'on a joué, ce que ça a coûté, ce que ça a appris.

  essais.py jouer <nom> <saveur> [--machines 3xd2-8,...] -- <commande...>   joue, chronomètre et note le verdict
  essais.py noter <nom> <saveur> <vert|rouge> <secondes> <jour> [--machines ...] [--lecon "..."]
  essais.py depenses <locations.jsonl>     résume les locations par jour et par gabarit, sans nom ni adresse
  essais.py publier [--verifier]           écrit docs/essais/README.md, ou dit s'il est en retard

Ce dépôt est public. Une ligne n'a que des champs connus, chacun d'une forme connue : tout le reste est refusé,
plutôt que cherché après coup. Un rouge se note comme un vert. La sortie des commandes n'entre jamais ici.
"""
import collections, datetime, json, os, pathlib, re, subprocess, sys, time

DOC = pathlib.Path(os.environ.get("ESSAIS_DOSSIER") or pathlib.Path(__file__).resolve().parents[3] / "docs/essais")
MACHINES = r"([1-9]\d?x(d2-[248]|poste)(,[1-9]\d?x(d2-[248]|poste))*)"
CHAMPS = {
    "essai": {"jour": r"20\d\d-\d\d-\d\d", "nom": r"[a-z0-9àâçéèêëîïôûù' -]{3,70}", "saveur": r"docker|k3s|commun",
              "verdict": r"vert|rouge", "secondes": int, "machines?": MACHINES, "commit?": r"[0-9a-f]{7,12}",
              "lecon?": r"[^<>|`@/\\]{3,240}"},
    "depense": {"jour": r"20\d\d-\d\d-\d\d", "gabarit": r"d2-[248]", "machines": int, "heures": float, "euros_ht": float},
}
# Second filet, pour le seul champ libre : adresse IP, nom de domaine, machine d'essai, longue suite qui ressemble à un secret.
INTERDIT = re.compile(r"\d{1,3}(\.\d{1,3}){3}|\b[a-z0-9-]+\.(com|net|org|be|fr|io|eu|dev)\b|\b(essai|banc)\d|[A-Za-z0-9+_=-]{28,}", re.I)


def controler(nature, ligne):
    forme = CHAMPS[nature]
    inconnus = set(ligne) - {c.rstrip("?") for c in forme}
    if inconnus:
        raise ValueError(f"champ inconnu : {', '.join(sorted(inconnus))}")
    for champ, attendu in forme.items():
        nom = champ.rstrip("?")
        if nom not in ligne:
            if champ.endswith("?"):
                continue
            raise ValueError(f"champ manquant : {nom}")
        v = ligne[nom]
        if attendu in (int, float):
            if isinstance(v, bool) or not isinstance(v, (int, float)) or v < 0 or (attendu is int and v != int(v)):
                raise ValueError(f"{nom} : nombre attendu")
        elif not isinstance(v, str) or not re.fullmatch(attendu, v) or (nom != "commit" and INTERDIT.search(v)):
            raise ValueError(f"{nom} : forme refusée")
    return ligne


def lire(nature):
    f = DOC / f"{nature}s.jsonl"
    return [controler(nature, json.loads(l)) for l in f.read_text().splitlines() if l.strip()] if f.exists() else []


def ecrire(nature, lignes, ajout=False):
    texte = "".join(json.dumps(controler(nature, l), ensure_ascii=False) + "\n" for l in lignes)
    DOC.mkdir(parents=True, exist_ok=True)
    with open(DOC / f"{nature}s.jsonl", "a" if ajout else "w") as f:
        f.write(texte)


def depenses(journal):
    """Une location finie compte pour son jour de départ. Une location en cours n'est pas comptée, mais annoncée."""
    lu = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00"))
    ouvertes, total = {}, collections.defaultdict(lambda: [0, 0.0, 0.0])
    for l in map(json.loads, pathlib.Path(journal).read_text().splitlines()):
        if l["geste"] == "louee":
            g, p = re.search(r"\bd2-[248]\b", l["detail"]), re.search(r"(\d+[.,]\d+) € HT par heure", l["detail"])
            if not g or not p:
                raise ValueError("location sans gabarit ou sans prix : " + l["quand"])
            ouvertes[l["ile"]] = (lu(l["quand"]), g[0], float(p[1].replace(",", ".")))
        elif l["geste"] == "rendue" and l["ile"] in ouvertes:
            debut, g, prix = ouvertes.pop(l["ile"])
            h, t = (lu(l["quand"]) - debut).total_seconds() / 3600, total[(debut.date().isoformat(), g)]
            t[0] += 1; t[1] += h; t[2] += h * prix
    if ouvertes:
        print(f"depenses: {len(ouvertes)} location(s) en cours, pas encore comptée(s)", file=sys.stderr)
    return [{"jour": j, "gabarit": g, "machines": n, "heures": round(h, 1), "euros_ht": round(e, 2)}
            for (j, g), (n, h, e) in sorted(total.items())]


def duree(s):
    return f"{s} s" if s < 120 else f"{s // 60} min {s % 60:02d} s"


def page():
    es, ds = lire("essai"), lire("depense")
    fr = lambda x, n: f"{x:.{n}f}".replace(".", ",")
    verts = sum(e["verdict"] == "vert" for e in es)
    o = ["# Essais joués, dépenses et leçons", "",
         "<!-- Page générée par infrastructure/sluis/essais/essais.py publier. Ne pas l'éditer. -->", "",
         "Sluis s'essaie d'abord sur lui-même. Cette page dit ce qui a été joué, les rouges compris, ce que cela a coûté,",
         "et ce que cela a appris, pour éviter à d'autres de le repayer. Données fictives partout.", "",
         f"**{len(es)} essais consignés : {verts} verts, {len(es) - verts} rouges.** "
         f"**{sum(d['machines'] for d in ds)} machines louées puis rendues, {fr(sum(d['heures'] for d in ds), 1)} heures, "
         f"environ {fr(sum(d['euros_ht'] for d in ds), 2)} € HT.**", "",
         "Le coût est une estimation : durée de location multipliée par le tarif horaire public, sans les copies S3.",
         "Un essai vert ne vaut ni certification, ni conformité.", "", "## Essais", "",
         "| Jour | Essai | Saveur | Machines | Verdict | Durée | Leçon |", "|---|---|---|---|---|---|---|"]
    for e in sorted(es, key=lambda e: e["jour"], reverse=True):
        o.append(f"| {e['jour']} | {e['nom']} | {e['saveur']} | {e.get('machines', '')} | {'🟢 vert' if e['verdict'] == 'vert' else '🔴 rouge'} "
                 f"| {duree(e['secondes']) if e['secondes'] else 'non relevée'} | {e.get('lecon', '')} |")
    o += ["", "## Dépenses", "", "| Jour | Gabarit | Machines | Heures | € HT estimés |", "|---|---|---|---|---|"]
    o += [f"| {d['jour']} | {d['gabarit']} | {d['machines']} | {fr(d['heures'], 1)} | {fr(d['euros_ht'], 2)} |" for d in ds]
    return "\n".join(o) + "\n"


def option(a, nom):
    if nom not in a:
        return None
    i = a.index(nom); v = a[i + 1]; del a[i:i + 2]
    return v


def main(a):
    if not a:
        print(__doc__); return 2
    geste, a = a[0], a[1:]
    if geste == "publier":
        f = DOC / "README.md"; neuf = page()
        if a == ["--verifier"]:
            ok = f.exists() and f.read_text() == neuf
            print("essais: 🟢 page à jour" if ok else "essais: 🔴 page en retard, lancer : essais.py publier")
            return 0 if ok else 1
        f.write_text(neuf); print(f"essais: 🟢 {f}"); return 0
    if geste == "depenses":
        ecrire("depense", depenses(a[0])); return 0
    code, cmd = 0, None
    if geste == "jouer":
        i = a.index("--"); a, cmd = a[:i], a[i + 1:]
    extra = {"machines": option(a, "--machines"), "lecon": option(a, "--lecon")}
    if cmd:
        nom, saveur = a
        l = {"jour": datetime.date.today().isoformat(), "nom": nom, "saveur": saveur, "verdict": "rouge", "secondes": 0}
        l.update({k: v for k, v in extra.items() if v})
        controler("essai", l)  # refuser avant de jouer, pas une heure après
        debut = time.monotonic(); code = subprocess.call(cmd)
        l.update(verdict="vert" if code == 0 else "rouge", secondes=max(1, round(time.monotonic() - debut)))
        r = subprocess.run(["git", "rev-parse", "--short=8", "HEAD"], capture_output=True, text=True)
        if r.returncode == 0:
            l["commit"] = r.stdout.strip()
    elif geste == "noter":
        nom, saveur, verdict, secondes, jour = a
        l = {"jour": jour, "nom": nom, "saveur": saveur, "verdict": verdict, "secondes": int(secondes)}
        l.update({k: v for k, v in extra.items() if v})
    else:
        print(__doc__); return 2
    ecrire("essai", [l], ajout=True)
    print(f"essais: {'🟢' if l['verdict'] == 'vert' else '🔴'} {l['nom']} noté", file=sys.stderr)
    return code


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except (ValueError, IndexError) as e:
        print(f"essais: 🔴 {e}", file=sys.stderr); sys.exit(2)
