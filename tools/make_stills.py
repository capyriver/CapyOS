"""Real screenshots for the website, rendered by CapyOS itself (dev build, off-screen, its own frame dump).
usage: python tools/make_stills.py <CapyOS ultra dev build> <out-dir>"""
import shutil, subprocess, sys, time, winreg, os
from pathlib import Path
from PIL import Image
exe, out = Path(sys.argv[1]), Path(sys.argv[2])
def shot(name, args, island=0, wait=5.0):
    k = winreg.CreateKey(winreg.HKEY_CURRENT_USER, r'Software\CapyOSDev')
    for n, v in (('UILanguage', 0), ('Glass', 0), ('IslandMode', island), ('RecQ', 5)): winreg.SetValueEx(k, n, 0, winreg.REG_DWORD, v)
    d = Path(os.environ['TEMP']) / ('nb-still-' + name); shutil.rmtree(d, ignore_errors=True); d.mkdir()
    p = subprocess.Popen(f'"{exe}" --dev --offscreen --demo --still --scale 2 {args} --panel-dump "{d}"')
    time.sleep(wait); p.kill(); time.sleep(0.4)
    fr = sorted(d.glob('p*.png'))
    if not fr: print(name, 'no frame'); return
    im = Image.open(fr[-2] if len(fr) > 1 else fr[-1]).convert('RGBA'); bb = im.getbbox()
    if bb: im = im.crop((max(0, bb[0] - 8), 0, min(im.width, bb[2] + 8), min(im.height, bb[3] + 12)))
    im.save(out / f'{name}.png', optimize=True); print(name, im.size)
    shutil.rmtree(d, ignore_errors=True)
for name, tab in (('ui-translate', 0), ('ui-clipboard', 2), ('ui-record', 3), ('ui-calculator', 4), ('ui-system', 7), ('ui-settings', 9)):
    shot(name, f'--tab {tab}')
shot('look-notch', '--hover', 0); shot('look-island', '--hover', 1)
shot('look-notch-open', '--tab 4', 0); shot('look-island-open', '--tab 4', 1)
