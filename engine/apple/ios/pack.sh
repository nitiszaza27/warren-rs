#!/bin/sh
# What the app carries besides code. The films are the largest part of it.
set -e
cd "$(dirname "$0")/../.."; R="$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH"; K=../public/kit; mkdir -p "$R/fonts" "$R/worlds" "$R/photos" "$R/era" "$R/songs"
copy() { rsync -rt --size-only "$@"; }
# what a test build is to do (build.sh): which server, whose room, no sound
rm -f "$R/try.json"; if [ "$CONFIGURATION" = Debug ] && [ -n "$WARREN_URL" ]; then printf '{"WARREN_URL":"%s","WARREN_ROOM":"%s","WARREN_LANG":"%s","WARREN_MUTE":"1","WARREN_TRACE":"1"}' "$WARREN_URL" "${WARREN_ROOM:-Try}" "${WARREN_LANG:-th}" > "$R/try.json"; fi
# the page that carries sound between people. (Xcode starts this with a path of its own, which knows no node)
N=$(command -v node || ls -t /opt/homebrew/bin/node /usr/local/bin/node "$HOME"/.local/share/fnm/aliases/default/bin/node "$HOME"/.nvm/versions/node/*/bin/node 2>/dev/null | head -1); [ -n "$N" ] || { echo "error: node is needed for live/build.mjs"; exit 1; }
"$N" live/build.mjs "$R/live"
copy house.json "$R/"; copy fonts/*.ttf "$R/fonts/"; copy $K/pfp/*.jpg "$R/photos/"; copy eras/art/*.png eras/art/*.jpg "$R/era/"; copy songs/*.m4a "$R/songs/"
for w in tokyo-rain candles sunset-waves pine-fog milky-way snow-city rain-window campfire fireplace autumn-leaves palm-pink; do copy "$K/scenes/$w.mp4" "$K/scenes/$w.jpg" "$R/worlds/"; done
for w in metro-pop aero-sea; do copy "$K/scenes/$w.jpg" "$R/worlds/"; done
