#!/usr/bin/env bash
# Louer et configurer une île de Sluis Archipel (ADR-052). <île> = nom court.
#
#   plan <île>                    plan chiffré, son empreinte et le prix ; ne crée rien
#   creer <île> <empreinte>       applique CE plan, après l'accord du superviseur (PAYANT)
#   empreinte <île> [SHA256:…]    compare la clé d'hôte au journal de démarrage, lu par l'API
#   configurer <île>              passage Ansible
#   verifier <île>                dérive : --check, zéro changement exigé
#   relever <île>                 volume, Docker, mémoire, disque, ports (lecture seule)
#   redemarrer <île>              redémarre l'île ; elle revient verrouillée
#   detruire <île>                rend une île déclarée jetable, puis dit ce qui reste
#   inventaire                    ce que le projet contient (code 3 s'il reste quelque chose)
#
# Gestes du superviseur, dans SON terminal, jamais dans une session d'agent :
#   totp <île>                    enrôle le code à six chiffres
#   chiffrer <île>                crée le volume chiffré, phrase tapée
#   ouvrir <île>                  ouvre la connexion que le lanceur réutilise 15 minutes
#   deverrouiller <île>           rouvre le volume après un redémarrage
#
# Identifiants : ARCHIPEL_ENV (~/.config/sluis-infra/archipel.env, 600), lus et jamais affichés.
# Variables : ~/.config/sluis-infra/archipel/<île>.tfvars. État : ~/.local/state/sluis-infra/archipel/.
# ARCHIPEL_REPETITION=<hôte>:<port> vise une machine virtuelle locale au lieu d'OVHcloud.
set -euo pipefail
umask 077

ICI="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=archipel/versions.env
# shellcheck disable=SC1091 # chemin calculé
source "$ICI/archipel/versions.env"
CONFIG="${ARCHIPEL_CONFIG:-$HOME/.config/sluis-infra/archipel}"
RACINE_ETAT="${ARCHIPEL_ETAT:-$HOME/.local/state/sluis-infra/archipel}"
FICHIER_ENV="${ARCHIPEL_ENV:-$HOME/.config/sluis-infra/archipel.env}"
TOFU="$RACINE_ETAT/bin/tofu-$TOFU_VERSION"
MODULE="$ICI/tofu/archipel"

die() { echo "archipel : 🔴 $*" >&2; exit 1; }
aide() { sed -n '2,/^set /p' "${BASH_SOURCE[0]}" | sed '$d;s/^# \{0,1\}//'; exit 2; }

# Le fichier est lu comme des données : un `source` lui donnerait le pouvoir de lancer des commandes.
charger_identifiants() {
  [ -f "$FICHIER_ENV" ] || die "identifiants absents : $FICHIER_ENV"
  [ "$(stat -c %a "$FICHIER_ENV")" = 600 ] || die "$FICHIER_ENV doit être en mode 600"
  local ligne cle valeur
  while IFS= read -r ligne || [ -n "$ligne" ]; do
    cle="${ligne%%=*}"; cle="${cle#export }"
    case "$cle" in OVH_APPLICATION_KEY | OVH_APPLICATION_SECRET | OVH_CONSUMER_KEY | OVH_CLOUD_PROJECT_SERVICE) ;; *) continue ;; esac
    valeur="${ligne#*=}"; valeur="${valeur%\"}"; valeur="${valeur#\"}"; valeur="${valeur%\'}"; valeur="${valeur#\'}"
    export "$cle=$valeur"
  done <"$FICHIER_ENV"
  for cle in OVH_APPLICATION_KEY OVH_APPLICATION_SECRET OVH_CONSUMER_KEY OVH_CLOUD_PROJECT_SERVICE; do
    [ -n "${!cle:-}" ] || die "$cle manque dans $FICHIER_ENV"
  done
}

ovh() { python3 -I "$ICI/archipel/ovh_lire.py" "$@"; }

# ── Location ─────────────────────────────────────────────────────────────────

installer_tofu() {
  [ -x "$TOFU" ] && return
  local d; d="$(mktemp -d)"
  curl -sfL -m 120 -o "$d/t.zip" \
    "https://github.com/opentofu/opentofu/releases/download/$TOFU_VERSION/tofu_${TOFU_VERSION#v}_linux_amd64.zip" \
    || die "OpenTofu non téléchargé"
  echo "$TOFU_ZIP_SHA256_LINUX_AMD64  $d/t.zip" | sha256sum -c --quiet || die "somme d'OpenTofu fausse"
  python3 -I -c 'import sys,zipfile; zipfile.ZipFile(sys.argv[1]).extract("tofu", sys.argv[2])' "$d/t.zip" "$d"
  mkdir -p "$RACINE_ETAT/bin"
  install -m 700 "$d/tofu" "$TOFU"
  rm -r "$d"
}

preparer_tofu() {
  [ -z "${ARCHIPEL_REPETITION:-}" ] || die "la répétition ne loue rien"
  charger_identifiants
  installer_tofu
  VARIABLES="$CONFIG/$ILE.tfvars"
  [ -f "$VARIABLES" ] || die "$VARIABLES absent : copier tofu/archipel/ile.tfvars.example"
  [ -s "$ETAT/phrase" ] || head -c 32 /dev/urandom | base64 -w0 >"$ETAT/phrase"
  TF_VAR_phrase_etat="$(cat "$ETAT/phrase")"
  TF_VAR_cle_ssh_publique="$(cat "$CLE.pub")"
  export TF_VAR_phrase_etat TF_VAR_cle_ssh_publique TF_VAR_ile="$ILE" TF_VAR_projet="$OVH_CLOUD_PROJECT_SERVICE"
  export TF_VAR_chemin_etat="$ETAT/etat.tfstate" TF_DATA_DIR="$ETAT/tofu"
  "$TOFU" -chdir="$MODULE" init -input=false -lockfile=readonly >/dev/null
}

empreinte_plan() { sha256sum "$ETAT/plan" | cut -c1-16; }

planifier() {
  preparer_tofu
  "$TOFU" -chdir="$MODULE" plan -input=false -var-file="$VARIABLES" -out="$ETAT/plan"
  local gabarit
  gabarit="$("$TOFU" -chdir="$MODULE" show -json "$ETAT/plan" | jq -er .variables.gabarit.value)"
  ovh prix "$gabarit"
  echo "empreinte du plan : $(empreinte_plan)"
}

creer() {
  [ -f "$ETAT/plan" ] || die "aucun plan : lancer d'abord plan $ILE"
  [ "${1:-}" = "$(empreinte_plan)" ] || die "l'empreinte donnée n'est pas celle du plan"
  preparer_tofu
  date -u +%FT%TZ >"$ETAT/cree-le"
  "$TOFU" -chdir="$MODULE" apply -input=false "$ETAT/plan"
  rm "$ETAT/plan"
  echo "Ensuite : $0 empreinte $ILE (compare le journal de démarrage, lu par l'API, et le réseau)"
}

detruire() {
  preparer_tofu
  [ "$("$TOFU" -chdir="$MODULE" output -json jetable 2>/dev/null)" = true ] \
    || die "$ILE n'est pas déclarée jetable dans son état : rien n'est détruit"
  "$TOFU" -chdir="$MODULE" destroy -input=false -auto-approve -var-file="$VARIABLES"
  fermer
  rm -f "$ETAT/known_hosts"
  [ ! -f "$ETAT/cree-le" ] || echo "créée le $(cat "$ETAT/cree-le"), détruite le $(date -u +%FT%TZ)"
  ovh inventaire
}

# ── Accès ────────────────────────────────────────────────────────────────────

# Adresse et options SSH. Aucune confiance au premier contact : seule la clé
# d'hôte vérifiée par `empreinte` est admise.
viser() {
  if [ -n "${ARCHIPEL_REPETITION:-}" ]; then
    HOTE="${ARCHIPEL_REPETITION%:*}"; PORT="${ARCHIPEL_REPETITION##*:}"
  else
    preparer_tofu
    HOTE="$("$TOFU" -chdir="$MODULE" output -raw adresse)" || die "aucune adresse : $ILE n'est pas créée"
    PORT=22
  fi
  SSH=(-i "$CLE" -p "$PORT" -o IdentitiesOnly=yes -o "UserKnownHostsFile=$ETAT/known_hosts"
    -o StrictHostKeyChecking=yes -o ControlMaster=auto -o "ControlPath=$ETAT/s" -o ControlPersist=15m
    -o ConnectTimeout=10)
}
joindre() { # sans invite : la clé seule avant le TOTP, la connexion du superviseur après
  viser
  ssh "${SSH[@]}" -o BatchMode=yes "debian@$HOTE" true 2>/dev/null \
    || die "île injoignable sans code : le superviseur lance d'abord « $0 ouvrir $ILE » dans son terminal"
}
fermer() { rm -f "$ETAT/s"; }

# Ces gestes affichent ou lisent un secret d'amorce (ADR-037, invariant 2).
terminal_du_superviseur() {
  [ -t 0 ] && [ -t 1 ] || die "geste du superviseur : à lancer dans son propre terminal, jamais par un agent"
  viser
}
distant() { ssh "${SSH[@]}" -t "debian@$HOTE" "$@"; }

verifier_empreinte() {
  local attendue="${1:-}" vue f="$ETAT/known_hosts.nouveau"
  # Sans argument : lue dans le journal de démarrage par l'API de l'hébergeur, pas par le réseau
  # de la machine. La console graphique, elle, ne montre plus que l'écran de connexion.
  if [ -z "$attendue" ] && [ -z "${ARCHIPEL_REPETITION:-}" ]; then
    charger_identifiants
    attendue="$(ovh console "archipel-$ILE")" || die "empreinte illisible dans le journal de démarrage"
  fi
  [[ "$attendue" =~ ^SHA256:[A-Za-z0-9+/]{43}$ ]] || die "empreinte attendue : SHA256:<43 caractères>"
  viser
  ssh-keyscan -T 10 -p "$PORT" -t ed25519 "$HOTE" 2>/dev/null >"$f" || true
  [ -s "$f" ] || die "aucune clé d'hôte ed25519 lue"
  vue="$(ssh-keygen -lf "$f" | awk '{print $2}')"
  if [ "$vue" != "$attendue" ]; then rm "$f"; die "empreinte différente de celle de la console : NE PAS se connecter"; fi
  mv "$f" "$ETAT/known_hosts"
  echo "Clé d'hôte vérifiée."
}

totp() {
  terminal_du_superviseur
  distant 'test ! -e ~/.google_authenticator || { echo "Code déjà enrôlé : rien à faire."; exit 0; }
    command -v google-authenticator >/dev/null || { sudo apt-get update -qq && sudo apt-get install -y -qq libpam-google-authenticator; }
    google-authenticator --time-based --disallow-reuse --force --rate-limit=3 --rate-time=30 --window-size=3'
}

chiffrer() {
  terminal_du_superviseur
  local taille="${ARCHIPEL_TAILLE_CHIFFRE:-12G}"
  [[ "$taille" =~ ^[0-9]+G$ ]] || die "taille au format <n>G"
  distant "set -e
    if sudo test -e /srv/chiffre.luks; then echo 'Volume déjà créé : rien à faire.'; exit 0; fi
    command -v cryptsetup >/dev/null || { sudo apt-get update -qq && sudo apt-get install -y -qq cryptsetup; }
    sudo install -d -m 0755 /srv
    sudo fallocate -l $taille /srv/chiffre.luks
    sudo chmod 600 /srv/chiffre.luks
    sudo cryptsetup luksFormat --type luks2 --cipher aes-xts-plain64 --key-size 512 --pbkdf argon2id --verify-passphrase /srv/chiffre.luks
    sudo cryptsetup open /srv/chiffre.luks sluis_chiffre
    sudo mkfs.ext4 -q -L sluis_chiffre /dev/mapper/sluis_chiffre
    sudo install -d -m 0755 /srv/chiffre
    sudo mount /dev/mapper/sluis_chiffre /srv/chiffre
    echo 'Volume chiffré créé et monté.'"
}

ouvrir() {
  terminal_du_superviseur
  ssh "${SSH[@]}" -o ControlMaster=yes -fN "debian@$HOTE"
  echo "Connexion ouverte pour le lanceur."
}

deverrouiller() {
  terminal_du_superviseur
  distant "set -e
    if ! findmnt -n /srv/chiffre >/dev/null; then
      if [ -n \"\$(sudo find /srv/chiffre -mindepth 1 -print -quit)\" ]; then echo 'Refus : des données en clair attendent sous le volume, à examiner avant de le monter.' >&2; exit 1; fi
      sudo test -e /dev/mapper/sluis_chiffre || sudo cryptsetup open /srv/chiffre.luks sluis_chiffre
      sudo mount /dev/mapper/sluis_chiffre /srv/chiffre
    fi
    for m in docker k3s; do if systemctl cat \$m >/dev/null 2>&1; then sudo systemctl start \$m; fi; done
    echo 'Volume ouvert.'"
}

# ── Configuration ────────────────────────────────────────────────────────────

ansible_outil() { uv tool run --quiet --from "ansible-core==$ANSIBLE_CORE_VERSION" "$@"; }
ansible_ile() {
  local journal="$1" code=0 bilan sources ports moteur groupe; shift
  joindre
  if [ -n "${ARCHIPEL_REPETITION:-}" ]; then
    sources="${ARCHIPEL_REPETITION_SOURCES:?}"; ports='[]'; moteur="${ARCHIPEL_REPETITION_MOTEUR:-docker}"
  else
    moteur="$("$TOFU" -chdir="$MODULE" output -raw moteur)"
    sources="$("$TOFU" -chdir="$MODULE" show -json | jq -ec '[.values.root_module.resources[]|select(.type=="ovh_cloud_security_group").values.rule[]|select(.port_range_min==22).remote_ip_prefix]')"
    ports="$("$TOFU" -chdir="$MODULE" show -json | jq -ec '[.values.root_module.resources[]|select(.type=="ovh_cloud_security_group").values.rule[]|select(.protocol=="TCP" and .port_range_min!=22).port_range_min]|unique')"
  fi
  case "$moteur" in docker) groupe=ile_docker ;; k3s) groupe=noeud_k3s ;; *) die "moteur inconnu : $moteur" ;; esac
  jq -n --arg g "$groupe" --arg h "$HOTE" --argjson p "$PORT" --arg c "$CLE" --arg i "$ILE" --argjson s "$sources" --argjson o "$ports" \
    '{iles:{hosts:{($i):{ansible_host:$h,ansible_port:$p,ansible_user:"debian",ansible_ssh_private_key_file:$c,
      ansible_python_interpreter:"/usr/bin/python3",ssh_sources_admises:$s,socle_ports_publics:$o}}},($g):{hosts:{($i):{}}}}' >"$ETAT/inventaire.json"
  ANSIBLE_CONFIG="$ICI/ansible/ansible.cfg" ANSIBLE_SSH_ARGS="${SSH[*]:4}" ANSIBLE_HOST_KEY_CHECKING=True \
    ANSIBLE_STDOUT_CALLBACK=bilan_ile ANSIBLE_CALLBACK_PLUGINS="$ICI/ansible/callback_plugins" \
    ansible_outil ansible-playbook -i "$ETAT/inventaire.json" \
    "$ICI/ansible/archipel.yml" "$@" >"$journal" 2>"$journal.err" || code=$?
  # Ansible peut écrire un avertissement avant le document : le bilan commence à la première accolade.
  sed -i -n '/^{/,$p' "$journal"
  bilan="$(jq -er '[.stats[]|.changed,(.failures+.unreachable)]|@tsv' "$journal")" || die "sortie d'Ansible illisible : $journal"
  read -r CHANGEMENTS ECHECS <<<"$bilan"
  if [ "$code" != 0 ] || [ "$ECHECS" != 0 ]; then
    jq -r '.echouees[]|"  \(.tache) : \(.message) \(.elements // "")"' "$journal" >&2 || true
    die "Ansible en échec : $journal"
  fi
}

exiger_le_code() {
  # Ansible compare des fichiers. Un passage interrompu peut les avoir écrits sans recharger sshd :
  # seul un essai réel, hors de la connexion ouverte (ssh retient la première option), dit si le code est exigé. Refus d'authentification attendu, pas une panne.
  local essai
  essai="$(ssh -o ControlMaster=no -o ControlPath=none -o BatchMode=yes "${SSH[@]}" "debian@$HOTE" true 2>&1)" \
    && die "la clé seule ouvre l'île : sshd n'exige pas le code"
  grep -q 'Permission denied (keyboard-interactive)' <<<"$essai" || die "réponse SSH inattendue : $essai"
}

configurer() {
  ansible_ile "$ETAT/configurer.json"
  exiger_le_code
  echo "configurer: 🟢 $CHANGEMENTS changement(s)"
}
verifier() {
  ansible_ile "$ETAT/verifier-$(date -u +%Y%m%dT%H%M%SZ).json" --check --diff
  [ "$CHANGEMENTS" = 0 ] || die "dérive : $CHANGEMENTS tâche(s) changeraient l'île"
  exiger_le_code
  echo "verifier: 🟢 zéro changement, code exigé à la connexion"
}

relever() {
  joindre
  ssh "${SSH[@]}" -o BatchMode=yes "debian@$HOTE" '
    echo "démarrée depuis : $(uptime -p)"
    echo "volume chiffré : $(findmnt -n -o SOURCE /srv/chiffre || echo verrouillé)"
    findmnt -n /srv/chiffre >/dev/null || echo "écrit en clair sous le volume : $(sudo find /srv/chiffre -mindepth 1 2>/dev/null | wc -l)"
    for m in docker k3s; do systemctl cat $m >/dev/null 2>&1 && echo "$m : $(systemctl is-active $m)"; done
    echo "mémoire (Mio) : $(free -m | awk "/^Mem/{print \$3\" utilisés sur \"\$2}")"
    echo "disque : $(df -h --output=used,size / | tail -1)"
    echo "ports ouverts : $(sudo ss -Hlntu | awk "{print \$1\":\"\$5}" | sort -u | tr "\n" " ")"'
}

redemarrer() {
  joindre
  ssh "${SSH[@]}" -o BatchMode=yes "debian@$HOTE" 'sudo systemctl reboot' || true
  fermer
  echo "Redémarrage demandé : le superviseur lance ensuite « $0 deverrouiller $ILE »."
}

CMD="${1:-}"
case "$CMD" in
inventaire) charger_identifiants; ovh inventaire; exit ;;
plan | creer | empreinte | configurer | verifier | relever | redemarrer | detruire | totp | chiffrer | ouvrir | deverrouiller) ;;
*) aide ;;
esac
ILE="${2:-}"
[[ "$ILE" =~ ^[a-z][a-z0-9]{1,14}$ ]] || die "nom d'île : minuscules et chiffres, 2 à 15 caractères"
ETAT="$RACINE_ETAT/$ILE"
mkdir -p "$ETAT"
CLE="$ETAT/cle"
[ -f "$CLE" ] || ssh-keygen -q -t ed25519 -N '' -C "archipel-$ILE" -f "$CLE"
case "$CMD" in
plan) planifier ;;
creer) creer "${3:-}" ;;
empreinte) verifier_empreinte "${3:-}" ;;
*) "$CMD" ;;
esac
