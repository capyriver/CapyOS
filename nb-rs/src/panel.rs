//! The panel that opens from the island: header (clock, media card) and tabs, drawn with Direct2D into a
//! per-pixel-alpha window. Immediate mode: every frame records its hit areas; hover eases per element.

use std::collections::HashMap;
use std::time::Instant;
use windows::core::{w, Result, HSTRING};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_PANEL: u32 = WM_APP + 40;
const WM_MOUSELEAVE: u32 = 0x02A3;
const PW: f32 = 760.0;
const PH: f32 = 500.0;

/// What the user did in the panel; main applies it.
pub enum Act { Close, Prev, PlayPause, Next, Seek(i64), Lang(u32), Island(u32), WallOn(bool), WallMode(u32), EdgeMode(u32), EdgeColor(u32), Sys(usize), Volume(f32), Mute, Activate(isize), PlayTrack(String, String), OpenUrl(String), AiCmd(u8) }

pub struct View {
    pub tr_lang_init: usize,
    pub title: String, pub artist: String, pub playing: bool, pub pos_ms: i64, pub dur_ms: i64,
    pub accent: (f32, f32, f32), pub lang: u32, pub island_mode: u32, pub wall_on: bool, pub wall_mode: u32, pub edge_mode: u32, pub edge_color: u32,
    pub volume: f32, pub muted: bool,
}

#[derive(Clone, Copy)] struct Spr { x: f32, v: f32 }
impl Spr { fn step(&mut self, t: f32, dt: f32) -> bool { let a = (t - self.x) * 220.0 - self.v * 24.0; self.v += a * dt; self.x += self.v * dt; if (t - self.x).abs() < 0.002 && self.v.abs() < 0.01 { self.x = t; self.v = 0.0; false } else { true } } }

pub struct Panel {
    pub hwnd: HWND,
    d2d: ID2D1Factory, rt: ID2D1DCRenderTarget, dw: IDWriteFactory, wic: IWICImagingFactory,
    fonts: HashMap<(u32, u8), IDWriteTextFormat>,
    round: ID2D1StrokeStyle, anim: HashMap<u32, f32>, dt: f32, more: bool, sub: u8,
    cover_wic: Option<IWICBitmap>, cover_bmp: Option<ID2D1Bitmap>,
    memdc: HDC, dib: HBITMAP, scale: f32,
    open: Spr, pub shown: bool, tab: usize, tabx: Spr,
    hits: Vec<(u32, D2D_RECT_F)>, hot: u32, press: u32, hv: HashMap<u32, f32>, mouse: (f32, f32), drag: u32,
    last: Instant, pub animating: bool, alpha: f32, ox: f32, oy: f32,
    pub view: View,
    view_tr_lang: usize,
    eds: [crate::editor::Editor; 4], focus: usize, layouts: HashMap<usize, (IDWriteTextLayout, f32, f32)>, blink: Instant,
    tr_out: String, tr_from: String, tr_due: Option<Instant>, tr_busy: bool, tr_tx: std::sync::mpsc::Sender<(String, String)>, tr_rx: std::sync::mpsc::Receiver<(String, String)>,
    note_due: Option<Instant>, pub clip: crate::clip::History, calc_hist: Vec<(String, String)>, flash: Option<(u32, Instant)>,
    hsv: (f32, f32, f32), hsv_of: u32,
    pub ai: Option<usize>, pub ai_failed: bool, ai_wic: [Option<IWICBitmap>; 2], ai_bmp: [Option<ID2D1Bitmap>; 2],
    wins: Vec<crate::winlist::Win>, wins_at: Option<Instant>, s_music: bool, s_hits: Vec<crate::search::Hit>, s_busy: bool, s_gen: u32,
    s_tx: std::sync::mpsc::Sender<(u32, Vec<crate::search::Hit>)>, s_rx: std::sync::mpsc::Receiver<(u32, Vec<crate::search::Hit>)>,
}

unsafe extern "system" fn panel_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSELEAVE | WM_ACTIVATE | WM_CHAR | WM_KEYDOWN | WM_MOUSEWHEEL => {
            if m == WM_MOUSEMOVE { let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); }
            if m == WM_LBUTTONDOWN { let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(h); }
            if m == WM_LBUTTONUP { let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture(); }
            if let Ok(owner) = GetWindow(h, GW_OWNER) { let w = if m == WM_MOUSEWHEEL { (wp.0 >> 16) & 0xFFFF } else { wp.0 & 0xFFFF }; let _ = SendMessageW(owner, WM_PANEL, WPARAM(m as usize | w << 16), lp); }
            LRESULT(0)
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

fn c(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F { D2D1_COLOR_F { r, g, b, a } }
fn rc(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F { D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h } }
fn hex(v: u32) -> (f32, f32, f32) { (((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0) }

const LANGS: [(&str, &str); 15] = [("English", "English"), ("Русский", "Russian"), ("中文", "Chinese"), ("Қазақша", "Kazakh"), ("Беларуская", "Belarusian"), ("Oʻzbekcha", "Uzbek"), ("Deutsch", "German"), ("Français", "French"), ("Español", "Spanish"), ("Italiano", "Italian"), ("Português", "Portuguese"), ("Türkçe", "Turkish"), ("Polski", "Polish"), ("日本語", "Japanese"), ("한국어", "Korean")];
const TR_LANGS: [(&str, &str); 9] = [("", "AUTO"), ("ru", "RU"), ("en", "EN"), ("kk", "KK"), ("de", "DE"), ("fr", "FR"), ("es", "ES"), ("zh-CN", "ZH"), ("tr", "TR")];
const CALC_KEYS: [&str; 19] = ["AC", "±", "%", "÷", "7", "8", "9", "×", "4", "5", "6", "−", "1", "2", "3", "+", "0", ",", "="];
pub fn notes_path() -> std::path::PathBuf { let d = std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("NotchBar"); let _ = std::fs::create_dir_all(&d); d.join("notes.txt") }
const AI_ICONS: [&[u8]; 2] = [include_bytes!("../../nb/src/icons/ai_claude.png"), include_bytes!("../../nb/src/icons/ai_chatgpt.png")];
const AI_TOP: f32 = 184.0;

/// PNG/JPEG bytes → a WIC bitmap with its own pixel copy (the source bytes may go away).
fn decode(wic: &IWICImagingFactory, bytes: &[u8]) -> Option<IWICBitmap> {
    unsafe {
        let st = wic.CreateStream().ok()?;
        st.InitializeFromMemory(bytes).ok()?;
        let dec = wic.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnLoad).ok()?;
        let fr = dec.GetFrame(0).ok()?;
        let cv = wic.CreateFormatConverter().ok()?;
        cv.Initialize(&fr, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).ok()?;
        wic.CreateBitmapFromSource(&cv, WICBitmapCacheOnLoad).ok()
    }
}
// iOS dark-mode system colours
type C3 = (f32, f32, f32);
const BLUE: C3 = (0.039, 0.518, 1.0);
const GREEN: C3 = (0.188, 0.820, 0.345);
const ORANGE: C3 = (1.0, 0.624, 0.039);
const RED: C3 = (1.0, 0.271, 0.227);
const INDIGO: C3 = (0.369, 0.361, 0.902);
const PURPLE: C3 = (0.749, 0.353, 0.949);
const TEAL: C3 = (0.251, 0.784, 0.878);
const PINK: C3 = (1.0, 0.216, 0.373);
const YELLOW: C3 = (1.0, 0.839, 0.039);
const GRAY: C3 = (0.557, 0.557, 0.576);
const PAL: [C3; 8] = [BLUE, GREEN, ORANGE, PURPLE, PINK, TEAL, INDIGO, RED];
const CARD: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.110, g: 0.110, b: 0.118, a: 1.0 };
const CARD2: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.173, g: 0.173, b: 0.180, a: 1.0 };
const FILL: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.463, g: 0.463, b: 0.502, a: 0.24 };
const SEL: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.388, g: 0.388, b: 0.400, a: 1.0 };
const SEP: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.329, g: 0.329, b: 0.345, a: 0.6 };
const LAB2: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.922, g: 0.922, b: 0.961, a: 0.6 };
const LAB3: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.922, g: 0.922, b: 0.961, a: 0.3 };
const WHITE: D2D1_COLOR_F = D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
fn ic(k: C3, a: f32) -> D2D1_COLOR_F { c(k.0, k.1, k.2, a) }

/// 1234567 → "1 234 567" (thin spaces), like the iPhone calculator; expressions stay as typed.
fn group_digits(s: &str) -> String {
    if s.is_empty() || s.chars().any(|ch| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '−')) { return s.to_string(); }
    let (sign, rest) = if s.starts_with('-') || s.starts_with('−') { ("−", &s[s.chars().next().unwrap().len_utf8()..]) } else { ("", s) };
    let (int, frac) = match rest.find('.') { Some(i) => (&rest[..i], &rest[i..]), None => (rest, "") };
    if int.len() <= 4 { return format!("{sign}{int}{frac}"); }
    let mut g = String::new();
    for (i, ch) in int.chars().enumerate() { if i > 0 && (int.len() - i) % 3 == 0 { g.push('\u{2009}'); } g.push(ch); }
    format!("{sign}{g}{frac}")
}

/// The ± key: flips the sign of the last number in the expression.
fn negate_last(s: &str) -> String {
    let ch: Vec<char> = s.chars().collect();
    if ch.is_empty() { return "−".into(); }
    let mut i = ch.len();
    while i > 0 && (ch[i - 1].is_ascii_digit() || ch[i - 1] == '.') { i -= 1; }
    if i == ch.len() { return s.to_string(); }
    let unary = i > 0 && (ch[i - 1] == '-' || ch[i - 1] == '−') && (i == 1 || "+-−×÷*/^(".contains(ch[i - 2]));
    let mut out = ch.clone();
    if unary { out.remove(i - 1); } else { out.insert(i, '−'); }
    out.into_iter().collect()
}

const PRESETS: [u32; 12] = [0xFF2D55, 0xFF6B00, 0xFFC300, 0x7CFF4F, 0x00FF9C, 0x00F0FF, 0x00A2FF, 0x3D5AFE, 0x7C4DFF, 0xFF4DF5, 0xFFFFFF, 0xE8324F];

fn hsv_rgb(h: f32, s: f32, v: f32) -> u32 {
    let h = h.rem_euclid(360.0); let c = v * s; let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs()); let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    (((r + m) * 255.0).round() as u32) << 16 | (((g + m) * 255.0).round() as u32) << 8 | ((b + m) * 255.0).round() as u32
}
fn rgb_hsv(c: u32) -> (f32, f32, f32) {
    let (r, g, b) = hex(c); let mx = r.max(g).max(b); let mn = r.min(g).min(b); let d = mx - mn;
    let h = if d < 1e-4 { 0.0 } else if mx == r { 60.0 * ((g - b) / d).rem_euclid(6.0) } else if mx == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    (h, if mx > 0.0 { d / mx } else { 0.0 }, mx)
}

impl Panel {
    pub fn create(owner: HWND) -> Result<Panel> {
        unsafe {
            let inst = GetModuleHandleW(None)?;
            let wc = WNDCLASSW { lpfnWndProc: Some(panel_proc), hInstance: inst.into(), lpszClassName: w!("NotchBarRsPanel"), hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, w!("NotchBarRsPanel"), w!("NotchBar"), WS_POPUP, 0, 0, 10, 10, owner, None, inst, None)?;
            let scale = GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
            let (pw, ph) = ((PW * scale) as i32, (PH * scale) as i32);
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let px = if std::env::args().any(|a| a == "--offscreen") { -pw - 6000 } else { (sw - pw) / 2 };
            SetWindowPos(hwnd, HWND_TOPMOST, px, 0, pw, ph, SWP_NOACTIVATE)?;
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let props = D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT, pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, usage: D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE, minLevel: D2D1_FEATURE_LEVEL_DEFAULT };
            let rt = d2d.CreateDCRenderTarget(&props)?;
            let round = d2d.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, dashStyle: D2D1_DASH_STYLE_SOLID, dashOffset: 0.0 }, None)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let (tr_tx, tr_rx) = std::sync::mpsc::channel();
            let (s_tx, s_rx) = std::sync::mpsc::channel();
            let ai_icons_wic = [decode(&wic, AI_ICONS[0]), decode(&wic, AI_ICONS[1])];
            let memdc = CreateCompatibleDC(None);
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: pw, biHeight: -ph, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let dib = CreateDIBSection(memdc, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
            SelectObject(memdc, dib);
            BITS.with(|b| b.set(bits as usize));
            Ok(Panel {
                hwnd, d2d, rt, dw, wic, fonts: HashMap::new(), cover_wic: None, cover_bmp: None, memdc, dib, scale,
                open: Spr { x: 0.0, v: 0.0 }, shown: false, tab: 0, tabx: Spr { x: 0.0, v: 0.0 }, hits: vec![], hot: 0, press: 0, hv: HashMap::new(), mouse: (-1.0, -1.0), drag: 0,
                last: Instant::now(), animating: false, alpha: 1.0, ox: 0.0, oy: 0.0,
                eds: [crate::editor::Editor::new(true), crate::editor::Editor::new(true), crate::editor::Editor::new(false), crate::editor::Editor::new(false)], focus: 0, layouts: HashMap::new(), blink: Instant::now(),
                tr_out: String::new(), tr_from: String::new(), tr_due: None, tr_busy: false, tr_tx, tr_rx, note_due: None, clip: Default::default(), calc_hist: vec![], flash: None,
                hsv: (350.0, 0.78, 0.91), hsv_of: u32::MAX,
                round, anim: HashMap::new(), dt: 0.016, more: false, sub: 0,
                ai: None, ai_failed: false, ai_wic: ai_icons_wic, ai_bmp: [None, None],
                wins: vec![], wins_at: None, s_music: false, s_hits: vec![], s_busy: false, s_gen: 0, s_tx, s_rx,
                view_tr_lang: 2,
                view: View { tr_lang_init: 2, title: String::new(), artist: String::new(), playing: false, pos_ms: 0, dur_ms: 0, accent: (0.91, 0.2, 0.31), lang: 1, island_mode: 0, wall_on: true, wall_mode: 2, edge_mode: 3, edge_color: 0xE8324F, volume: 0.5, muted: false },
            })
        }
    }

    pub fn set_cover(&mut self, bytes: &[u8]) {
        unsafe {
            self.cover_bmp = None;
            self.cover_wic = decode(&self.wic, bytes);
            crate::log(&format!("panel cover: {} bytes, decoded {}", bytes.len(), self.cover_wic.is_some()));
        }
        self.animating = true;
    }

    pub fn toggle(&mut self) { if self.shown { self.close() } else { self.show() } }
    pub fn show(&mut self) {
        if self.eds[1].text.is_empty() { if let Ok(n) = std::fs::read_to_string(notes_path()) { self.eds[1].set(&n); self.eds[1].changed = false; } }
        self.shown = true; self.animating = true;
        if let Some((v, m)) = crate::sysctl::volume() { self.view.volume = v; self.view.muted = m; }
        unsafe { let _ = ShowWindow(self.hwnd, SW_SHOW); let _ = SetForegroundWindow(self.hwnd); }
    }
    pub fn close(&mut self) { self.shown = false; self.animating = true; }

    fn ru(&self) -> bool { self.view.lang == 1 }
    fn tr<'a>(&self, en: &'a str, ru: &'a str) -> &'a str { match self.view.lang { 0 => en, 1 => ru, l => crate::i18n::get(l, en).unwrap_or(en) } }

    fn font(&mut self, size: f32, bold: bool) -> IDWriteTextFormat { self.font_k(size, if bold { 1 } else { 0 }) }
    /// wt: 0 regular, 1 semibold, 2 light, 3 bold.
    fn font_k(&mut self, size: f32, wt: u8) -> IDWriteTextFormat {
        let key = ((size * 10.0) as u32, wt);
        if let Some(f) = self.fonts.get(&key) { return f.clone(); }
        unsafe {
            let (fam, weight) = match wt { 0 => (w!("Segoe UI Variable Text"), DWRITE_FONT_WEIGHT_NORMAL), 1 => (w!("Segoe UI Variable Display"), DWRITE_FONT_WEIGHT_SEMI_BOLD), 2 => (w!("Segoe UI Variable Display"), DWRITE_FONT_WEIGHT_LIGHT), _ => (w!("Segoe UI Variable Display"), DWRITE_FONT_WEIGHT_BOLD) };
            let f = self.dw.CreateTextFormat(fam, None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("")).unwrap();
            let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            let trim = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
            let _ = f.SetTrimming(&trim, None);
            let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            self.fonts.insert(key, f.clone());
            f
        }
    }
    fn brush(&self, col: D2D1_COLOR_F) -> Option<ID2D1SolidColorBrush> { unsafe { let mut k = col; k.a *= self.alpha; self.rt.CreateSolidColorBrush(&k, None).ok() } }
    fn rr(&self, x: f32, y: f32, w: f32, h: f32, r: f32, col: D2D1_COLOR_F) { if let Some(b) = self.brush(col) { unsafe { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(x + self.ox, y + self.oy, w, h), radiusX: r, radiusY: r }, &b); } } }
    fn stroke(&self, x: f32, y: f32, w: f32, h: f32, r: f32, col: D2D1_COLOR_F, t: f32) { if let Some(b) = self.brush(col) { unsafe { self.rt.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(x + self.ox, y + self.oy, w, h), radiusX: r, radiusY: r }, &b, t, None); } } }
    fn circle(&self, x: f32, y: f32, r: f32, col: D2D1_COLOR_F) { if let Some(b) = self.brush(col) { unsafe { self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: x + self.ox, y: y + self.oy }, radiusX: r, radiusY: r }, &b); } } }
    fn text(&mut self, s: &str, x: f32, y: f32, w: f32, h: f32, size: f32, bold: bool, col: D2D1_COLOR_F, align: i32) { self.textw(s, x, y, w, h, size, if bold { 1 } else { 0 }, col, align) }
    fn textw(&mut self, s: &str, x: f32, y: f32, w: f32, h: f32, size: f32, wt: u8, col: D2D1_COLOR_F, align: i32) {
        let f = self.font_k(size, wt);
        unsafe { let _ = f.SetTextAlignment(match align { 1 => DWRITE_TEXT_ALIGNMENT_CENTER, 2 => DWRITE_TEXT_ALIGNMENT_TRAILING, _ => DWRITE_TEXT_ALIGNMENT_LEADING }); }
        let t: Vec<u16> = s.encode_utf16().collect();
        if let Some(b) = self.brush(col) { unsafe { self.rt.DrawText(&t, &f, &rc(x + self.ox, y + self.oy, w, h), &b, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL); } }
    }
    fn tri(&self, cx: f32, cy: f32, sz: f32, dir: f32, col: D2D1_COLOR_F) {
        unsafe {
            let Ok(g) = self.d2d.CreatePathGeometry() else { return };
            let Ok(sk) = g.Open() else { return };
            let (cx, cy) = (cx + self.ox, cy + self.oy);
            sk.BeginFigure(D2D_POINT_2F { x: cx - sz * 0.5 * dir, y: cy - sz * 0.55 }, D2D1_FIGURE_BEGIN_FILLED);
            sk.AddLine(D2D_POINT_2F { x: cx + sz * 0.5 * dir, y: cy });
            sk.AddLine(D2D_POINT_2F { x: cx - sz * 0.5 * dir, y: cy + sz * 0.55 });
            sk.EndFigure(D2D1_FIGURE_END_CLOSED);
            let _ = sk.Close();
            if let Some(b) = self.brush(col) { self.rt.FillGeometry(&g, &b, None); }
        }
    }
    /// Registers a hit area; returns the eased hover amount 0..1.
    fn reg(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32) -> f32 {
        self.hits.push((id, rc(x + self.ox, y + self.oy, w, h)));
        *self.hv.get(&id).unwrap_or(&0.0)
    }
    fn chip(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, label: &str, sel: bool) {
        let t = self.reg(id, x, y, w, h);
        self.rr(x, y, w, h, h / 2.0, if sel { SEL } else { c(0.463, 0.463, 0.502, 0.24 + 0.1 * t) });
        self.textw(label, x, y, w, h, 12.5, 1, WHITE, 1);
    }
    fn button(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, label: &str) {
        let t = self.reg(id, x, y, w, h);
        self.rr(x, y, w, h, h / 2.0, c(0.463, 0.463, 0.502, 0.24 + 0.12 * t));
        self.textw(label, x + 6.0, y, w - 12.0, h, 13.5, 1, WHITE, 1);
    }
    fn section(&mut self, s: &str, x: f32, y: f32) { self.text(&s.to_uppercase(), x, y, 400.0, 18.0, 12.0, false, LAB2, 0); }

    /// Eases a value towards `target` (switch knobs, segment pills); keeps frames coming until it settles.
    fn ease(&mut self, id: u32, target: f32) -> f32 {
        let k = 1.0 - (-self.dt * 16.0).exp();
        let v = self.anim.entry(id).or_insert(target);
        *v += (target - *v) * k;
        if (target - *v).abs() > 0.002 { self.more = true; } else { *v = target; }
        *v
    }
    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, col: D2D1_COLOR_F, t: f32) {
        if let Some(b) = self.brush(col) { unsafe { self.rt.DrawLine(D2D_POINT_2F { x: x1 + self.ox, y: y1 + self.oy }, D2D_POINT_2F { x: x2 + self.ox, y: y2 + self.oy }, &b, t, &self.round); } }
    }
    fn oval(&self, cx: f32, cy: f32, rx: f32, ry: f32, col: D2D1_COLOR_F, t: f32) {
        if let Some(b) = self.brush(col) { unsafe { self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + self.ox, y: cy + self.oy }, radiusX: rx, radiusY: ry }, &b, t, None); } }
    }
    fn poly(&self, pts: &[(f32, f32)], col: D2D1_COLOR_F) {
        unsafe {
            let Ok(g) = self.d2d.CreatePathGeometry() else { return };
            let Ok(sk) = g.Open() else { return };
            sk.BeginFigure(D2D_POINT_2F { x: pts[0].0 + self.ox, y: pts[0].1 + self.oy }, D2D1_FIGURE_BEGIN_FILLED);
            for p in &pts[1..] { sk.AddLine(D2D_POINT_2F { x: p.0 + self.ox, y: p.1 + self.oy }); }
            sk.EndFigure(D2D1_FIGURE_END_CLOSED);
            let _ = sk.Close();
            if let Some(b) = self.brush(col) { self.rt.FillGeometry(&g, &b, None); }
        }
    }
    /// Arc from a0 to a1 degrees (0 = right, clockwise).
    fn arc(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, col: D2D1_COLOR_F, t: f32) {
        let p = |a: f32| D2D_POINT_2F { x: cx + self.ox + r * a.to_radians().cos(), y: cy + self.oy + r * a.to_radians().sin() };
        unsafe {
            let Ok(g) = self.d2d.CreatePathGeometry() else { return };
            let Ok(sk) = g.Open() else { return };
            sk.BeginFigure(p(a0), D2D1_FIGURE_BEGIN_HOLLOW);
            sk.AddArc(&D2D1_ARC_SEGMENT { point: p(a1), size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: if a1 - a0 > 180.0 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
            sk.EndFigure(D2D1_FIGURE_END_OPEN);
            let _ = sk.Close();
            if let Some(b) = self.brush(col) { self.rt.DrawGeometry(&g, &b, t, &self.round); }
        }
    }
    fn bitmap_rr(&self, bmp: &ID2D1Bitmap, x: f32, y: f32, w: f32, h: f32, r: f32) {
        unsafe {
            let sz = bmp.GetSize();
            let props = D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
            let bp = D2D1_BRUSH_PROPERTIES { opacity: self.alpha, transform: Matrix3x2::identity() };
            if let Ok(br) = self.rt.CreateBitmapBrush(bmp, Some(&props), Some(&bp)) {
                br.SetTransform(&Matrix3x2 { M11: w / sz.width.max(1.0), M12: 0.0, M21: 0.0, M22: h / sz.height.max(1.0), M31: x + self.ox, M32: y + self.oy });
                self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(x + self.ox, y + self.oy, w, h), radiusX: r, radiusY: r }, &br);
            }
        }
    }

    /// SF Symbols-like glyphs drawn from shapes (our own drawings, no Apple artwork). `bg` is for cut-outs.
    fn glyph(&mut self, g: &str, cx: f32, cy: f32, s: f32, col: D2D1_COLOR_F, bg: D2D1_COLOR_F) {
        let t = (s * 0.085).max(1.4);
        match g {
            "globe" => { self.ring(cx, cy, s * 0.42, col, t); self.oval(cx, cy, s * 0.17, s * 0.42, col, t); self.line(cx - s * 0.42, cy, cx + s * 0.42, cy, col, t); }
            "island" => self.rr(cx - s * 0.42, cy - s * 0.14, s * 0.84, s * 0.28, s * 0.14, col),
            "photo" => {
                self.stroke(cx - s * 0.4, cy - s * 0.32, s * 0.8, s * 0.64, s * 0.1, col, t);
                self.circle(cx + s * 0.16, cy - s * 0.1, s * 0.08, col);
                self.poly(&[(cx - s * 0.32, cy + s * 0.25), (cx - s * 0.08, cy - s * 0.02), (cx + s * 0.08, cy + s * 0.16), (cx + s * 0.18, cy + s * 0.08), (cx + s * 0.32, cy + s * 0.25)], col);
            }
            "play" => self.tri(cx + s * 0.06, cy, s * 0.6, 1.0, col),
            "shot" => {
                for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let (x0, y0) = (cx + sx * s * 0.38, cy + sy * s * 0.32);
                    self.line(x0, y0, x0 - sx * s * 0.2, y0, col, t); self.line(x0, y0, x0, y0 - sy * s * 0.18, col, t);
                }
                self.circle(cx, cy, s * 0.1, col);
            }
            "lock" => { self.stroke(cx - s * 0.17, cy - s * 0.4, s * 0.34, s * 0.48, s * 0.17, col, t * 1.1); self.rr(cx - s * 0.28, cy - s * 0.06, s * 0.56, s * 0.44, s * 0.08, col); }
            "moon" => { self.circle(cx, cy, s * 0.34, col); self.circle(cx + s * 0.17, cy - s * 0.13, s * 0.27, bg); }
            "desktop" => {
                self.stroke(cx - s * 0.4, cy - s * 0.32, s * 0.8, s * 0.5, s * 0.07, col, t);
                self.line(cx, cy + s * 0.19, cx, cy + s * 0.32, col, t); self.line(cx - s * 0.18, cy + s * 0.34, cx + s * 0.18, cy + s * 0.34, col, t);
            }
            "chart" => for (i, hh) in [0.36f32, 0.62, 0.46].iter().enumerate() { let x = cx - s * 0.31 + i as f32 * s * 0.23; self.rr(x, cy + s * 0.32 - s * hh, s * 0.16, s * hh, s * 0.04, col); },
            "folder" => { self.rr(cx - s * 0.4, cy - s * 0.3, s * 0.34, s * 0.16, s * 0.05, col); self.rr(cx - s * 0.4, cy - s * 0.2, s * 0.8, s * 0.52, s * 0.08, col); }
            "speaker" | "mute" => {
                self.rr(cx - s * 0.38, cy - s * 0.13, s * 0.16, s * 0.26, s * 0.03, col);
                self.poly(&[(cx - s * 0.25, cy - s * 0.13), (cx - s * 0.02, cy - s * 0.34), (cx - s * 0.02, cy + s * 0.34), (cx - s * 0.25, cy + s * 0.13)], col);
                if g == "speaker" { self.arc(cx + s * 0.02, cy, s * 0.16, -45.0, 45.0, col, t); self.arc(cx + s * 0.02, cy, s * 0.32, -48.0, 48.0, col, t); }
                else { self.line(cx + s * 0.12, cy - s * 0.12, cx + s * 0.36, cy + s * 0.12, col, t); self.line(cx + s * 0.36, cy - s * 0.12, cx + s * 0.12, cy + s * 0.12, col, t); }
            }
            "note" => { self.circle(cx - s * 0.12, cy + s * 0.24, s * 0.13, col); self.line(cx, cy + s * 0.24, cx, cy - s * 0.36, col, t); self.line(cx, cy - s * 0.36, cx + s * 0.24, cy - s * 0.24, col, t); }
            "edge" => self.stroke(cx - s * 0.38, cy - s * 0.3, s * 0.76, s * 0.6, s * 0.12, col, t * 1.5),
            "xmark" => { self.line(cx - s * 0.2, cy - s * 0.2, cx + s * 0.2, cy + s * 0.2, col, t); self.line(cx + s * 0.2, cy - s * 0.2, cx - s * 0.2, cy + s * 0.2, col, t); }
            "search" => { self.ring(cx - s * 0.06, cy - s * 0.06, s * 0.25, col, t); self.line(cx + s * 0.13, cy + s * 0.13, cx + s * 0.33, cy + s * 0.33, col, t * 1.2); }
            "chev" => { self.line(cx - s * 0.08, cy - s * 0.2, cx + s * 0.1, cy, col, t); self.line(cx + s * 0.1, cy, cx - s * 0.08, cy + s * 0.2, col, t); }
            "back" => { self.line(cx + s * 0.08, cy - s * 0.24, cx - s * 0.12, cy, col, t * 1.2); self.line(cx - s * 0.12, cy, cx + s * 0.08, cy + s * 0.24, col, t * 1.2); }
            "check" => { self.line(cx - s * 0.24, cy, cx - s * 0.06, cy + s * 0.18, col, t * 1.2); self.line(cx - s * 0.06, cy + s * 0.18, cx + s * 0.26, cy - s * 0.2, col, t * 1.2); }
            "window" => { self.stroke(cx - s * 0.4, cy - s * 0.3, s * 0.8, s * 0.6, s * 0.08, col, t); self.line(cx - s * 0.4, cy - s * 0.12, cx + s * 0.4, cy - s * 0.12, col, t); }
            "info" => self.textw("i", cx - s / 2.0, cy - s / 2.0, s, s, s * 0.8, 3, col, 1),
            _ => {}
        }
    }
    /// An iOS settings icon: a coloured rounded square with a white glyph.
    fn icon_tile(&mut self, x: f32, y: f32, s: f32, col: C3, g: &str) {
        self.rr(x, y, s, s, s * 0.23, ic(col, 1.0));
        self.glyph(g, x + s / 2.0, y + s / 2.0, s * 0.62, WHITE, ic(col, 1.0));
    }
    fn letter_tile(&mut self, x: f32, y: f32, s: f32, col: C3, ch: &str) {
        self.rr(x, y, s, s, s * 0.23, ic(col, 1.0));
        self.textw(ch, x, y, s, s, s * 0.5, 1, WHITE, 1);
    }
    /// iOS tinted button.
    fn pill(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, label: &str, tint: C3) {
        let t = self.reg(id, x, y, w, h);
        let p = if self.press == id { 0.12 } else { 0.0 };
        self.rr(x, y, w, h, h / 2.0, ic(tint, 0.18 + 0.08 * t + p));
        self.textw(label, x + 6.0, y, w - 12.0, h, 14.0, 1, ic(tint, 1.0), 1);
    }
    /// iOS segmented control; segment ids are base, base+1, …
    fn seg(&mut self, base: u32, x: f32, y: f32, w: f32, h: f32, labels: &[&str], sel: usize) {
        let n = labels.len().max(1);
        let sw = (w - 4.0) / n as f32;
        self.rr(x, y, w, h, 9.0, FILL);
        for i in 1..n { if i != sel && i != sel + 1 { let lx = x + 2.0 + i as f32 * sw; self.rr(lx - 0.5, y + 8.0, 1.0, h - 16.0, 0.0, c(1.0, 1.0, 1.0, 0.14)); } }
        let p = self.ease(base, sel as f32);
        self.rr(x + 2.0 + p * sw, y + 3.0, sw, h - 4.0, 7.0, c(0.0, 0.0, 0.0, 0.18));
        self.rr(x + 2.0 + p * sw, y + 2.0, sw, h - 4.0, 7.0, SEL);
        for (i, l) in labels.iter().enumerate() {
            let bx = x + 2.0 + i as f32 * sw;
            let t = self.reg(base + i as u32, bx, y, sw, h);
            let fs = ((sw - 8.0) / (l.chars().count().max(1) as f32 * 0.6)).clamp(9.5, 13.0);
            self.textw(l, bx + 2.0, y, sw - 4.0, h, fs, 1, c(1.0, 1.0, 1.0, if i == sel { 1.0 } else { 0.78 + 0.22 * t }), 1);
        }
    }
    /// iOS switch (51×31).
    fn switch(&mut self, id: u32, x: f32, y: f32, on: bool) {
        let k = self.ease(id + 50000, if on { 1.0 } else { 0.0 });
        self.reg(id, x - 4.0, y - 4.0, 59.0, 39.0);
        let off = (0.471f32, 0.471f32, 0.502f32);
        self.rr(x, y, 51.0, 31.0, 15.5, c(off.0 + (GREEN.0 - off.0) * k, off.1 + (GREEN.1 - off.1) * k, off.2 + (GREEN.2 - off.2) * k, 0.32 + 0.68 * k));
        let kx = x + 15.5 + 20.0 * k;
        self.circle(kx, y + 16.5, 14.0, c(0.0, 0.0, 0.0, 0.18));
        self.circle(kx, y + 15.5, 13.5, WHITE);
    }
    /// A grouped-list row inside a card: icon tile, title (+ subtitle), value, chevron, separator.
    fn row(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, icon: Option<(C3, &str)>, title: &str, sub: Option<&str>, value: &str, chevron: bool, last: bool) {
        let t = if id != 0 { self.reg(id, x, y, w, h) } else { 0.0 };
        if t > 0.01 { self.rr(x, y, w, h, 12.0, c(1.0, 1.0, 1.0, 0.05 * t)); }
        let mut tx = x + 16.0;
        if let Some((col, g)) = icon { self.icon_tile(x + 14.0, y + (h - 29.0) / 2.0, 29.0, col, g); tx = x + 56.0; }
        if let Some(sb) = sub {
            self.text(title, tx, y + 6.0, x + w - tx - 60.0, 20.0, 14.5, false, WHITE, 0);
            self.text(sb, tx, y + 26.0, x + w - tx - 60.0, 16.0, 11.5, false, LAB2, 0);
        } else { self.text(title, tx, y, w * 0.55, h, 15.0, false, WHITE, 0); }
        let vr = x + w - if chevron { 34.0 } else { 16.0 };
        if !value.is_empty() { self.text(value, vr - 260.0, y, 260.0, h, 15.0, false, LAB2, 2); }
        if chevron { self.glyph("chev", x + w - 20.0, y + h / 2.0, 22.0, LAB3, CARD); }
        if !last { self.rr(tx, y + h - 0.5, x + w - tx, 0.75, 0.0, SEP); }
    }
    pub fn mouse(&mut self, msg: u32, lp: LPARAM) -> Option<Act> {
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32 / self.scale, ((lp.0 >> 16) & 0xFFFF) as i16 as f32 / self.scale);
        let hit = |s: &Self, x: f32, y: f32| s.hits.iter().rev().find(|(_, r)| x >= r.left && x < r.right && y >= r.top && y < r.bottom).map(|h| h.0).unwrap_or(0);
        match msg {
            WM_MOUSEMOVE => { self.mouse = (x, y); let h = hit(self, x, y); if h != self.hot { self.hot = h; self.animating = true; } if self.drag != 0 { return self.drag_value(x, y); } None }
            WM_MOUSELEAVE => { self.hot = 0; self.animating = true; None }
            WM_LBUTTONDOWN => { self.press = hit(self, x, y); self.animating = true; if (900..=903).contains(&self.press) { self.focus = (self.press - 899) as usize; self.place_caret(x, y); } if self.press == 600 || self.press == 601 || (610..=614).contains(&self.press) { self.drag = self.press; return self.drag_value(x, y); } None }
            WM_LBUTTONUP => { self.animating = true; let h = hit(self, x, y); let p = std::mem::take(&mut self.press); let was_drag = std::mem::take(&mut self.drag); if was_drag != 0 || h != p || h == 0 { return None; } self.animating = true; self.click(h) }
            _ => None,
        }
    }

    fn drag_value(&mut self, x: f32, y: f32) -> Option<Act> {
        let Some((_, r)) = self.hits.iter().find(|(i, _)| *i == self.drag).cloned() else { return None };
        self.animating = true;
        if (610..=614).contains(&self.drag) {
            let fx = ((x - r.left) / (r.right - r.left)).clamp(0.0, 1.0);
            let fy = ((y - r.top) / (r.bottom - r.top)).clamp(0.0, 1.0);
            let (h, sat, v) = self.hsv;
            let col = match self.drag {
                610 => { self.hsv = (h, fx, 1.0 - fy); hsv_rgb(h, fx, 1.0 - fy) }
                611 => { self.hsv = (fx * 359.9, sat, v); hsv_rgb(fx * 359.9, sat, v) }
                d => { let sh = [16, 8, 0][(d - 612) as usize]; let c = (self.view.edge_color & !(0xFF << sh)) | (((fx * 255.0).round() as u32) << sh); let oh = self.hsv.0; self.hsv = rgb_hsv(c); if self.hsv.1 < 0.001 { self.hsv.0 = oh; } c }
            };
            self.view.edge_color = col; self.hsv_of = col; self.view.edge_mode = 2;
            return Some(Act::EdgeColor(col));
        }
        let f = ((x - r.left - 6.0) / (r.right - r.left - 12.0)).clamp(0.0, 1.0);
        if self.drag == 600 { let f = (1.0 - (y - r.top) / (r.bottom - r.top)).clamp(0.0, 1.0); self.view.volume = f; Some(Act::Volume(f)) } // vertical, like Control Center
        else if self.view.dur_ms > 0 { Some(Act::Seek((f * self.view.dur_ms as f32) as i64)) } else { None }
    }

    fn click(&mut self, id: u32) -> Option<Act> {
        match id {
            1 => Some(Act::Prev), 2 => Some(Act::PlayPause), 3 => Some(Act::Next),
            10..=18 => { self.ai = None; self.sub = 0; self.tab = (id - 10) as usize; self.focus = [1, 0, 0, 3, 2, 4, 0, 0, 0][self.tab]; if self.tab == 1 { self.refresh_wins(); } None }
            100..=114 => { self.view.lang = id - 100; Some(Act::Lang(id - 100)) }
            120 | 121 => { self.view.island_mode = id - 120; Some(Act::Island(id - 120)) }
            200 => { self.view.wall_on = !self.view.wall_on; Some(Act::WallOn(self.view.wall_on)) }
            210 | 211 => { self.view.wall_mode = if id == 210 { 2 } else { 0 }; Some(Act::WallMode(self.view.wall_mode)) }
            220..=223 => { self.view.edge_mode = [3, 1, 2, 0][(id - 220) as usize]; Some(Act::EdgeMode(self.view.edge_mode)) }
            230..=241 => { self.view.edge_color = PRESETS[(id - 230) as usize]; self.view.edge_mode = 2; Some(Act::EdgeColor(self.view.edge_color)) }
            300..=305 => Some(Act::Sys((id - 300) as usize)),
            602 => { self.view.muted = !self.view.muted; Some(Act::Mute) }
            400..=408 => { self.view_tr_lang = (id - 400) as usize; self.tr_due = Some(Instant::now()); None }
            410 => { if let Some(t) = crate::clip::get_text() { self.eds[0].set(&t); self.tr_due = Some(Instant::now()); } None }
            411 => { self.eds[0].set(""); self.tr_out.clear(); None }
            412 => { if !self.tr_out.is_empty() { crate::clip::set_text(&self.tr_out); self.flash = Some((412, Instant::now())); } None }
            500..=529 => { if let Some((t, _)) = self.clip.items.get((id - 500) as usize) { crate::clip::set_text(&t.clone()); self.flash = Some((id, Instant::now())); } None }
            530 => { self.clip.items.clear(); None }
            700..=719 => { self.calc_key(CALC_KEYS[(id - 700) as usize]); None }
            950 | 951 => { let i = (id - 950) as usize; self.ai = if self.ai == Some(i) { None } else { Some(i) }; None }
            960..=962 => Some(Act::AiCmd((id - 960) as u8)),
            963 => { self.ai = None; None }
            800 | 801 => { self.s_music = id == 801; self.search(); None }
            810..=817 => { let Some(h) = self.s_hits.get((id - 810) as usize).cloned() else { return None }; if self.s_music { Some(Act::PlayTrack(h.title, h.artist)) } else { Some(Act::OpenUrl(h.url)) } }
            850..=861 => self.wins.get((id - 850) as usize).map(|w| Act::Activate(w.hwnd)),
            870..=881 => { if let Some(w) = self.wins.get((id - 870) as usize) { crate::winlist::close(w.hwnd); self.wins_at = Some(Instant::now() + std::time::Duration::from_millis(400)); } None }
            130 => { self.sub = 1; None }
            131 => { self.sub = 0; None }
            224 => { self.view.edge_mode = if self.view.edge_mode != 0 { 0 } else { 3 }; Some(Act::EdgeMode(self.view.edge_mode)) }
            720..=729 => { if let Some((e, _)) = self.calc_hist.get((id - 720) as usize).cloned() { self.eds[2].set(&e); } None }
            _ => None,
        }
    }

    /// One frame; returns true while it still needs frames.
    pub fn render(&mut self) -> bool {
        self.tick();
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        self.dt = dt; self.more = false;
        let mut moving = self.open.step(if self.shown { 1.0 } else { 0.0 }, dt);
        moving |= self.tabx.step(self.tab as f32, dt);
        for (id, v) in self.hv.iter_mut() { let t = if *id == self.hot { 1.0 } else { 0.0 }; let k = 1.0 - (-dt * if t > 0.5 { 20.0 } else { 11.0 }).exp(); *v += (t - *v) * k; if (t - *v).abs() > 0.004 { moving = true; } else { *v = t; } }
        if self.hot != 0 && !self.hv.contains_key(&self.hot) { self.hv.insert(self.hot, 0.0); moving = true; }
        if self.view.playing && self.shown { moving = true; }
        let o = self.open.x;
        if !self.shown && o <= 0.001 { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } self.animating = false; return false; }
        self.hits.clear();
        unsafe {
            let s = self.scale;
            let (pw, ph) = ((PW * s) as i32, (PH * s) as i32);
            if self.rt.BindDC(self.memdc, &RECT { left: 0, top: 0, right: pw, bottom: ph }).is_err() { return false; }
            self.rt.BeginDraw();
            self.rt.Clear(Some(&c(0.0, 0.0, 0.0, 0.0)));
            self.rt.SetTransform(&Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: 0.0, M32: 0.0 });
            for i in 0..2 { if self.ai_bmp[i].is_none() { if let Some(w) = &self.ai_wic[i] { self.ai_bmp[i] = self.rt.CreateBitmapFromWicBitmap(w, None).ok(); } } }
            if self.cover_bmp.is_none() { if let Some(cv) = &self.cover_wic { let r = self.rt.CreateBitmapFromWicBitmap(cv, None); if let Err(e) = &r { crate::log(&format!("panel cover bitmap: {e}")); } self.cover_bmp = r.ok(); } }
            // the shape grows out of the island
            let (w, h) = (220.0 + (740.0 - 220.0) * o, 38.0 + (480.0 - 38.0) * o);
            let flush = self.view.island_mode == 0;
            let (x, y) = ((PW - w) / 2.0, if flush { 0.0 } else { 8.0 });
            let lift = if flush { 34.0 } else { 0.0 }; // flush: the top corners sit above the screen edge
            self.alpha = 1.0; self.ox = 0.0; self.oy = 0.0;
            for k in 1..=4 { let f = k as f32 * 3.0; self.rr(x - f, y - lift - f + 6.0, w + 2.0 * f, h + lift + 2.0 * f, 30.0 + f, c(0.0, 0.0, 0.0, 0.07 * o)); }
            self.rr(x, y - lift, w, h + lift, 18.0 + 14.0 * o, c(0.0, 0.0, 0.0, 1.0));
            self.stroke(x + 0.5, y - lift + 0.5, w - 1.0, h + lift - 1.0, 18.0 + 14.0 * o, c(1.0, 1.0, 1.0, 0.09 * o), 1.0);
            let (ar, ag, ab) = self.view.accent;
            for k in 0..10 { let f = k as f32 / 10.0; self.rr(x, y, w, h * (0.12 + 0.05 * k as f32), 18.0 + 14.0 * o, c(ar, ag, ab, 0.012 * o * (1.0 - f))); } // accent glow fading downwards
            if o > 0.55 {
                self.alpha = ((o - 0.55) / 0.4).clamp(0.0, 1.0);
                self.ox = x; self.oy = y + (1.0 - self.alpha) * -10.0;
                self.header();
                self.tabs();
                if self.ai.is_some() { self.ai_bar(); } else { match self.tab { 0 => self.tab_translate(), 1 => self.tab_windows(), 2 => self.tab_clip(), 3 => self.tab_calc(), 4 => self.tab_notes(), 5 => self.tab_search(), 6 => self.tab_wall(), 7 => self.tab_system(), _ => self.tab_settings() } }
            }
            let _ = self.rt.EndDraw(None, None);
            let screen = GetDC(None);
            let mut src = POINT::default();
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(self.hwnd, screen, None, Some(&SIZE { cx: pw, cy: ph }), self.memdc, Some(&mut src), COLORREF(0), Some(&blend), ULW_ALPHA);
            ReleaseDC(None, screen);
        }
        moving |= self.more;
        self.animating = moving;
        moving
    }

    fn header(&mut self) {
        let now = chrono_now();
        self.textw(&format!("{:02}:{:02}", now.0, now.1), 26.0, 14.0, 170.0, 46.0, 38.0, 1, WHITE, 0);
        let date = date_text(self.view.lang);
        self.text(&date, 28.0, 58.0, 180.0, 18.0, 12.5, false, LAB2, 0);
        self.ai_icons(138.0, 24.0);
        // Now Playing, like the Control Center media tile
        let (mx, my, mw, mh) = (210.0, 14.0, 510.0, 66.0);
        self.rr(mx, my, mw, mh, 18.0, CARD);
        if let Some(b) = self.cover_bmp.clone() { self.bitmap_rr(&b, mx + 9.0, my + 9.0, 48.0, 48.0, 10.0); }
        else { self.rr(mx + 9.0, my + 9.0, 48.0, 48.0, 10.0, CARD2); self.glyph("note", mx + 33.0, my + 33.0, 26.0, LAB2, CARD2); }
        let title = if self.view.title.is_empty() { self.tr("Nothing is playing", "Ничего не играет").to_string() } else { self.view.title.clone() };
        let artist = self.view.artist.clone();
        self.textw(&title, mx + 70.0, my + 10.0, 300.0, 22.0, 15.0, 1, WHITE, 0);
        self.text(&artist, mx + 70.0, my + 31.0, 300.0, 18.0, 12.5, false, LAB2, 0);
        if self.view.dur_ms > 0 {
            let f = (self.view.pos_ms as f32 / self.view.dur_ms as f32).clamp(0.0, 1.0);
            let t = self.reg(601, mx + 66.0, my + 48.0, 300.0, 14.0);
            let hh = 4.0 + 3.0 * t;
            self.rr(mx + 70.0, my + 55.0 - hh / 2.0, 292.0, hh, hh / 2.0, c(1.0, 1.0, 1.0, 0.2));
            self.rr(mx + 70.0, my + 55.0 - hh / 2.0, (292.0 * f).max(hh), hh, hh / 2.0, c(1.0, 1.0, 1.0, 0.85));
        }
        let cy = my + mh / 2.0;
        for (i, (id, bx)) in [(1u32, mx + 404.0), (2, mx + 446.0), (3, mx + 488.0)].iter().enumerate() {
            let r = 18.0;
            let t = self.reg(*id, bx - r, cy - r, r * 2.0, r * 2.0);
            let pr = if self.press == *id { 0.12 } else { 0.0 };
            if t > 0.01 || pr > 0.0 { self.circle(*bx, cy, r, c(1.0, 1.0, 1.0, 0.1 * t + pr)); }
            match i {
                0 => { self.tri(bx - 4.5, cy, 11.0, -1.0, WHITE); self.tri(bx + 4.5, cy, 11.0, -1.0, WHITE); }
                2 => { self.tri(bx - 4.5, cy, 11.0, 1.0, WHITE); self.tri(bx + 4.5, cy, 11.0, 1.0, WHITE); }
                _ => if self.view.playing { for dx in [-6.0f32, 2.0] { self.rr(bx + dx, cy - 9.0, 4.5, 18.0, 1.5, WHITE); } } else { self.tri(bx + 2.0, cy, 17.0, 1.0, WHITE); },
            }
        }
    }
    fn tabs(&mut self) {
        let names = [self.tr("Translate", "Перевод"), self.tr("Windows", "Окна"), self.tr("Clipboard", "Буфер"), self.tr("Calc", "Счёт"), self.tr("Notes", "Заметки"), self.tr("Search", "Поиск"), self.tr("Wallpaper", "Обои"), self.tr("System", "Система"), self.tr("Settings", "Настройки")];
        self.rr(20.0, 92.0, 700.0, 36.0, 10.0, FILL);
        let tw = 696.0 / 9.0;
        if self.ai.is_none() {
            let px = 22.0 + self.tabx.x * tw;
            self.rr(px, 95.0, tw, 32.0, 8.0, c(0.0, 0.0, 0.0, 0.2));
            self.rr(px, 94.0, tw, 32.0, 8.0, SEL);
        }
        for (i, n) in names.iter().enumerate() {
            let x = 22.0 + i as f32 * tw;
            let t = self.reg(10 + i as u32, x, 94.0, tw, 32.0);
            let sel = if self.ai.is_some() { 0.0 } else { (1.0 - (self.tabx.x - i as f32).abs()).clamp(0.0, 1.0) };
            let fs = ((tw - 8.0) / (n.chars().count().max(1) as f32 * 0.6)).clamp(9.5, 12.5); // long names shrink instead of being cut
            self.textw(n, x + 2.0, 94.0, tw - 4.0, 32.0, fs, 1, c(1.0, 1.0, 1.0, 0.72 + 0.28 * t.max(sel)), 1);
        }
    }
    fn edit_format(&mut self, size: f32) -> IDWriteTextFormat {
        let key = ((size * 10.0) as u32 + 100000, 0u8);
        if let Some(f) = self.fonts.get(&key) { return f.clone(); }
        unsafe {
            let f = self.dw.CreateTextFormat(w!("Segoe UI Variable Text"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("")).unwrap();
            let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
            self.fonts.insert(key, f.clone());
            f
        }
    }

    /// A text field: frame, text with selection, blinking caret; `slot` 1..3 (translate, notes, calculator).
    fn editor(&mut self, slot: usize, x: f32, y: f32, w: f32, h: f32, size: f32, hint: &str, lpad: f32) {
        let id = 899 + slot as u32;
        let t = self.reg(id, x, y, w, h);
        let foc = self.focus == slot;
        self.rr(x, y, w, h, 12.0, if foc { c(0.13, 0.13, 0.14, 1.0) } else { c(0.11 + 0.02 * t, 0.11 + 0.02 * t, 0.118 + 0.02 * t, 1.0) });
        let caret = if slot == 2 { YELLOW } else { BLUE }; // Notes use the Notes yellow
        let ed = self.eds[slot - 1].clone();
        let fmt = self.edit_format(size);
        let (tx, ty, tw, th) = (x + lpad, y + 12.0, w - lpad - 14.0, h - 24.0);
        if ed.text.is_empty() { self.text(hint, tx, ty, tw, size * 1.6, size, false, LAB3, 0); }
        unsafe {
            let Ok(lay) = self.dw.CreateTextLayout(&ed.text, &fmt, tw, th) else { return };
            let (ox, oy) = (tx + self.ox, ty + self.oy);
            if let Some((a, b)) = ed.selection() {
                let mut n = 0u32;
                let _ = lay.HitTestTextRange(a as u32, (b - a) as u32, 0.0, 0.0, None, &mut n);
                let mut ms = vec![DWRITE_HIT_TEST_METRICS::default(); n as usize];
                if lay.HitTestTextRange(a as u32, (b - a) as u32, 0.0, 0.0, Some(&mut ms), &mut n).is_ok() {
                    if let Some(br) = self.brush(ic(caret, 0.4)) { for m in &ms { self.rt.FillRectangle(&rc(ox + m.left, oy + m.top, m.width.max(3.0), m.height), &br); } }
                }
            }
            if let Some(br) = self.brush(WHITE) { self.rt.DrawTextLayout(D2D_POINT_2F { x: ox, y: oy }, &lay, &br, D2D1_DRAW_TEXT_OPTIONS_CLIP); }
            if foc && (self.blink.elapsed().as_millis() / 530) % 2 == 0 {
                let (mut px, mut py) = (0f32, 0f32);
                let mut m = DWRITE_HIT_TEST_METRICS::default();
                if lay.HitTestTextPosition(ed.cur as u32, false, &mut px, &mut py, &mut m).is_ok() {
                    if let Some(br) = self.brush(ic(caret, 1.0)) { self.rt.FillRectangle(&rc(ox + px, oy + py, 2.0, m.height.max(size * 1.2)), &br); }
                }
            }
            self.layouts.insert(slot, (lay, ox, oy));
        }
    }
    fn place_caret(&mut self, x: f32, y: f32) {
        let slot = self.focus;
        let Some((lay, ox, oy)) = self.layouts.get(&slot).cloned() else { return };
        unsafe {
            let (mut trailing, mut inside) = (Default::default(), Default::default());
            let mut m = DWRITE_HIT_TEST_METRICS::default();
            if lay.HitTestPoint(x - ox, y - oy, &mut trailing, &mut inside, &mut m).is_ok() {
                let e = &mut self.eds[slot - 1];
                e.cur = (m.textPosition as usize + if trailing.as_bool() { 1 } else { 0 }).min(e.text.len());
                if windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x10) >= 0 { e.anc = e.cur; }
            }
        }
        self.blink = Instant::now();
    }

    /// Keyboard for the focused field; Esc closes the panel.
    pub fn key(&mut self, msg: u32, code: u16) -> Option<Act> {
        use crate::editor::KeyResult;
        if msg == WM_KEYDOWN && code == 0x1B { return Some(Act::Close); }
        if self.focus == 0 { return None; }
        let r = { let e = &mut self.eds[self.focus - 1]; if msg == WM_CHAR { e.char(code) } else { e.key(code) } };
        self.blink = Instant::now(); self.animating = true;
        match (self.focus, r) {
            (1, KeyResult::Changed) => self.tr_due = Some(Instant::now() + std::time::Duration::from_millis(450)),
            (2, KeyResult::Changed) => self.note_due = Some(Instant::now() + std::time::Duration::from_millis(1000)),
            (3, KeyResult::Enter) => self.calc_key("="),
            (4, KeyResult::Enter) => self.search(),
            (_, KeyResult::Escape) => return Some(Act::Close),
            _ => {}
        }
        None
    }

    /// Background work: translation results, debounced translate and note saving.
    fn tick(&mut self) {
        while let Ok((out, from)) = self.tr_rx.try_recv() { self.tr_out = out; self.tr_from = from; self.tr_busy = false; self.animating = true; }
        if let Some(d) = self.tr_due { if Instant::now() >= d { self.tr_due = None; self.translate(); } }
        while let Ok((g, hits)) = self.s_rx.try_recv() { if g == self.s_gen { self.s_hits = hits; self.s_busy = false; self.animating = true; } }
        if let Some(d) = self.wins_at { if Instant::now() >= d { self.wins_at = None; self.refresh_wins(); } }
        if let Some(d) = self.note_due { if Instant::now() >= d { self.note_due = None; let _ = std::fs::write(notes_path(), self.eds[1].string()); } }
    }

    fn translate(&mut self) {
        let text = self.eds[0].string();
        if text.trim().is_empty() { self.tr_out.clear(); return; }
        let mut tl = TR_LANGS[self.view_tr_lang].0.to_string();
        if tl.is_empty() { tl = if text.chars().filter(|c| ('а'..='я').contains(&c.to_lowercase().next().unwrap_or(' '))).count() * 2 > text.chars().filter(|c| c.is_alphabetic()).count() { "en".into() } else { "ru".into() }; }
        self.tr_busy = true;
        let tx = self.tr_tx.clone();
        std::thread::spawn(move || {
            let body = format!("q={}", crate::net::enc(&text));
            let path = format!("/translate_a/single?client=gtx&sl=auto&tl={tl}&dt=t");
            let r = crate::net::request("POST", "translate.googleapis.com", &path, "Content-Type: application/x-www-form-urlencoded;charset=UTF-8\r\n", Some(&body));
            let (out, from) = match r {
                Some(r) if r.code == 200 => {
                    let v: serde_json::Value = serde_json::from_str(&r.body).unwrap_or_default();
                    let out: String = v[0].as_array().map(|a| a.iter().filter_map(|s| s[0].as_str()).collect()).unwrap_or_default();
                    (out, v[2].as_str().unwrap_or("").to_string())
                }
                Some(r) if r.code == 429 => ("Google Translate refused the request (429 — too many requests from this network). Try again later.".into(), String::new()),
                _ => ("No connection to the translator.".into(), String::new()),
            };
            let _ = tx.send((out, from));
        });
    }

    fn tab_translate(&mut self) {
        let labels: Vec<String> = TR_LANGS.iter().enumerate().map(|(i, (_, l))| if i == 0 { self.tr("Auto", "Авто").to_string() } else { l.to_string() }).collect();
        let lr: Vec<&str> = labels.iter().map(|x| x.as_str()).collect();
        self.seg(400, 24.0, 140.0, 696.0, 30.0, &lr, self.view_tr_lang);
        let hint = self.tr("Type or paste text", "Введите или вставьте текст").to_string();
        self.editor(1, 24.0, 180.0, 340.0, 232.0, 15.0, &hint, 14.0);
        self.rr(376.0, 180.0, 344.0, 232.0, 12.0, CARD);
        let out = if self.tr_busy && self.tr_out.is_empty() { "…".to_string() } else if self.tr_out.is_empty() { self.tr("Translation", "Перевод").to_string() } else { self.tr_out.clone() };
        let f = self.edit_format(15.0);
        let col = if self.tr_out.is_empty() { LAB3 } else { WHITE };
        unsafe { let t: Vec<u16> = out.encode_utf16().collect(); if let Some(b) = self.brush(col) { self.rt.DrawText(&t, &f, &rc(390.0 + self.ox, 192.0 + self.oy, 316.0, 186.0), &b, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL); } }
        if !self.tr_from.is_empty() { let f = format!("{} → {}", self.tr_from.to_uppercase(), TR_LANGS[self.view_tr_lang].1); self.text(&f, 390.0, 384.0, 316.0, 20.0, 11.5, true, LAB3, 0); }
        self.pill(410, 24.0, 424.0, 120.0, 34.0, self.tr("Paste", "Вставить"), BLUE);
        self.pill(411, 152.0, 424.0, 120.0, 34.0, self.tr("Clear", "Очистить"), RED);
        let copied = self.flash.map_or(false, |(i, t)| i == 412 && t.elapsed().as_millis() < 1200);
        self.pill(412, 576.0, 424.0, 144.0, 34.0, if copied { self.tr("Copied ✓", "Скопировано ✓") } else { self.tr("Copy", "Копировать") }, if copied { GREEN } else { BLUE });
    }
    fn tab_notes(&mut self) {
        let hint = self.tr("Notes — saved automatically", "Заметки — сохраняются сами").to_string();
        self.editor(2, 24.0, 140.0, 696.0, 322.0, 15.0, &hint, 16.0);
    }
    fn tab_clip(&mut self) {
        if self.clip.items.is_empty() {
            self.glyph("doc", 372.0, 240.0, 40.0, LAB3, c(0.0, 0.0, 0.0, 1.0));
            self.text(self.tr("Copy any text — it shows up here. Click an entry to copy it again.", "Скопируйте любой текст — он появится здесь. Клик по записи — снова скопировать."), 24.0, 280.0, 696.0, 30.0, 13.0, false, LAB2, 1);
            return;
        }
        let items: Vec<(String, std::time::SystemTime)> = self.clip.items.iter().take(6).cloned().collect();
        let n = items.len();
        self.rr(24.0, 140.0, 696.0, n as f32 * 46.0, 12.0, CARD);
        for (i, (t, when)) in items.iter().enumerate() {
            let y = 140.0 + i as f32 * 46.0;
            let id = 500 + i as u32;
            let h = self.reg(id, 24.0, y, 696.0, 46.0);
            let flash = self.flash.map_or(false, |(f, at)| f == id && at.elapsed().as_millis() < 900);
            if flash { self.rr(24.0, y, 696.0, 46.0, 12.0, ic(BLUE, 0.3)); } else if h > 0.01 { self.rr(24.0, y, 696.0, 46.0, 12.0, c(1.0, 1.0, 1.0, 0.05 * h)); }
            let one: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
            self.text(&one, 40.0, y, 560.0, 46.0, 14.5, false, WHITE, 0);
            let ago = when.elapsed().map(|d| d.as_secs()).unwrap_or(0);
            let a = if ago < 60 { self.tr("now", "сейчас").to_string() } else if ago < 3600 { format!("{} {}", ago / 60, self.tr("min", "мин")) } else { format!("{} {}", ago / 3600, self.tr("h", "ч")) };
            self.text(&a, 610.0, y, 94.0, 46.0, 13.0, false, LAB2, 2);
            if i + 1 < n { self.rr(40.0, y + 45.5, 680.0, 0.75, 0.0, SEP); }
        }
        self.pill(530, 576.0, 428.0, 144.0, 32.0, self.tr("Clear all", "Очистить всё"), RED);
    }
    fn calc_key(&mut self, k: &str) {
        match k {
            "AC" | "C" => self.eds[2].set(""),
            "=" => { let s = self.eds[2].string(); if let Some(v) = crate::calc::eval(&s) { let r = crate::calc::fmt(v); self.calc_hist.insert(0, (s, r.clone())); self.calc_hist.truncate(5); self.eds[2].set(&r); } }
            "±" => { let s = self.eds[2].string(); self.eds[2].set(&negate_last(&s)); }
            "⌫" => { let _ = self.eds[2].char(8); }
            "," => self.eds[2].insert(&[b'.' as u16]),
            k => { let w: Vec<u16> = k.encode_utf16().collect(); self.eds[2].insert(&w); }
        }
        self.focus = 3; self.animating = true;
    }
    /// The iPhone calculator: big light digits, round keys (grey functions, dark digits, orange operators).
    fn tab_calc(&mut self) {
        let expr = self.eds[2].string();
        let live = crate::calc::eval(&expr).map(crate::calc::fmt);
        let has_op = expr.chars().skip(1).any(|ch| "+-−×÷*/^%x:()".contains(ch));
        let (small, big) = if has_op { (expr.clone(), live.clone().unwrap_or_else(|| expr.clone())) } else { (String::new(), if expr.is_empty() { "0".to_string() } else { expr.clone() }) };
        let big = group_digits(&big);
        if !small.is_empty() { self.text(&small, 24.0, 144.0, 420.0, 30.0, 20.0, false, LAB2, 2); }
        let n = big.chars().count() as f32;
        let fs = (64.0 * (11.0 / n.max(1.0)).min(1.0)).max(24.0);
        self.textw(&big, 24.0, 170.0, 420.0, 86.0, fs, 2, WHITE, 2);
        let hist = self.calc_hist.clone();
        if !hist.is_empty() {
            self.rr(24.0, 272.0, 420.0, hist.len() as f32 * 38.0, 12.0, CARD);
            for (i, (e, r)) in hist.iter().enumerate() {
                let y = 272.0 + i as f32 * 38.0;
                let h = self.reg(720 + i as u32, 24.0, y, 420.0, 38.0);
                if h > 0.01 { self.rr(24.0, y, 420.0, 38.0, 12.0, c(1.0, 1.0, 1.0, 0.05 * h)); }
                self.text(e, 40.0, y, 240.0, 38.0, 13.5, false, LAB2, 0);
                self.textw(&group_digits(r), 200.0, y, 228.0, 38.0, 15.0, 1, WHITE, 2);
                if i + 1 < hist.len() { self.rr(40.0, y + 37.5, 404.0, 0.75, 0.0, SEP); }
            }
        }
        let pend = expr.chars().last().filter(|ch| "÷×−+".contains(*ch));
        let (ks, gap) = (58.0f32, 9.0f32);
        for (i, k) in CALC_KEYS.iter().enumerate() {
            let (col, span, row) = if i >= 16 { let (cc, sp) = [(0usize, 2usize), (2, 1), (3, 1)][i - 16]; (cc, sp, 4usize) } else { (i % 4, 1, i / 4) };
            let x = 461.0 + col as f32 * (ks + gap);
            let y = 140.0 + row as f32 * (ks + gap);
            let w = ks * span as f32 + gap * (span as f32 - 1.0);
            let id = 700 + i as u32;
            let t = self.reg(id, x, y, w, ks);
            let pr = self.press == id;
            let label = if *k == "AC" && !expr.is_empty() { "C" } else { *k };
            let top = i < 3;
            let op = matches!(*k, "÷" | "×" | "−" | "+" | "=");
            let held = op && *k != "=" && pend == k.chars().next();
            let (bg, fg) = if top { (if pr { c(0.85, 0.85, 0.85, 1.0) } else { c(0.647, 0.647, 0.647, 1.0) }, c(0.0, 0.0, 0.0, 1.0)) }
                else if op { if held { (WHITE, ic(ORANGE, 1.0)) } else { (if pr { c(1.0, 0.8, 0.55, 1.0) } else { ic(ORANGE, 1.0) }, WHITE) } }
                else { (if pr { c(0.45, 0.45, 0.45, 1.0) } else { c(0.2, 0.2, 0.2, 1.0) }, WHITE) };
            self.rr(x, y, w, ks, ks / 2.0, bg);
            if t > 0.01 && !pr { self.rr(x, y, w, ks, ks / 2.0, c(1.0, 1.0, 1.0, 0.08 * t)); }
            let size = if op { 30.0 } else if top { 22.0 } else { 26.0 };
            self.textw(label, x, y - 1.0, ks, ks, size, if top { 1 } else { 0 }, fg, 1);
        }
    }
    /// A service icon in a rounded tile (ChatGPT's black mark sits on white, like its app icon).
    fn ai_tile(&mut self, i: usize, x: f32, y: f32, s: f32, r: f32) {
        if i == 1 { self.rr(x, y, s, s, r, c(1.0, 1.0, 1.0, 1.0)); }
        let Some(bmp) = self.ai_bmp[i].clone() else { self.rr(x, y, s, s, r, if i == 0 { c(0.85, 0.47, 0.34, 1.0) } else { c(1.0, 1.0, 1.0, 1.0) }); return };
        let m = if i == 1 { s * 0.14 } else { 0.0 };
        unsafe {
            let sz = bmp.GetSize();
            let props = D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
            let bp = D2D1_BRUSH_PROPERTIES { opacity: self.alpha, transform: Matrix3x2::identity() };
            if let Ok(br) = self.rt.CreateBitmapBrush(&bmp, Some(&props), Some(&bp)) {
                let k = (s - 2.0 * m) / sz.width.max(1.0);
                br.SetTransform(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: x + m + self.ox, M32: y + m + self.oy });
                let rr = D2D1_ROUNDED_RECT { rect: rc(x + m + self.ox, y + m + self.oy, s - 2.0 * m, s - 2.0 * m), radiusX: if m > 0.0 { 0.0 } else { r }, radiusY: if m > 0.0 { 0.0 } else { r } };
                self.rt.FillRoundedRectangle(&rr, &br);
            }
        }
    }

    /// Claude and ChatGPT next to the clock; a click opens that chat over the tab area.
    fn ai_icons(&mut self, x: f32, y: f32) {
        for i in 0..2 {
            let s = 28.0; let ix = x + i as f32 * (s + 8.0);
            let t = self.reg(950 + i as u32, ix - 3.0, y - 3.0, s + 6.0, s + 6.0);
            let on = self.ai == Some(i);
            let g = s + 3.0 * t; let (gx, gy) = (ix - (g - s) / 2.0, y - (g - s) / 2.0);
            let (ar, ag, ab) = self.view.accent;
            if on { self.stroke(gx - 3.0, gy - 3.0, g + 6.0, g + 6.0, 11.0, c(ar.max(0.4), ag.max(0.3), ab.max(0.3), 0.95), 2.0); }
            self.ai_tile(i, gx, gy, g, 8.0);
            if !on { self.stroke(gx + 0.5, gy + 0.5, g - 1.0, g - 1.0, 8.0, c(1.0, 1.0, 1.0, 0.13), 1.0); }
        }
    }

    /// Replaces the tab content while a chat is open; the chat itself is a WebView popup over the card below.
    fn ai_bar(&mut self) {
        let i = self.ai.unwrap_or(0);
        self.ai_tile(i, 24.0, 142.0, 30.0, 8.0);
        self.textw(crate::ai::NAMES[i], 64.0, 140.0, 200.0, 34.0, 17.0, 1, WHITE, 0);
        self.pill(960, 372.0, 141.0, 136.0, 32.0, self.tr("+ New chat", "+ Новый чат"), BLUE);
        self.pill(961, 514.0, 141.0, 40.0, 32.0, "↻", BLUE);
        self.pill(962, 560.0, 141.0, 120.0, 32.0, self.tr("Browser ↗", "Браузер ↗"), BLUE);
        let t = self.reg(963, 688.0, 141.0, 32.0, 32.0);
        self.circle(704.0, 157.0, 16.0, c(0.463, 0.463, 0.502, 0.24 + 0.2 * t));
        self.glyph("xmark", 704.0, 157.0, 20.0, LAB2, CARD);
        self.rr(20.0, AI_TOP, 700.0, 480.0 - AI_TOP - 12.0, 14.0, CARD);
        let msg = if self.ai_failed { self.tr("Chats need Microsoft Edge WebView2 and WebView2Loader.dll next to NotchBar.exe", "Для чатов нужен Microsoft Edge WebView2 и WebView2Loader.dll рядом с NotchBar.exe") } else { self.tr("Opening…", "Открываю…") };
        self.text(msg, 40.0, 300.0, 660.0, 30.0, 13.0, false, LAB2, 1);
    }
    /// Where the chat popup goes (screen pixels): over the card, reaching below the panel, inside the work area.
    pub fn ai_want(&self) -> Option<(usize, RECT)> {
        let i = self.ai?;
        if !self.shown || self.open.x < 0.985 { return None; }
        unsafe {
            let mut wr = RECT::default();
            GetWindowRect(self.hwnd, &mut wr).ok()?;
            let s = self.scale;
            let ox = (PW - 740.0) / 2.0;
            let top = if self.view.island_mode == 0 { 0.0 } else { 8.0 };
            let (x, y) = (wr.left + ((ox + 20.0) * s) as i32, wr.top + ((top + AI_TOP) * s) as i32);
            let w = (700.0 * s) as i32;
            let mut h = (620.0 * s) as i32;
            let mon = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(mon, &mut mi).as_bool() && y + h > mi.rcWork.bottom - 8 && wr.left >= mi.rcMonitor.left - 10 { h = (mi.rcWork.bottom - 8 - y).max((240.0 * s) as i32); }
            Some((i, RECT { left: x, top: y, right: x + w, bottom: y + h }))
        }
    }

    fn refresh_wins(&mut self) { self.wins = crate::winlist::list(std::process::id()); self.wins.truncate(12); self.animating = true; }

    fn tab_windows(&mut self) {
        if self.wins.is_empty() { self.text(self.tr("No open windows", "Открытых окон нет"), 24.0, 260.0, 696.0, 30.0, 13.0, false, LAB2, 1); return; }
        let wins = self.wins.clone();
        for colm in 0..2usize {
            let part: Vec<(usize, &crate::winlist::Win)> = wins.iter().enumerate().skip(colm * 6).take(6).collect();
            if part.is_empty() { continue; }
            let (x, w) = (24.0 + colm as f32 * 354.0, 342.0);
            self.rr(x, 140.0, w, part.len() as f32 * 52.0, 12.0, CARD);
            for (k, (i, win)) in part.iter().enumerate() {
                let y = 140.0 + k as f32 * 52.0;
                let id = 850 + *i as u32;
                let t = self.reg(id, x, y, w, 52.0);
                if t > 0.01 { self.rr(x, y, w, 52.0, 12.0, c(1.0, 1.0, 1.0, 0.05 * t)); }
                let hsh = win.app.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
                let ini: String = win.app.chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_else(|| "?".into());
                self.letter_tile(x + 12.0, y + 11.0, 30.0, PAL[(hsh % 8) as usize], &ini);
                self.text(&win.title, x + 54.0, y + 7.0, w - 100.0, 20.0, 14.0, false, if win.minimized { LAB2 } else { WHITE }, 0);
                let sub = if win.minimized { format!("{} · {}", win.app, self.tr("minimized", "свёрнуто")) } else { win.app.clone() };
                self.text(&sub, x + 54.0, y + 27.0, w - 100.0, 16.0, 11.5, false, LAB2, 0);
                let ct = self.reg(870 + *i as u32, x + w - 40.0, y + 12.0, 28.0, 28.0);
                if t > 0.01 || ct > 0.01 {
                    self.circle(x + w - 26.0, y + 26.0, 12.0, c(0.463, 0.463, 0.502, 0.3 + 0.4 * ct));
                    self.glyph("xmark", x + w - 26.0, y + 26.0, 15.0, WHITE, CARD);
                }
                if k + 1 < part.len() { self.rr(x + 54.0, y + 51.5, w - 54.0, 0.75, 0.0, SEP); }
            }
        }
    }
    fn search(&mut self) {
        let q = self.eds[3].string();
        if q.trim().is_empty() { return; }
        self.s_gen += 1; self.s_busy = true; self.s_hits.clear();
        let (g, music, ru, tx) = (self.s_gen, self.s_music, self.ru(), self.s_tx.clone());
        std::thread::spawn(move || { let r = if music { crate::search::music(&q) } else { crate::search::web(&q, ru) }; let _ = tx.send((g, r)); });
    }

    fn tab_search(&mut self) {
        let hint = self.tr("Search the web or music — Enter", "Поиск в интернете или музыки — Enter").to_string();
        self.editor(4, 24.0, 140.0, 472.0, 44.0, 15.0, &hint, 40.0);
        self.glyph("search", 44.0, 162.0, 22.0, LAB2, CARD);
        let m = self.s_music;
        let l = [self.tr("Web", "Интернет"), self.tr("Music", "Музыка")];
        self.seg(800, 506.0, 146.0, 214.0, 32.0, &l, m as usize);
        if self.s_busy { self.text(self.tr("Searching…", "Ищу…"), 24.0, 280.0, 696.0, 30.0, 13.0, false, LAB2, 1); return; }
        if self.s_hits.is_empty() {
            let msg = if self.s_gen == 0 { self.tr("Music results play in your player on click.", "Клик по треку — включится в вашем плеере.") } else { self.tr("Nothing found", "Ничего не найдено") };
            self.text(msg, 24.0, 280.0, 696.0, 30.0, 13.0, false, LAB2, 1); return;
        }
        let hits: Vec<crate::search::Hit> = self.s_hits.iter().take(6).cloned().collect();
        let n = hits.len();
        self.rr(24.0, 196.0, 696.0, n as f32 * 44.0, 12.0, CARD);
        for (i, h) in hits.iter().enumerate() {
            let y = 196.0 + i as f32 * 44.0;
            let t = self.reg(810 + i as u32, 24.0, y, 696.0, 44.0);
            if t > 0.01 { self.rr(24.0, y, 696.0, 44.0, 12.0, c(1.0, 1.0, 1.0, 0.05 * t)); }
            if m { self.icon_tile(36.0, y + 8.0, 28.0, PINK, "note"); } else { self.icon_tile(36.0, y + 8.0, 28.0, BLUE, "globe"); }
            self.text(&h.title, 76.0, y + 4.0, 630.0, 20.0, 14.0, false, WHITE, 0);
            let sub = if m || h.sub.is_empty() { if m { h.sub.clone() } else { h.url.clone() } } else { h.sub.clone() };
            self.text(&sub, 76.0, y + 23.0, 630.0, 16.0, 11.5, false, LAB2, 0);
            if i + 1 < n { self.rr(76.0, y + 43.5, 644.0, 0.75, 0.0, SEP); }
        }
    }
    fn tab_settings(&mut self) {
        if self.sub == 1 { return self.lang_page(); }
        self.section(self.tr("General", "Общие"), 40.0, 140.0);
        self.rr(24.0, 160.0, 696.0, 104.0, 12.0, CARD);
        let lang_name = LANGS[(self.view.lang as usize).min(14)].0;
        self.row(130, 24.0, 160.0, 696.0, 52.0, Some((BLUE, "globe")), self.tr("Interface language", "Язык интерфейса"), None, lang_name, true, false);
        self.row(0, 24.0, 212.0, 696.0, 52.0, Some((INDIGO, "island")), self.tr("Island", "Островок"), None, "", false, true);
        let labs = [self.tr("Attached", "Прилегает"), self.tr("Floating", "Плавающий")];
        self.seg(120, 720.0 - 16.0 - 250.0, 222.0, 250.0, 32.0, &labs, (self.view.island_mode as usize).min(1));
        self.section(self.tr("About", "О программе"), 40.0, 282.0);
        self.rr(24.0, 302.0, 696.0, 104.0, 12.0, CARD);
        self.row(0, 24.0, 302.0, 696.0, 52.0, Some((GREEN, "window")), self.tr("Open the panel", "Открыть панель"), None, "Ctrl+Alt+N", false, false);
        self.row(0, 24.0, 354.0, 696.0, 52.0, Some((GRAY, "info")), self.tr("Version", "Версия"), None, env!("CARGO_PKG_VERSION"), false, true);
    }

    /// Settings › Interface language, a pushed page like on the iPhone.
    fn lang_page(&mut self) {
        let t = self.reg(131, 20.0, 136.0, 190.0, 32.0);
        let blue = ic(BLUE, 1.0 - 0.35 * t);
        self.glyph("back", 34.0, 152.0, 22.0, blue, CARD);
        self.text(self.tr("Settings", "Настройки"), 46.0, 136.0, 160.0, 32.0, 15.0, false, blue, 0);
        self.textw(self.tr("Interface language", "Язык интерфейса"), 180.0, 136.0, 380.0, 32.0, 15.0, 1, WHITE, 1);
        let (x0, y0, cw, rh) = (24.0, 176.0, 232.0, 57.0);
        self.rr(x0, y0, 696.0, rh * 5.0, 12.0, CARD);
        for (i, (n, en)) in LANGS.iter().enumerate() {
            let (colm, row) = ((i % 3) as f32, (i / 3) as f32);
            let (x, y) = (x0 + colm * cw, y0 + row * rh);
            let t = self.reg(100 + i as u32, x, y, cw, rh);
            if t > 0.01 { self.rr(x, y, cw, rh, 10.0, c(1.0, 1.0, 1.0, 0.05 * t)); }
            self.text(n, x + 16.0, y + 9.0, cw - 56.0, 22.0, 15.0, false, WHITE, 0);
            self.text(en, x + 16.0, y + 30.0, cw - 56.0, 16.0, 11.5, false, LAB2, 0);
            if self.view.lang == i as u32 { self.glyph("check", x + cw - 26.0, y + rh / 2.0, 22.0, ic(BLUE, 1.0), CARD); }
            if row < 4.0 { self.rr(x + 16.0, y + rh - 0.5, cw - 16.0, 0.75, 0.0, SEP); }
            if colm < 2.0 { self.rr(x + cw - 0.5, y + 8.0, 0.75, rh - 16.0, 0.0, SEP); }
        }
    }
    /// A rounded rectangle filled with a linear gradient.
    fn grad(&self, x: f32, y: f32, w: f32, h: f32, r: f32, stops: &[(f32, D2D1_COLOR_F)], vertical: bool) {
        unsafe {
            let st: Vec<D2D1_GRADIENT_STOP> = stops.iter().map(|(p, c)| { let mut k = *c; k.a *= self.alpha; D2D1_GRADIENT_STOP { position: *p, color: k } }).collect();
            let Ok(col) = self.rt.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let (x, y) = (x + self.ox, y + self.oy);
            let lp = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x, y }, endPoint: if vertical { D2D_POINT_2F { x, y: y + h } } else { D2D_POINT_2F { x: x + w, y } } };
            if let Ok(br) = self.rt.CreateLinearGradientBrush(&lp, None, &col) { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(x, y, w, h), radiusX: r, radiusY: r }, &br); }
        }
    }
    fn ring(&self, x: f32, y: f32, r: f32, col: D2D1_COLOR_F, t: f32) { if let Some(b) = self.brush(col) { unsafe { self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: x + self.ox, y: y + self.oy }, radiusX: r, radiusY: r }, &b, t, None); } } }

    fn tab_wall(&mut self) {
        self.rr(24.0, 140.0, 696.0, 132.0, 12.0, CARD);
        self.row(0, 24.0, 140.0, 696.0, 44.0, Some((GREEN, "photo")), self.tr("Live desktop", "Живые обои"), None, "", false, false);
        self.switch(200, 720.0 - 16.0 - 51.0, 146.5, self.view.wall_on);
        self.row(0, 24.0, 184.0, 696.0, 44.0, Some((PINK, "play")), self.tr("Background", "Фон"), None, "", false, false);
        let wm = if self.view.wall_mode == 2 { 0 } else { 1 };
        let l = [self.tr("Music video", "Клип"), self.tr("Cover", "Обложка")];
        self.seg(210, 720.0 - 16.0 - 230.0, 191.0, 230.0, 30.0, &l, wm);
        self.row(0, 24.0, 228.0, 696.0, 44.0, Some((ORANGE, "edge")), self.tr("Edge light", "Подсветка краёв"), None, "", false, true);
        let em = [3u32, 1, 2, 0].iter().position(|m| *m == self.view.edge_mode).unwrap_or(0);
        let l2 = [self.tr("Music", "Музыка"), "RGB", self.tr("Color", "Цвет"), self.tr("Off", "Выкл")];
        self.seg(220, 720.0 - 16.0 - 330.0, 235.0, 330.0, 30.0, &l2, em);
        // RGB studio: saturation/brightness square, hue strip, R/G/B, presets; every move lights the desktop live
        if self.hsv_of != self.view.edge_color { let oh = self.hsv.0; self.hsv = rgb_hsv(self.view.edge_color); if self.hsv.1 < 0.001 { self.hsv.0 = oh; } self.hsv_of = self.view.edge_color; }
        let (h, sat, v) = self.hsv;
        let col = self.view.edge_color;
        let (cr, cg, cb) = hex(col);
        self.rr(24.0, 284.0, 696.0, 180.0, 12.0, CARD);
        let (sx, sy, ss) = (38.0, 298.0, 152.0);
        self.reg(610, sx, sy, ss, ss);
        let (pr, pg, pb) = hex(hsv_rgb(h, 1.0, 1.0));
        self.grad(sx, sy, ss, ss, 12.0, &[(0.0, c(1.0, 1.0, 1.0, 1.0)), (1.0, c(pr, pg, pb, 1.0))], false);
        self.grad(sx, sy, ss, ss, 12.0, &[(0.0, c(0.0, 0.0, 0.0, 0.0)), (1.0, c(0.0, 0.0, 0.0, 1.0))], true);
        let (kx, ky) = (sx + sat * ss, sy + (1.0 - v) * ss);
        self.ring(kx, ky, 9.0, WHITE, 2.5); self.circle(kx, ky, 6.5, c(cr, cg, cb, 1.0));
        let (hx, hy, hw) = (214.0, 302.0, 300.0);
        let t = self.reg(611, hx - 6.0, hy - 6.0, hw + 12.0, 26.0);
        let rainbow: Vec<(f32, D2D1_COLOR_F)> = (0..=6).map(|k| { let (r, g, b) = hex(hsv_rgb(k as f32 * 60.0, 1.0, 1.0)); (k as f32 / 6.0, c(r, g, b, 1.0)) }).collect();
        self.grad(hx, hy, hw, 14.0, 7.0, &rainbow, false);
        let px = hx + h / 360.0 * hw;
        self.circle(px, hy + 7.0, 9.0 + 1.5 * t, WHITE); self.circle(px, hy + 7.0, 6.0 + 1.5 * t, c(pr, pg, pb, 1.0));
        for (k, (lb, sh)) in [("R", 16u32), ("G", 8), ("B", 0)].iter().enumerate() {
            let y = 336.0 + k as f32 * 32.0;
            let t = self.reg(612 + k as u32, hx - 6.0, y - 6.0, hw + 12.0, 22.0);
            self.text(lb, hx - 4.0, y - 6.0, 16.0, 22.0, 11.5, true, LAB2, 0);
            let (bx, bw) = (hx + 16.0, hw - 16.0);
            let (a0, a1) = (hex(col & !(0xFF << sh)), hex(col | (0xFF << sh)));
            self.grad(bx, y, bw, 10.0, 5.0, &[(0.0, c(a0.0, a0.1, a0.2, 1.0)), (1.0, c(a1.0, a1.1, a1.2, 1.0))], false);
            let val = (col >> sh) & 255;
            let kx = bx + val as f32 / 255.0 * bw;
            self.circle(kx, y + 5.0, 8.0 + 1.5 * t, WHITE); self.circle(kx, y + 5.0, 5.0 + 1.5 * t, c(cr, cg, cb, 1.0));
            self.text(&val.to_string(), hx + hw + 8.0, y - 6.0, 36.0, 22.0, 11.5, true, c(1.0, 1.0, 1.0, 0.85), 2);
        }
        for (i, pc) in PRESETS.iter().enumerate() {
            let (cx, cy) = (226.0 + i as f32 * 26.0, 444.0);
            let t = self.reg(230 + i as u32, cx - 13.0, cy - 13.0, 26.0, 26.0);
            if *pc == col && self.view.edge_mode == 2 { self.circle(cx, cy, 12.5, WHITE); }
            let (r, g, b) = hex(*pc);
            self.circle(cx, cy, 10.0 + 1.5 * t, c(r, g, b, 1.0));
        }
        self.rr(566.0, 298.0, 140.0, 104.0, 14.0, c(cr, cg, cb, 1.0));
        self.text(&format!("#{:06X}", col), 566.0, 410.0, 140.0, 22.0, 13.0, true, LAB2, 1);
    }
    /// Control Center: a tile of round action buttons, a tall volume slider, Sound and quick toggles.
    fn tab_system(&mut self) {
        self.rr(24.0, 140.0, 300.0, 322.0, 26.0, CARD);
        let items: [(C3, &str, &str); 6] = [
            (PINK, "shot", self.tr("Screenshot", "Скриншот")), (ORANGE, "lock", self.tr("Lock", "Блокировка")),
            (INDIGO, "moon", self.tr("Display off", "Выключить экран")), (TEAL, "desktop", self.tr("Show desktop", "Свернуть всё")),
            (GREEN, "chart", self.tr("Task Manager", "Диспетчер задач")), (BLUE, "folder", self.tr("File Explorer", "Проводник")),
        ];
        for (i, (col, g, label)) in items.iter().enumerate() {
            let (cx, cy) = (104.0 + (i % 2) as f32 * 140.0, 190.0 + (i / 2) as f32 * 100.0);
            let id = 300 + i as u32;
            let t = self.reg(id, cx - 62.0, cy - 36.0, 124.0, 94.0);
            let cc = ic(*col, if self.press == id { 0.7 } else { 1.0 });
            self.circle(cx, cy, 30.0 + 1.5 * t, cc);
            self.glyph(g, cx, cy, 32.0, WHITE, cc);
            self.text(label, cx - 64.0, cy + 36.0, 128.0, 18.0, 11.5, true, c(1.0, 1.0, 1.0, 0.85), 1);
        }
        // volume: tall slider, white fill from the bottom
        let v = if self.view.muted { 0.0 } else { self.view.volume };
        let (vx, vy, vw, vh) = (336.0, 140.0, 100.0, 322.0);
        self.reg(600, vx, vy, vw, vh);
        let track = c(0.2, 0.2, 0.212, 1.0);
        self.rr(vx, vy, vw, vh, 26.0, track);
        let top = vy + vh * (1.0 - v);
        unsafe { self.rt.PushAxisAlignedClip(&rc(vx + self.ox, top + self.oy, vw, vh * v + 1.0), D2D1_ANTIALIAS_MODE_ALIASED); }
        self.rr(vx, vy, vw, vh, 26.0, c(1.0, 1.0, 1.0, 0.95));
        unsafe { self.rt.PopAxisAlignedClip(); }
        let gy = vy + vh - 40.0;
        let covered = top < gy; // the fill is behind the icon: draw it dark
        self.glyph(if self.view.muted { "mute" } else { "speaker" }, vx + vw / 2.0, gy, 32.0, if covered { c(0.33, 0.33, 0.35, 1.0) } else { WHITE }, track);
        let pct = format!("{}%", (v * 100.0).round());
        self.textw(&pct, vx, vy + 12.0, vw, 24.0, 14.0, 1, if top < vy + 40.0 { c(0.33, 0.33, 0.35, 1.0) } else { LAB2 }, 1);
        // Sound tile
        let (tx, ty) = (448.0, 140.0);
        let t = self.reg(602, tx, ty, 272.0, 150.0);
        self.rr(tx, ty, 272.0, 150.0, 26.0, CARD);
        if t > 0.01 { self.rr(tx, ty, 272.0, 150.0, 26.0, c(1.0, 1.0, 1.0, 0.04 * t)); }
        let m = self.view.muted;
        let cc = if m { ic(RED, 1.0) } else { c(0.3, 0.3, 0.32, 1.0) };
        self.circle(tx + 62.0, ty + 75.0, 32.0, cc);
        self.glyph(if m { "mute" } else { "speaker" }, tx + 62.0, ty + 75.0, 32.0, WHITE, cc);
        self.textw(self.tr("Sound", "Звук"), tx + 108.0, ty + 48.0, 150.0, 26.0, 17.0, 1, WHITE, 0);
        let sub = if m { self.tr("Muted", "Без звука").to_string() } else { pct.clone() };
        self.text(&sub, tx + 108.0, ty + 76.0, 150.0, 22.0, 13.0, false, LAB2, 0);
        // quick toggles: live wallpaper, edge light
        let (dx, dy) = (448.0, 302.0);
        self.rr(dx, dy, 272.0, 160.0, 26.0, CARD);
        let toggles: [(u32, bool, C3, &str, &str); 2] = [(200, self.view.wall_on, GREEN, "photo", self.tr("Live desktop", "Живые обои")), (224, self.view.edge_mode != 0, ORANGE, "edge", self.tr("Edge light", "Подсветка краёв"))];
        for (k, (id, on, col, g, label)) in toggles.iter().enumerate() {
            let (cx, cy) = (dx + 70.0 + k as f32 * 132.0, dy + 64.0);
            let t = self.reg(*id, cx - 62.0, dy + 10.0, 124.0, 140.0);
            let cc = if *on { ic(*col, 1.0) } else { c(0.3, 0.3, 0.32, 1.0) };
            self.circle(cx, cy, 30.0 + 1.5 * t, cc);
            self.glyph(g, cx, cy, 32.0, WHITE, cc);
            self.text(label, cx - 64.0, cy + 38.0, 128.0, 18.0, 11.5, true, c(1.0, 1.0, 1.0, 0.85), 1);
        }
        let _ = HSTRING::new();
    }
}

thread_local! { static BITS: std::cell::Cell<usize> = std::cell::Cell::new(0); }
impl Panel {
    /// Test harness: sample text in the fields.
    pub fn test_fill(&mut self) {
        self.eds[0].set("Привет! Как дела? Это NotchBar на Rust.");
        self.tr_due = Some(Instant::now());
        self.eds[2].set("(12+8)×3−5");
        self.calc_key("=");
        self.eds[2].set("2^10/4");
        self.eds[3].set(if std::env::args().any(|a| a == "--music") { "Daft Punk Get Lucky" } else { "Rust programming language" });
        self.s_music = std::env::args().any(|a| a == "--music");
        crate::log(&format!("winlist: {} real windows", crate::winlist::list(std::process::id()).len()));
        self.wins = [("Spotify Premium", "Spotify", false), ("NotchBar — README.md", "notepad", false), ("YouTube Music", "chrome", true), ("Downloads", "explorer", false), ("Calculator", "CalculatorApp", true)]
            .iter().enumerate().map(|(i, (t, a, m))| crate::winlist::Win { hwnd: i as isize + 1, title: t.to_string(), app: a.to_string(), minimized: *m }).collect();
        self.search();
        self.clip.items.insert(0, ("https://music.youtube.com/watch?v=4NRXx6U8ABQ".into(), std::time::SystemTime::now()));
        self.clip.items.insert(0, ("Заметка из буфера обмена".into(), std::time::SystemTime::now()));
    }
    pub fn set_tab(&mut self, t: usize) { self.tab = t.min(8); self.focus = [1, 0, 0, 3, 2, 4, 0, 0, 0][self.tab]; if self.tab == 1 { self.refresh_wins(); } self.tabx.x = self.tab as f32; self.animating = true; }
    /// Test harness: the panel's pixels as a PNG.
    pub fn dump(&self, path: &str) {
        unsafe {
            let (pw, ph) = ((PW * self.scale) as u32, (PH * self.scale) as u32);
            let bits = BITS.with(|b| b.get()) as *const u8; if bits.is_null() { return; }
            let px = std::slice::from_raw_parts(bits, (pw * ph * 4) as usize);
            let Ok(bmp) = self.wic.CreateBitmapFromMemory(pw, ph, &GUID_WICPixelFormat32bppPBGRA, pw * 4, px) else { return };
            let Ok(st) = self.wic.CreateStream() else { return };
            if st.InitializeFromFilename(&HSTRING::from(path), 0x40000000).is_err() { return; }
            let Ok(enc) = self.wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()) else { return };
            let _ = enc.Initialize(&st, WICBitmapEncoderNoCache);
            let mut fr = None; let mut bag = None;
            if enc.CreateNewFrame(&mut fr, &mut bag).is_ok() { if let Some(f) = fr { let _ = f.Initialize(bag.as_ref()); let _ = f.WriteSource(&bmp, std::ptr::null()); let _ = f.Commit(); } }
            let _ = enc.Commit();
        }
    }
}

impl Drop for Panel { fn drop(&mut self) { unsafe { let _ = DeleteObject(self.dib); let _ = DeleteDC(self.memdc); let _ = DestroyWindow(self.hwnd); } } }

fn chrono_now() -> (u16, u16) { unsafe { let t = windows::Win32::System::SystemInformation::GetLocalTime(); (t.wHour, t.wMinute) } }

/// "Tuesday, 17 November" in the interface language, from Windows' own locale data.
fn date_text(lang: u32) -> String {
    const LOC: [&str; 15] = ["en-US", "ru-RU", "zh-CN", "kk-KZ", "be-BY", "uz-Latn-UZ", "de-DE", "fr-FR", "es-ES", "it-IT", "pt-BR", "tr-TR", "pl-PL", "ja-JP", "ko-KR"];
    let l = (lang as usize).min(14);
    let pat = match l { 0 => "dddd, MMMM d", 2 | 13 => "M月d日 dddd", 14 => "M월 d일 dddd", 6 => "dddd, d. MMMM", 8 | 10 => "dddd, d 'de' MMMM", _ => "dddd, d MMMM" };
    unsafe {
        let mut buf = [0u16; 80];
        let n = windows::Win32::Globalization::GetDateFormatEx(&HSTRING::from(LOC[l]), windows::Win32::Globalization::ENUM_DATE_FORMATS_FLAGS(0), None, &HSTRING::from(pat), Some(&mut buf), None);
        if n > 1 {
            let s = String::from_utf16_lossy(&buf[..n as usize - 1]);
            let mut ch = s.chars();
            return ch.next().map(|f| f.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or(s);
        }
        let t = windows::Win32::System::SystemInformation::GetLocalTime();
        format!("{:02}.{:02}", t.wDay, t.wMonth)
    }
}
