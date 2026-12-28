"""Joue les gestes du superviseur dans un pseudo-terminal, pour la RÉPÉTITION seulement.

Le code et la phrase sont fictifs, nés et jetés avec la machine virtuelle. Ce fichier ne sert
jamais sur une île louée : il refuse de tourner sans ARCHIPEL_REPETITION sur 127.0.0.1.
"""
import base64
import hashlib
import hmac
import os
import pathlib
import pty
import re
import select
import struct
import sys
import time

PHRASE = "phrase-fictive-de-repetition"


def code(secret):
    pas = int(time.time()) // 30
    cle = base64.b32decode(secret + "=" * (-len(secret) % 8))  # google-authenticator rend 26 lettres, sans bourrage
    h = hmac.new(cle, struct.pack(">Q", pas), hashlib.sha1).digest()
    o = h[-1] & 15
    return f"{(struct.unpack('>I', h[o:o + 4])[0] & 0x7FFFFFFF) % 1000000:06d}", pas


def main():
    geste, dossier, lanceur = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
    if not os.environ.get("ARCHIPEL_REPETITION", "").startswith("127.0.0.1:"):
        sys.exit("gestes fictifs : répétition locale seulement")
    fichier, dernier = dossier / "etat" / "code-fictif", dossier / "etat" / "dernier-pas"
    pid, fd = pty.fork()
    if pid == 0:
        os.execv(lanceur, [lanceur, geste, "repetition"])
    vu, tampon, limite = "", "", time.time() + 240
    while time.time() < limite:
        if not select.select([fd], [], [], 1)[0]:
            continue
        try:
            morceau = os.read(fd, 4096).decode(errors="replace")
        except OSError:
            break
        if not morceau:
            break
        vu, tampon = vu + morceau, tampon + morceau
        reponse = None
        if re.search(r"Verification code: ?$", tampon):
            valeur, pas = code(fichier.read_text())
            while dernier.exists() and int(dernier.read_text()) >= pas:  # un code ne sert qu'une fois
                time.sleep(1)
                valeur, pas = code(fichier.read_text())
            dernier.write_text(str(pas))
            reponse = valeur
        elif re.search(r"[Ee]nter code from app.*: ?$", tampon):
            reponse = "-1"
        elif re.search(r"Are you sure\?.*: ?$", tampon):
            reponse = "YES"
        elif re.search(r"(passphrase|phrase secrète)[^\n]*: ?$", tampon):
            reponse = PHRASE
        if reponse:
            os.write(fd, (reponse + "\n").encode())
            tampon = ""
    else:
        os.kill(pid, 15)
        sys.exit(f"{geste} : délai dépassé\n{vu[-800:]}")
    statut = os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])
    secret = re.search(r"secret key is: ([A-Z2-7]+)", vu)
    if geste == "totp" and secret:
        fichier.write_text(secret.group(1))
    if statut:
        sys.exit(f"{geste} : code {statut}\n{vu[-1200:]}")
    print(f"geste fictif joué : {geste}")


main()
