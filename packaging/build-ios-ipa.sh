#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

OUT_IPA="${1:-flowgocraft-ios-arm64.ipa}"
VERSION_NAME="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"

export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-15.0}"
SDKROOT="$(xcrun --sdk iphoneos --show-sdk-path)"
export SDKROOT

echo "Building FlowgoCraft v${VERSION_NAME} for aarch64-apple-ios (SDK: $SDKROOT)"

# 1. Build native iOS ARM64 executable (wgpu / Metal backend)
cargo build --release --target aarch64-apple-ios --bin flowgocraft

# 2. Assemble Payload/FlowgoCraft.app bundle
WORK_DIR="$ROOT_DIR/target/ios-ipa"
APP_DIR="$WORK_DIR/Payload/FlowgoCraft.app"
rm -rf "$WORK_DIR"
mkdir -p "$APP_DIR"

cp "$ROOT_DIR/target/aarch64-apple-ios/release/flowgocraft" "$APP_DIR/flowgocraft"
chmod +x "$APP_DIR/flowgocraft"
printf 'APPL????' > "$APP_DIR/PkgInfo"

sed "s/__VERSION__/${VERSION_NAME}/g" "$ROOT_DIR/ios/Info.plist" > "$APP_DIR/Info.plist"

# 3. Generate opaque iOS app icons from the full-bleed dark-background launcher PNG
ICON_SRC="$ROOT_DIR/android/res/mipmap-xxxhdpi/ic_launcher.png"
if [ -f "$ICON_SRC" ] && command -v sips >/dev/null 2>&1; then
  sips -z 120 120 "$ICON_SRC" --out "$APP_DIR/AppIcon60x60@2x.png" >/dev/null
  sips -z 180 180 "$ICON_SRC" --out "$APP_DIR/AppIcon60x60@3x.png" >/dev/null
  sips -z 152 152 "$ICON_SRC" --out "$APP_DIR/AppIcon76x76@2x.png" >/dev/null
  sips -z 167 167 "$ICON_SRC" --out "$APP_DIR/AppIcon83.5x83.5@2x.png" >/dev/null
fi

# 4. Package unsigned .ipa (ready for AltStore, SideStore, Sideloadly, TrollStore, or Xcode re-signing)
ABS_OUT_IPA="$OUT_IPA"
if [[ "$ABS_OUT_IPA" != /* ]]; then
  ABS_OUT_IPA="$ROOT_DIR/$OUT_IPA"
fi
rm -f "$ABS_OUT_IPA"
(
  cd "$WORK_DIR"
  zip -qry "$ABS_OUT_IPA" Payload
)

ls -lh "$ABS_OUT_IPA"
echo "Successfully built unsigned iOS ARM64 IPA: $ABS_OUT_IPA"
