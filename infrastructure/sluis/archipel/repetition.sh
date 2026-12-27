#!/usr/bin/env bash
# Répéter une île sur une machine virtuelle locale, sans rien louer : même image
# Debian 13, taille d'un d2-2 par défaut (1 cœur, 2 Go, 25 Go).
#   lever      crée la machine et attend SSH
#   jouer      toute la séquence, gestes du superviseur compris, sur des secrets FICTIFS
#   console    fin du journal de démarrage (empreinte de la clé d'hôte)
#   baisser    supprime la machine et son disque
# Exige Docker et /dev/kvm. COEURS et MEMOIRE changent la taille.
set -euo pipefail
umask 077
ICI="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=versions.env
# shellcheck disable=SC1091 # chemin calculé
source "$ICI/versions.env"
D="${REPETITION_DOSSIER:-$HOME/.local/state/sluis-infra/repetition}"
NOM=archipel-repetition
PORT="${REPETITION_PORT:-2222}"
export ARCHIPEL_REPETITION="127.0.0.1:$PORT" ARCHIPEL_REPETITION_SOURCES='["10.0.2.2/32"]' ARCHIPEL_ETAT="$D/etat"
export ARCHIPEL_TAILLE_CHIFFRE="${ARCHIPEL_TAILLE_CHIFFRE:-12G}"
echec() { echo "repetition : 🔴 $*" >&2; exit 1; }
ile() { "$ICI/../archipel.sh" "$1" repetition "${@:2}"; }

lever() {
  local img="$D/debian-$DEBIAN_IMAGE_VERSION.qcow2" cle="$D/etat/repetition/cle"
  ! docker container inspect "$NOM" >/dev/null 2>&1 || echec "déjà levée : baisser d'abord"
  mkdir -p "$D/etat/repetition" "$D/vm"
  if [ ! -f "$img" ]; then
    curl -sfL -m 600 -o "$img.partiel" \
      "https://cloud.debian.org/images/cloud/trixie/$DEBIAN_IMAGE_VERSION/debian-13-genericcloud-amd64-$DEBIAN_IMAGE_VERSION.qcow2"
    echo "$DEBIAN_IMAGE_SHA512  $img.partiel" | sha512sum -c --quiet || echec "somme de l'image Debian fausse"
    mv "$img.partiel" "$img"
  fi
  [ -f "$cle" ] || ssh-keygen -q -t ed25519 -N '' -C archipel-repetition -f "$cle"
  printf 'instance-id: %s\nlocal-hostname: repetition\n' "$(date +%s)" >"$D/vm/meta-data"
  printf '#cloud-config\nssh_authorized_keys:\n  - %s\n' "$(cat "$cle.pub")" >"$D/vm/user-data"
  docker build -q -t "$NOM" -f "$ICI/Containerfile.repetition" "$ICI" >/dev/null
  # Réseau de l'hôte et écoute locale : QEMU présente alors les connexions sous 10.0.2.2. Par un pont
  # Docker, elles garderaient une adresse 172.17.x, que le pare-feu de l'île refuse à raison.
  docker run -d --name "$NOM" --device /dev/kvm --network host -v "$D:/d" "$NOM" sh -c "
    cd /d/vm && genisoimage -quiet -o graine.iso -V cidata -r -J user-data meta-data &&
    qemu-img create -q -f qcow2 -b ../$(basename "$img") -F qcow2 disque.qcow2 25G &&
    exec qemu-system-x86_64 -enable-kvm -cpu host -smp ${COEURS:-1} -m ${MEMOIRE:-2048} -display none \
      -drive file=disque.qcow2,if=virtio,discard=unmap -drive file=graine.iso,if=virtio,media=cdrom,readonly=on \
      -nic user,model=virtio,hostfwd=tcp:127.0.0.1:$PORT-:22 -serial file:/d/vm/console.log" >/dev/null
  attendre
  echo "lever: 🟢 $(docker exec "$NOM" cat /d/vm/console.log | grep -c . ) lignes de console"
}
attendre() { # SSH répond (bannière), 3 minutes au plus
  for _ in $(seq 90); do
    [ "$(timeout 2 bash -c "exec 3<>/dev/tcp/127.0.0.1/$PORT; head -c 4 <&3" 2>/dev/null)" != SSH- ] || return 0
    sleep 2
  done
  echec "SSH ne répond pas : $0 console"
}
console() { docker exec "$NOM" cat /d/vm/console.log | tail -n "${1:-40}"; }
baisser() {
  docker rm -f "$NOM" >/dev/null 2>&1 || true
  # Le disque appartient à root : la machine l'a écrit depuis son conteneur.
  docker run --rm -v "$D:/d" "$NOM" rm -rf /d/vm
  rm -rf "$D/etat"
  echo "baisser: 🟢 machine et disque supprimés"
}

jouer() {
  local t0=$SECONDS vue
  rm -f "$D/etat/repetition/known_hosts" "$D/etat/repetition/s"
  etape() { echo "── $* ($((SECONDS - t0)) s)"; }
  refuse() { if "$@" >/dev/null 2>&1; then echec "aurait dû être refusé : $*"; fi; }

  etape "empreinte lue dans la console"
  for _ in $(seq 45); do
    vue="$(docker exec "$NOM" cat /d/vm/console.log | grep -oE 'SHA256:[A-Za-z0-9+/]{43} [^ ]+ \(ED25519\)' | tail -1 | cut -d' ' -f1)" || true
    [ -z "$vue" ] || break
    sleep 2
  done
  [ -n "$vue" ] || echec "aucune empreinte dans la console"
  refuse ile empreinte "SHA256:$(printf 'A%.0s' $(seq 43))"
  refuse ile relever # aucune confiance au premier contact
  ile empreinte "$vue"

  etape "gestes du superviseur refusés hors d'un terminal"
  for g in totp chiffrer ouvrir deverrouiller; do refuse ile "$g" </dev/null; done

  etape "configuration refusée sans code enrôlé ni volume"
  refuse ile verifier # la clé seule ouvre encore l'île
  refuse ile configurer
  python3 -I "$ICI/gestes_fictifs.py" totp "$D" "$ICI/../archipel.sh"
  refuse ile configurer
  python3 -I "$ICI/gestes_fictifs.py" chiffrer "$D" "$ICI/../archipel.sh"

  etape "configurer, puis zéro dérive"
  ile configurer
  ile verifier
  ile relever

  vue="$(ile relever)" # pas de tube vers grep -q : avec pipefail, il peut rendre un faux vert
  [[ $vue != *:5355* ]] || echec "LLMNR est encore à l'écoute"

  etape "redémarrage : l'île revient verrouillée"
  ile redemarrer
  sleep 5
  attendre
  refuse ile relever # la connexion du superviseur est tombée
  python3 -I "$ICI/gestes_fictifs.py" ouvrir "$D" "$ICI/../archipel.sh"
  ile relever | tee "$D/verrouillee.txt"
  grep -q 'volume chiffré : verrouillé' "$D/verrouillee.txt" || echec "le volume s'est ouvert seul"
  grep -qE '^(docker|k3s) : (inactive|failed)$' "$D/verrouillee.txt" || echec "le moteur n'est pas arrêté, volume verrouillé"
  grep -q 'écrit en clair sous le volume : 0$' "$D/verrouillee.txt" || echec "des données ont été écrites en clair"
  refuse ile configurer

  etape "déverrouillage : l'île repart, sans dérive"
  python3 -I "$ICI/gestes_fictifs.py" deverrouiller "$D" "$ICI/../archipel.sh"
  ile relever
  ile verifier
  etape "répétition 🟢"
}

case "${1:-}" in
lever | jouer | console | baisser) "$@" ;;
*) sed -n '2,8p' "${BASH_SOURCE[0]}"; exit 2 ;;
esac
