#!/usr/bin/env bash
# Kupu OS uninstaller — skeleton Fase 1 (PRD §2.1 D4).
set -Eeuo pipefail
IFS=$'\n\t'

readonly SCRIPT_NAME="${0##*/}"
DRY_RUN=0
PURGE=0
TARGET_USER="${SUDO_USER:-$(id -un)}"
TARGET_HOME=""

usage() {
  cat <<USAGE
$SCRIPT_NAME — hapus konfigurasi Kupu OS

Pemakaian:
  sudo ./$SCRIPT_NAME [--dry-run] [--purge]

  --dry-run  Tampilkan perintah tanpa mengubah sistem
  --purge    Hapus juga paket yang dipasang installer (berisiko)
USAGE
}

log() { printf '[kupu] %s\n' "$*"; }
die() { printf '[kupu] GAGAL: %s\n' "$*" >&2; exit 1; }

run() {
  if (( DRY_RUN )); then
    printf '[dry-run] %s\n' "$*"
    return 0
  fi
  "$@"
}

while (($#)); do
  case "$1" in
    --dry-run) DRY_RUN=1 ;;
    --purge)   PURGE=1 ;;
    -h|--help) usage; exit 0 ;;
    *) usage; die "opsi tidak dikenal: $1" ;;
  esac
  shift
done

[[ ${EUID} -eq 0 ]] || die "jalankan sebagai root: sudo ./$SCRIPT_NAME"
TARGET_HOME="$(getent passwd "$TARGET_USER" | cut -d: -f6)"
[[ -n $TARGET_HOME ]] || die "home $TARGET_USER tidak ditemukan"

log "menghentikan layanan"
run systemctl --user disable --now kupud.service || true
run systemctl disable lightdm.service || true

log "mengembalikan konfigurasi LightDM"
if [[ -f /etc/lightdm/lightdm.conf.kupu.bak ]]; then
  run cp -a /etc/lightdm/lightdm.conf.kupu.bak /etc/lightdm/lightdm.conf
fi

log "menghapus unit/polkit/sudoers"
run rm -f /etc/systemd/user/kupud.service
run rm -f /etc/polkit-1/rules.d/49-kupu-nm.rules
run rm -f /etc/sudoers.d/kupu-helper

log "menghapus tema IceWM (file pengguna lain tidak disentuh)"
run rm -rf "$TARGET_HOME/.icewm/theme/Kupu98"

if (( PURGE )); then
  log "TODO(Fase 1): purge paket runtime yang dipasang installer"
fi

log "selesai. Reboot untuk kembali ke sesi Debian standar."
