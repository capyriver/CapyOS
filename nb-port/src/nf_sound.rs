// ---- nf_sound.rs: notification sounds, synthesized in code (no sound files, nothing to license) ----
// Each sound is rendered once into a 44.1 kHz mono WAV in memory (a few dozen KB) and played with PlaySound.
pub static mut gNfSound: i32 = 1; pub static mut gNfVol: f32 = 0.55; pub static mut NF_MUTE: bool = false;
pub const NF_SOUNDS: [(&str, &str, &str); 13] = [("Off", "Без звука", "静音"), ("Drop", "Капля", "水滴"), ("Bell", "Колокольчик", "铃铛"), ("Marimba", "Маримба", "马林巴"),
    ("Glass", "Стекло", "玻璃"), ("Bubble", "Пузырь", "气泡"), ("Harp", "Арфа", "竖琴"), ("Crystal", "Кристалл", "水晶"), ("Soft", "Мягкий", "柔和"),
    ("Retro", "Ретро", "复古"), ("Cosmos", "Космос", "宇宙"), ("Capy", "Капибара", "水豚"), ("Xylophone", "Ксилофон", "木琴")];
pub unsafe fn nf_sound_name(i: i32) -> &'static str { let s = NF_SOUNDS[(i.clamp(0, 12)) as usize]; WL(s.0, s.1, s.2) }
const SR: f32 = 44100.0;
fn add_tone(b: &mut Vec<f32>, at: f32, dur: f32, amp: f32, att: f32, tau: f32, f: &dyn Fn(f32) -> f32, parts: &[(f32, f32, f32)]) {
    let s0 = (at * SR) as usize; let n = (dur * SR) as usize; if b.len() < s0 + n { b.resize(s0 + n, 0.0); }
    let mut ph = vec![0f32; parts.len()];
    for k in 0..n { let t = k as f32 / SR; let fr = f(t); let e = if t < att { t / att } else { (-(t - att) / tau).exp() } * if k + 400 > n { (n - k) as f32 / 400.0 } else { 1.0 };
        let mut v = 0.0; for (j, p) in parts.iter().enumerate() { ph[j] += 2.0 * std::f32::consts::PI * fr * p.0 / SR; let pd = if p.2 >= 1.0 { 1.0 } else { (-t * (1.0 / p.2 - 1.0) / tau).exp() }; v += p.1 * ph[j].sin() * pd; }
        b[s0 + k] += amp * e * v; }
}
fn pluck(b: &mut Vec<f32>, at: f32, f: f32, amp: f32, dur: f32) {
    let s0 = (at * SR) as usize; let n = (dur * SR) as usize; if b.len() < s0 + n { b.resize(s0 + n, 0.0); }
    let p = (SR / f) as usize; let mut seed: u32 = 0x9E3779B9 ^ (f as u32); let mut line: Vec<f32> = (0..p).map(|_| { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; (seed as f32 / u32::MAX as f32) * 2.0 - 1.0 }).collect();
    for _ in 0..3 { let c = line.clone(); for i in 0..p { line[i] = 0.25 * c[(i + p - 1) % p] + 0.5 * c[i] + 0.25 * c[(i + 1) % p]; } }   // softer, rounder pluck
    for k in 0..n { let i = k % p; let nx = (i + 1) % p; let v = line[i]; line[i] = 0.4985 * (line[i] + line[nx]); b[s0 + k] += amp * v * if k + 400 > n { (n - k) as f32 / 400.0 } else { 1.0 }; }
}
fn synth(i: i32) -> Vec<f32> {
    let mut b: Vec<f32> = Vec::new(); let c = |v: f32| move |_t: f32| v;
    match i {
        1 => { add_tone(&mut b, 0.0, 0.32, 1.0, 0.004, 0.07, &|t| 420.0 + 1150.0 * (1.0 - (-t / 0.035).exp()), &[(1.0, 1.0, 1.0)]);
               add_tone(&mut b, 0.13, 0.28, 0.55, 0.004, 0.06, &|t| 620.0 + 1500.0 * (1.0 - (-t / 0.03).exp()), &[(1.0, 1.0, 1.0)]); }
        2 => { add_tone(&mut b, 0.0, 1.5, 0.8, 0.003, 0.75, &c(880.0), &[(1.0, 1.0, 1.0), (2.0, 0.45, 0.6), (2.76, 0.35, 0.45), (5.4, 0.18, 0.25)]);
               add_tone(&mut b, 0.16, 1.3, 0.55, 0.003, 0.7, &c(1318.5), &[(1.0, 1.0, 1.0), (2.76, 0.3, 0.4)]); }
        3 => { for (k, f) in [659.25f32, 880.0, 1108.7].iter().enumerate() { add_tone(&mut b, k as f32 * 0.1, 0.45, 0.8, 0.002, 0.16, &c(*f), &[(1.0, 1.0, 1.0), (4.0, 0.3, 0.25), (9.9, 0.08, 0.1)]); } }
        4 => { add_tone(&mut b, 0.0, 1.0, 0.7, 0.002, 0.42, &|t| 2093.0 * (1.0 + 0.003 * (t * 38.0).sin()), &[(1.0, 1.0, 1.0), (2.32, 0.35, 0.5), (4.25, 0.12, 0.3)]);
               add_tone(&mut b, 0.08, 0.9, 0.45, 0.002, 0.38, &c(3136.0), &[(1.0, 1.0, 1.0), (2.32, 0.25, 0.5)]); }
        5 => { add_tone(&mut b, 0.0, 0.16, 1.0, 0.003, 0.05, &|t| 260.0 + 700.0 * (t / 0.09).min(1.0).powf(0.7), &[(1.0, 1.0, 1.0)]);
               add_tone(&mut b, 0.1, 0.18, 0.9, 0.003, 0.055, &|t| 380.0 + 950.0 * (t / 0.09).min(1.0).powf(0.7), &[(1.0, 1.0, 1.0)]); }
        6 => { for (k, f) in [523.25f32, 659.25, 783.99, 1046.5].iter().enumerate() { pluck(&mut b, k as f32 * 0.065, *f, 0.75, 1.0); } }
        7 => { for (k, f) in [1567.98f32, 2093.0, 2637.0, 3135.96].iter().enumerate() { add_tone(&mut b, k as f32 * 0.055, 0.6, 0.55, 0.002, 0.28, &c(*f), &[(1.0, 1.0, 1.0), (3.0, 0.12, 0.4)]); } }
        8 => { add_tone(&mut b, 0.0, 1.0, 0.6, 0.03, 0.42, &c(523.25), &[(1.0, 1.0, 1.0), (2.0, 0.15, 0.5)]); add_tone(&mut b, 0.0, 1.0, 0.5, 0.03, 0.42, &c(783.99), &[(1.0, 1.0, 1.0)]);
               add_tone(&mut b, 0.09, 0.9, 0.3, 0.03, 0.4, &c(1046.5), &[(1.0, 1.0, 1.0)]); }
        9 => { for (k, f) in [987.77f32, 1318.5].iter().enumerate() { let s0 = (k as f32 * 0.085 * SR) as usize; let n = (0.08 * SR) as usize; if b.len() < s0 + n { b.resize(s0 + n, 0.0); }
                 for j in 0..n { let t = j as f32 / SR; let sq = if (t * f).fract() < 0.5 { 1.0 } else { -1.0 }; b[s0 + j] += 0.32 * sq * (1.0 - t / 0.08).max(0.0).powf(0.5); } } }
        10 => { let s0 = 0usize; let n = (0.9 * SR) as usize; b.resize(n, 0.0); let (mut pc, mut pm) = (0f32, 0f32);
                for j in s0..n { let t = j as f32 / SR; let f = 660.0 + 330.0 * (1.0 - (-t / 0.12).exp()); pm += 2.0 * std::f32::consts::PI * f * 1.5 / SR; pc += 2.0 * std::f32::consts::PI * f / SR + 2.2 * (-t / 0.25).exp() * pm.sin() * 0.05;
                    b[j] += 0.7 * (pc.sin() + 0.4 * (pc * 2.0).sin() * (-t / 0.2).exp()) * (if t < 0.01 { t / 0.01 } else { (-(t - 0.01) / 0.33).exp() }); } }
        11 => { add_tone(&mut b, 0.0, 0.16, 0.9, 0.012, 0.07, &|t| 540.0 - 160.0 * (t / 0.12).min(1.0), &[(1.0, 1.0, 1.0), (2.0, 0.2, 1.0)]);
                add_tone(&mut b, 0.14, 0.2, 0.9, 0.012, 0.08, &|t| 600.0 + 160.0 * (t / 0.14).min(1.0), &[(1.0, 1.0, 1.0), (2.0, 0.2, 1.0)]); }
        12 => { for (k, f) in [783.99f32, 987.77, 1174.66].iter().enumerate() { add_tone(&mut b, k as f32 * 0.075, 0.4, 0.75, 0.001, 0.11, &c(*f), &[(1.0, 1.0, 1.0), (3.0, 0.35, 0.35), (6.3, 0.1, 0.2)]); } }
        _ => {}
    }
    // equal loudness: aim at the same RMS, never above 0.9 peak
    let pk = b.iter().fold(0f32, |m, v| m.max(v.abs())); let rms = (b.iter().map(|v| v * v).sum::<f32>() / b.len().max(1) as f32).sqrt();
    if pk > 0.0 && rms > 0.0 { let g = (0.9 / pk).min(0.2 / rms); for v in b.iter_mut() { *v *= g; } }
    b
}
pub static mut SND_BUF: Vec<u8> = Vec::new();
pub unsafe fn nf_play(i: i32, vol: f32) {
    use windows_sys::Win32::Media::Audio::*;
    if NF_MUTE || i <= 0 || vol <= 0.01 { return; }
    PlaySoundW(null(), 0, 0);   // stop the previous one before its buffer is replaced
    SND_BUF = nf_wav(i, vol); PlaySoundW(SND_BUF.as_ptr() as *const u16, 0, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
}
pub fn nf_wav(i: i32, vol: f32) -> Vec<u8> {
    let s = synth(i); let g = vol * vol; let n = s.len();
    let mut b = Vec::with_capacity(44 + n * 2); let dl = (n * 2) as u32;
    b.extend(b"RIFF"); b.extend((36 + dl).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(1u16.to_le_bytes());
    b.extend(44100u32.to_le_bytes()); b.extend(88200u32.to_le_bytes()); b.extend(2u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(dl.to_le_bytes());
    for v in s { b.extend((((v * g).clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()); }
    b
}
