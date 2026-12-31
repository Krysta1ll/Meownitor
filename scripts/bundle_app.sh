#!/usr/bin/env bash
# bundle_app.sh [--install]: tests, builds and signs .build/app/Meownitor.app; with --install it also takes the place of the installed one.
set -euo pipefail

if [ -d "/Applications/Xcode.app/Contents/Developer" ]; then
    export DEVELOPER_DIR="/Applications/Xcode.app/Contents/Developer"
fi

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"
# the compiler writes the paths of the sources into the program: not with somebody's name in them
export RUSTFLAGS="--remap-path-prefix=$HOME=~"

bash "$ROOT_DIR/scripts/check_private.sh"

echo "=== 0. Testing and building what is in Rust ==="
(cd "$ROOT_DIR/rust/meownitor-scene" && cargo test)
(cd "$ROOT_DIR/rust/meownitor-core" && cargo test && cargo build --release)

# Swift does not see that the library from Rust has changed: without these it links it anew
rm -rf "$ROOT_DIR/.build/release/Meownitor" "$ROOT_DIR"/.build/debug/*.xctest

echo "=== 1. Running swift test ==="
swift test

echo "=== 2. Building release binary ==="
swift build -c release
BIN_PATH="$ROOT_DIR/.build/release/Meownitor"

APP_DIR="$ROOT_DIR/.build/app/Meownitor.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources" "$APP_DIR/Contents/PlugIns"

cp "$BIN_PATH" "$APP_DIR/Contents/MacOS/Meownitor"
strip -x "$APP_DIR/Contents/MacOS/Meownitor" || true

if [ -d "$ROOT_DIR/Resources/Fonts" ]; then
    mkdir -p "$APP_DIR/Contents/Resources/Fonts"
    cp "$ROOT_DIR/Resources/Fonts/"* "$APP_DIR/Contents/Resources/Fonts/"
fi

# what the licences of the crates and fonts ask for
python3 "$ROOT_DIR/scripts/notices.py" "$APP_DIR/Contents/Resources/Licenses"

echo "=== 3. Generating AppIcon.icns ==="
ICONSET_DIR="$ROOT_DIR/.build/app/AppIcon.iconset"
rm -rf "$ICONSET_DIR"
mkdir -p "$ICONSET_DIR"

(cd "$ROOT_DIR/rust/zijing-kit" && cargo run --release --example icon -- monitor "$ICONSET_DIR/icon_512x512@2x.png")
for size in 16 32 128 256 512; do
    sips -z $size $size "$ICONSET_DIR/icon_512x512@2x.png" --out "$ICONSET_DIR/icon_${size}x${size}.png" >/dev/null
    [ $size = 512 ] || sips -z $((size * 2)) $((size * 2)) "$ICONSET_DIR/icon_512x512@2x.png" --out "$ICONSET_DIR/icon_${size}x${size}@2x.png" >/dev/null
done

iconutil -c icns "$ICONSET_DIR" -o "$APP_DIR/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET_DIR"

echo "=== 4. Writing Info.plist (with meownitor:// URL scheme) ==="
cat > "$APP_DIR/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>zh-Hant</string>
    <key>CFBundleExecutable</key>
    <string>Meownitor</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>app.meowpuut.meownitor</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Meownitor</string>
    <key>CFBundleDisplayName</key>
    <string>Meownitor</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>2.1.0</string>
    <key>CFBundleVersion</key>
    <string>6</string>
    <key>LSMinimumSystemVersion</key>
    <string>14.0</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSAppleEventsUsageDescription</key>
    <string>Meownitor 用它看 Finder 開著哪些視窗、前往資料夾、合成分頁。</string>
    <key>NSAppTransportSecurity</key>
    <dict>
        <key>NSAllowsLocalNetworking</key>
        <true/>
    </dict>
    <key>CFBundleURLTypes</key>
    <array>
        <dict>
            <key>CFBundleURLName</key>
            <string>app.meowpuut.meownitor.url</string>
            <key>CFBundleURLSchemes</key>
            <array>
                <string>meownitor</string>
            </array>
        </dict>
    </array>
</dict>
</plist>
PLIST

echo "=== 5. Building native Finder Sync Extension (MeownitorFinderSync.appex) ==="
APPEX_DIR="$APP_DIR/Contents/PlugIns/MeownitorFinderSync.appex"
mkdir -p "$APPEX_DIR/Contents/MacOS" "$APPEX_DIR/Contents/Resources"

SDK_PATH="$(xcrun --show-sdk-path)"
swiftc -O -parse-as-library -application-extension \
    -target arm64-apple-macos14.0 \
    -sdk "$SDK_PATH" \
    -framework Cocoa -framework FinderSync -framework Foundation \
    -Xlinker -e -Xlinker _NSExtensionMain \
    "$ROOT_DIR/Sources/MeownitorFinderSync/FinderSync.swift" \
    -o "$APPEX_DIR/Contents/MacOS/MeownitorFinderSync"

cat > "$APPEX_DIR/Contents/Info.plist" <<'APPEXPLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>zh-Hant</string>
    <key>CFBundleDisplayName</key>
    <string>Meownitor</string>
    <key>CFBundleExecutable</key>
    <string>MeownitorFinderSync</string>
    <key>CFBundleIdentifier</key>
    <string>app.meowpuut.meownitor.FinderSync</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>MeownitorFinderSync</string>
    <key>CFBundlePackageType</key>
    <string>XPC!</string>
    <key>CFBundleShortVersionString</key>
    <string>2.1.0</string>
    <key>CFBundleVersion</key>
    <string>5</string>
    <key>LSMinimumSystemVersion</key>
    <string>14.0</string>
    <key>NSExtension</key>
    <dict>
        <key>NSExtensionPointIdentifier</key>
        <string>com.apple.FinderSync</string>
        <key>NSExtensionPrincipalClass</key>
        <string>MeownitorFinderSync</string>
    </dict>
</dict>
</plist>
APPEXPLIST

APPEX_ENT="$ROOT_DIR/.build/app/MeownitorFinderSync.entitlements"
cat > "$APPEX_ENT" <<'ENT'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>com.apple.security.app-sandbox</key>
    <true/>
</dict>
</plist>
ENT

echo "=== 6. Signing ==="
codesign --force --entitlements "$APPEX_ENT" --sign - "$APPEX_DIR"
codesign --force --sign - "$APP_DIR"
rm -f "$APPEX_ENT"
bash "$ROOT_DIR/scripts/check_private.sh" "$APP_DIR"
echo "Built: $APP_DIR"
[ "${1:-}" = "--install" ] || exit 0

echo "=== 7. Installing to /Applications ==="
# The first versions were called PulseMac. Whatever is there stops first and then goes to the Trash; settings and ledger stay.
for old in PulseMac Meownitor; do
    app="/Applications/$old.app"
    [ -d "$app" ] || continue
    for ext in "$app"/Contents/PlugIns/*.appex; do
        [ -d "$ext" ] || continue
        id="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$ext/Contents/Info.plist")"
        pluginkit -e ignore -i "$id" || true
        pluginkit -r "$ext" || true
    done
    pkill -f "^$app/" || true
    for _ in 1 2 3 4 5 6 7 8 9 10; do pgrep -f "^$app/" >/dev/null || break; sleep 0.5; done
    if pgrep -f "^$app/" >/dev/null; then echo "$old is still running. Quit it and try again; nothing was replaced." >&2; exit 1; fi
    if ! mv "$app" "$HOME/.Trash/$old $(date +%Y%m%d-%H%M%S).app"; then
        echo "macOS did not let $old.app be moved to the Trash. Allow this terminal under Privacy & Security, App Management, and try again; $old.app is still in place." >&2; exit 1
    fi
    echo "In the Trash: $old.app"
done
cp -R "$APP_DIR" "/Applications/Meownitor.app"
# the copy just built would answer to the same name
pluginkit -r "$APP_DIR/Contents/PlugIns/MeownitorFinderSync.appex" || true
pluginkit -a "/Applications/Meownitor.app/Contents/PlugIns/MeownitorFinderSync.appex" || true
pluginkit -e use -i "app.meowpuut.meownitor.FinderSync" || true
cat <<'TEXT'
Installed: /Applications/Meownitor.app

macOS takes it for a new program. Grant again, as far as you want them (System Settings, Privacy & Security, or 提醒 in Meownitor):
  - System & App Protection Override (覆蓋系統與App防護; before macOS 27.3: Accessibility):
    shortcuts everywhere, menus of other programs. It lets Meownitor see and control the whole Mac.
  - Full Disk Access (完整磁碟): finding all that a program left behind
  - App Management (管理 App): uninstalling programs
  - Automation, Finder (自動化): asked when Finder windows are first read
  - Notifications (通知): asked at the first start
Also: open at login is to be switched on again, and the Finder extension if its button is missing.
Entries of PulseMac in these lists can be removed.
TEXT
