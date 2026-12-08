"""Website videos rendered by CapyOS itself (no screen capture), 3840x2160 at 120 fps, plus 1080p60 copies.
usage: python tools/make_video.py <CapyOS-ultra dev build> <out-dir> [fps]
1. wallpaper.mp4: the live music wallpaper (stage) with synced lyrics, rendered at 4K on a virtual clock.
2. demo.mp4: the island and panel tour at 3x scale, composited on that wallpaper like a real 4K desktop.
Each gets a 3D camera fly-in (perspective), fades, a 1080p60 copy (-1080.mp4) and a poster (.jpg)."""
import os, shutil, subprocess, sys, time, winreg
from pathlib import Path
from PIL import Image, ImageEnhance
import imageio_ffmpeg
exe, out = Path(sys.argv[1]), Path(sys.argv[2]); FPS = int(sys.argv[3]) if len(sys.argv) > 3 else 120
out.mkdir(parents=True, exist_ok=True); FF = imageio_ffmpeg.get_ffmpeg_exe(); W, H = 3840, 2160
k = winreg.CreateKey(winreg.HKEY_CURRENT_USER, r'Software\CapyOSDev')
for n, v in (('UILanguage', 0), ('Glass', 0), ('IslandMode', 0), ('EdgeMode', 3)): winreg.SetValueEx(k, n, 0, winreg.REG_DWORD, v)

def camera(dur):   # plain frames: the site loops these videos, so no fly-in or fades
    return "null"
TRACK = out / 'track.wav'   # original soundtrack "Holiday" (tools/make_music.py), no third-party music
if not TRACK.exists(): subprocess.run([sys.executable, str(Path(__file__).with_name('make_music.py')), str(TRACK), '42'], check=True)
def encoder(path, dur):
    return subprocess.Popen([FF, '-y', '-loglevel', 'warning', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{W}x{H}', '-r', str(FPS), '-i', '-', '-i', str(TRACK),
        '-map', '0:v', '-map', '1:a', '-vf', camera(dur), '-shortest',
        '-c:v', 'libx264', '-preset', 'medium', '-crf', '21', '-x264-params', 'rc-lookahead=12:threads=6', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', str(path)], stdin=subprocess.PIPE)
def frames_live(proc, d, pat, key):
    """yield frame files in order while the app is still writing them; a frame is used once a newer one exists"""
    done = set()
    while True:
        alive = proc.poll() is None
        fs = sorted((f for f in d.glob(pat) if f.name not in done), key=key)
        ready = fs if not alive else fs[:-1]
        for f in ready:
            for _ in range(20):
                try: im = Image.open(f); im.load(); break
                except Exception: time.sleep(0.05)
            yield f, im; done.add(f.name); f.unlink(missing_ok=True)
        if not alive and not ready: return
        if not ready: time.sleep(0.05)
def downscale(src, dst):
    subprocess.run([FF, '-y', '-loglevel', 'error', '-i', str(src), '-vf', 'scale=1920:-2:flags=lanczos,fps=60', '-c:v', 'libx264', '-preset', 'slow', '-crf', '22', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '160k', '-movflags', '+faststart', str(dst)], check=True)
def poster(src, at, dst):
    subprocess.run([FF, '-y', '-loglevel', 'error', '-ss', str(at), '-i', str(src), '-frames:v', '1', '-vf', 'scale=1920:-2,format=yuvj420p', '-q:v', '3', str(dst)], check=True)

# ---- 1. live wallpaper ----
tmp = Path(os.environ['TEMP']) / ('nb-stage-%d' % os.getpid()); shutil.rmtree(tmp, ignore_errors=True); tmp.mkdir(exist_ok=True); [f.unlink(missing_ok=True) for f in tmp.glob('*')]
app = subprocess.Popen(f'"{exe}" --dev --demo --tour --offscreen --stage-window --stage-gdi --stage-size {W}x{H} --render-fps {FPS} --stage-dump "{tmp}"')
enc = encoder(out / 'wallpaper.mp4', 20.4); n = 0; bg = None
for f, im in frames_live(app, tmp, 's*.png', lambda f: f.name):
    im = im.convert('RGB')
    if im.size != (W, H): im = im.resize((W, H), Image.LANCZOS)
    if n == 2: bg = im.copy()
    enc.stdin.write(im.tobytes()); n += 1
enc.stdin.close(); enc.wait(); print('wallpaper frames', n)
shutil.rmtree(tmp, ignore_errors=True)
# a calm desktop for the panel video: the wallpaper before the lyrics start, a little darker
desk = ImageEnhance.Brightness(bg if bg else Image.new('RGB', (W, H), (12, 8, 18))).enhance(0.62)

# ---- 2. island and panel tour ----
tmp = Path(os.environ['TEMP']) / ('nb-tour-%d' % os.getpid()); shutil.rmtree(tmp, ignore_errors=True); tmp.mkdir(exist_ok=True); [f.unlink(missing_ok=True) for f in tmp.glob('*')]
app = subprocess.Popen(f'"{exe}" --dev --demo --tour --offscreen --scale 3 --render-fps {FPS} --panel-dump "{tmp}"')
enc = encoder(out / "demo.mp4", 37.4); n = 0
for f, im in frames_live(app, tmp, 't*.png', lambda f: int(f.stem[1:])):
    im = im.convert('RGBA'); fr = desk.copy(); fr.paste(im, ((W - im.width) // 2, 0), im)
    enc.stdin.write(fr.tobytes()); n += 1
enc.stdin.close(); enc.wait(); print('panel frames', n)
shutil.rmtree(tmp, ignore_errors=True)

for name, at in (('wallpaper', 7.5), ('demo', 7.9)):
    downscale(out / f'{name}.mp4', out / f'{name}-1080.mp4'); poster(out / f'{name}.mp4', at, out / f'{name}.jpg')
    print(name, (out / f'{name}.mp4').stat().st_size // 1048576, 'MB 4K,', (out / f'{name}-1080.mp4').stat().st_size // 1048576, 'MB 1080p')
