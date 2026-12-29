#!/usr/bin/env bash
# OMA-Widget — build AppImage. Usage:
#   ./build-appimage.sh --install-deps --install
set -euo pipefail
cd "$(dirname "$0")"

INSTALL_DEPS=0
INSTALL=0
for arg in "$@"; do
  case "$arg" in
    --install-deps) INSTALL_DEPS=1 ;;
    --install) INSTALL=1 ;;
    *) echo "unknown option: $arg" >&2; exit 1 ;;
  esac
done

if [ "$INSTALL_DEPS" = 1 ]; then
  echo "==> Installing build dependencies (Xubuntu 24.04)…"
  sudo apt-get update
  sudo apt-get install -y \
    build-essential curl wget file libssl-dev \
    libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
    librsvg2-dev libxdo-dev patchelf
  if ! command -v cargo >/dev/null 2>&1; then
    echo "==> Installing Rust (rustup)…"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  fi
fi

# cargo may live in ~/.cargo/bin without being on PATH (rustup default)
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found. Run with --install-deps first." >&2
  exit 1
fi
echo "==> cargo: $(command -v cargo) ($(cargo --version))"
if command -v sccache >/dev/null 2>&1; then
  export RUSTC_WRAPPER=sccache
  echo "==> sccache: on ($(command -v sccache))"
else
  echo "==> sccache: not found, building without it"
fi
if ! cargo tauri --version >/dev/null 2>&1; then
  echo "==> Installing tauri-cli v2…"
  cargo install tauri-cli --version "^2" --locked
fi

echo "==> Building OMA-Widget AppImage…"
cargo tauri build --bundles appimage

APPIMAGE="$(find src-tauri/target/release/bundle/appimage -maxdepth 1 -name '*.AppImage' | head -n 1)"
if [ -z "$APPIMAGE" ]; then
  echo "AppImage not found after build." >&2
  exit 1
fi
echo "==> Built: $APPIMAGE"

if [ "$INSTALL" = 1 ]; then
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
  echo "==> Installed to $DEST/OMA-Widget.AppImage"
  echo "    Launch it from the app menu (OMA-Widget). Nothing auto-starts."
fi
