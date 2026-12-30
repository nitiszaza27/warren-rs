#!/bin/sh
# The engine for whatever Xcode is building: a phone or a simulator. Called by the project; needs cargo.
set -e
cd "$(dirname "$0")/../.."; export PATH="$HOME/.cargo/bin:$PATH" IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-17.0}"
case "${PLATFORM_NAME:-iphonesimulator}" in iphoneos) T=aarch64-apple-ios;; *) T=aarch64-apple-ios-sim;; esac
# where something went wrong is written into the app, and with it the name of whoever built it: not in one that is handed out
[ "${ENGINE_PROFILE:-fast}" = release ] && export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=."
# cargo builds its own tools for this Mac: Xcode's settings for the phone are not for them
env -u SDKROOT -u LIBRARY_PATH -u CPATH cargo build --profile "${ENGINE_PROFILE:-fast}" -p warren-apple --target $T
mkdir -p target; touch target/ios-is-built
