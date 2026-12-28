"""Sortie JSON d'un passage sur une île : le bilan et ce qui a changé ou échoué.

Dans le dépôt et non dans une collection : configurer une île ne doit pas dépendre de la
disponibilité de Galaxy. Une tâche `no_log` n'a que son nom.
"""
import json

from ansible.plugins.callback import CallbackBase

DOCUMENTATION = """
name: bilan_ile
type: stdout
short_description: bilan JSON d'un passage sur une île
description: Écrit un seul document JSON à la fin du passage.
"""


class CallbackModule(CallbackBase):
    CALLBACK_VERSION = 2.0
    CALLBACK_TYPE = "stdout"
    CALLBACK_NAME = "bilan_ile"

    def __init__(self):
        super().__init__()
        self.changees, self.echouees = [], []

    def _noter(self, liste, resultat):
        r = resultat.result
        cache = r.get("_ansible_no_log") or "censored" in r
        ligne = {"tache": resultat.task.get_name(), "message": "" if cache else str(r.get("msg", ""))[:600]}
        if not cache and r.get("results"):
            ligne["elements"] = [str(x.get("msg", ""))[:300] for x in r["results"] if x.get("failed")]
        liste.append(ligne)

    def v2_runner_on_ok(self, result):
        if result.result.get("changed"):
            self._noter(self.changees, result)

    def v2_runner_on_failed(self, result, ignore_errors=False):
        if not ignore_errors:
            self._noter(self.echouees, result)

    def v2_runner_on_unreachable(self, result):
        self._noter(self.echouees, result)

    def v2_playbook_on_stats(self, stats):
        machines = {h: stats.summarize(h) for h in stats.processed}
        print(json.dumps({"changees": self.changees, "echouees": self.echouees, "stats": machines},
                         ensure_ascii=False, indent=1))
