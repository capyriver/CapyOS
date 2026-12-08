"""Build nb-port/res/res.o: a COFF object with the .rsrc section of 3.13's res.rc (icon 1, manifest 1, version info).
No windres is available with the GNU Rust toolchain, so the resource tree is written directly (what cvtres would emit)."""
import struct, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / 'nb' / 'src'
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / 'nb-port' / 'res' / 'res.o'
DESC = sys.argv[2] if len(sys.argv) > 2 else 'CapyOS'
ORIG = sys.argv[3] if len(sys.argv) > 3 else 'CapyOS.exe'
VER = tuple(int(x) for x in (sys.argv[4] if len(sys.argv) > 4 else '4.0.0.0').split('.')); VERS = '.'.join(map(str, VER[:3]))

RT_ICON, RT_GROUP_ICON, RT_VERSION, RT_MANIFEST = 3, 14, 16, 24
LANG = 0x0419

def icon_resources(path):
    d = path.read_bytes(); _, typ, n = struct.unpack_from('<HHH', d, 0); assert typ == 1
    icons, grp = [], struct.pack('<HHH', 0, 1, n)
    for i in range(n):
        w, h, cc, r, planes, bpp, size, off = struct.unpack_from('<BBBBHHII', d, 6 + 16 * i)
        icons.append((i + 1, d[off:off + size]))
        grp += struct.pack('<BBBBHHIH', w, h, cc, r, planes, bpp, size, i + 1)
    return icons, grp

def ver_block(key, value=b'', vtype=1, children=b''):
    k = (key + '\0').encode('utf-16-le')
    hdr_len = 6 + len(k); pad1 = (4 - hdr_len % 4) % 4
    vlen = len(value) // 2 if vtype == 1 else len(value)
    body = k + b'\0' * pad1 + value
    pad2 = (4 - (6 + len(body)) % 4) % 4
    body += b'\0' * pad2 + children
    return struct.pack('<HHH', 6 + len(body), vlen, vtype) + body

def version_info():
    def s(k, v): return ver_block(k, (v + '\0').encode('utf-16-le'), 1)
    strs = b''.join([s('CompanyName', 'Jhon'), s('FileDescription', DESC), s('LegalCopyright', '© 2026 Jhon. All rights reserved.'), s('ProductName', 'CapyOS'),
                     s('FileVersion', VERS), s('OriginalFilename', ORIG), s('InternalName', ORIG[:-4]), s('ProductVersion', VERS)])
    table = ver_block('041904B0', b'', 1, strs)
    sfi = ver_block('StringFileInfo', b'', 1, table)
    vfi = ver_block('VarFileInfo', b'', 1, ver_block('Translation', struct.pack('<HH', 0x0419, 1200), 0))
    ms = (VER[0] << 16) | VER[1]; ls = (VER[2] << 16) | VER[3]
    ffi = struct.pack('<13I', 0xFEEF04BD, 0x00010000, ms, ls, ms, ls, 0x3F, 0, 0x40004, 1, 0, 0, 0)
    return ver_block('VS_VERSION_INFO', ffi, 0, sfi + vfi)

icons, grp = icon_resources(SRC / 'app.ico')
manifest = (SRC / 'app.manifest').read_bytes()
res = {RT_ICON: icons, RT_GROUP_ICON: [(1, grp)], RT_MANIFEST: [(1, manifest)], RT_VERSION: [(1, version_info())]}

# resource directory: type -> id -> language -> data entry
types = sorted(res)
dirs = bytearray(); entries_fix = []
def dir_hdr(n): return struct.pack('<IIHHHH', 0, 0, 0, 0, 0, n)
# layout: root dir, type dirs, name dirs, data entries, data
root_size = 16 + 8 * len(types)
type_dirs = []; off = root_size
for t in types: type_dirs.append(off); off += 16 + 8 * len(res[t])
name_dirs = {}
for t in types:
    for (i, _) in res[t]: name_dirs[(t, i)] = off; off += 16 + 8
data_entries = {}
for t in types:
    for (i, _) in res[t]: data_entries[(t, i)] = off; off += 16
data_off = {}
for t in types:
    for (i, d) in res[t]: off = (off + 7) & ~7; data_off[(t, i)] = off; off += len(d)
total = off
buf = bytearray(total)
struct.pack_into('<IIHHHH', buf, 0, 0, 0, 0, 0, 0, len(types))
for k, t in enumerate(types): struct.pack_into('<II', buf, 16 + 8 * k, t, 0x80000000 | type_dirs[k])
for k, t in enumerate(types):
    o = type_dirs[k]; struct.pack_into('<IIHHHH', buf, o, 0, 0, 0, 0, 0, len(res[t]))
    for j, (i, _) in enumerate(res[t]): struct.pack_into('<II', buf, o + 16 + 8 * j, i, 0x80000000 | name_dirs[(t, i)])
    for (i, d) in res[t]:
        o2 = name_dirs[(t, i)]; struct.pack_into('<IIHHHH', buf, o2, 0, 0, 0, 0, 0, 1); struct.pack_into('<II', buf, o2 + 16, LANG, data_entries[(t, i)])
        de = data_entries[(t, i)]; struct.pack_into('<IIII', buf, de, data_off[(t, i)], len(d), 0, 0); entries_fix.append(de)
        buf[data_off[(t, i)]:data_off[(t, i)] + len(d)] = d

# COFF: header, one section .rsrc, relocations (ADDR32NB to the section symbol), symbol table, string table
nrel = len(entries_fix); sec_off = 20 + 40; rel_off = sec_off + total; sym_off = rel_off + 10 * nrel
hdr = struct.pack('<HHIIIHH', 0x8664, 1, 0, sym_off, 1, 0, 0)
sec = struct.pack('<8sIIIIIIHHI', b'.rsrc', 0, 0, total, sec_off, rel_off, 0, nrel, 0, 0x40000040)
rels = b''.join(struct.pack('<IIH', de, 0, 3) for de in entries_fix)  # IMAGE_REL_AMD64_ADDR32NB
sym = struct.pack('<8sIhHBB', b'.rsrc', 0, 1, 0, 3, 0)  # static section symbol
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_bytes(hdr + sec + bytes(buf) + rels + sym + struct.pack('<I', 4))
print('res.o', OUT.stat().st_size, 'bytes,', len(icons), 'icons')
