// ---- q4.c + conv.c: screen recorder (DXGI desktop duplication / GDI, BGRA->NV12, Media Foundation H.264 + AAC) ----
use windows::Win32::Media::MediaFoundation as mf;

// ---------- conv.c ----------
pub struct Conv { pub sw: i32, pub sh: i32, pub ow: i32, pub oh: i32, pub f: i32, pub mw: i32, pub mh: i32, pub direct: bool, pub mid: Vec<u8>, pub xo: Vec<i32>, pub xw: Vec<i32>, pub yo: Vec<i32>, pub yw: Vec<i32>, pub src: *const u8, pub sp: i32, pub dst: *mut u8 }
unsafe impl Send for Conv {} unsafe impl Sync for Conv {}
pub struct CurImg { pub w: i32, pub h: i32, pub hx: i32, pub hy: i32, pub px: Vec<u8>, pub inv: Vec<u8> }
pub fn conv_init(sw: i32, sh: i32, ow: i32, oh: i32) -> Option<Conv> {
    let mut f = sh / oh; if sw / ow < f { f = sw / ow; } if f < 1 { f = 1; } if f > 4 { f = 4; }
    let (mw, mh) = (sw / f, sh / f);
    let mut c = Conv { sw, sh, ow, oh, f, mw, mh, direct: mw == ow && mh == oh, mid: if f > 1 { vec![0u8; (mw * mh * 4) as usize] } else { Vec::new() }, xo: vec![0; ow as usize], xw: vec![0; ow as usize], yo: vec![0; oh as usize], yw: vec![0; oh as usize], src: null(), sp: 0, dst: null_mut() };
    for x in 0..ow as usize { let mut s = (x as f64 + 0.5) * mw as f64 / ow as f64 - 0.5; if s < 0.0 { s = 0.0; } let mut i = s as i32; if i > mw - 2 { i = mw - 2; } if i < 0 { i = 0; } let wv = (((s - i as f64) * 256.0 + 0.5) as i32).clamp(0, 256); c.xo[x] = i; c.xw[x] = wv; }
    for y in 0..oh as usize { let mut s = (y as f64 + 0.5) * mh as f64 / oh as f64 - 0.5; if s < 0.0 { s = 0.0; } let mut i = s as i32; if i > mh - 2 { i = mh - 2; } if i < 0 { i = 0; } let wv = (((s - i as f64) * 256.0 + 0.5) as i32).clamp(0, 256); c.yo[y] = i; c.yw[y] = wv; }
    Some(c)
}
unsafe fn pre_rows(c: &Conv, y0: i32, y1: i32) {
    let (f, mw) = (c.f, c.mw as usize); let s = c.src; let sp = c.sp as usize; let mid = c.mid.as_ptr() as *mut u8;
    for y in y0 as usize..y1 as usize { let mut d = mid.add(y * mw * 4);
        if f == 2 { let mut a = s.add(y * 2 * sp); let mut b = a.add(sp);
            for _ in 0..mw { *d = ((*a as u32 + *a.add(4) as u32 + *b as u32 + *b.add(4) as u32 + 2) >> 2) as u8; *d.add(1) = ((*a.add(1) as u32 + *a.add(5) as u32 + *b.add(1) as u32 + *b.add(5) as u32 + 2) >> 2) as u8; *d.add(2) = ((*a.add(2) as u32 + *a.add(6) as u32 + *b.add(2) as u32 + *b.add(6) as u32 + 2) >> 2) as u8; *d.add(3) = 255; a = a.add(8); b = b.add(8); d = d.add(4); } }
        else { let ff = (f * f) as u32;
            for x in 0..mw { let (mut s0, mut s1, mut s2) = (0u32, 0u32, 0u32);
                for j in 0..f as usize { let mut q = s.add((y * f as usize + j) * sp + x * f as usize * 4); for _ in 0..f { s0 += *q as u32; s1 += *q.add(1) as u32; s2 += *q.add(2) as u32; q = q.add(4); } }
                *d = ((s0 + ff / 2) / ff) as u8; *d.add(1) = ((s1 + ff / 2) / ff) as u8; *d.add(2) = ((s2 + ff / 2) / ff) as u8; *d.add(3) = 255; d = d.add(4); } }
    }
}
#[inline] fn yv(r: i32, g: i32, b: i32) -> u8 { (((47 * r + 157 * g + 16 * b + 128) >> 8) + 16) as u8 }
unsafe fn nv_rows(c: &Conv, p0: i32, p1: i32) {
    let (s, sp) = if c.f > 1 { (c.mid.as_ptr(), (c.mw * 4) as usize) } else { (c.src, c.sp as usize) };
    let (ow, oh) = (c.ow as usize, c.oh as usize); let yb = c.dst; let uvb = c.dst.add(ow * oh);
    let mw4 = (c.mw * 4) as usize; let mut tmp: Vec<u16> = if c.direct { Vec::new() } else { vec![0u16; mw4 * 2] };
    for p in p0 as usize..p1 as usize {
        let y = p * 2; let y0r = yb.add(y * ow); let y1r = y0r.add(ow); let uv = uvb.add(p * ow);
        if c.direct { let mut a = s.add(y * sp); let mut b = a.add(sp); let mut x = 0;
            while x < ow { let g = |q: *const u8, i: usize| *q.add(i) as i32;
                let (r0, g0, b0, r1, g1, b1) = (g(a, 2), g(a, 1), g(a, 0), g(a, 6), g(a, 5), g(a, 4)); let (r2, g2, b2, r3, g3, b3) = (g(b, 2), g(b, 1), g(b, 0), g(b, 6), g(b, 5), g(b, 4));
                *y0r.add(x) = yv(r0, g0, b0); *y0r.add(x + 1) = yv(r1, g1, b1); *y1r.add(x) = yv(r2, g2, b2); *y1r.add(x + 1) = yv(r3, g3, b3);
                let (R, Gc, B) = (r0 + r1 + r2 + r3, g0 + g1 + g2 + g3, b0 + b1 + b2 + b3);
                *uv.add(x) = (((-26 * R - 87 * Gc + 113 * B + 512) >> 10) + 128) as u8; *uv.add(x + 1) = (((112 * R - 102 * Gc - 10 * B + 512) >> 10) + 128) as u8;
                a = a.add(8); b = b.add(8); x += 2; } }
        else { let (t0, t1) = tmp.split_at_mut(mw4);
            for j in 0..2 { let t: &mut [u16] = if j == 0 { &mut *t0 } else { &mut *t1 }; let yy = y + j; let a = s.add(c.yo[yy] as usize * sp); let b = a.add(sp); let wy = c.yw[yy] as u32; let iy = 256 - wy;
                for i in 0..mw4 { t[i] = (*a.add(i) as u32 * iy + *b.add(i) as u32 * wy) as u16; } }
            let mut x = 0; while x < ow {
                let (xo0, wx0) = (c.xo[x] as usize * 4, c.xw[x] as i64); let ix0 = 256 - wx0; let (xo1, wx1) = (c.xo[x + 1] as usize * 4, c.xw[x + 1] as i64); let ix1 = 256 - wx1;
                let tp = |t: &[u16], o: usize, k: usize, iw: i64, ww: i64| ((t[o + k] as i64 * iw + t[o + k + 4] as i64 * ww + 32768) >> 16) as i32;
                let (b0, g0, r0) = (tp(t0, xo0, 0, ix0, wx0), tp(t0, xo0, 1, ix0, wx0), tp(t0, xo0, 2, ix0, wx0)); let (b1, g1, r1) = (tp(t0, xo1, 0, ix1, wx1), tp(t0, xo1, 1, ix1, wx1), tp(t0, xo1, 2, ix1, wx1));
                let (b2, g2, r2) = (tp(t1, xo0, 0, ix0, wx0), tp(t1, xo0, 1, ix0, wx0), tp(t1, xo0, 2, ix0, wx0)); let (b3, g3, r3) = (tp(t1, xo1, 0, ix1, wx1), tp(t1, xo1, 1, ix1, wx1), tp(t1, xo1, 2, ix1, wx1));
                *y0r.add(x) = yv(r0, g0, b0); *y0r.add(x + 1) = yv(r1, g1, b1); *y1r.add(x) = yv(r2, g2, b2); *y1r.add(x + 1) = yv(r3, g3, b3);
                let (R, Gc, B) = (r0 + r1 + r2 + r3, g0 + g1 + g2 + g3, b0 + b1 + b2 + b3);
                *uv.add(x) = (((-26 * R - 87 * Gc + 113 * B + 512) >> 10) + 128) as u8; *uv.add(x + 1) = (((112 * R - 102 * Gc - 10 * B + 512) >> 10) + 128) as u8;
                x += 2; } }
    }
}
pub unsafe fn conv_part(c: &Conv, stage: i32, idx: i32, n: i32) { if stage == 0 { if c.f > 1 { pre_rows(c, c.mh * idx / n, c.mh * (idx + 1) / n); } } else { let p = c.oh / 2; nv_rows(c, p * idx / n, p * (idx + 1) / n); } }
pub fn nv12_blend(dst: &mut [u8], ow: i32, oh: i32, ci: &CurImg, x0: i32, y0: i32) {
    if ci.px.is_empty() { return; } let (owu, ohu) = (ow as usize, oh as usize);
    for j in 0..ci.h { let y = y0 + j; if y < 0 || y >= oh { continue; }
        for i in 0..ci.w { let x = x0 + i; if x < 0 || x >= ow { continue; }
            let qi = ((j * ci.w + i) * 4) as usize; let a = ci.px[qi + 3] as i32; let yp = y as usize * owu + x as usize;
            if !ci.inv.is_empty() && ci.inv[(j * ci.w + i) as usize] != 0 { dst[yp] = (251 - dst[yp] as i32) as u8; continue; }
            if a == 0 { continue; }
            let v = (dst[yp] as i32 * (255 - a) + 127) / 255 + ((16 * a + 127) / 255) + ((47 * ci.px[qi + 2] as i32 + 157 * ci.px[qi + 1] as i32 + 16 * ci.px[qi] as i32 + 128) >> 8);
            dst[yp] = v.min(255) as u8; } }
    let bx0 = (if x0 < 0 { 0 } else { x0 }) & !1; let by0 = (if y0 < 0 { 0 } else { y0 }) & !1; let uvo = owu * ohu;
    let mut y = by0; while y < y0 + ci.h && y < oh { let mut x = bx0; while x < x0 + ci.w && x < ow {
        let (mut A, mut R, mut Gc, mut B) = (0, 0, 0, 0);
        for dy in 0..2 { for dx in 0..2 { let i = x + dx - x0; let j = y + dy - y0; if i < 0 || j < 0 || i >= ci.w || j >= ci.h { continue; } let q = ((j * ci.w + i) * 4) as usize; A += ci.px[q + 3] as i32; R += ci.px[q + 2] as i32; Gc += ci.px[q + 1] as i32; B += ci.px[q] as i32; } }
        if A != 0 { let o = uvo + (y / 2) as usize * owu + x as usize; let a = A;
            let u = (dst[o] as i32 * (1020 - a) + 510) / 1020 + (128 * a + 510) / 1020 + ((-26 * R - 87 * Gc + 113 * B + 512) >> 10);
            let v = (dst[o + 1] as i32 * (1020 - a) + 510) / 1020 + (128 * a + 510) / 1020 + ((112 * R - 102 * Gc - 10 * B + 512) >> 10);
            dst[o] = u.clamp(0, 255) as u8; dst[o + 1] = v.clamp(0, 255) as u8; }
        x += 2; } y += 2; }
}

// ---------- q4.c ----------
pub struct Rec { pub w: Option<mf::IMFSinkWriter>, pub vs: u32, pub as_: u32, pub hasAudio: bool, pub cs: std::sync::Mutex<()>, pub ow: i32, pub oh: i32, pub fps: i32, pub src: RECT, pub path: WS, pub ok: bool,
    pub ac: Option<windows::Win32::Media::Audio::IAudioClient>, pub cc: Option<windows::Win32::Media::Audio::IAudioCaptureClient>, pub ach: i32, pub afloat: bool, pub abits: i32, pub sr: u32, pub vframes: AtomicI32, pub dda: bool, pub done: AtomicI32,
    pub cw: i32, pub ch: i32, pub hevc: bool, pub mgr: Option<mf::IMFDXGIDeviceManager>, pub dropped: AtomicI32, pub pass: Option<Vec<u8>> }
pub static mut gRec: *mut Rec = null_mut();
pub unsafe fn rec_time() -> i64 { let q = qpc(); let mut t = q - gRecStartQ - gRecPausedTotal; if gRecPaused.load(SeqCst) != 0 { t -= q - gRecPauseQ; } (t as f64 * 10000000.0 / gQpf as f64) as i64 }
pub unsafe fn rec_secs() -> u32 { if gRecOn.load(SeqCst) != 0 { (rec_time() / 10000000) as u32 } else { 0 } }
unsafe fn audio_init(r: &mut Rec) -> bool {
    use windows::Win32::Media::Audio::*; use windows::Win32::System::Com::*;
    let mut ok = false;
    if let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) { if let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, eConsole) { if let Ok(ac) = dev.Activate::<IAudioClient>(CLSCTX_ALL, None) { if let Ok(wf) = ac.GetMixFormat() {
        let f = &*wf; r.ach = f.nChannels as i32; r.sr = f.nSamplesPerSec; r.abits = f.wBitsPerSample as i32;
        if f.wFormatTag as u32 == 3 { r.afloat = true; }
        else if f.wFormatTag as u32 == windows::Win32::Media::KernelStreaming::WAVE_FORMAT_EXTENSIBLE { let x = &*(wf as *const WAVEFORMATEXTENSIBLE); let sub = x.SubFormat; r.afloat = sub == g(0x00000003_0000_0010_8000_00aa00389b71); if !r.afloat && sub != g(0x00000001_0000_0010_8000_00aa00389b71) { r.abits = 0; } }
        if (r.sr == 48000 || r.sr == 44100) && ((r.afloat && r.abits == 32) || (!r.afloat && r.abits == 16)) && r.ach >= 1 && ac.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 10000000, 0, wf, None).is_ok() {
            if let Ok(cc) = ac.GetService::<IAudioCaptureClient>() { r.cc = Some(cc); r.ac = Some(ac.clone()); ok = true; } }
        CoTaskMemFree(Some(wf as *const c_void)); } } } }
    if !ok { r.cc = None; r.ac = None; } ok
}
unsafe fn mk_type(major: &windows::core::GUID, sub: &windows::core::GUID) -> mf::IMFMediaType { let t = mf::MFCreateMediaType().unwrap(); let _ = t.SetGUID(&mf::MF_MT_MAJOR_TYPE, major); let _ = t.SetGUID(&mf::MF_MT_SUBTYPE, sub); t }
fn g(u: u128) -> windows::core::GUID { windows::core::GUID::from_u128(u) }
unsafe fn set_709(t: &mf::IMFMediaType) { let _ = t.SetUINT32(&g(0x3e23d450_2c75_4d25_a00e_b91670d12327), 1); let _ = t.SetUINT32(&g(0xc21b8ee5_b956_4071_8daf_325edf5cab11), 2); let _ = t.SetUINT32(&g(0xdbfbe4d7_0740_4ee0_8192_850ab0e21935), 2); let _ = t.SetUINT32(&g(0x5fb0fce9_be5c_4935_a811_ec838f8eed93), 5); }
/// lvl 0: High profile + BT.709 tags + VBR/GOP encoder params; 1: without encoder params; 2: plain; 3: plain software encoder
unsafe fn writer_init(r: &mut Rec, br: u32, lvl: i32) -> bool {
    let res = (|| -> windows::core::Result<bool> {
        let mut at: Option<mf::IMFAttributes> = None; mf::MFCreateAttributes(&mut at, 2)?; let at = at.unwrap();
        at.SetUINT32(&mf::MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, (lvl < 3) as u32)?;
        if let Some(m) = &r.mgr { at.SetUnknown(&mf::MF_SINK_WRITER_D3D_MANAGER, m)?; }
        if r.mgr.is_some() && r.fps >= 120 && std::env::var("CAPYOS_REC_NOLL").is_err() { let _ = at.SetUINT32(&mf::MF_LOW_LATENCY, 1); }   // no look-ahead: the encoder keeps up with 120 fps at.SetGUID(&g(0x150ff23f_4abc_478b_ac4f_e1916fba1cca), &g(0xdc6cd05d_b9d0_40ef_bd35_fa622c1ab28a))?;
        let wr = mf::MFCreateSinkWriterFromURL(&windows::core::HSTRING::from_wide(&r.path)?, None, &at)?; r.w = Some(wr.clone());
        let fs = ((r.ow as u64) << 32) | r.oh as u32 as u64; let fr = ((r.fps as u64) << 32) | 1; let par = (1u64 << 32) | 1;
        let o = mk_type(&mf::MFMediaType_Video, if r.hevc { &mf::MFVideoFormat_HEVC } else { &mf::MFVideoFormat_H264 });
        o.SetUINT32(&mf::MF_MT_AVG_BITRATE, br)?; o.SetUINT32(&mf::MF_MT_INTERLACE_MODE, mf::MFVideoInterlace_Progressive.0 as u32)?;
        o.SetUINT64(&mf::MF_MT_FRAME_SIZE, fs)?; o.SetUINT64(&mf::MF_MT_FRAME_RATE, fr)?; o.SetUINT64(&mf::MF_MT_PIXEL_ASPECT_RATIO, par)?;
        if lvl < 2 { o.SetUINT32(&g(0xad76a80b_2d5c_4e0b_b375_64e520137036), if r.hevc { 1 } else { 100 })?; set_709(&o); }
        /* big / fast modes need a high codec level (HEVC 6.2 = 186, H.264 6.2 = 62), else the encoder refuses them */
        { let mbs = ((r.ow + 15) / 16) as i64 * ((r.oh + 15) / 16) as i64 * r.fps as i64; if mbs > 1_000_000 && r.pass.is_none() { let _ = o.SetUINT32(&g(0x96f66574_11c5_4015_8666_bff516436da7), if r.hevc { if (r.ow as i64 * r.oh as i64 * r.fps as i64) > 1_069_547_520 { 186 } else { 156 } } else { if mbs > 2_073_600 { 62 } else { 52 } }); } }
        if let Some(seq) = &r.pass { o.SetBlob(&mf::MF_MT_MPEG_SEQUENCE_HEADER, seq)?; r.vs = wr.AddStream(&o)?; wr.SetInputMediaType(r.vs, &o, None)?; } else {
        r.vs = wr.AddStream(&o)?;
        let inp = mk_type(&mf::MFMediaType_Video, &mf::MFVideoFormat_NV12);
        inp.SetUINT32(&mf::MF_MT_INTERLACE_MODE, mf::MFVideoInterlace_Progressive.0 as u32)?;
        inp.SetUINT64(&mf::MF_MT_FRAME_SIZE, fs)?; inp.SetUINT64(&mf::MF_MT_FRAME_RATE, fr)?; inp.SetUINT64(&mf::MF_MT_PIXEL_ASPECT_RATIO, par)?;
        inp.SetUINT32(&mf::MF_MT_DEFAULT_STRIDE, r.ow as u32)?; inp.SetUINT32(&mf::MF_MT_ALL_SAMPLES_INDEPENDENT, 1)?;
        if lvl < 2 { set_709(&inp); }
        let mut ep: Option<mf::IMFAttributes> = None;
        if lvl == 0 { mf::MFCreateAttributes(&mut ep, 3)?; let e = ep.as_ref().unwrap(); e.SetUINT32(&g(0x1c0608e9_370c_4710_8a58_cb6181c42423), 2)?; e.SetUINT32(&g(0xf7222374_2144_4815_b550_a37f8e12ee52), br)?; e.SetUINT32(&g(0x95f31b26_95a4_41aa_9303_246a7fc6eef1), (r.fps * 2) as u32)?;
            if r.fps >= 120 || r.ow * r.oh > 2560 * 1440 { let _ = e.SetUINT32(&g(0x98332df8_03cd_476b_89fa_3f9e442dec9f), 0); } }
        wr.SetInputMediaType(r.vs, &inp, ep.as_ref())?; }
        if r.cc.is_some() {
            let ao = mk_type(&mf::MFMediaType_Audio, &mf::MFAudioFormat_AAC);
            ao.SetUINT32(&mf::MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?; ao.SetUINT32(&mf::MF_MT_AUDIO_SAMPLES_PER_SECOND, r.sr)?; ao.SetUINT32(&mf::MF_MT_AUDIO_NUM_CHANNELS, 2)?; ao.SetUINT32(&mf::MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 24000)?;
            let ai = mk_type(&mf::MFMediaType_Audio, &mf::MFAudioFormat_PCM);
            ai.SetUINT32(&mf::MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?; ai.SetUINT32(&mf::MF_MT_AUDIO_SAMPLES_PER_SECOND, r.sr)?; ai.SetUINT32(&mf::MF_MT_AUDIO_NUM_CHANNELS, 2)?; ai.SetUINT32(&mf::MF_MT_AUDIO_BLOCK_ALIGNMENT, 4)?; ai.SetUINT32(&mf::MF_MT_AUDIO_AVG_BYTES_PER_SECOND, r.sr * 4)?;
            if let Ok(s) = wr.AddStream(&ao) { r.as_ = s; if wr.SetInputMediaType(s, &ai, None).is_ok() { r.hasAudio = true; } }
        }
        Ok(wr.BeginWriting().is_ok())
    })();
    res.unwrap_or(false)
}
unsafe fn write_sample(r: &Rec, stream: u32, data: &[u8], t: i64, dur: i64) {
    let Ok(b) = mf::MFCreateMemoryBuffer(data.len() as u32) else { return };
    let mut p: *mut u8 = null_mut(); if b.Lock(&mut p, None, None).is_ok() { std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len()); let _ = b.Unlock(); }
    let _ = b.SetCurrentLength(data.len() as u32);
    if let Ok(s) = mf::MFCreateSample() { let _ = s.AddBuffer(&b); let _ = s.SetSampleTime(t); let _ = s.SetSampleDuration(dur); let _l = r.cs.lock().unwrap(); if let Some(w) = &r.w { let _ = w.WriteSample(stream, &s); } }
}
unsafe fn write_vbuf(r: &Rec, b: &mf::IMFMediaBuffer, t: i64, dur: i64) -> bool {
    let mut ok = false;
    if let Ok(s) = mf::MFCreateSample() { let _ = s.AddBuffer(b); let _ = s.SetSampleTime(t); let _ = s.SetSampleDuration(dur); let _l = r.cs.lock().unwrap(); if let Some(w) = &r.w { ok = w.WriteSample(r.vs, &s).is_ok(); } }
    if ok { r.vframes.fetch_add(1, SeqCst); } ok
}
// ---- DXGI desktop duplication ----
use windows::Win32::Graphics::{Direct3D11 as d3d, Dxgi as dxgi};
struct Dda { dev: d3d::ID3D11Device, ctx: d3d::ID3D11DeviceContext, dup: dxgi::IDXGIOutputDuplication, stage: d3d::ID3D11Texture2D, have: bool, dirty: bool }
unsafe fn dda_init(mon: RECT) -> Option<Dda> {
    use windows::core::Interface;
    let f: dxgi::IDXGIFactory1 = dxgi::CreateDXGIFactory1().ok()?;
    let mut found: Option<(dxgi::IDXGIAdapter1, dxgi::IDXGIOutput)> = None; let mut i = 0;
    while found.is_none() { let Ok(ad) = f.EnumAdapters1(i) else { break }; i += 1; let mut k = 0;
        while let Ok(out) = ad.EnumOutputs(k) { k += 1; if let Ok(od) = out.GetDesc() { let dc = od.DesktopCoordinates;
            if od.AttachedToDesktop.as_bool() && dc.left == mon.left && dc.top == mon.top && dc.right == mon.right && dc.bottom == mon.bottom && (od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_IDENTITY || od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_UNSPECIFIED) { found = Some((ad.clone(), out)); break; } } } }
    let (ad, out) = found?;
    let fl = [windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_10_1, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_10_0, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_9_3];
    let mut dev: Option<d3d::ID3D11Device> = None; let mut ctx: Option<d3d::ID3D11DeviceContext> = None;
    d3d::D3D11CreateDevice(&ad, windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN, None, d3d::D3D11_CREATE_DEVICE_BGRA_SUPPORT, Some(&fl), d3d::D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).ok()?;
    let (dev, ctx) = (dev?, ctx?);
    let o1: dxgi::IDXGIOutput1 = out.cast().ok()?; let dup = o1.DuplicateOutput(&dev).ok()?;
    let dd = dup.GetDesc(); let (w, h) = (dd.ModeDesc.Width as i32, dd.ModeDesc.Height as i32);
    if w != mon.right - mon.left || h != mon.bottom - mon.top { return None; }
    let td = d3d::D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: d3d::D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: d3d::D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0 };
    let mut stage: Option<d3d::ID3D11Texture2D> = None; dev.CreateTexture2D(&td, None, Some(&mut stage)).ok()?;
    Some(Dda { dev, ctx, dup, stage: stage?, have: false, dirty: false })
}
/// 1: new desktop image copied into stage, 0: nothing new, -1: duplication lost
unsafe fn dda_grab(d: &mut Dda, timeout: u32) -> i32 {
    use windows::core::Interface;
    let mut fi: dxgi::DXGI_OUTDUPL_FRAME_INFO = zeroed(); let mut res: Option<dxgi::IDXGIResource> = None;
    match d.dup.AcquireNextFrame(timeout, &mut fi, &mut res) { Ok(()) => {}, Err(e) if e.code() == dxgi::DXGI_ERROR_WAIT_TIMEOUT => return 0, Err(_) => return -1 }
    let mut got = 0;
    if let Some(r) = &res { if fi.LastPresentTime != 0 || fi.AccumulatedFrames > 0 || !d.have { if let Ok(tex) = r.cast::<d3d::ID3D11Texture2D>() { d.ctx.CopyResource(&d.stage, &tex); got = 1; d.have = true; d.dirty = true; } } }
    drop(res); let _ = d.dup.ReleaseFrame(); got
}
// ---- conversion worker pool ----
struct CPool { tx: Vec<std::sync::mpsc::Sender<(usize, i32, i32, i32)>>, done: std::sync::mpsc::Receiver<()>, th: Vec<std::thread::JoinHandle<()>> }
fn pool_new(nw: usize) -> CPool {
    let (dtx, drx) = std::sync::mpsc::channel::<()>(); let mut tx = Vec::new(); let mut th = Vec::new();
    for _ in 0..nw { let (t, r) = std::sync::mpsc::channel::<(usize, i32, i32, i32)>(); let d = dtx.clone(); tx.push(t);
        th.push(std::thread::spawn(move || { unsafe { windows_sys::Win32::System::Threading::SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL); } while let Ok((cp, stage, idx, n)) = r.recv() { if cp == 0 { break; } unsafe { conv_part(&*(cp as *const Conv), stage, idx, n); } let _ = d.send(()); } })); }
    CPool { tx, done: drx, th }
}
unsafe fn conv_run(c: &Conv, p: &CPool, stage: i32) { let nw = p.tx.len(); let n = nw as i32 + 1; for (i, t) in p.tx.iter().enumerate() { let _ = t.send((c as *const Conv as usize, stage, i as i32 + 1, n)); } conv_part(c, stage, 0, n); for _ in 0..nw { let _ = p.done.recv(); } }
unsafe fn conv_frame(c: &mut Conv, p: &CPool, src: *const u8, pitch: i32, dst: *mut u8) { c.src = src; c.sp = pitch; c.dst = dst; if c.f > 1 { conv_run(c, p, 0); } conv_run(c, p, 1); }
// ---- cursor: rendered once per shape on black & white to recover alpha (+ invert mask for XOR cursors) ----
struct CurCache { hc: HCURSOR, im: CurImg }
unsafe fn cur_make(cc: &mut CurCache, hc: HCURSOR, k: f32) {
    cc.hc = hc; cc.im = CurImg { w: 0, h: 0, hx: 0, hy: 0, px: Vec::new(), inv: Vec::new() };
    let mut ii: ICONINFO = zeroed(); if GetIconInfo(hc, &mut ii) == 0 { return; }
    let mut bm: BITMAP = zeroed(); let (mut bw, mut bh) = (32, 32);
    if ii.hbmColor != 0 && GetObjectW(ii.hbmColor, size_of::<BITMAP>() as i32, &mut bm as *mut _ as *mut c_void) != 0 { bw = bm.bmWidth; bh = bm.bmHeight; }
    else if ii.hbmMask != 0 && GetObjectW(ii.hbmMask, size_of::<BITMAP>() as i32, &mut bm as *mut _ as *mut c_void) != 0 { bw = bm.bmWidth; bh = bm.bmHeight / 2; }
    let (hx, hy) = (ii.xHotspot as i32, ii.yHotspot as i32);
    if ii.hbmColor != 0 { DeleteObject(ii.hbmColor); } if ii.hbmMask != 0 { DeleteObject(ii.hbmMask); }
    let w = ((bw as f32 * k + 0.5) as i32).clamp(4, 256); let h = ((bh as f32 * k + 0.5) as i32).clamp(4, 256);
    let sdc = GetDC(0); let m = CreateCompatibleDC(sdc); ReleaseDC(0, sdc);
    let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = w; bi.bmiHeader.biHeight = -h; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32;
    let (mut pb, mut pw): (*mut c_void, *mut c_void) = (null_mut(), null_mut()); let b1 = CreateDIBSection(m, &bi, DIB_RGB_COLORS, &mut pb, 0, 0); let b2 = CreateDIBSection(m, &bi, DIB_RGB_COLORS, &mut pw, 0, 0);
    if b1 != 0 && b2 != 0 && !pb.is_null() && !pw.is_null() {
        let n = (w * h) as usize; std::ptr::write_bytes(pb as *mut u8, 0, n * 4); std::ptr::write_bytes(pw as *mut u8, 255, n * 4);
        let o = SelectObject(m, b1); DrawIconEx(m, 0, 0, hc, w, h, 0, 0, DI_NORMAL); GdiFlush();
        SelectObject(m, b2); DrawIconEx(m, 0, 0, hc, w, h, 0, 0, DI_NORMAL); GdiFlush(); SelectObject(m, o);
        let B = std::slice::from_raw_parts(pb as *const u8, n * 4); let W = std::slice::from_raw_parts(pw as *const u8, n * 4);
        let mut px = vec![0u8; n * 4]; let mut inv = vec![0u8; n]; let mut any = false;
        for i in 0..n { let db = W[i * 4] as i32 - B[i * 4] as i32; let dg = W[i * 4 + 1] as i32 - B[i * 4 + 1] as i32; let dr = W[i * 4 + 2] as i32 - B[i * 4 + 2] as i32;
            let mut a = 255 - (db + dg + dr) / 3; let q = &mut px[i * 4..i * 4 + 4];
            if B[i * 4 + 1] > 200 && W[i * 4 + 1] < 55 { inv[i] = 1; q.fill(0); any = true; continue; }
            if a <= 0 { q.fill(0); continue; }
            if a > 255 { a = 255; } any = true;
            q[0] = B[i * 4].min(a as u8); q[1] = B[i * 4 + 1].min(a as u8); q[2] = B[i * 4 + 2].min(a as u8); q[3] = a as u8; }
        if any { cc.im.px = px; cc.im.inv = inv; }
        cc.im.w = w; cc.im.h = h; cc.im.hx = (hx as f32 * k + 0.5) as i32; cc.im.hy = (hy as f32 * k + 0.5) as i32;
    }
    if b1 != 0 { DeleteObject(b1); } if b2 != 0 { DeleteObject(b2); } DeleteDC(m);
}
unsafe fn video_thread(r: &Rec) {
    windows_sys::Win32::System::Threading::SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
    if let Some(g) = REC_GPU.take() { gpu_loop(r, g); return; }
    let (sw, sh) = (r.src.right - r.src.left, r.src.bottom - r.src.top);
    let mut dd = dda_init(r.src); let had_dda = dd.is_some(); let rp = r as *const Rec as *mut Rec; (*rp).dda = had_dda;
    let (mut sdc, mut mdc, mut dib, mut old, mut gbits): (HDC, HDC, HBITMAP, HGDIOBJ, *mut c_void) = (0, 0, 0, 0, null_mut());
    let mut cv = match conv_init(sw, sh, r.ow, r.oh) { Some(c) => c, None => { gRecOn.store(0, SeqCst); return; } };
    let mut si: windows_sys::Win32::System::SystemInformation::SYSTEM_INFO = zeroed(); windows_sys::Win32::System::SystemInformation::GetSystemInfo(&mut si); let nth = ((si.dwNumberOfProcessors as i32) - 1).clamp(1, 4); let pool = pool_new((nth - 1) as usize);
    let fd = 10000000i64 / r.fps as i64; let len = (r.ow * r.oh * 3 / 2) as usize;
    let mut clean = vec![0u8; len]; let mut clean_ok = false;
    let mut last: Option<mf::IMFMediaBuffer> = None; let (mut last_cur, mut last_x, mut last_y, mut last_hc) = (false, 0, 0, 0isize); let mut changed = true;
    let mut cc = CurCache { hc: 0, im: CurImg { w: 0, h: 0, hx: 0, hy: 0, px: Vec::new(), inv: Vec::new() } }; let k = r.ow as f32 / sw as f32;
    let mut frame: i64 = 0; let mut dda_retry = GetTickCount();
    windows_sys::Win32::Media::timeBeginPeriod(1);
    while gRecOn.load(SeqCst) != 0 {
        if gRecPaused.load(SeqCst) != 0 { if let Some(d) = dd.as_mut() { dda_grab(d, 10); } else { Sleep(10); } continue; }
        let t = rec_time(); let mut want = frame * fd;
        if t < want { let ms = (want - t) / 10000;
            if dd.is_some() && ms >= 2 { let g = dda_grab(dd.as_mut().unwrap(), (ms - 1) as u32); if g < 0 { dd = dda_init(r.src); } }
            else if ms >= 2 { Sleep((ms - 1) as u32); } else { Sleep(0); }
            continue; }
        if t > want + fd * 4 { frame = t / fd; want = frame * fd; }
        if dd.is_none() && had_dda && GetTickCount().wrapping_sub(dda_retry) > 2000 { dda_retry = GetTickCount(); dd = dda_init(r.src); }
        if dd.is_some() {
            let g = dda_grab(dd.as_mut().unwrap(), 0); if g < 0 { dd = dda_init(r.src); if let Some(d) = dd.as_mut() { dda_grab(d, 50); } }
            if let Some(d) = dd.as_mut() { if d.have && d.dirty { let mut mp: d3d::D3D11_MAPPED_SUBRESOURCE = zeroed();
                if d.ctx.Map(&d.stage, 0, d3d::D3D11_MAP_READ, 0, Some(&mut mp)).is_ok() && !mp.pData.is_null() { conv_frame(&mut cv, &pool, mp.pData as *const u8, mp.RowPitch as i32, clean.as_mut_ptr()); d.ctx.Unmap(&d.stage, 0); clean_ok = true; changed = true; d.dirty = false; } } }
        }
        if dd.as_ref().map(|d| !d.have).unwrap_or(true) {
            if mdc == 0 { sdc = GetDC(0); mdc = CreateCompatibleDC(sdc);
                let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = sw; bi.bmiHeader.biHeight = -sh; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32;
                dib = CreateDIBSection(mdc, &bi, DIB_RGB_COLORS, &mut gbits, 0, 0); old = SelectObject(mdc, dib); }
            if !gbits.is_null() { BitBlt(mdc, 0, 0, sw, sh, sdc, r.src.left, r.src.top, SRCCOPY); GdiFlush(); conv_frame(&mut cv, &pool, gbits as *const u8, sw * 4, clean.as_mut_ptr()); clean_ok = true; changed = true; }
        }
        if !clean_ok { frame += 1; continue; }
        let (mut cur_on, mut cx, mut cy, mut hc) = (false, 0, 0, 0isize);
        if optRecCursor != 0 { let mut ci: CURSORINFO = zeroed(); ci.cbSize = size_of::<CURSORINFO>() as u32; if GetCursorInfo(&mut ci) != 0 && (ci.flags & CURSOR_SHOWING) != 0 && ci.hCursor != 0 { hc = ci.hCursor; if hc != cc.hc { cur_make(&mut cc, hc, k); }
            if !cc.im.px.is_empty() { cur_on = true; cx = ((ci.ptScreenPos.x - r.src.left) as f32 * k + 0.5) as i32 - cc.im.hx; cy = ((ci.ptScreenPos.y - r.src.top) as f32 * k + 0.5) as i32 - cc.im.hy; } } }
        let mut b: Option<mf::IMFMediaBuffer> = None;
        if !changed && last.is_some() && cur_on == last_cur && (!cur_on || (cx == last_x && cy == last_y && hc == last_hc)) { b = last.clone(); }
        else if let Ok(nb) = mf::MFCreateMemoryBuffer(len as u32) { let mut q: *mut u8 = null_mut(); if nb.Lock(&mut q, None, None).is_ok() { std::ptr::copy_nonoverlapping(clean.as_ptr(), q, len); if cur_on { nv12_blend(std::slice::from_raw_parts_mut(q, len), r.ow, r.oh, &cc.im, cx, cy); } let _ = nb.Unlock(); } let _ = nb.SetCurrentLength(len as u32); last = Some(nb.clone()); b = Some(nb); }
        changed = false; last_cur = cur_on; last_x = cx; last_y = cy; last_hc = hc;
        if let Some(b) = b { write_vbuf(r, &b, want, fd); }
        frame += 1;
    }
    windows_sys::Win32::Media::timeEndPeriod(1);
    for t in pool.tx.iter() { let _ = t.send((0, 0, 0, 0)); } for th in pool.th { let _ = th.join(); }
    if mdc != 0 { SelectObject(mdc, old); DeleteObject(dib); DeleteDC(mdc); ReleaseDC(0, sdc); }
}
unsafe fn rec_thread(rp: SendPtr<Rec>) {
    use windows::Win32::System::Com::*;
    let r = &mut *rp.0; let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let _ = mf::MFStartup(mf::MF_VERSION, mf::MFSTARTUP_FULL);
    let del = |p: &WS| { let zp = z(p); windows_sys::Win32::Storage::FileSystem::DeleteFileW(zp.as_ptr()); };
    if optRecAudio != 0 { audio_init(r); }
    let br = RQ[gRecQ as usize].br; let mut ok = false;
    /* GPU: desktop -> colour convert + scale on the video card -> hardware encoder, no CPU copies.
       H.264 tops out at 4K60 (level 5.2), so faster/larger modes use HEVC first */
    if let Some((mut gp, mgr)) = gpu_init(r.src, r.ow, r.oh, r.fps) {
        if gp.wgc.is_some() && std::env::var("CAPYOS_REC_NONV").is_err() { if let Some(nvx) = nv_init(&gp.dev, &gp.vdev, &gp.venum, r.ow, r.oh, r.fps, br) {
            r.pass = Some(nvx.seq.clone()); r.mgr = None; r.hevc = false; ok = writer_init(r, br, 2);
            if ok { gp.nv = Some(nvx); rec_log("writer: nvenc passthrough"); } else { let mut nvx = nvx; nv_close(&mut nvx); r.pass = None; r.w = None; del(&r.path); r.hasAudio = false; rec_log("writer passthrough failed"); } } }
        r.mgr = Some(mgr); let mbs = ((r.ow + 15) / 16) as i64 * ((r.oh + 15) / 16) as i64 * r.fps as i64; let first_hevc = mbs > 2_073_600 && std::env::var("CAPYOS_REC_H264").is_err();
        if !ok { 'enc: for hv in [first_hevc, !first_hevc] { r.hevc = hv; for lvl in 0..3 { let t0 = GetTickCount(); ok = writer_init(r, br, lvl); rec_log(&format!("writer hevc={} lvl={} ok={} {}ms", hv, lvl, ok, GetTickCount().wrapping_sub(t0))); if ok { break 'enc; } r.w = None; del(&r.path); r.hasAudio = false; } } } else { r.mgr = None; }
        if ok { REC_GPU = Some(gp); rec_log(&format!("gpu {}x{}@{} {}", r.ow, r.oh, r.fps, if r.hevc { "hevc" } else { "h264" })); }
        else { r.mgr = None; r.hevc = false; drop(gp); rec_log("gpu writer failed, cpu path"); }
    } else { rec_log("gpu init failed, cpu path"); }
    if !ok { r.ow = r.cw; r.oh = r.ch; }
    for lvl in 0..4 { if ok { break; } ok = writer_init(r, br, lvl); if !ok { r.w = None; del(&r.path); r.hasAudio = false; } }
    if !ok && r.cc.is_some() { r.cc = None; for lvl in 0..4 { if ok { break; } ok = writer_init(r, br, lvl); if !ok { r.w = None; del(&r.path); } } }
    if !ok { r.w = None; del(&r.path); gRecOn.store(0, SeqCst); r.ok = false; r.cc = None; r.ac = None; let _ = mf::MFShutdown(); CoUninitialize(); r.done.store(1, SeqCst); PostMessageW(gW, WM_RECDONE, 0, rp.0 as isize); return; }
    gRecStartQ = qpc(); gRecPausedTotal = 0; VREADY.store(REC_GPU.is_none(), SeqCst);   // GPU path: the clock starts with the first encoded frame
    let vp = SendPtr(rp.0); let vt = std::thread::spawn(move || { let vp = vp; unsafe { video_thread(&*vp.0) } });
    if r.hasAudio { let _ = r.ac.as_ref().unwrap().Start(); }
    let mut written: u64 = 0; let mut buf = vec![0i16; (r.sr * 2 + 8) as usize];
    while gRecOn.load(SeqCst) != 0 {
        Sleep(10);
        if !r.hasAudio { continue; }
        let cc = r.cc.as_ref().unwrap();
        if !VREADY.load(SeqCst) { while let Ok(pk) = cc.GetNextPacketSize() { if pk == 0 { break; } let mut d: *mut u8 = null_mut(); let mut nf = 0u32; let mut fl = 0u32; if cc.GetBuffer(&mut d, &mut nf, &mut fl, None, None).is_err() { break; } let _ = cc.ReleaseBuffer(nf); } continue; } let mut n = 0usize; let maxn = r.sr as usize;
        while let Ok(pk) = cc.GetNextPacketSize() { if pk == 0 { break; }
            let mut d: *mut u8 = null_mut(); let mut nf = 0u32; let mut fl = 0u32;
            if cc.GetBuffer(&mut d, &mut nf, &mut fl, None, None).is_err() { break; }
            if gRecPaused.load(SeqCst) == 0 { let mut i = 0u32; while i < nf && n < maxn { for c in 0..2usize { let ch = if (c as i32) < r.ach { c } else { 0 }; let idx = i as usize * r.ach as usize + ch;
                    let mut v = if fl & windows::Win32::Media::Audio::AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 { 0.0 } else if r.afloat { *(d as *const f32).add(idx) } else { *(d as *const i16).add(idx) as f32 / 32768.0 };
                    if v > 1.0 { v = 1.0; } if v < -1.0 { v = -1.0; } buf[n * 2 + c] = (v * 32767.0) as i16; } i += 1; n += 1; } }
            let _ = cc.ReleaseBuffer(nf);
        }
        if gRecPaused.load(SeqCst) != 0 { continue; }
        let expect = (rec_time() as f64 * r.sr as f64 / 10000000.0) as u64;
        if expect > written + n as u64 + (r.sr / 20) as u64 { let mut gp = (expect - written - n as u64 - (r.sr / 50) as u64) as usize; if gp > maxn { gp = maxn; } let zb = vec![0u8; gp * 4]; let zt = (written as f64 * 10000000.0 / r.sr as f64) as i64; let zd = (gp as f64 * 10000000.0 / r.sr as f64) as i64; write_sample(r, r.as_, &zb, zt, zd); written += gp as u64; }
        if n > 0 { let t = (written as f64 * 10000000.0 / r.sr as f64) as i64; let dur = (n as f64 * 10000000.0 / r.sr as f64) as i64; let bytes = std::slice::from_raw_parts(buf.as_ptr() as *const u8, n * 4); write_sample(r, r.as_, bytes, t, dur); written += n as u64; }
    }
    let _ = vt.join();
    if r.hasAudio { let _ = r.ac.as_ref().unwrap().Stop(); }
    { let _l = r.cs.lock().unwrap(); r.ok = r.vframes.load(SeqCst) > 0 && r.w.as_ref().map(|w| w.Finalize().is_ok()).unwrap_or(false); }
    rec_log(&format!("done ok={} frames={} dropped={} secs={:.2}", r.ok, r.vframes.load(SeqCst), r.dropped.load(SeqCst), rec_time() as f64 / 1e7));
    r.mgr = None;
    r.w = None;
    if r.vframes.load(SeqCst) == 0 { del(&r.path); }
    r.cc = None; r.ac = None;
    let _ = mf::MFShutdown(); CoUninitialize();
    r.done.store(1, SeqCst);
    PostMessageW(gW, WM_RECDONE, 0, rp.0 as isize);
}
pub unsafe fn rec_start() {
    if gRecOn.load(SeqCst) != 0 || gRecBusy != 0 { return; }
    rec_dir();
    if gDev != 0 { if let Ok(d) = std::env::var("CAPYOS_REC_DIR") { gRecDir = w(&d); } }   // tests: never into the user's Videos
    let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; let c = POINT { x: (gMon.left + gMon.right) / 2, y: (gMon.top + gMon.bottom) / 2 }; GetMonitorInfoW(MonitorFromPoint(c, MONITOR_DEFAULTTOPRIMARY), &mut mi);
    let src = mi.rcMonitor; let (sw, sh) = (src.right - src.left, src.bottom - src.top);
    let rh = RQ[gRecQ as usize].h; let mut th = rh; if th == 0 || th > sh { th = sh; }
    let ch = th & !1; let mut cw = ((sw as f64 * th as f64 / sh as f64 + 0.5) as i32) & !3; if cw > sw { cw = sw & !3; }
    let oh = (if rh > 0 { rh } else { sh }) & !1; let ow = ((sw as f64 * oh as f64 / sh as f64 + 0.5) as i32) & !3;
    let st = local_time();
    let path = wcap(&cf!("%ls\\CapyOS Videos_%04d-%02d-%02d_%02d-%02d-%02d.mp4", &gRecDir, st.wYear as i32, st.wMonth as i32, st.wDay as i32, st.wHour as i32, st.wMinute as i32, st.wSecond as i32), 260);
    let r = Box::new(Rec { w: None, vs: 0, as_: 0, hasAudio: false, cs: std::sync::Mutex::new(()), ow, oh, fps: RQ[gRecQ as usize].fps, src, path, ok: false, ac: None, cc: None, ach: 0, afloat: false, abits: 0, sr: 0, vframes: AtomicI32::new(0), dda: false, done: AtomicI32::new(0), cw, ch, hevc: false, mgr: None, dropped: AtomicI32::new(0), pass: None });
    gRec = Box::into_raw(r); gRecOn.store(1, SeqCst); gRecPaused.store(0, SeqCst); gRecBusy = 1;
    SetWindowDisplayAffinity(gW, if optHideCap != 0 { 0x11 } else { 0 });
    let reason = zs(UI(24)); windows_sys::Win32::System::Shutdown::ShutdownBlockReasonCreate(gW, reason.as_ptr());
    let p = SendPtr(gRec); spawn(move || unsafe { rec_thread(p) });
    toast(&w(UI(25)), 4);
}
pub unsafe fn rec_pause() {
    if gRecOn.load(SeqCst) == 0 { return; } let q = qpc();
    if gRecPaused.load(SeqCst) != 0 { gRecPausedTotal += q - gRecPauseQ; gRecPaused.store(0, SeqCst); toast(&w(UI(26)), 4); }
    else { gRecPauseQ = q; gRecPaused.store(1, SeqCst); toast(&w(UI(27)), 4); }
}
pub unsafe fn rec_stop() { if gRecOn.load(SeqCst) == 0 { return; } if gRecPaused.load(SeqCst) != 0 { let q = qpc(); gRecPausedTotal += q - gRecPauseQ; gRecPaused.store(0, SeqCst); } gRecOn.store(0, SeqCst); toast(&w(UI(28)), 4); }
/// block until the current recording is finalized (exit / shutdown) so the MP4 is always playable
pub unsafe fn rec_wait_saved(max_ms: u32) {
    let t0 = GetTickCount();
    while gRecBusy != 0 && !(!gRec.is_null() && (*gRec).done.load(SeqCst) != 0) && GetTickCount().wrapping_sub(t0) < max_ms { let mut m2: MSG = zeroed(); while PeekMessageW(&mut m2, 0, WM_RECDONE, WM_RECDONE, PM_REMOVE) != 0 { DispatchMessageW(&m2); } if gRecBusy != 0 { Sleep(20); } }
}
pub unsafe fn rec_done(lp: LPARAM) {
    let r = Box::from_raw(lp as *mut Rec); gRecBusy = 0; gRecOn.store(0, SeqCst); apply_capture_hide(); windows_sys::Win32::System::Shutdown::ShutdownBlockReasonDestroy(gW);
    if r.ok { gRecLast = r.path.clone(); toast(&w(UI(163)), 0); } else { toast(&w(UI(164)), 3); }
    gRec = null_mut(); kick();
}
pub unsafe fn rec_shutdown() { if !gRec.is_null() { gRecOn.store(0, SeqCst); rec_wait_saved(60000); } }

// ---------- GPU recorder: duplication -> video processor (BGRA -> NV12 + scale) -> hardware encoder ----------
fn rec_log(m: &str) { unsafe { if gDev == 0 { return; } } use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("nb_rec.log")) { let _ = writeln!(f, "{}", m); } }
struct Gpu { dev: d3d::ID3D11Device, ctx: d3d::ID3D11DeviceContext, vctx: d3d::ID3D11VideoContext, vdev: d3d::ID3D11VideoDevice, venum: d3d::ID3D11VideoProcessorEnumerator, vp: d3d::ID3D11VideoProcessor,
    out: Option<dxgi::IDXGIOutput1>, dup: Option<dxgi::IDXGIOutputDuplication>, desk: d3d::ID3D11Texture2D, comp: d3d::ID3D11Texture2D, iview: d3d::ID3D11VideoProcessorInputView, cst: d3d::ID3D11Texture2D,
    alloc: mf::IMFVideoSampleAllocatorEx, oviews: Vec<(usize, u32, d3d::ID3D11VideoProcessorOutputView)>, have: bool, sw: i32, sh: i32, dirty: bool, lastcur: (isize, i32, i32, bool), nv: Option<Nvenc>,
    wgc: Option<(windows::Graphics::Capture::Direct3D11CaptureFramePool, windows::Graphics::Capture::GraphicsCaptureSession)> }
unsafe impl Send for Gpu {}
static mut REC_GPU: Option<Gpu> = None;
const CST: i32 = 256;
unsafe fn tex2d(dev: &d3d::ID3D11Device, w: i32, h: i32, usage: d3d::D3D11_USAGE, bind: u32, cpu: u32) -> Option<d3d::ID3D11Texture2D> {
    let td = d3d::D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: cpu, MiscFlags: 0 };
    let mut t = None; dev.CreateTexture2D(&td, None, Some(&mut t)).ok()?; t }
unsafe fn tex2d_misc(dev: &d3d::ID3D11Device, w: i32, h: i32, bind: u32, misc: u32) -> Option<d3d::ID3D11Texture2D> {
    let td = d3d::D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: d3d::D3D11_USAGE_DEFAULT, BindFlags: bind, CPUAccessFlags: 0, MiscFlags: misc };
    let mut t = None; dev.CreateTexture2D(&td, None, Some(&mut t)).ok()?; t }
unsafe fn mk_dev(ad: &dxgi::IDXGIAdapter1) -> Option<(d3d::ID3D11Device, d3d::ID3D11DeviceContext)> {
    use windows::core::Interface;
    let fl = [windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_1, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_10_1];
    let mut dev: Option<d3d::ID3D11Device> = None; let mut ctx: Option<d3d::ID3D11DeviceContext> = None;
    d3d::D3D11CreateDevice(ad, windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN, None, d3d::D3D11_CREATE_DEVICE_BGRA_SUPPORT | d3d::D3D11_CREATE_DEVICE_VIDEO_SUPPORT, Some(&fl), d3d::D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).ok()?;
    let (dev, ctx) = (dev?, ctx?); if let Ok(mt) = ctx.cast::<d3d::ID3D11Multithread>() { let _ = mt.SetMultithreadProtected(true); } Some((dev, ctx))
}
/// Windows Graphics Capture of the monitor on the given device (Windows composes the cursor in)
unsafe fn wgc_start(dev: &d3d::ID3D11Device, mon: RECT) -> Option<(windows::Graphics::Capture::Direct3D11CaptureFramePool, windows::Graphics::Capture::GraphicsCaptureSession, i32, i32)> {
    use windows::core::Interface; use windows::Graphics::Capture::*;
    let c = POINT { x: (mon.left + mon.right) / 2, y: (mon.top + mon.bottom) / 2 }; let hm = MonitorFromPoint(c, MONITOR_DEFAULTTOPRIMARY);
    let interop = windows::core::factory::<GraphicsCaptureItem, windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop>().ok()?;
    let item: GraphicsCaptureItem = interop.CreateForMonitor(windows::Win32::Graphics::Gdi::HMONITOR(hm as _)).ok()?;
    let dd: dxgi::IDXGIDevice = dev.cast().ok()?; let insp = windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11DeviceFromDXGIDevice(&dd).ok()?;
    let wdev: windows::Graphics::DirectX::Direct3D11::IDirect3DDevice = insp.cast().ok()?;
    let sz = item.Size().ok()?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&wdev, windows::Graphics::DirectX::DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, sz).ok()?;
    let ses = pool.CreateCaptureSession(&item).ok()?;
    let _ = ses.SetIsCursorCaptureEnabled(optRecCursor != 0); let _ = ses.SetIsBorderRequired(false);
    let _ = ses.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: 10000 });   // as fast as the screen refreshes
    ses.StartCapture().ok()?;
    Some((pool, ses, sz.Width, sz.Height))
}
/// newest WGC frame into `desk` (polls up to `timeout` ms)
unsafe fn wgc_grab(g: &mut Gpu, pool: windows::Graphics::Capture::Direct3D11CaptureFramePool, timeout: u32) -> i32 {
    use windows::core::Interface;
    let t0 = GetTickCount();
    loop {
        let mut last = None; while let Ok(f) = pool.TryGetNextFrame() { last = Some(f); }
        if let Some(f) = last { if let Ok(sf) = f.Surface() { if let Ok(acc) = sf.cast::<windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess>() {
            if let Ok(tex) = acc.GetInterface::<d3d::ID3D11Texture2D>() { let mut td: d3d::D3D11_TEXTURE2D_DESC = zeroed(); tex.GetDesc(&mut td);
                if td.Width as i32 == g.sw && td.Height as i32 == g.sh { g.ctx.CopyResource(&g.desk, &tex); g.have = true; } } } } let _ = f.Close(); return 1; }
        if GetTickCount().wrapping_sub(t0) >= timeout { return 0; } Sleep(1);
    }
}
unsafe fn gpu_init(mon: RECT, ow: i32, oh: i32, fps: i32) -> Option<(Gpu, mf::IMFDXGIDeviceManager)> {
    use windows::core::Interface;
    let f: dxgi::IDXGIFactory1 = dxgi::CreateDXGIFactory1().ok()?;
    /* 1. the strongest GPU (high-performance preference) with Windows Graphics Capture */
    let mut pick: Option<(d3d::ID3D11Device, d3d::ID3D11DeviceContext, Option<dxgi::IDXGIOutput1>, Option<dxgi::IDXGIOutputDuplication>, Option<(windows::Graphics::Capture::Direct3D11CaptureFramePool, windows::Graphics::Capture::GraphicsCaptureSession)>, i32, i32)> = None;
    if std::env::var("CAPYOS_REC_NOWGC").is_err() && (fps <= 60 || nvenc_available() || std::env::var("CAPYOS_REC_WGC").is_ok()) { if let Ok(f6) = f.cast::<dxgi::IDXGIFactory6>() { if let Ok(ad) = f6.EnumAdapterByGpuPreference::<dxgi::IDXGIAdapter1>(0, dxgi::DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE) {
        if let Ok(dsc) = ad.GetDesc1() { rec_log(&format!("wgc adapter {}", String::from_utf16_lossy(cut0(&dsc.Description)))); }
        if let Some((dev, ctx)) = mk_dev(&ad) { if let Some((pool, ses, w2, h2)) = wgc_start(&dev, mon) { pick = Some((dev, ctx, None, None, Some((pool, ses)), w2, h2)); } else { rec_log("wgc start failed"); } } } } }
    /* 2. desktop duplication on the GPU that drives this screen */
    if pick.is_none() {
        let mut found: Option<(dxgi::IDXGIAdapter1, dxgi::IDXGIOutput)> = None; let mut i = 0;
        while found.is_none() { let Ok(ad) = f.EnumAdapters1(i) else { break }; i += 1; let mut k = 0;
            while let Ok(out) = ad.EnumOutputs(k) { k += 1; if let Ok(od) = out.GetDesc() { let dc = od.DesktopCoordinates;
                if od.AttachedToDesktop.as_bool() && dc.left == mon.left && dc.top == mon.top && dc.right == mon.right && dc.bottom == mon.bottom && (od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_IDENTITY || od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_UNSPECIFIED) { found = Some((ad.clone(), out)); break; } } } }
        let (ad, out) = found?; if let Ok(dsc) = ad.GetDesc1() { rec_log(&format!("dda adapter {}", String::from_utf16_lossy(cut0(&dsc.Description)))); }
        let (dev, ctx) = mk_dev(&ad)?;
        let o1: dxgi::IDXGIOutput1 = out.cast().ok()?; let dup = match o1.DuplicateOutput(&dev) { Ok(d) => d, Err(e) => { rec_log(&format!("gpu: duplicate {:?}", e)); return None; } };
        let dd = dup.GetDesc(); let (w2, h2) = (dd.ModeDesc.Width as i32, dd.ModeDesc.Height as i32);
        if w2 != mon.right - mon.left || h2 != mon.bottom - mon.top { rec_log("gpu: size mismatch"); return None; }
        pick = Some((dev, ctx, Some(o1), Some(dup), None, w2, h2));
    }
    let (dev, ctx, o1, dup, wgc, sw, sh) = pick?;
    let rt = (d3d::D3D11_BIND_RENDER_TARGET.0 | d3d::D3D11_BIND_SHADER_RESOURCE.0) as u32;
    let desk = tex2d(&dev, sw, sh, d3d::D3D11_USAGE_DEFAULT, rt, 0)?; let comp = tex2d_misc(&dev, sw, sh, rt, d3d::D3D11_RESOURCE_MISC_GDI_COMPATIBLE.0 as u32).or_else(|| tex2d(&dev, sw, sh, d3d::D3D11_USAGE_DEFAULT, rt, 0))?;
    let cst = tex2d(&dev, CST, CST, d3d::D3D11_USAGE_STAGING, 0, (d3d::D3D11_CPU_ACCESS_READ.0 | d3d::D3D11_CPU_ACCESS_WRITE.0) as u32)?;
    let vdev: d3d::ID3D11VideoDevice = dev.cast().ok()?; let vctx: d3d::ID3D11VideoContext = ctx.cast().ok()?;
    let rate = dxgi::Common::DXGI_RATIONAL { Numerator: fps as u32, Denominator: 1 };
    let cd = d3d::D3D11_VIDEO_PROCESSOR_CONTENT_DESC { InputFrameFormat: d3d::D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE, InputFrameRate: rate, InputWidth: sw as u32, InputHeight: sh as u32, OutputFrameRate: rate, OutputWidth: ow as u32, OutputHeight: oh as u32, Usage: if fps >= 120 { d3d::D3D11_VIDEO_USAGE_OPTIMAL_SPEED } else { d3d::D3D11_VIDEO_USAGE_OPTIMAL_QUALITY } };
    let venum = match vdev.CreateVideoProcessorEnumerator(&cd) { Ok(v) => v, Err(e) => { rec_log(&format!("gpu: vp enum {:?}", e)); return None; } };
    let vp = vdev.CreateVideoProcessor(&venum, 0).ok()?;
    let mut ivd: d3d::D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC = zeroed(); ivd.ViewDimension = d3d::D3D11_VPIV_DIMENSION_TEXTURE2D;
    let mut iview = None; if vdev.CreateVideoProcessorInputView(if wgc.is_some() { &desk } else { &comp }, &venum, &ivd, Some(&mut iview)).is_err() { rec_log("gpu: input view"); return None; } let iview = iview?;
    vctx.VideoProcessorSetStreamFrameFormat(&vp, 0, d3d::D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE);
    vctx.VideoProcessorSetStreamAutoProcessingMode(&vp, 0, false);
    /* full-range RGB in, BT.709 limited-range YUV out (what players expect) */
    let cin = d3d::D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: 0 }; let cout = d3d::D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: (1 << 2) | (1 << 4) };
    vctx.VideoProcessorSetStreamColorSpace(&vp, 0, &cin); vctx.VideoProcessorSetOutputColorSpace(&vp, &cout);
    let mut tok = 0u32; let mut mgr: Option<mf::IMFDXGIDeviceManager> = None; mf::MFCreateDXGIDeviceManager(&mut tok, &mut mgr).ok()?; let mgr = mgr?; mgr.ResetDevice(&dev, tok).ok()?;
    let mut ap: *mut c_void = null_mut(); mf::MFCreateVideoSampleAllocatorEx(&mf::IMFVideoSampleAllocatorEx::IID, &mut ap).ok()?; let alloc = mf::IMFVideoSampleAllocatorEx::from_raw(ap);
    alloc.SetDirectXManager(&mgr).ok()?;
    let t = mk_type(&mf::MFMediaType_Video, &mf::MFVideoFormat_NV12); let _ = t.SetUINT64(&mf::MF_MT_FRAME_SIZE, ((ow as u64) << 32) | oh as u32 as u64); let _ = t.SetUINT64(&mf::MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1);
    let _ = t.SetUINT32(&mf::MF_MT_INTERLACE_MODE, mf::MFVideoInterlace_Progressive.0 as u32); let _ = t.SetUINT64(&mf::MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1);
    let mut ok = false;
    for bind in [d3d::D3D11_BIND_RENDER_TARGET.0 as u32 | 0x400 /* VIDEO_ENCODER */, d3d::D3D11_BIND_RENDER_TARGET.0 as u32] {
        let mut at: Option<mf::IMFAttributes> = None; if mf::MFCreateAttributes(&mut at, 2).is_err() { continue; } let at = at.unwrap();
        let _ = at.SetUINT32(&mf::MF_SA_D3D11_BINDFLAGS, bind);
        if alloc.InitializeSampleAllocatorEx(12, 48, &at, &t).is_ok() { ok = true; break; } }
    if !ok { rec_log("gpu: sample allocator"); return None; }
    Some((Gpu { dev, ctx, vctx, vdev, venum, vp, out: o1, dup, desk, comp, iview, cst, alloc, oviews: Vec::new(), have: false, sw, sh, dirty: true, lastcur: (0, 0, 0, false), nv: None, wgc }, mgr))
}
/// 1: a new desktop image, 0: nothing new, -1: duplication lost
unsafe fn gpu_grab(g: &mut Gpu, timeout: u32) -> i32 {
    use windows::core::Interface;
    if let Some((pool, _)) = &g.wgc { return wgc_grab(g, pool.clone(), timeout); }
    let Some(dup) = &g.dup else { return -1 };
    let mut fi: dxgi::DXGI_OUTDUPL_FRAME_INFO = zeroed(); let mut res: Option<dxgi::IDXGIResource> = None;
    match dup.AcquireNextFrame(timeout, &mut fi, &mut res) { Ok(()) => {}, Err(e) if e.code() == dxgi::DXGI_ERROR_WAIT_TIMEOUT => return 0, Err(_) => { g.dup = None; return -1; } }
    let mut got = 0;
    if let Some(r) = &res { if fi.LastPresentTime != 0 || fi.AccumulatedFrames > 0 || !g.have { if let Ok(tex) = r.cast::<d3d::ID3D11Texture2D>() { g.ctx.CopyResource(&g.desk, &tex); g.have = true; g.dirty = true; got = 1; } } }
    drop(res); let _ = dup.ReleaseFrame(); got
}
unsafe fn gpu_relost(g: &mut Gpu) { if g.wgc.is_some() { Sleep(5); return; } g.dup = g.out.as_ref().and_then(|o| o.DuplicateOutput(&g.dev).ok()); if g.dup.is_none() { Sleep(30); } }
/// the cursor is drawn into the frame on the video card side: read back only the small square under it, blend, write back
unsafe fn gpu_cursor(g: &Gpu, ci: &CurImg, x0: i32, y0: i32) {
    let (x1, y1) = (x0.max(0), y0.max(0)); let (x2, y2) = ((x0 + ci.w).min(g.sw).min(x1 + CST), (y0 + ci.h).min(g.sh).min(y1 + CST)); if x2 <= x1 || y2 <= y1 { return; }
    let (w, h) = (x2 - x1, y2 - y1);
    let bx = d3d::D3D11_BOX { left: x1 as u32, top: y1 as u32, front: 0, right: x2 as u32, bottom: y2 as u32, back: 1 };
    g.ctx.CopySubresourceRegion(&g.cst, 0, 0, 0, 0, &g.comp, 0, Some(&bx));
    let mut mp: d3d::D3D11_MAPPED_SUBRESOURCE = zeroed();
    if g.ctx.Map(&g.cst, 0, d3d::D3D11_MAP_READ_WRITE, 0, Some(&mut mp)).is_err() || mp.pData.is_null() { return; }
    let base = mp.pData as *mut u8; let pitch = mp.RowPitch as usize;
    for j in 0..h { let cy = y1 + j - y0; for i in 0..w { let cx = x1 + i - x0; let k = (cy * ci.w + cx) as usize; let d = base.add(j as usize * pitch + i as usize * 4);
        if !ci.inv.is_empty() && ci.inv[k] != 0 { *d = 255 - *d; *d.add(1) = 255 - *d.add(1); *d.add(2) = 255 - *d.add(2); continue; }
        let a = ci.px[k * 4 + 3] as u32; if a == 0 { continue; } let ia = 255 - a;
        for c in 0..3 { *d.add(c) = (ci.px[k * 4 + c] as u32 + (*d.add(c) as u32 * ia + 127) / 255).min(255) as u8; } } }
    g.ctx.Unmap(&g.cst, 0);
    let sb = d3d::D3D11_BOX { left: 0, top: 0, front: 0, right: w as u32, bottom: h as u32, back: 1 };
    g.ctx.CopySubresourceRegion(&g.comp, 0, x1 as u32, y1 as u32, 0, &g.cst, 0, Some(&sb));
}
/// one video frame: compose, convert/scale on the GPU into an encoder surface, hand it to the writer
unsafe fn gpu_emit(g: &mut Gpu, r: &Rec, cur: Option<(HCURSOR, i32, i32)>, t: i64, dur: i64) -> bool {
    use windows::core::Interface;
    if !g.have { return false; }
    if let Some(mut nvx) = g.nv.take() { let ok = nv_emit(g, &mut nvx, r, t, dur); g.nv = Some(nvx); return ok; }
    let synth = SYNTH; let q0 = qpc();
    if !synth && g.wgc.is_none() { let lc = match cur { Some((hc, x, y)) => (hc as isize, x, y, true), None => (0, 0, 0, false) };
        if g.dirty || lc != g.lastcur { g.ctx.CopyResource(&g.comp, &g.desk); if let Some((hc, x, y)) = cur { gpu_cursor_gdi(g, hc, x, y); } g.dirty = false; g.lastcur = lc; } }
    let q1 = qpc(); let Ok(sm) = g.alloc.AllocateSample() else { r.dropped.fetch_add(1, SeqCst); return false };   // the encoder is behind: skip this frame
    let Ok(buf) = sm.GetBufferByIndex(0) else { return false }; let Ok(dx) = buf.cast::<mf::IMFDXGIBuffer>() else { return false };
    let mut tp: *mut c_void = null_mut(); if dx.GetResource(&d3d::ID3D11Texture2D::IID, &mut tp).is_err() || tp.is_null() { return false; }
    let qa = qpc(); T_AL += (qa - q1) * 1000000 / gQpf;
    let tex = d3d::ID3D11Texture2D::from_raw(tp); let sub = dx.GetSubresourceIndex().unwrap_or(0); let key = tex.as_raw() as usize;
    let ov = match g.oviews.iter().find(|(k, s2, _)| *k == key && *s2 == sub) { Some((_, _, v)) => v.clone(), None => {
        let mut od: d3d::D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC = zeroed();
        if sub == 0 { od.ViewDimension = d3d::D3D11_VPOV_DIMENSION_TEXTURE2D; } else { od.ViewDimension = d3d::D3D11_VPOV_DIMENSION_TEXTURE2DARRAY; od.Anonymous.Texture2DArray = d3d::D3D11_TEX2D_ARRAY_VPOV { MipSlice: 0, FirstArraySlice: sub, ArraySize: 1 }; }
        let mut v = None; if g.vdev.CreateVideoProcessorOutputView(&tex, &g.venum, &od, Some(&mut v)).is_err() { return false; } let v = v.unwrap();
        if g.oviews.len() > 64 { g.oviews.clear(); } g.oviews.push((key, sub, v.clone())); v } };
    let st = d3d::D3D11_VIDEO_PROCESSOR_STREAM { Enable: true.into(), OutputIndex: 0, InputFrameOrField: 0, PastFrames: 0, FutureFrames: 0, ppPastSurfaces: null_mut(), pInputSurface: std::mem::ManuallyDrop::new(Some(g.iview.clone())),
        ppFutureSurfaces: null_mut(), ppPastSurfacesRight: null_mut(), pInputSurfaceRight: std::mem::ManuallyDrop::new(None), ppFutureSurfacesRight: null_mut() };
    let mut sts = [st]; let ok = synth || g.vctx.VideoProcessorBlt(&g.vp, &ov, 0, &sts).is_ok(); std::mem::ManuallyDrop::drop(&mut sts[0].pInputSurface);
    if !ok { return false; } let q2 = qpc();
    if let Ok(ml) = buf.GetMaxLength() { let _ = buf.SetCurrentLength(ml); }
    let _ = sm.SetSampleTime(t); let _ = sm.SetSampleDuration(dur);
    let w = { let _l = r.cs.lock().unwrap(); r.w.as_ref().map(|w| w.WriteSample(r.vs, &sm).is_ok()).unwrap_or(false) };
    let q3 = qpc(); let us = |a: i64, b: i64| (b - a) * 1000000 / gQpf; T_CUR += us(q0, q1); T_BLT += us(q1, q2); T_WR += us(q2, q3);
    if w { r.vframes.fetch_add(1, SeqCst); } w
}
static mut SYNTH: bool = false; static VREADY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true); static mut T_AL: i64 = 0; static mut T_CUR: i64 = 0; static mut T_BLT: i64 = 0; static mut T_WR: i64 = 0;
unsafe fn gpu_loop(r: &Rec, mut g: Gpu) {
    SYNTH = std::env::var("CAPYOS_REC_SYNTH").is_ok();
    /* warm-up: the encoder needs a moment for its first frame; the recording clock (and the sound) start only after it */
    { let t0 = GetTickCount(); let mut ok = false; while !ok && gRecOn.load(SeqCst) != 0 && GetTickCount().wrapping_sub(t0) < 4000 { if gpu_grab(&mut g, 20) < 0 { gpu_relost(&mut g); } if g.have { ok = gpu_emit(&mut g, r, None, 0, 10000000i64 / r.fps as i64); } }
      rec_log(&format!("warm-up {}ms ok={}", GetTickCount().wrapping_sub(t0), ok)); gRecStartQ = qpc(); gRecPausedTotal = 0; VREADY.store(true, SeqCst); }
    let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    let fd = 10000000i64 / r.fps as i64; let mut frame: i64 = 1; let (mut emit_max, mut emit_sum, mut emit_n, mut sec_t) = (0i64, 0i64, 0i64, GetTickCount());
    let mut cc = CurCache { hc: 0, im: CurImg { w: 0, h: 0, hx: 0, hy: 0, px: Vec::new(), inv: Vec::new() } };
    windows_sys::Win32::Media::timeBeginPeriod(1);
    while gRecOn.load(SeqCst) != 0 {
        if gRecPaused.load(SeqCst) != 0 { if gpu_grab(&mut g, 10) < 0 { gpu_relost(&mut g); } continue; }
        let t = rec_time(); let mut want = frame * fd;
        if t < want { let ms = (want - t) / 10000;
            if ms >= 2 { if gpu_grab(&mut g, (ms - 1) as u32) < 0 { gpu_relost(&mut g); } } else { Sleep(0); }
            continue; }
        if t > want + fd * 4 { let nf = t / fd; r.dropped.fetch_add((nf - frame) as i32, SeqCst); frame = nf; want = frame * fd; }
        if gpu_grab(&mut g, 0) < 0 { gpu_relost(&mut g); }
        let mut cur: Option<(HCURSOR, i32, i32)> = None;
        if optRecCursor != 0 && g.wgc.is_none() { let mut ci: CURSORINFO = zeroed(); ci.cbSize = size_of::<CURSORINFO>() as u32;
            if GetCursorInfo(&mut ci) != 0 && (ci.flags & CURSOR_SHOWING) != 0 && ci.hCursor != 0 { if ci.hCursor != cc.hc { cur_hot(&mut cc, ci.hCursor); }
                cur = Some((ci.hCursor, ci.ptScreenPos.x - r.src.left - cc.im.hx, ci.ptScreenPos.y - r.src.top - cc.im.hy)); } }
        let q0 = qpc(); gpu_emit(&mut g, r, cur, want, fd); let us = ((qpc() - q0) as f64 * 1e6 / gQpf as f64) as i64; emit_max = emit_max.max(us); emit_sum += us; emit_n += 1;
        if GetTickCount().wrapping_sub(sec_t) >= 1000 { sec_t = GetTickCount(); rec_log(&format!("sec: frames={} dropped={} emit avg={}us max={}us | alloc {} cur {} blt {} write {} (us/frame)", r.vframes.load(SeqCst), r.dropped.load(SeqCst), emit_sum / emit_n.max(1), emit_max, T_AL / emit_n.max(1), T_CUR / emit_n.max(1), T_BLT / emit_n.max(1), T_WR / emit_n.max(1))); T_CUR = 0; T_BLT = 0; T_WR = 0; T_AL = 0; emit_max = 0; emit_sum = 0; emit_n = 0; }
        frame += 1;
    }
    if let Some(mut nvx) = g.nv.take() { nv_finish(&mut nvx, r); }
    windows_sys::Win32::Media::timeEndPeriod(1);
}

/// the hot spot of a cursor shape (cached per shape)
unsafe fn cur_hot(cc: &mut CurCache, hc: HCURSOR) { cc.hc = hc; let mut ii: ICONINFO = zeroed(); if GetIconInfo(hc, &mut ii) != 0 { cc.im.hx = ii.xHotspot as i32; cc.im.hy = ii.yHotspot as i32; if ii.hbmColor != 0 { DeleteObject(ii.hbmColor); } if ii.hbmMask != 0 { DeleteObject(ii.hbmMask); } } }
/// the cursor drawn by GDI straight onto the GPU frame (handles colour, alpha and inverting cursors, no read-back)
unsafe fn gpu_cursor_gdi(g: &Gpu, hc: HCURSOR, x: i32, y: i32) {
    use windows::core::Interface;
    let Ok(sf) = g.comp.cast::<dxgi::IDXGISurface1>() else { return };
    if let Ok(dc) = sf.GetDC(false) { DrawIconEx(dc.0 as HDC, x, y, hc, 0, 0, 0, 0, DI_NORMAL); let _ = sf.ReleaseDC(None); }
}
