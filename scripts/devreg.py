import winreg
for name in (r'Software\CapyOSDev', r'Software\NotchBarDev', r'Software\IslandBarDev'):
    try: k = winreg.OpenKey(winreg.HKEY_CURRENT_USER, name, 0, winreg.KEY_ALL_ACCESS)
    except OSError: print(name, 'absent'); continue
    vals = []
    i = 0
    while True:
        try: vals.append(winreg.EnumValue(k, i)[0]); i += 1
        except OSError: break
    for v in ('WallRestore', 'WallMode', 'WallVideo'):
        if v in vals: winreg.DeleteValue(k, v); print(name, 'removed', v)
    print(name, 'values:', len(vals))
