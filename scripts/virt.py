"""Dev-only offline rendering for the website videos: a virtual clock lets the app render every frame at an exact
1/fps step (any resolution via --scale), instead of recording in real time."""
from pathlib import Path
import sys
S = Path(sys.argv[1])
def ed(f, a, b, n=1):
    p = S / f; s = p.read_text(encoding='utf-8'); assert a in s, (f, a[:70]); p.write_text(s.replace(a, b, n), encoding='utf-8')
ed('q1.rs', 'pub fn now() -> u32 { unsafe { GetTickCount() } }',
   'pub static mut VCLK_ON: bool = false; pub static mut VCLK_MS: f64 = 0.0; pub static mut VCLK_BASE: u32 = 0; pub static mut VCLK_Q: i64 = 0;\n'
   'pub fn now() -> u32 { unsafe { if VCLK_ON { VCLK_BASE.wrapping_add(VCLK_MS as u32) } else { GetTickCount() } } }')
ed('q7a.rs', 'pub fn qpc() -> i64 { let mut q = 0i64; unsafe { windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut q); } q }',
   'pub fn qpc() -> i64 { unsafe { if VCLK_ON { return VCLK_Q + (VCLK_MS * gQpf as f64 / 1000.0) as i64; } } let mut q = 0i64; unsafe { windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut q); } q }')
ed('q2.rs', 'let t = GetTickCount() as f64 / 1000.0;', 'let t = now() as f64 / 1000.0;')
ed('q2.rs', 'let a = (GetTickCount() as f64 * 0.45) % 360.0;', 'let a = (now() as f64 * 0.45) % 360.0;')
ed('q6a.rs', 'let blink = (0.55 + 0.45 * (GetTickCount() as f64 / 260.0).sin()) as f32;', 'let blink = (0.55 + 0.45 * (now() as f64 / 260.0).sin()) as f32;')
# --scale N renders at N x (4K frames from a normal screen)
ed('q8.rs', '    PW = (WW as f32 * S).ceil() as i32;', '    if gDev != 0 { if let Some(v) = cmd_after("--scale ") { let k = wtoi(&v); if (1..=4).contains(&k) { S = k as f32; } } }\n    PW = (WW as f32 * S).ceil() as i32;')
# while touring, ignore the real media session (the PC owner's own music must not end up in the video)
ed('q8.rs', 'unsafe fn media_session_msg(mut j: MediaMsg) {\n', 'unsafe fn media_session_msg(mut j: MediaMsg) {\n    if gTourT0 != 0 { return; }\n')
print('ok')
