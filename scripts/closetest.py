import ctypes, ctypes.wintypes as wt, subprocess, sys, time
u = ctypes.windll.user32
exe = sys.argv[1]; extra = sys.argv[2:]
p = subprocess.Popen([exe, '--dev', '--offscreen', *extra]); time.sleep(4)
found = []
@ctypes.WINFUNCTYPE(ctypes.c_bool, wt.HWND, wt.LPARAM)
def cb(h, l):
    pid = wt.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(pid)); b = ctypes.create_unicode_buffer(64); u.GetClassNameW(h, b, 64)
    if pid.value == p.pid and b.value.startswith('CapyOS'): found.append(h)
    return True
u.EnumWindows(cb, 0); print('main window:', bool(found))
if found: u.PostMessageW(found[0], 0x0010, 0, 0)
for i in range(16):
    time.sleep(0.5)
    if p.poll() is not None: print('exited after WM_CLOSE in %.1fs, code %s' % ((i + 1) * 0.5, p.returncode)); break
else: print('STILL RUNNING 8s after WM_CLOSE'); p.kill()
