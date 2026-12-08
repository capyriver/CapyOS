"""Site hero video: the island and panel tour (rendered by CapyOS itself on a virtual clock, glass on)
over a still of the live wallpaper scene. usage: python tools/make_hero.py <CapyOS dev build> <desk.png 3840x2160> <out-dir>"""
import os, shutil, struct, subprocess, sys, time, winreg
from pathlib import Path
from PIL import Image, ImageEnhance
import imageio_ffmpeg
exe, deskp, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]); out.mkdir(parents=True, exist_ok=True)
FF = imageio_ffmpeg.get_ffmpeg_exe(); W, H, FPS = 3840, 2160, 60
k = winreg.CreateKey(winreg.HKEY_CURRENT_USER, r'Software\CapyOSDev')
for n, v in (('UILanguage', 0), ('Glass', 2), ('GlassTint', 0), ('IslandMode', 0), ('EdgeMode', 3)): winreg.SetValueEx(k, n, 0, winreg.REG_DWORD, v)
desk = ImageEnhance.Brightness(Image.open(deskp).convert('RGB').resize((W, H))).enhance(0.85)
# what the glass sees: the part of the desktop behind the panel (top centre)
pw, ph = 2166, 1326; behind = desk.crop(((W - pw) // 2, 0, (W + pw) // 2, ph))
raw = Path(os.environ['TEMP']) / 'nb-hero-glass.raw'; raw.write_bytes(struct.pack('<II', pw, ph) + behind.convert('RGBA').tobytes('raw', 'BGRA'))
tmp = Path(os.environ['TEMP']) / ('nb-hero-%d' % os.getpid()); shutil.rmtree(tmp, ignore_errors=True); tmp.mkdir()
env = dict(os.environ, CAPYOS_GLASS_TEST=str(raw))
app = subprocess.Popen(f'"{exe}" --dev --demo --tour --offscreen --scale 3 --render-fps {FPS} --panel-dump "{tmp}"', env=env)
enc = subprocess.Popen([FF, '-y', '-loglevel', 'warning', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{W}x{H}', '-r', str(FPS), '-i', '-',
    '-c:v', 'libx264', '-preset', 'medium', '-crf', '19', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', str(out / 'tour4k.mp4')], stdin=subprocess.PIPE)
done, n = set(), 0
while True:
    alive = app.poll() is None
    fs = sorted((f for f in tmp.glob('t*.png') if f.name not in done), key=lambda f: int(f.stem[1:]))
    ready = fs if not alive else fs[:-1]
    for f in ready:
        for _ in range(20):
            try: im = Image.open(f); im.load(); break
            except Exception: time.sleep(0.05)
        im = im.convert('RGBA'); fr = desk.copy(); fr.paste(im, ((W - im.width) // 2, 0), im)
        enc.stdin.write(fr.tobytes()); n += 1; done.add(f.name); f.unlink(missing_ok=True)
    if not alive and not ready: break
    if not ready: time.sleep(0.05)
enc.stdin.close(); enc.wait(); shutil.rmtree(tmp, ignore_errors=True); print('frames', n)
