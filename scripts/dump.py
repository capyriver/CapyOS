"""Render one panel frame of a NotchBar build to PNG (the app's own --panel-dump; no screen capture, dev settings key)."""
import subprocess, sys, time, shutil, winreg, os
from pathlib import Path
exe, tab, out = sys.argv[1], sys.argv[2], Path(sys.argv[3]); extra = sys.argv[4] if len(sys.argv) > 4 else ''
k = winreg.CreateKey(winreg.HKEY_CURRENT_USER, r'Software\NotchBarDev')
for n, v in (('UILanguage', 0), ('Glass', 0), ('IslandMode', 0)): winreg.SetValueEx(k, n, 0, winreg.REG_DWORD, v)
d = out.with_suffix(''); shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True)
p = subprocess.Popen('"%s" --dev --offscreen --demo --tab %s %s --panel-dump "%s"' % (exe, tab, extra, d))
time.sleep(5); p.kill()
fr = sorted(d.iterdir())
if fr: shutil.copy(fr[-1], out); print(out, len(fr))
else: print('no frames')
shutil.rmtree(d, ignore_errors=True)
