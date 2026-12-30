"""Whose typefaces these are and under what terms, read from the files themselves: python3 fonts/licences.py > fonts/licences.json"""
import json, pathlib, struct

def names(d):
    """The words a typeface says about itself, by number; English first."""
    at = next(struct.unpack_from('>I', d, 20 + i * 16)[0] for i in range(struct.unpack_from('>H', d, 4)[0]) if d[12 + i * 16:16 + i * 16] == b'name')
    n, words = struct.unpack_from('>HH', d, at + 2); out = {}
    for i in range(n):
        where, _, tongue, k, size, off = struct.unpack_from('>6H', d, at + 6 + i * 12); t = d[at + words + off:at + words + off + size].decode('utf-16-be' if where != 1 else 'mac_roman', 'replace').strip().replace('\r\n', '\n').replace('\r', '\n')
        if t and (k not in out or tongue == 0x409): out[k] = t
    return out

out = {}
for f in sorted(pathlib.Path(__file__).parent.glob('*.ttf')):
    n = names(f.read_bytes()); low = (n.get(13, '') + ' ' + n.get(14, '')).lower()
    kind = 'OFL-1.1' if 'open font license' in low or 'sil.org/ofl' in low or 'openfontlicense' in low else 'Apache-2.0' if 'apache' in low else ''
    e = out.setdefault(n.get(16) or n.get(1) or f.stem, {'by': n.get(0, ''), 'licence': kind, 'terms': n.get(13, ''), 'url': n.get(14, ''), 'files': []}); e['files'].append(f.stem)
# these two say it elsewhere: Google Fonts keeps Monoton's OFL.txt beside it; DejaVu's own terms are in `terms`
out['Monoton'] |= {'licence': 'OFL-1.1', 'by': 'Copyright (c) 2011 by vernon adams (vern@newtypography.co.uk), with Reserved Font Names "Monoton"', 'url': 'https://github.com/google/fonts/tree/main/ofl/monoton'}
out['DejaVu Sans']['licence'] = 'Bitstream-Vera'
print(json.dumps(out, ensure_ascii=False, indent=1))
