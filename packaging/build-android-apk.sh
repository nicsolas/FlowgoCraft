#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

OUT_APK="${1:-flowgocraft-android-arm64.apk}"
VERSION_NAME="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
VERSION_CODE="${ANDROID_VERSION_CODE:-802}"

ANDROID_SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "$ANDROID_SDK" ] || [ ! -d "$ANDROID_SDK" ]; then
  echo "Error: ANDROID_HOME / ANDROID_SDK_ROOT is not set or does not exist."
  exit 1
fi

BUILD_TOOLS_DIR="$(ls -d "$ANDROID_SDK"/build-tools/* 2>/dev/null | sort -V | tail -n 1)"
PLATFORM_DIR="$(ls -d "$ANDROID_SDK"/platforms/android-* 2>/dev/null | sort -V | tail -n 1)"
if [ -z "$BUILD_TOOLS_DIR" ] || [ -z "$PLATFORM_DIR" ]; then
  echo "Error: Android build-tools or platforms not found in $ANDROID_SDK"
  exit 1
fi

AAPT2="$BUILD_TOOLS_DIR/aapt2"
ZIPALIGN="$BUILD_TOOLS_DIR/zipalign"
APKSIGNER="$BUILD_TOOLS_DIR/apksigner"
ANDROID_JAR="$PLATFORM_DIR/android.jar"

echo "Using Android SDK: $ANDROID_SDK"
echo "  build-tools: $BUILD_TOOLS_DIR"
echo "  platform:    $PLATFORM_DIR"
echo "  version:     $VERSION_NAME (code $VERSION_CODE)"

WORK_DIR="$ROOT_DIR/target/android-apk"
rm -rf "$WORK_DIR"
mkdir -p "$WORK_DIR/stage/lib"

# 1. Build native arm64-v8a shared library via cargo-ndk
cargo ndk -t arm64-v8a --platform 26 -o "$WORK_DIR/stage/lib" build --release --lib

# 2. Compile Android resources (launcher icon)
"$AAPT2" compile --dir "$ROOT_DIR/android/res" -o "$WORK_DIR/res.zip"

# 3. Link manifest + resources into unsigned base APK
"$AAPT2" link \
  -o "$WORK_DIR/unaligned.apk" \
  -I "$ANDROID_JAR" \
  --manifest "$ROOT_DIR/android/AndroidManifest.xml" \
  -R "$WORK_DIR/res.zip" \
  --auto-add-overlay \
  --min-sdk-version 26 \
  --target-sdk-version 35 \
  --version-code "$VERSION_CODE" \
  --version-name "$VERSION_NAME"

# 4. Pack lib/arm64-v8a/libflowgocraft.so into the APK
(
  cd "$WORK_DIR/stage"
  zip -r "$WORK_DIR/unaligned.apk" lib
)

# 5. Page-align the APK
"$ZIPALIGN" -f -p 4 "$WORK_DIR/unaligned.apk" "$WORK_DIR/aligned.apk"

# 6. Sign the APK (use CI/user keystore if provided, otherwise generate a signing key)
KEYSTORE="${ANDROID_KEYSTORE_PATH:-$WORK_DIR/flowgocraft-signing.jks}"
KEY_ALIAS="${ANDROID_KEY_ALIAS:-flowgocraft}"
KEY_PASS="${ANDROID_KEYSTORE_PASS:-flowgocraft}"

if [ ! -f "$KEYSTORE" ]; then
  keytool -genkeypair -v \
    -keystore "$KEYSTORE" \
    -alias "$KEY_ALIAS" \
    -keyalg RSA -keysize 2048 -validity 10000 \
    -storepass "$KEY_PASS" -keypass "$KEY_PASS" \
    -dname "CN=FlowgoCraft, OU=Education, O=FlowgoCraft, C=IT"
fi

"$APKSIGNER" sign \
  --ks "$KEYSTORE" \
  --ks-key-alias "$KEY_ALIAS" \
  --ks-pass "pass:$KEY_PASS" \
  --key-pass "pass:$KEY_PASS" \
  --out "$OUT_APK" \
  "$WORK_DIR/aligned.apk"

"$APKSIGNER" verify --verbose "$OUT_APK"
ls -lh "$OUT_APK"
echo "Successfully built signed Android APK: $OUT_APK"
