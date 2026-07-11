#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PREFIX="${PREFIX:-$HOME/.local}"
APP_ID="io.github.macoscontrolcenter.popos"
EXTENSION_ID="macos-control-center@manus"

if [[ "${1:-}" == "--install-deps" ]]; then
  if ! command -v apt-get >/dev/null 2>&1; then
    echo "A instalação automática de dependências só está disponível em sistemas baseados em APT." >&2
    exit 1
  fi
  sudo apt-get update
  sudo apt-get install -y \
    build-essential pkg-config rustup \
    libgtk-4-dev libadwaita-1-dev libglib2.0-dev \
    network-manager bluez brightnessctl playerctl wireplumber
fi

for package in gtk4 libadwaita-1; do
  if ! pkg-config --exists "$package"; then
    echo "Dependência de desenvolvimento ausente: $package" >&2
    echo "Execute: ./scripts/install.sh --install-deps" >&2
    exit 1
  fi
done

cd "$PROJECT_DIR"
if command -v rustup >/dev/null 2>&1; then
  rustup toolchain install stable --profile minimal
  rustup run stable cargo build --release
else
  cargo build --release
fi

install -Dm755 "target/release/macos-control-center-popos" "$PREFIX/bin/macos-control-center-popos"
install -Dm644 "data/$APP_ID.desktop" "$PREFIX/share/applications/$APP_ID.desktop"
install -Dm644 "data/$APP_ID.metainfo.xml" "$PREFIX/share/metainfo/$APP_ID.metainfo.xml"
install -Dm644 "assets/$APP_ID-512.png" "$PREFIX/share/icons/hicolor/512x512/apps/$APP_ID.png"
install -Dm644 "integration/cosmic/${APP_ID}Applet.desktop" "$PREFIX/share/applications/${APP_ID}Applet.desktop"

if command -v gnome-shell >/dev/null 2>&1; then
  EXTENSION_DIR="$HOME/.local/share/gnome-shell/extensions/$EXTENSION_ID"
  rm -rf "$EXTENSION_DIR"
  mkdir -p "$EXTENSION_DIR"
  GNOME_MAJOR="$(gnome-shell --version | grep -oE '[0-9]+' | head -1 || true)"
  if [[ -n "$GNOME_MAJOR" && "$GNOME_MAJOR" -lt 45 ]]; then
    cp -a integration/gnome-shell/legacy/. "$EXTENSION_DIR/"
  else
    cp -a "integration/gnome-shell/$EXTENSION_ID/." "$EXTENSION_DIR/"
  fi
  if command -v gnome-extensions >/dev/null 2>&1; then
    gnome-extensions enable "$EXTENSION_ID" >/dev/null 2>&1 || true
  fi
fi

command -v update-desktop-database >/dev/null 2>&1 \
  && update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 \
  && gtk-update-icon-cache -q -t -f "$PREFIX/share/icons/hicolor" >/dev/null 2>&1 || true

echo
echo "Instalação concluída em $PREFIX."
echo "Abra 'macOS Control Center for Pop!_OS' pelo menu de aplicativos."
echo "No COSMIC, adicione 'Control Center' em Configurações > Desktop > Painel > Applets."
echo "No GNOME, encerre e inicie a sessão se o ícone do painel ainda não aparecer."
