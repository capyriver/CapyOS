"""Cut Pro features out of the Free build: put #[cfg(feature = "pro")] on each listed function and write inert
stand-ins with the same signature into stub_pro.rs (#[cfg(not(feature = "pro"))])."""
import re, sys
from pathlib import Path
SRC = Path(sys.argv[1])
NAMES = sys.argv[2].split(',')
stubs = []
for f in sorted(SRC.glob('*.rs')):
    if f.name.startswith('stub_') or f.name == 'strings.rs': continue
    s = f.read_text(encoding='utf-8'); changed = False
    for n in NAMES:
        m = re.search(r'^(pub (?:unsafe )?fn ' + re.escape(n) + r'\b[^{]*)\{', s, re.M)
        if not m: continue
        start = m.start()
        prev = s[max(0, start - 30):start]
        if 'feature = "pro"' in prev:
            sig = m.group(1).strip()
        else:
            s = s[:start] + '#[cfg(feature = "pro")] ' + s[start:]; changed = True; sig = m.group(1).strip()
        ret = re.search(r'->\s*(.+)$', sig)
        body = '{}'
        if ret:
            t = ret.group(1).strip()
            body = {'bool': '{ false }', 'i32': '{ 0 }', 'u32': '{ 0 }', 'f32': '{ 0.0 }', 'u64': '{ 0 }', 'usize': '{ 0 }'}.get(t, '{ Default::default() }')
            if t.startswith('*mut'): body = '{ null_mut() }'
            if t.startswith('*const'): body = '{ null() }'
        stubs.append(sig + ' ' + body)
    if changed: f.write_text(s, encoding='utf-8')
found = {re.search(r'fn (\w+)', x).group(1) for x in stubs}
print('missing:', [n for n in NAMES if n not in found])
out = SRC / 'stub_pro.rs'
old = out.read_text(encoding='utf-8') if out.exists() else '// Free build: the Pro features (translation, spell check, clipboard history, screen recording, search, window list)\n// are NOT compiled into this executable. Inert stand-ins with the same names keep the shared code linking.\n'
have = set(re.findall(r'fn (\w+)', old))
add = [x for x in stubs if re.search(r'fn (\w+)', x).group(1) not in have]
out.write_text(old + ''.join(x + '\n' for x in add), encoding='utf-8')
print('stubs added:', len(add))
