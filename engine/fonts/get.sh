#!/bin/bash
# The engine's typefaces, all open licence (SIL OFL / Apache 2.0), from Google Fonts: the ones Warren's pages already use.
# Letters are drawn by the engine from these files, so a word is the same shape on every machine.
cd "$(dirname "$0")"
get() { # file family weight (a weight as Google writes it: "1,400" is a slanted 400)
  local url; url=$(curl -sf --get "https://fonts.googleapis.com/css2" --data-urlencode "family=$2:$([[ $3 == *,* ]] && echo ital,)wght@$3" -A 'WarrenBot/1.0' | grep -o 'https://[^)]*' | head -1); [ -n "$url" ] && curl -sf "$url" -o "$1.ttf" && echo "$1 $(wc -c < "$1.ttf")" || echo "MISSING $1"; }
export -f get
# The second half is what the eras are written in: open faces of the same widths as the ones Windows had.
xargs -P 6 -L 1 bash -c 'get "$0" "$1" "$2"' <<L
inter-400 "Inter" 400
inter-700 "Inter" 700
thai-400 "Noto Sans Thai" 400
thai-700 "Noto Sans Thai" 700
pirata "Pirata One" 400
unifraktur "UnifrakturCook" 700
greatvibes "Great Vibes" 400
sniglet "Sniglet" 800
bodoni "Bodoni Moda" 700
anton "Anton" 400
monoton "Monoton" 400
marker "Permanent Marker" 400
silkscreen "Silkscreen" 400
kanit "Kanit" 700
charm "Charm" 700
chonburi "Chonburi" 400
itim "Itim" 400
inter-300 "Inter" 300
tinos-400 "Tinos" 400
tinos-700 "Tinos" 700
tinos-400i "Tinos" 1,400
tinos-700i "Tinos" 1,700
arimo-400 "Arimo" 400
arimo-700 "Arimo" 700
cousine-700 "Cousine" 700
comic-400 "Comic Relief" 400
comic-700 "Comic Relief" 700
gelasio-400i "Gelasio" 1,400
sarabun "Sarabun" 400
sarabun-700 "Sarabun" 700
kosugi "Kosugi Maru" 400
hachi "Hachi Maru Pop" 400
yusei "Yusei Magic" 400
mali "Mali" 600
michroma "Michroma" 400
creepster "Creepster" 400
nosifer "Nosifer" 400
pacifico "Pacifico" 400
bungee "Bungee" 400
orbitron "Orbitron" 700
fredoka "Fredoka" 600
glitch "Rubik Glitch" 400
press "Press Start 2P" 400
elite "Special Elite" 400
playfair "Playfair Display" 600
L
# DejaVu is not on Google Fonts: the letters of Verdana and Tahoma, hinted by hand for screens without smoothing
t=$(mktemp -d) && (cd "$t" && npm pack --silent dejavu-fonts-ttf@2.37.3 >/dev/null && tar xzf dejavu-fonts-ttf-2.37.3.tgz) && for p in dejavu-400:DejaVuSans dejavu-700:DejaVuSans-Bold dejacond-400:DejaVuSansCondensed dejacond-700:DejaVuSansCondensed-Bold; do
  cp "$t/package/ttf/${p#*:}.ttf" "${p%%:*}.ttf" && echo "${p%%:*} $(wc -c < "${p%%:*}.ttf")" || echo "MISSING ${p%%:*}"; done
# the thin one is not fetched: it is worked out from the two weights there are
[ -f thai-400.ttf ] && [ -f thai-700.ttf ] && python3 -I thin.py thai-400.ttf thai-700.ttf 200 thai-200.ttf
