import json, os, pathlib, subprocess, sys, tempfile, unittest
ICI = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(ICI))
import essais

BON = {"jour": "2026-12-28", "nom": "machine perdue puis reprise", "saveur": "docker", "verdict": "rouge", "secondes": 12}


class Essais(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory(); essais.DOC = pathlib.Path(self.d.name)
    def tearDown(self):
        self.d.cleanup()
    def refuse(self, **k):
        with self.assertRaises(ValueError):
            essais.controler("essai", {**BON, **k})

    def test_une_ligne_saine_passe(self):
        essais.controler("essai", {**BON, "lecon": "Attendre l'état du cluster, jamais une durée fixe."})
    def test_adresse_domaine_machine_secret_refuses(self):
        for l in ("vu sur 203.0.113.7", "chez client.example.com", "sur essai12", "clé AGE-SECRET-KEY-1QQQQQQQQQQQQQQQQQQQQ", "moi@ici"):
            self.refuse(lecon=l)
    def test_champ_inconnu_refuse(self):
        self.refuse(sortie="tout le journal")
    def test_verdict_et_duree_verifies(self):
        self.refuse(verdict="presque"); self.refuse(secondes=-1); self.refuse(secondes="12")
    def test_ligne_ajoutee_a_la_main_refusee_a_la_lecture(self):
        (essais.DOC / "essais.jsonl").write_text(json.dumps({**BON, "ile": "essai3"}) + "\n")
        with self.assertRaises(ValueError):
            essais.page()
    def test_un_rouge_est_note_et_rend_son_code(self):
        env = {**os.environ, "ESSAIS_DOSSIER": self.d.name}
        r = subprocess.run([sys.executable, str(ICI / "essais.py"), "jouer", "essai rouge", "commun", "--", "sh", "-c", "exit 7"], env=env, capture_output=True)
        self.assertEqual(r.returncode, 7)
        self.assertEqual(essais.lire("essai")[0]["verdict"], "rouge")
    def test_nom_refuse_avant_de_jouer(self):
        t = essais.DOC / "joue"
        r = subprocess.run([sys.executable, str(ICI / "essais.py"), "jouer", "chez client.example.com", "commun", "--", "touch", str(t)], capture_output=True)
        self.assertEqual(r.returncode, 2); self.assertFalse(t.exists())
    def test_depenses_sans_nom_ni_location_en_cours(self):
        f = essais.DOC / "l.jsonl"
        l = lambda q, i, g, d="": json.dumps({"quand": q, "ile": i, "geste": g, "detail": d})
        p = "DE1, docker, d2-4 : 0.0206 € HT par heure"
        f.write_text("\n".join([l("2026-12-28T10:00:00Z", "a", "louee", p), l("2026-12-28T12:00:00Z", "a", "rendue"), l("2026-12-28T12:00:00Z", "b", "louee", p)]))
        self.assertEqual(essais.depenses(f), [{"jour": "2026-12-28", "gabarit": "d2-4", "machines": 1, "heures": 2.0, "euros_ht": 0.04}])
    def test_page_en_retard_vue(self):
        essais.ecrire("essai", [BON]); self.assertEqual(essais.main(["publier"]), 0); self.assertEqual(essais.main(["publier", "--verifier"]), 0)
        essais.ecrire("essai", [BON], ajout=True); self.assertEqual(essais.main(["publier", "--verifier"]), 1)


if __name__ == "__main__":
    unittest.main()
