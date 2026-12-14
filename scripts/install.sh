#!/usr/bin/env bash
# Kupu OS installer — skeleton Fase 1 (PRD §2.1 D4, §7.5 task 1.1–1.7).
#
# BELUM PRODUKSI. Setiap langkah ditandai TODO sampai implementasi selesai.
set -Eeuo pipefail
IFS=$'\n\t'

readonly SCRIPT_NAME="${0##*/}"
readonly LOG_FILE="/var/log/kupu-install.log"
readonly REPO_URL="https://github.com/kupu-os/kupu-os"

DRY_RUN=0
ASSUME_YES=0
BUILD_FROM_SOURCE=0
TARGET_USER="${SUDO_USER:-$(id -un)}"
TARGET_HOME=""

usage() {
  cat <<USAGE
$SCRIPT_NAME — installer Kupu OS (Debian 13 amd64)

Pemakaian:
  sudo ./$SCRIPT_NAME [opsi]

Opsi:
  --dry-run        Tampilkan perintah tanpa mengubah sistem
  --yes            Jangan bertanya (non-interaktif)
  --build          Build dari source (butuh rustup + header X11)
  --release <tag>  Versi rilis .deb yang diunduh (default: v0.1.0)
  -h, --help       Bantuan ini

Prasyarat: Debian 13 "Trixie" amd64, koneksi internet, minimal 1,5 GB disk.
USAGE
}

log()  { printf '[kupu] %s\n' "$*" | tee -a "$LOG_FILE"; }
warn() { printf '[kupu] PERINGATAN: %s\n' "$*" >&2; }
die()  { printf '[kupu] GAGAL: %s\n' "$*" >&2; exit 1; }

run() {
  if (( DRY_RUN )); then
    printf '[dry-run] %s\n' "$*"
    return 0
  fi
  "$@"
}

require_root() {
  [[ ${EUID} -eq 0 ]] || die "jalankan sebagai root: sudo ./$SCRIPT_NAME"
}

confirm() {
  (( ASSUME_YES )) && return 0
  local reply
  read -r -p "[kupu] Lanjutkan instalasi Kupu OS? [y/N] " reply
  [[ $reply =~ ^[Yy]$ ]] || die "dibatalkan oleh pengguna"
}

preflight() {
  command -v apt-get >/dev/null || die "apt-get tidak ditemukan"
  command -v dpkg   >/dev/null || die "dpkg tidak ditemukan"

  # shellcheck disable=SC1091
  . /etc/os-release
  [[ ${ID:-} == "debian" ]] || die "distro tidak didukung: ${ID:-unknown} (wajib Debian 13)"
  [[ ${VERSION_CODENAME:-} == "trixie" ]] || die "wajib Debian 13 (trixie), ditemukan: ${VERSION_CODENAME:-unknown}"
  [[ $(dpkg --print-architecture) == "amd64" ]] || die "arsitektur harus amd64"

  TARGET_HOME="$(getent passwd "$TARGET_USER" | cut -d: -f6)"
  [[ -n $TARGET_HOME && -d $TARGET_HOME ]] || die "home untuk $TARGET_USER tidak ditemukan"

  local free_kb
  free_kb=$(df -Pk /var | awk 'NR==2 {print $4}')
  (( free_kb > 1536000 )) || die "disk /var < 1,5 GB"

  log "target user: $TARGET_USER ($TARGET_HOME)"
}

install_packages() {
  local packages=(
    xserver-xorg xserver-xorg-core xserver-xorg-video-modesetting
    xserver-xorg-input-libinput xinit x11-xserver-utils
    icewm lightdm lightdm-gtk-greeter
    xterm mc feh scrot fonts-dejavu-core
    pipewire pipewire-alsa wireplumber alsa-utils
    network-manager wpasupplicant rfkill
    policykit-1 ca-certificates jq xz-utils curl
  )

  log "memasang paket runtime (${#packages[@]} paket)"
  run apt-get update
  run env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${packages[@]}"
}

install_binaries() {
  if (( BUILD_FROM_SOURCE )); then
    log "TODO(Fase 1): build kupud/kupu-ui via cargo (lihat PRD §7.2)"
    return 0
  fi
  log "TODO(Fase 1): unduh .deb rilis + verifikasi SHA256SUMS dari $REPO_URL"
}

install_theme() {
  local theme_dir="$TARGET_HOME/.icewm"
  log "memasang tema IceWM Kupu98 ke $theme_dir"
  run install -d -m 0755 -o "$TARGET_USER" -g "$TARGET_USER" \
    "$theme_dir" "$theme_dir/theme/Kupu98"
  run install -m 0644 -o "$TARGET_USER" -g "$TARGET_USER" \
    assets/icewm/keys assets/icewm/preferences assets/icewm/menu "$theme_dir/"
  run install -m 0644 -o "$TARGET_USER" -g "$TARGET_USER" \
    assets/icewm/theme/Kupu98/default.theme "$theme_dir/theme/Kupu98/"
  warn "TODO(Fase 1): salin aset XPM/font W95FA/ikon kupu-16.png"
}

configure_lightdm() {
  local conf="/etc/lightdm/lightdm.conf"

  if [[ ! -f "$conf.kupu.bak" ]]; then
    run cp -a "$conf" "$conf.kupu.bak"
  fi

  log "mengaktifkan autologin untuk $TARGET_USER"
  if (( DRY_RUN )); then
    printf '[dry-run] set autologin-user=%s di %s\n' "$TARGET_USER" "$conf"
    return 0
  fi

  local tmp
  tmp=$(mktemp)
  awk -v user="$TARGET_USER" '
    /^\[Seat:\*\]/ { in_seat = 1 }
    in_seat && /^autologin-user=/ { next }
    in_seat && /^autologin-user-timeout=/ { next }
    { print }
  ' "$conf" >"$tmp"

  # Ganti baris autologin lama dengan yang baru, atau tambahkan di akhir.
  sed -i "/^autologin-user=/d; /^autologin-user-timeout=/d" "$tmp"
  printf 'autologin-user=%s\nautologin-user-timeout=0\n' "$TARGET_USER" >>"$tmp"
  install -m 0644 "$tmp" "$conf"
  rm -f "$tmp"
}

configure_policy() {
  log "memasang policy, unit systemd, aturan polkit, dan sudoers helper"
  warn "TODO(Fase 1): install -m 0644 assets/systemd/kupud.service /etc/systemd/user/"
  warn "TODO(Fase 1): install -m 0644 assets/polkit/49-kupu-nm.rules /etc/polkit-1/rules.d/"
  warn "TODO(Fase 1): install -m 0440 assets/sudoers/kupu-helper /etc/sudoers.d/ + visudo -cf"
  run usermod -aG netdev,video,audio "$TARGET_USER"
}

enable_services() {
  log "mengaktifkan layanan"
  run systemctl enable lightdm.service
  run systemctl enable NetworkManager.service
  # TODO(Fase 2): aktifkan unit user sebagai $TARGET_USER, bukan root.
  run systemctl --user enable kupud.service || warn "unit user belum terpasang (Fase 2)"
}

verify() {
  log "verifikasi pasca-instalasi"
  if (( DRY_RUN )); then
    printf '[dry-run] lewati verifikasi\n'
    return 0
  fi
  systemctl is-enabled lightdm.service >/dev/null || die "lightdm tidak enabled"
  [[ -f "$TARGET_HOME/.icewm/preferences" ]] || die "preferences IceWM hilang"
  log "OK. Reboot untuk masuk ke desktop Kupu."
  log "Langkah berikutnya: atur API key lewat Pengaturan (Super+Space)."
}

main() {
  local release="v0.1.0"
  while (($#)); do
    case "$1" in
      --dry-run) DRY_RUN=1 ;;
      --yes|-y)  ASSUME_YES=1 ;;
      --build)   BUILD_FROM_SOURCE=1 ;;
      --release) shift; release="${1:?--release butuh nilai}" ;;
      -h|--help) usage; exit 0 ;;
      *) usage; die "opsi tidak dikenal: $1" ;;
    esac
    shift
  done
  : "$release"

  mkdir -p "$(dirname "$LOG_FILE")"
  require_root
  preflight
  confirm
  install_packages
  install_binaries
  install_theme
  configure_lightdm
  configure_policy
  enable_services
  verify
}

main "$@"
