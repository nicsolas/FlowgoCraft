#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_SRC="$SCRIPT_DIR/flowgocraft"
ICON_SRC="$SCRIPT_DIR/icon.png"

BIN_DIR="$HOME/.local/bin"
APP_BUNDLE="$HOME/Applications/FlowgoCraft.app"
APP_MACOS="$APP_BUNDLE/Contents/MacOS"
APP_RES="$APP_BUNDLE/Contents/Resources"

if [ ! -f "$BIN_SRC" ]; then
  echo "Errore: eseguibile flowgocraft non trovato in $SCRIPT_DIR"
  exit 1
fi

mkdir -p "$BIN_DIR" "$APP_MACOS" "$APP_RES"
install -m 755 "$BIN_SRC" "$BIN_DIR/flowgocraft"
install -m 755 "$BIN_SRC" "$APP_MACOS/flowgocraft"

# Converte icon.png in AppIcon.icns se sips/iconutil sono disponibili su macOS
ICON_KEY=""
if [ -f "$ICON_SRC" ] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  ICONSET="$(mktemp -d)/flowgocraft.iconset"
  mkdir -p "$ICONSET"
  for sz in 16 32 64 128 256 512; do
    sips -z "$sz" "$sz" "$ICON_SRC" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null 2>&1 || true
  done
  if iconutil -c icns "$ICONSET" -o "$APP_RES/AppIcon.icns" >/dev/null 2>&1; then
    ICON_KEY="  <key>CFBundleIconFile</key>
  <string>AppIcon</string>"
  fi
  rm -rf "$(dirname "$ICONSET")"
fi

cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>FlowgoCraft</string>
  <key>CFBundleDisplayName</key>
  <string>FlowgoCraft</string>
  <key>CFBundleIdentifier</key>
  <string>io.github.nicsolas.flowgocraft</string>
  <key>CFBundleVersion</key>
  <string>0.6.1</string>
  <key>CFBundleShortVersionString</key>
  <string>0.6.1</string>
  <key>CFBundleExecutable</key>
  <string>flowgocraft</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>NSHighResolutionCapable</key>
  <true/>
$ICON_KEY
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>fprg</string>
      </array>
      <key>CFBundleTypeName</key>
      <string>Diagramma Flowgorithm</string>
      <key>CFBundleTypeRole</key>
      <string>Editor</string>
    </dict>
  </array>
</dict>
</plist>
EOF

# Rimuove l'attributo di quarantena se presente sull'app scaricata da GitHub
xattr -dr com.apple.quarantine "$APP_BUNDLE" "$BIN_DIR/flowgocraft" 2>/dev/null || true

echo ""
echo "Installazione completata!"
echo "  - App macOS:   $APP_BUNDLE"
echo "  - Eseguibile:  $BIN_DIR/flowgocraft"
echo ""
echo "Puoi aprire FlowgoCraft da ~/Applications (o Spotlight) oppure da terminale."
echo "Per avviare in Modalità Verifica: \"$BIN_DIR/flowgocraft\" --exam"
