"""After tools/make_video.py: web copies (1440p120, 1080p60), hero clip, posters; copy into site-src, site and cf/public.
usage: python tools/finish_videos.py <video-dir>"""
import shutil, subprocess, sys
from pathlib import Path
import imageio_ffmpeg
FF = imageio_ffmpeg.get_ffmpeg_exe(); V = Path(sys.argv[1]); ROOT = Path(__file__).resolve().parent.parent
def run(*a): subprocess.run([FF, '-y', '-loglevel', 'error', *a], check=True)
def dur(p):
    out = subprocess.run([FF, '-i', str(p)], capture_output=True, text=True).stderr
    h, m, s = out.split('Duration: ')[1].split(',')[0].split(':'); return int(h) * 3600 + int(m) * 60 + float(s)
SRC = ROOT / 'site-src'
for n in ('demo', 'wallpaper'):
    m = V / f'{n}.mp4'; t = round(dur(m) - 0.9, 2)
    run('-ss', '0.6', '-t', str(t), '-i', str(m), '-vf', 'scale=2560:1440:flags=lanczos', '-r', '120', '-c:v', 'libx264', '-profile:v', 'high', '-level', '5.2', '-preset', 'medium', '-crf', '20', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', str(SRC / f'{n}-1440.mp4'))
    run('-ss', '0.6', '-t', str(t), '-i', str(m), '-vf', 'scale=1920:1080:flags=lanczos', '-r', '60', '-c:v', 'libx264', '-profile:v', 'high', '-level', '4.2', '-preset', 'slow', '-crf', '22', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '160k', '-movflags', '+faststart', str(SRC / f'{n}-1080.mp4'))
    run('-ss', '3', '-i', str(SRC / f'{n}-1080.mp4'), '-frames:v', '1', '-vf', 'format=yuvj420p', '-q:v', '3', str(SRC / f'{n}.jpg'))
    shutil.copy2(m, SRC / f'{n}.mp4')
# hero: island + calculator, before the notes (no text caret in the first screen)
run('-ss', '2.4', '-t', '6.5', '-i', str(V / 'demo.mp4'), '-an', '-vf', 'crop=2240:980:800:0,scale=1120:-2:flags=lanczos,fps=60', '-c:v', 'libx264', '-crf', '22', '-preset', 'slow', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', str(SRC / 'hero.mp4'))
run('-ss', '5.6', '-i', str(SRC / 'hero.mp4'), '-frames:v', '1', '-vf', 'format=yuvj420p', '-q:v', '3', str(SRC / 'hero.jpg'))
files = [f'{n}{s}' for n in ('demo', 'wallpaper') for s in ('.mp4', '-1440.mp4', '-1080.mp4', '.jpg')] + ['hero.mp4', 'hero.jpg']
for d in (ROOT / 'site', ROOT / 'cf' / 'public'):
    for f in files: shutil.copy2(SRC / f, d / f)
print('videos ready:', ', '.join(f'{f} {(SRC / f).stat().st_size // 1024} KB' for f in files))
