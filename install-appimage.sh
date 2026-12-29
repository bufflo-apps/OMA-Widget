#!/usr/bin/env bash
# Install an already-built OMA-Widget AppImage from this folder.
set -euo pipefail
cd "$(dirname "$0")"
APPIMAGE="$(find . -maxdepth 3 -name '*.AppImage' | head -n 1)"
if [ -z "$APPIMAGE" ]; then
  echo "No AppImage found. Build first: ./build-appimage.sh --install-deps --install" >&2
  exit 1
fi
DEST="$HOME/.local/opt/omawidget"
mkdir -p "$DEST" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/256x256/apps"
cp "$APPIMAGE" "$DEST/OMA-Widget.AppImage"
chmod +x "$DEST/OMA-Widget.AppImage"
cp src-tauri/icons/256x256.png "$HOME/.local/share/icons/hicolor/256x256/apps/omawidget.png"
cat > "$HOME/.local/share/applications/omawidget.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=OMA-Widget
Comment=Desktop widget panel: clock, weather, system, battery, calendar, to-do, memos
Exec=$DEST/OMA-Widget.AppImage
Icon=omawidget
Categories=Utility;
Terminal=false
EOF
echo "Installed: $DEST/OMA-Widget.AppImage (nothing auto-starts)"
