"""Render the same panel tab with NotchBar 3.13 (C) and the Rust port in --dev --demo mode and compare the frames pixel by pixel.
Glass is switched off in the dev settings so neither build reads the screen."""
import subprocess, sys, time, os, shutil, winreg
from pathlib import Path
from PIL import Image, ImageChops
ROOT = Path(sys.argv[1]); OUT = Path(sys.argv[2]); tabs = [int(t) for t in sys.argv[3].split(',')]; lang = int(sys.argv[4]) if len(sys.argv) > 4 else 1
C_EXE = ROOT / 'nb' / 'NotchBar.exe'; R_EXE = Path(os.environ['TEMP']) / 'nbp' / 'release' / 'NotchBar.exe'
k = winreg.CreateKey(winreg.HKEY_CURRENT_USER, r'Software\NotchBarDev')
for n, v in [('Glass', 0), ('UILanguage', lang), ('Dock', 0), ('IslandMode', 0), ('WallRestore', 0), ('Lang', 0), ('Along', 0xFFFE7961), ('FaceId', 0), ('GlassTint', 0), ('EdgeMode', 3), ('StageVer', 2), ('AIService', 0)]:
    winreg.SetValueEx(k, n, 0, winreg.REG_DWORD, v)
def run(exe, tab, d, extra):
    if d.exists(): shutil.rmtree(d)
    d.mkdir(parents=True)
    cmd = '"%s" --dev --demo --tab %d --panel-dump "%s" %s' % (exe, tab, d, ' '.join(extra))
    p = subprocess.Popen(cmd, cwd=str(exe.parent)); time.sleep(6.5); p.kill(); p.wait()
res = []
for t in tabs:
    dc = OUT / f'c{t}'; dr = OUT / f'r{t}'
    run(C_EXE, t, dc, [])
    run(R_EXE, t, dr, ['--offscreen'])
    fc = sorted(dc.glob('p*.png')); fr = sorted(dr.glob('p*.png'))
    if not fc or not fr: res.append((t, 'no frames', len(fc), len(fr))); continue
    a = Image.open(fc[min(12, len(fc) - 1)]).convert('RGBA'); b = Image.open(fr[min(12, len(fr) - 1)]).convert('RGBA')
    if a.size != b.size: res.append((t, 'size', a.size, b.size)); continue
    diff = ImageChops.difference(a, b); bbox = diff.getbbox(); px = sum(1 for v in diff.convert('L').getdata() if v > 8)
    a.save(OUT / f'c{t}.png'); b.save(OUT / f'r{t}.png'); diff.point(lambda v: 255 if v > 8 else 0).save(OUT / f'd{t}.png')
    res.append((t, 'diff px>8:', px, 'bbox', bbox))
for r in res: print(*r)
