"""The Japanese typefaces for the browser: python3 fonts/small.py <in.ttf> <out.ttf>

Each is 3 to 4 MB, nearly all of it kanji. This keeps the outlines of everything else, and of the kanji on our own pages (the sample
house and the eras). Glyphs keep their numbers and widths, so a line is exactly as long as with the whole file. A kanji left out
leaves the font's list of letters too: the browser then draws it (`Type.known`)."""
import json, struct, sys, pathlib
here = pathlib.Path(__file__).parent.parent
d = open(sys.argv[1], 'rb').read()
U = lambda f, o: struct.unpack_from('>' + f, d, o)
T = {d[12 + i * 16:16 + i * 16]: U('II', 20 + i * 16) for i in range(U('H', 4)[0])}
def cut(t): return d[T[t][0]:T[t][0] + T[t][1]]

pages = [here / 'house.json', *sorted((here / 'eras').glob('*.json'))]
used = {ord(c) for p in pages for c in json.dumps(json.loads(p.read_text()), ensure_ascii=False)}
kanji = lambda c: 0x3400 <= c <= 0x9FFF or 0xF900 <= c <= 0xFAFF or c >= 0x20000

# which letter is which glyph
o = T[b'cmap'][0]; letters = {}
for i in range(U('H', o + 2)[0]):
    q = o + U('I', o + 8 + i * 8)[0]; kind = U('H', q)[0]
    if kind == 12:
        for g in range(U('I', q + 12)[0]):
            a, b, n = U('III', q + 16 + g * 12); letters.update({c: n + c - a for c in range(a, b + 1)})
    elif kind == 4:
        n = U('H', q + 6)[0] // 2; end, start, delta, off = (q + 14, q + 16 + n * 2, q + 16 + n * 4, q + 16 + n * 6)
        for g in range(n):
            e, s, dl, r = (U('H', x + g * 2)[0] for x in (end, start, delta, off))
            for c in range(s, e + 1):
                if c == 0xFFFF: continue
                v = (c + dl) & 0xFFFF if r == 0 else U('H', off + g * 2 + r + (c - s) * 2)[0]
                if r and v: v = (v + dl) & 0xFFFF
                if v: letters.setdefault(c, v)
letters = {c: g for c, g in letters.items() if not kanji(c) or c in used}

# their outlines, and the parts those are put together from
long = U('h', T[b'head'][0] + 50)[0]; n = U('H', T[b'maxp'][0] + 4)[0]
loca = [U('I', T[b'loca'][0] + i * 4)[0] if long else U('H', T[b'loca'][0] + i * 2)[0] * 2 for i in range(n + 1)]
glyf = cut(b'glyf'); keep, todo = set(), [0, *letters.values()]
while todo:
    g = todo.pop()
    if g in keep: continue
    keep.add(g); x = glyf[loca[g]:loca[g + 1]]
    if len(x) < 10 or struct.unpack_from('>h', x)[0] >= 0: continue
    p = 10
    while True:
        f, part = struct.unpack_from('>HH', x, p); todo.append(part)
        p += 4 + (4 if f & 1 else 2) + (2 if f & 8 else 4 if f & 0x40 else 8 if f & 0x80 else 0)
        if not f & 0x20: break
body, at = bytearray(), [0]
for g in range(n):
    if g in keep: body += glyf[loca[g]:loca[g + 1]]; body += b'\0' * (-len(body) % 4)
    at.append(len(body))
runs = []
for c in sorted(letters):
    if runs and c == runs[-1][1] + 1 and letters[c] == runs[-1][2] + c - runs[-1][0]: runs[-1][1] = c
    else: runs.append([c, c, letters[c]])
table = struct.pack('>HHIII', 12, 0, 16 + 12 * len(runs), 0, len(runs)) + b''.join(struct.pack('>III', *r) for r in runs)
new = {t: cut(t) for t in T if t not in (b'vhea', b'vmtx')}
head = bytearray(new[b'head']); struct.pack_into('>I', head, 8, 0); struct.pack_into('>h', head, 50, 1)
new |= {b'cmap': struct.pack('>HHHHI', 0, 1, 3, 10, 12) + table, b'glyf': bytes(body), b'loca': struct.pack(f'>{n + 1}I', *at), b'head': bytes(head), b'post': struct.pack('>I', 0x30000) + new[b'post'][4:32]}
add = lambda b: sum(struct.unpack(f'>{(len(b) + 3) // 4}I', b + b'\0' * (-len(b) % 4))) & 0xFFFFFFFF
k = len(new); e = 1
while e * 2 <= k: e *= 2
first = struct.pack('>IHHHH', 0x10000, k, e * 16, e.bit_length() - 1, k * 16 - e * 16); pos = 12 + k * 16; rows, rest = b'', b''
for t in sorted(new): rows += struct.pack('>4sIII', t, add(new[t]), pos + len(rest), len(new[t])); rest += new[t] + b'\0' * (-len(new[t]) % 4)
out = bytearray(first + rows + rest); h = pos + rest.index(bytes(head)); struct.pack_into('>I', out, h + 8, (0xB1B0AFBA - add(bytes(out))) & 0xFFFFFFFF)
open(sys.argv[2], 'wb').write(out); print(pathlib.Path(sys.argv[2]).name, len(d), '->', len(out), 'bytes,', len(letters), 'letters')
