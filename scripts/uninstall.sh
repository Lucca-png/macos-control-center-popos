#!/usr/bin/env bash
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
APP_ID="io.github.macoscontrolcenter.popos"
EXTENSION_ID="macos-control-center@manus"

if command -v gnome-extensions >/dev/null 2>&1; then
  gnome-extensions disable "$EXTENSION_ID" >/dev/null 2>&1 || true
fi

rm -f "$PREFIX/bin/macos-control-center-popos"
rm -f "$PREFIX/share/applications/$APP_ID.desktop"
rm -f "$PREFIX/share/applications/${APP_ID}Applet.desktop"
rm -f "$PREFIX/share/metainfo/$APP_ID.metainfo.xml"
rm -f "$PREFIX/share/icons/hicolor/512x512/apps/$APP_ID.png"
rm -rf "$HOME/.local/share/gnome-shell/extensions/$EXTENSION_ID"
rm -f "$HOME/.config/autostart/$APP_ID.desktop"

command -v update-desktop-database >/dev/null 2>&1 \
  && update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true

echo "macOS Control Center for Pop!_OS foi removido."
