"""Original song "Holiday" (synth-pop) as the soundtrack for the CapyOS videos, synthesized from scratch (no samples, no third-party music).
usage: python tools/make_music.py <out.wav> [seconds]"""
import sys, wave
import numpy as np
SR = 48000; BPM = 120; BEAT = 60 / BPM
dur = float(sys.argv[2]) if len(sys.argv) > 2 else 40.0
N = int(SR * dur); L = np.zeros(N); R = np.zeros(N)
t_all = np.arange(N) / SR
def note(m): return 440.0 * 2 ** ((m - 69) / 12)
def add(sig, start, pan=0.0, gain=1.0):
    i = int(start * SR); j = min(N, i + len(sig))
    if i >= N or j <= i: return
    s = sig[:j - i] * gain; L[i:j] += s * (1 - pan) * 0.5 * 2 ** 0.5 * 0.7071; R[i:j] += s * (1 + pan) * 0.5 * 2 ** 0.5 * 0.7071
def env(n, a, d, s, r, hold):
    out = np.zeros(n); ai, di, hi = int(a * SR), int(d * SR), int(hold * SR); ri = int(r * SR)
    k = 0
    for seg in (np.linspace(0, 1, ai, endpoint=False), np.linspace(1, s, di, endpoint=False)):
        m = min(len(seg), n - k); out[k:k + m] = seg[:m]; k += m
    if hi > k: out[k:min(n, hi)] = s; k = min(n, hi)
    m = min(ri, n - k); out[k:k + m] = np.linspace(s, 0, ri)[:m]; return out
def lowpass(x, cutoff):   # one-pole, cutoff may be an array
    a = np.exp(-2 * np.pi * np.broadcast_to(cutoff, x.shape) / SR); y = np.empty_like(x); acc = 0.0
    for i in range(len(x)): acc = (1 - a[i]) * x[i] + a[i] * acc; y[i] = acc
    return y
def saw(f, n, det=0.0):
    t = np.arange(n) / SR; return 2 * ((t * f * (1 + det)) % 1) - 1
rng = np.random.default_rng(7)
# "Holiday": C - G - Am - F (2 bars each), bright and wide
prog = [(60, 64, 67, 72), (55, 59, 62, 67), (57, 60, 64, 69), (53, 57, 60, 65)]
bar = 4 * BEAT; bars = int(dur / bar) + 1
for b in range(bars):
    ch = prog[(b // 2) % 4]; st = b * bar
    if b % 2 == 0:   # pad, two bars long
        n = int(2 * bar * SR); pad = np.zeros(n)
        for m in ch:
            for d in (-0.004, 0.0, 0.005): pad += saw(note(m), n, d)
        pad = lowpass(pad / 12, 900 + 500 * np.sin(np.linspace(0, np.pi, n))) * env(n, 0.6, 0.5, 0.8, 1.2, 2 * bar - 1.2)
        add(pad, st, -0.2, 0.55); add(np.roll(pad, 480), st, 0.2, 0.55)
    root = ch[0] - 24
    for k in range(8):   # driving 8th-note bass
        n = int(BEAT / 2 * SR); s = saw(note(root + (12 if k % 4 == 3 else 0)), n) + 0.5 * saw(note(root), n, 0.003)
        s = lowpass(s, 600 + 2600 * np.exp(-np.arange(n) / SR * 18)) * env(n, 0.003, 0.08, 0.6, 0.05, BEAT / 2 - 0.05)
        add(s, st + k * BEAT / 2, 0.0, 0.5)
    if b >= 2:   # arpeggio lead after the intro
        arp = [ch[0] + 12, ch[1] + 12, ch[2] + 12, ch[3] + 12, ch[2] + 12, ch[1] + 12]
        for k in range(16):
            n = int(BEAT / 4 * SR * 1.6); f = note(arp[k % len(arp)])
            tt = np.arange(n) / SR; s = (np.sign(np.sin(2 * np.pi * f * tt)) * 0.5 + np.sin(2 * np.pi * f * 2 * tt) * 0.3)
            s = lowpass(s, 3800) * env(n, 0.002, 0.07, 0.25, 0.12, n / SR - 0.12)
            add(s, st + k * BEAT / 4, 0.35 if k % 2 else -0.35, 0.16)
    for k in range(4):   # kick on every beat
        n = int(0.45 * SR); tt = np.arange(n) / SR; ph = 2 * np.pi * np.cumsum(45 + 110 * np.exp(-tt * 28)) / SR
        add(np.sin(ph) * np.exp(-tt * 6.5), st + k * BEAT, 0.0, 0.95)
    for k in (1, 3):     # snare with a gated tail
        n = int(0.35 * SR); tt = np.arange(n) / SR; nz = rng.standard_normal(n)
        s = (lowpass(nz, 5200) * 0.8 + np.sin(2 * np.pi * 190 * tt) * 0.5) * np.exp(-tt * 14)
        add(s, st + k * BEAT, 0.05, 0.42)
    for k in range(8):   # hats
        n = int(0.06 * SR); nz = rng.standard_normal(n); s = (nz - lowpass(nz, 7000)) * np.exp(-np.arange(n) / SR * 70)
        add(s, st + k * BEAT / 2 + 0.002, 0.25, 0.22 if k % 2 else 0.12)
# space: simple stereo echo, then gentle master
for x, d, g in ((L, 0.375, 0.28), (R, 0.5, 0.25)):
    i = int(d * SR); x[i:] += g * x[:-i].copy()
mix = np.stack([L, R], 1); mix /= np.max(np.abs(mix)) + 1e-9; mix = np.tanh(mix * 1.4) / np.tanh(1.4) * 0.89
fade = int(1.2 * SR); mix[:int(0.3 * SR)] *= np.linspace(0, 1, int(0.3 * SR))[:, None]; mix[-fade:] *= np.linspace(1, 0, fade)[:, None]
with wave.open(sys.argv[1], 'wb') as w:
    w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes((mix * 32767).astype('<i2').tobytes())
print('wrote', sys.argv[1], dur, 's')
