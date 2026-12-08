import shutil, subprocess, sys, time, winreg, os
from pathlib import Path
from PIL import Image
exe = Path(sys.argv[1]); out = Path(sys.argv[2])
k = winreg.CreateKey(winreg.HKEY_CURRENT_USER, r'Software\CapyOSDev')
for n, v in (('UILanguage', int(os.environ.get('LANGN','1'))), ('Glass', int(os.environ.get('GLASS','0'))), ('IslandMode', 1)): winreg.SetValueEx(k, n, 0, winreg.REG_DWORD, v)
d = Path(os.environ['TEMP']) / 'nb-still-set'; shutil.rmtree(d, ignore_errors=True); d.mkdir()
p = subprocess.Popen(f'"{exe}" --dev --offscreen --demo --still --scale 2 --tab {os.environ.get("TABN","9")} --panel-dump "{d}"'); time.sleep(6); p.kill(); time.sleep(0.4)
fr = sorted(d.glob('p*.png')); im = Image.open(fr[-2] if len(fr) > 1 else fr[-1]).convert('RGBA'); bb = im.getbbox(); im = im.crop(bb) if bb else im
im.save(out, optimize=True); print(im.size)
