#!/bin/sh
# Builds build/Warren.app: the engine (Rust), the shell (Swift), the films, photos, pages and fonts. RELEASE=1 for the one to hand out.
set -e
cd "$(dirname "$0")/../.."; export PATH="$HOME/.cargo/bin:$PATH" MACOSX_DEPLOYMENT_TARGET=14.0
[ -n "$RELEASE" ] && { P=release; O=-O; } || { P=fast; O=-Onone; }
# where something went wrong is written into the app, and with it the name of whoever built it: not in one that is handed out
[ -n "$RELEASE" ] && export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=."
cargo build --profile $P -p warren-apple
A=build/Warren.app/Contents; mkdir -p "$A/MacOS" "$A/Resources/fonts" "$A/Resources/worlds" "$A/Resources/photos" "$A/Resources/era" "$A/Resources/songs"
swiftc $O -swift-version 5 -target arm64-apple-macos14.0 -import-objc-header apple/shell/warren.h apple/shell/*.swift apple/mac/*.swift \
  -L target/$P -lwarren_apple -framework AppKit -framework AVFoundation -framework Metal -framework QuartzCore -framework CoreText -framework WebKit -framework Security -framework UserNotifications -o "$A/MacOS/Warren"
cp house.json "$A/Resources/"; cp fonts/*.ttf "$A/Resources/fonts/"; cp ../public/kit/pfp/*.jpg "$A/Resources/photos/"; cp eras/art/*.png eras/art/*.jpg "$A/Resources/era/"; cp songs/*.m4a "$A/Resources/songs/"
# the page that carries sound between people
node live/build.mjs "$A/Resources/live"
for w in tokyo-rain candles sunset-waves pine-fog milky-way snow-city rain-window campfire fireplace autumn-leaves palm-pink; do cp -n "../public/kit/scenes/$w.mp4" "../public/kit/scenes/$w.jpg" "$A/Resources/worlds/" || true; done
for w in metro-pop aero-sea; do cp -n "../public/kit/scenes/$w.jpg" "$A/Resources/worlds/" || true; done
[ -f "$A/Resources/Warren.icns" ] || { I=$(mktemp -d)/w.iconset; mkdir "$I"; S="$(ls ../ios/App/App/Assets.xcassets/AppIcon.appiconset/*.png ../public/icon*.png 2>/dev/null | head -1)"; [ -n "$S" ] && { for n in 16 32 128 256 512; do sips -z $n $n "$S" --out "$I/icon_${n}x$n.png" >/dev/null; sips -z $((n*2)) $((n*2)) "$S" --out "$I/icon_${n}x$n@2x.png" >/dev/null; done; iconutil -c icns "$I" -o "$A/Resources/Warren.icns"; }; }
cat > "$A/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleExecutable</key><string>Warren</string><key>CFBundleIdentifier</key><string>net.watsocial.warren.mac</string><key>CFBundleName</key><string>Warren</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>0.1</string><key>CFBundleVersion</key><string>1</string><key>CFBundleIconFile</key><string>Warren</string><key>LSMinimumSystemVersion</key><string>14.0</string><key>NSHighResolutionCapable</key><true/><key>ATSApplicationFontsPath</key><string>fonts</string><key>NSMicrophoneUsageDescription</key><string>Whoever you are talking with hears you while you talk. The mic is off whenever you turn it off or leave.</string><key>NSCameraUsageDescription</key><string>Whoever you are talking with sees you while your camera is on. It is off until you turn it on.</string><key>CFBundleDevelopmentRegion</key><string>en</string><key>CFBundleLocalizations</key><array><string>th</string><string>en</string></array><key>CFBundleAllowMixedLocalizations</key><true/><key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict><key>NSPrincipalClass</key><string>NSApplication</string></dict></plist>
P
# why the microphone and the camera are asked for, in Thai too: what the system shows is written like this
mkdir -p "$A/Resources/th.lproj" "$A/Resources/en.lproj"; grep -E "NSMicrophone|NSCamera" apple/ios/App/th.lproj/InfoPlist.strings > "$A/Resources/th.lproj/InfoPlist.strings"; grep -E "NSMicrophone|NSCamera" apple/ios/App/en.lproj/InfoPlist.strings > "$A/Resources/en.lproj/InfoPlist.strings"
[ -n "$RELEASE" ] && strip -S -x "$A/MacOS/Warren"
codesign --force --sign - build/Warren.app
du -sh build/Warren.app
