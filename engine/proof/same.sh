#!/bin/sh
# Is it the same picture everywhere? The whole app through the steps in same.txt, painted by the Mac app (Swift), by Rust alone
# (no window at all), by the Windows app (here, in a window on Metal, without its three buttons) and inside an iPhone simulator, then
# compared pixel by pixel with the Mac app's. Pictures from a real Windows machine (windows/proof.mjs there) go in <out>/pc.
# One number is meant to be bad: iphone/phone-page, about half. A narrow window on a Mac keeps 44 points at its top for its three buttons
# (clear.rs, `brow_high`), a phone has none; moved up by that much the two are the same.
#   sh proof/same.sh <out> [simulator id]      then the browser: http://localhost:5170/engine/same.html (after web/build.sh)
set -e
cd "$(dirname "$0")/.."; export PATH="$HOME/.cargo/bin:$PATH"; O=$1; SIM=$2; NOW=1798044480000; ROOT=$PWD; mkdir -p "$O/mac" "$O/rust" "$O/windows" "$O/iphone" build/web/same
cargo build -q --profile fast -p warren-host --example shots; cargo build -q --profile fast -p warren-windows
[ -z "$SIM" ] || cargo build -q --profile fast -p warren-host --example shots --target aarch64-apple-ios-sim
grep -v '^#' proof/same.txt | { while IFS='|' read -r run w h lang dark steps; do
  mac=$(echo "$steps" | sed -E "s#shot ([a-z0-9-]+)#wait 2.2;shot $O/mac/\1.png#g"); touches=$(echo "$steps" | sed -E 's/shot /shot:/g; s/key //g; s/click ([0-9]+) ([0-9]+)/\1,\2/g' | tr ';' ' ')
  rm -rf "$O/home-$run"; mkdir -p "$O/home-$run"
  WARREN_HOME="$O/home-$run" WARREN_NOW=$NOW WARREN_LANG=$lang WARREN_DARK=$dark WARREN_SIZE=${w}x$h WARREN_URL=http://localhost:9 WARREN_DRIVE="wait 2;$mac;quit" build/Warren.app/Contents/MacOS/Warren > "$O/mac-$run.txt" 2>&1 < /dev/null &
  # shellcheck disable=SC2086
  WARREN_LANG=$lang DARK=$dark target/fast/examples/shots "$O/rust" "$w" "$h" "end-$run" $touches > "$O/rust-$run.txt" 2>&1 < /dev/null &
  # shellcheck disable=SC2086
  [ -z "$SIM" ] || SIMCTL_CHILD_ROOT=$ROOT SIMCTL_CHILD_WARREN_LANG=$lang SIMCTL_CHILD_DARK=$dark xcrun simctl spawn "$SIM" "$ROOT/target/aarch64-apple-ios-sim/fast/examples/shots" "$O/iphone" "$w" "$h" "end-$run" $touches > "$O/iphone-$run.txt" 2>&1 < /dev/null &
done; wait; }
node windows/proof.mjs "$O/windows" > "$O/windows.txt" || cat "$O/windows.txt"
for p in "$O"/mac/*.png "$O"/windows/*.png "$O"/pc/*.png; do [ ! -f "$p" ] || ffmpeg -v error -y -i "$p" -f rawvideo -pix_fmt rgba "${p%.png}.rgba" < /dev/null; done; cp "$O"/mac/*.rgba build/web/same/
for s in rust windows pc iphone; do echo "== $s against the Mac app"; { for p in "$O"/mac/*.rgba; do n=$(basename "$p"); case $n in phone*) w=780;; *) w=2940;; esac; [ ! -f "$O/$s/$n" ] || node proof/compare.mjs $w "$p" "$O/$s/$n" & done; wait; } | sort; done
