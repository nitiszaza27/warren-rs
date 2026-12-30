#!/bin/sh
# Builds the iPhone app: build/ios/Warren.app for a simulator. DEVICE=1 for a phone (arm64, not signed), RELEASE=1 for the one to hand
# out, ARCHIVE=1 an archive of that one (not signed: Xcode signs it when it goes to the App Store, with whoever's account it is).
#   sh apple/ios/build.sh && xcrun simctl install <simulator> build/ios/Warren.app
# WARREN_URL=http://localhost:5170 WARREN_ROOM=<name>: for trying it out against a server on this Mac, in a room of its own, without sound.
set -e
cd "$(dirname "$0")"; OUT=../../build/ios; mkdir -p "$OUT"; xcodegen -q
T=; [ -n "$WARREN_URL" ] && T="WARREN_URL=$WARREN_URL WARREN_ROOM=${WARREN_ROOM:-Try} WARREN_LANG=${WARREN_LANG:-th}"
C=Debug; [ -n "$RELEASE$ARCHIVE" ] && C=Release
S=iphonesimulator; SIGN="CODE_SIGN_IDENTITY=- CODE_SIGNING_REQUIRED=NO"; [ -n "$DEVICE$ARCHIVE" ] && { S=iphoneos; SIGN="CODE_SIGNING_ALLOWED=NO"; }
# shellcheck disable=SC2086
if [ -n "$ARCHIVE" ]; then xcodebuild -quiet -project Warren.xcodeproj -scheme Warren -configuration $C -destination 'generic/platform=iOS' -archivePath "$OUT/Warren.xcarchive" -derivedDataPath "$OUT/work" $SIGN archive; du -sh "$OUT/Warren.xcarchive/Products/Applications/Warren.app"; exit; fi
# shellcheck disable=SC2086
xcodebuild -quiet -project Warren.xcodeproj -scheme Warren -configuration $C -sdk $S -arch arm64 -derivedDataPath "$OUT/work" $SIGN $T build
[ -n "$DEVICE" ] && A=Warren-phone.app || A=Warren.app; rm -rf "${OUT:?}/$A"; cp -cR "$OUT/work/Build/Products/$C-$S/Warren.app" "$OUT/$A"; du -sh "$OUT/$A"
