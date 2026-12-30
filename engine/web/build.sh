#!/bin/sh
# The engine for a browser: build/web (the wasm, its page, typefaces, word lists; /engine/ in dev, and what proof/same.html runs in),
# and from it ../public/app, which is what the site ships at /app (pack.mjs). The films and photos are Warren's own, under /kit.
#   FAST=1 while working on it: larger, nothing squeezed, and done in a fraction of the time. `npm run deploy` refuses such a build.
set -e
cd "$(dirname "$0")/.."; export PATH="$HOME/.cargo/bin:$PATH"
export WARREN_SOURCES="$(node web/sources.mjs)" # as they are now, not as they are when this is done
made="$(node web/sources.mjs --wasm)${FAST:+ fast}"; rm -f build/wasm.txt
[ -x target/tools/bin/wasm-bindgen ] || cargo install wasm-bindgen-cli --version 0.2.130 --locked --root target/tools --target-dir target/tools-build
how=${FAST:+fast}; how=${how:-web} # (everybody can download this: whose machine built it is nobody's business)
if [ -n "$FAST" ]; then cargo build -p warren-web --profile $how --target wasm32-unknown-unknown
else CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=." cargo build -p warren-web --profile $how --target wasm32-unknown-unknown; fi
mkdir -p build/web/fonts build/web/era
rm -rf build/web/words; cargo run -q --profile fast -p warren-web --example lists -- build/web/words # where Thai, Lao… break a line, one file a language
# (the names of 9,000 functions are a megabyte that only a developer reads)
target/tools/bin/wasm-bindgen --target web --no-typescript $([ -n "$FAST" ] || echo --remove-name-section --remove-producers-section) --out-dir build/web/pkg target/wasm32-unknown-unknown/$how/warren_web.wasm
echo "$made" > build/wasm.txt # (what this wasm was made from: pack.mjs can be run alone, and must not take an old one for a new one)
cp web/site/* house.json proof/same.txt proof/same.html web/proof/photo.html build/web/; cp eras/art/*.png eras/art/*.jpg build/web/era/
if [ -d songs ]; then mkdir -p build/web/song; cp songs/*.m4a build/web/song/; fi
for f in fonts/*.ttf; do case $f in */kosugi.ttf|*/hachi.ttf|*/yusei.ttf) [ "build/web/$f" -nt "$f" ] || python3 fonts/small.py "$f" "build/web/$f";; *) cp "$f" build/web/fonts/;; esac; done
node web/pack.mjs ${FAST:+--fast}
