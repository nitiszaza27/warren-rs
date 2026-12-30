"""A thinner cut of a typeface we have in two weights: python3 -I fonts/thin.py <400.ttf> <700.ttf> <weight> <out.ttf>

Both files come from one drawing, so every glyph has the same points in the same order in each. What a point does on its way from 400 to
700 it does the other way round below 400. Letters, widths and the tables that put Thai marks on their consonants are the 400's.
thai-200.ttf (the 2011 page) is made like this out of Noto Sans Thai; a real Light from Google Fonts is on the list of wishes."""
import struct, sys, pathlib
a, b, weight, out = sys.argv[1:]; k = (float(weight) - 400) / 300
class Font:
    def __init__(s, path):
        s.d = open(path, 'rb').read(); s.t = {s.d[12 + i * 16:16 + i * 16]: struct.unpack_from('>II', s.d, 20 + i * 16) for i in range(struct.unpack_from('>H', s.d, 4)[0])}
        s.n = struct.unpack_from('>H', s.cut(b'maxp'), 4)[0]; long = struct.unpack_from('>h', s.cut(b'head'), 50)[0]; l = s.cut(b'loca')
        s.loca = [struct.unpack_from('>I', l, i * 4)[0] if long else struct.unpack_from('>H', l, i * 2)[0] * 2 for i in range(s.n + 1)]; s.glyf = s.cut(b'glyf')
        s.wide = struct.unpack_from('>H', s.cut(b'hhea'), 34)[0]; m = s.cut(b'hmtx')
        s.hmtx = [struct.unpack_from('>Hh', m, i * 4) if i < s.wide else (struct.unpack_from('>H', m, (s.wide - 1) * 4)[0], struct.unpack_from('>h', m, s.wide * 4 + (i - s.wide) * 2)[0]) for i in range(s.n)]
    def cut(s, t): return s.d[s.t[t][0]:s.t[t][0] + s.t[t][1]]
    def glyph(s, g):
        x = s.glyf[s.loca[g]:s.loca[g + 1]]
        if len(x) < 10: return None
        n = struct.unpack_from('>h', x)[0]
        if n < 0:
            parts, p = [], 10
            while True:
                f, part = struct.unpack_from('>HH', x, p); p += 4; two = f & 1; at = struct.unpack_from('>hh' if two else '>bb', x, p); p += 4 if two else 2; m = 2 if f & 8 else 4 if f & 0x40 else 8 if f & 0x80 else 0; parts.append((f, part, at, x[p:p + m])); p += m
                if not f & 0x20: return ('parts', parts)
        ends = list(struct.unpack_from(f'>{n}H', x, 10)); p = 10 + n * 2; p += 2 + struct.unpack_from('>H', x, p)[0]; many = ends[-1] + 1; flags = []
        while len(flags) < many:
            f = x[p]; p += 1; flags.append(f)
            if f & 8: flags += [f] * x[p]; p += 1
        xy = []
        for short, same in ((2, 16), (4, 32)):
            v, o = 0, []
            for f in flags[:many]:
                if f & short: v += x[p] if f & same else -x[p]; p += 1
                elif not f & same: v += struct.unpack_from('>h', x, p)[0]; p += 2
                o.append(v)
            xy.append(o)
        return ('lines', ends, [f & 1 for f in flags[:many]], xy[0], xy[1])
A, B = Font(a), Font(b); assert A.n == B.n
mix = lambda p, q: round(p + (q - p) * k)
made, boxes, odd = {}, {}, 0
def box(g):
    """(the outline is what is known: a glyph made of others is as large as they are)"""
    if g in boxes: return boxes[g]
    v = made[g]
    if v is None: boxes[g] = None; return None
    if v[0] == 'lines': boxes[g] = (min(v[3]), min(v[4]), max(v[3]), max(v[4])) if v[3] else None; return boxes[g]
    all = []
    for f, part, at, m in v[1]:
        q = box(part)
        if q: all.append((q[0] + at[0], q[1] + at[1], q[2] + at[0], q[3] + at[1]))
    boxes[g] = tuple(fn(z[i] for z in all) for i, fn in enumerate((min, min, max, max))) if all else None; return boxes[g]
for g in range(A.n):
    p, q = A.glyph(g), B.glyph(g)
    if p and q and p[0] == q[0] == 'lines' and p[1] == q[1] and p[2] == q[2]: made[g] = ('lines', p[1], p[2], [mix(*v) for v in zip(p[3], q[3])], [mix(*v) for v in zip(p[4], q[4])])
    elif p and q and p[0] == q[0] == 'parts' and [v[1] for v in p[1]] == [v[1] for v in q[1]]: made[g] = ('parts', [(f, i, (mix(at[0], w[2][0]), mix(at[1], w[2][1])) if f & 2 else at, m) for (f, i, at, m), w in zip(p[1], q[1])])
    else: made[g] = p; odd += p is not None
body, loca = bytearray(), [0]
for g in range(A.n):
    v, q = made[g], box(g)
    if v and q:
        body += struct.pack('>hhhhh', len(v[1]) if v[0] == 'lines' else -1, *q)
        if v[0] == 'lines':
            body += struct.pack(f'>{len(v[1])}H', *v[1]) + b'\0\0' + bytes(v[2])
            for o in (v[3], v[4]): body += struct.pack(f'>{len(o)}h', *[c - (o[i - 1] if i else 0) for i, c in enumerate(o)])
        else:
            for n, (f, i, at, m) in enumerate(v[1]): body += struct.pack('>HHhh', (f | 1) & ~0x100 & ~0x20 | (0x20 if n < len(v[1]) - 1 else 0), i, *at) + m
        body += b'\0' * (-len(body) % 4)
    loca.append(len(body))
hm = b''.join(struct.pack('>Hh', max(0, mix(A.hmtx[g][0], B.hmtx[g][0])), (box(g) or (0,))[0]) for g in range(A.n))
new = {t: A.cut(t) for t in A.t if t not in (b'fpgm', b'prep', b'cvt ', b'gasp', b'DSIG', b'hdmx', b'STAT')}
head = bytearray(new[b'head']); struct.pack_into('>I', head, 8, 0); struct.pack_into('>h', head, 50, 1); hhea = bytearray(new[b'hhea']); struct.pack_into('>H', hhea, 34, A.n); os2 = bytearray(new[b'OS/2']); struct.pack_into('>H', os2, 4, int(weight))
new |= {b'glyf': bytes(body), b'loca': struct.pack(f'>{A.n + 1}I', *loca), b'hmtx': hm, b'hhea': bytes(hhea), b'head': bytes(head), b'OS/2': bytes(os2)}
add = lambda x: sum(struct.unpack(f'>{(len(x) + 3) // 4}I', x + b'\0' * (-len(x) % 4))) & 0xFFFFFFFF
n = len(new); e = 1
while e * 2 <= n: e *= 2
first = struct.pack('>IHHHH', 0x10000, n, e * 16, e.bit_length() - 1, n * 16 - e * 16); pos = 12 + n * 16; rows, rest = b'', b''
for t in sorted(new): rows += struct.pack('>4sIII', t, add(new[t]), pos + len(rest), len(new[t])); rest += new[t] + b'\0' * (-len(new[t]) % 4)
o = bytearray(first + rows + rest); h = pos + rest.index(bytes(head)); struct.pack_into('>I', o, h + 8, (0xB1B0AFBA - add(bytes(o))) & 0xFFFFFFFF)
open(out, 'wb').write(o); print(pathlib.Path(out).name, len(o), 'bytes,', A.n, 'glyphs,', odd, 'not the same in both')
