"""python3 -m unittest infrastructure/sluis/recettes/test_recettes.py"""
import importlib.util
import pathlib
import unittest

spec = importlib.util.spec_from_file_location("recettes", pathlib.Path(__file__).with_name("recettes.py"))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


def r(**k):
    return {"id": "a", "titre": "t", "niveau": "basic", "couche": "plateforme", "etat": "ecrite", **k}


class Recettes(unittest.TestCase):
    def ids(self, *a, **k):
        base = [r(id="b"), r(id="i", niveau="important"), r(id="e", niveau="essential"),
                r(id="p", niveau="important", rgpd=True), r(id="d", saveurs=["docker"])]
        return [x["id"] for x in m.exigees(base, *a, **k)]

    def test_le_catalogue_est_coherent(self):
        self.assertEqual(m.defauts(m.lire(m.CATALOGUE.read_text())), [])

    def test_les_niveaux_se_cumulent(self):
        self.assertEqual(self.ids("basic", "k3s"), ["b"])
        self.assertEqual(self.ids("important", "k3s"), ["b", "i", "p"])
        self.assertEqual(self.ids("essential", "k3s"), ["b", "i", "e", "p"])

    def test_le_rgpd_s_ajoute_a_un_niveau_plus_bas(self):
        self.assertEqual(self.ids("basic", "k3s", rgpd=True), ["b", "p"])
        self.assertEqual(self.ids("rgpd", "k3s"), ["p"])

    def test_une_saveur_ne_porte_que_ses_recettes(self):
        self.assertEqual(self.ids("basic", "docker"), ["b", "d"])

    def test_defauts_refuses(self):
        for mauvais in (r(etat="prouvee"), r(niveau="small"), r(saveurs=["nomad"]), r(exigences=["PR.DS"]), r(xyz=1)):
            self.assertEqual(len(m.defauts([mauvais])), 1, mauvais)
        self.assertEqual(len(m.defauts([r(), r()])), 1)


if __name__ == "__main__":
    unittest.main()
