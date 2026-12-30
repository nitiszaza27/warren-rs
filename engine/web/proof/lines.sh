#!/bin/sh
# Do lines break in a browser where they break in an app? sh web/proof/lines.sh, then open http://localhost:5181/lines.html (needs web/build.sh once)
set -e; cd "$(dirname "$0")/../.."; export PATH="$HOME/.cargo/bin:$PATH"; O=build/lines; mkdir -p $O
cargo build -p warren-web --profile fast --features proof --target wasm32-unknown-unknown; target/tools/bin/wasm-bindgen --target web --no-typescript --out-dir $O/pkg target/wasm32-unknown-unknown/fast/warren_web.wasm
rm -rf $O/words; cp -R build/web/fonts build/web/words web/proof/lines.html web/proof/lines.json $O/; cargo run -q --profile fast -p warren-web --example lines -- $O/fonts > $O/lines.app.json
[ -n "$NOSERVE" ] || python3 -m http.server --bind 127.0.0.1 --directory $O "${PORT:-5181}"
