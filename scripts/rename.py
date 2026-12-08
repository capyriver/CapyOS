"""NotchBar -> IslandBar everywhere (app, launcher, server, site, tools)."""
from pathlib import Path
import sys, re
ROOT = Path(sys.argv[1])
dirs = ['nb-port/src', 'nb-port/Cargo.toml', 'nb-setup/src', 'nb-setup/Cargo.toml', 'nb-setup/build.rs', 'nb-port/build.rs', 'site-src', 'tools']
TEXT = {'.rs', '.toml', '.js', '.mjs', '.html', '.css', '.json', '.vtt', '.py', '.txt', '.ps1'}
R = [('islandbar.vercel.app', 'capyos-app.vercel.app'), ('IslandBarVideo', 'CapyOS Videos'), ('ISLANDBAR', 'CAPYOS'), ('IslandBar', 'CapyOS')]
changed = 0
for d in dirs:
    p = ROOT / d
    files = [p] if p.is_file() else [f for f in p.rglob('*') if f.is_file() and 'node_modules' not in f.parts and f.suffix.lower() in TEXT]
    for f in files:
        try: s = f.read_text(encoding='utf-8')
        except Exception: continue
        o = s
        for a, b in R: s = s.replace(a, b)
        if s != o: f.write_text(s, encoding='utf-8'); changed += 1
print('files changed', changed)
# key prefix NB -> IB (server and app hints)
for f in [ROOT / 'site-src/api/_core.js']:
    s = f.read_text(encoding='utf-8')
    s = s.replace("const body = 'IB' + EDITIONS[ed].letter", "const body = 'CO' + EDITIONS[ed].letter").replace('/^(IB[PU]-', '/^(CO[PU]-')
    f.write_text(s, encoding='utf-8')
for f in list((ROOT / 'site-src').glob('*.html')) + [ROOT / 'site-src/script.js', ROOT / 'nb-port/src/license.rs', ROOT / 'site-src/ПРОЧТИ.txt']:
    s = f.read_text(encoding='utf-8'); s2 = re.sub(r'\bNB([PU])-', r'IB\1-', s)
    if s2 != s: f.write_text(s2, encoding='utf-8')
# rename files whose names carry the old name
for f in ROOT.joinpath('site-src').glob('*IslandBar*'): f.rename(f.with_name(f.name.replace('IslandBar', 'CapyOS')))
print('ok')
