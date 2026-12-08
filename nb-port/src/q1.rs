// ---- q1.c: constants, types, globals, strings, net, keyboard helpers ----

pub const WW: i32 = 760; pub const WH: i32 = 480; pub const EXW: i32 = 720; pub const EXH: i32 = 440;
pub const C_BG: ARGB = 0xFF000000; pub const C_CARD: ARGB = 0xFF17171C; pub const C_CARD2: ARGB = 0xFF24242B; pub const C_CARD3: ARGB = 0xFF32323B;
pub const C_LINE: ARGB = 0x1AFFFFFF; pub const C_TXT: ARGB = 0xFFFFFFFF; pub const C_TXT2: ARGB = 0xFFC9C9D3; pub const C_TXT3: ARGB = 0xFF8E8E9A;
pub const C_RED: ARGB = 0xFFFF453A; pub const C_GREEN: ARGB = 0xFF30D158; pub const C_ORANGE: ARGB = 0xFFFF9F0A; pub const C_BLUE: ARGB = 0xFF0A84FF;

pub const WM_TRAY: u32 = WM_APP + 1; pub const WM_TRDONE: u32 = WM_APP + 2; pub const WM_TOASTM: u32 = WM_APP + 3; pub const WM_SHOWTR: u32 = WM_APP + 4;
pub const WM_SPDONE: u32 = WM_APP + 5; pub const WM_TOGGLE: u32 = WM_APP + 6; pub const WM_ARTDONE: u32 = WM_APP + 7; pub const WM_RECDONE: u32 = WM_APP + 8;
pub const WM_SUGDONE: u32 = WM_APP + 9; pub const WM_SRCHDONE: u32 = WM_APP + 10; pub const WM_GLASSDONE: u32 = WM_APP + 11; pub const WM_GLASSCAP: u32 = WM_APP + 12;
pub const CREATE_WAITABLE_TIMER_HIGH_RESOLUTION: u32 = 2;

pub const T_TR: i32 = 0; pub const T_WIN: i32 = 1; pub const T_CLIP: i32 = 2; pub const T_REC: i32 = 3; pub const T_CALC: i32 = 4; pub const T_NOTE: i32 = 5;
pub const T_SRCH: i32 = 6; pub const T_SYS: i32 = 7; pub const T_WALL: i32 = 8; pub const T_SET: i32 = 9; pub const NT: i32 = 10;
/// Edition of this executable: 0 Free, 1 Pro, 2 Ultra. Tabs of a higher edition are not in this build at all.
pub const EDITION: i32 = if cfg!(feature = "ultra") { 2 } else if cfg!(feature = "pro") { 1 } else { 0 };
pub const fn tab_on(t: i32) -> bool { match t { T_TR | T_WIN | T_CLIP | T_REC | T_SRCH => EDITION >= 1, T_WALL => EDITION >= 2, _ => t >= 0 && t < NT } }
pub fn tab_vis(t: i32) -> f32 { (0..t).filter(|&i| tab_on(i)).count() as f32 }
pub fn first_tab() -> i32 { (0..NT).find(|&t| tab_on(t)).unwrap_or(T_SET) }
pub fn prev_tab(t: i32) -> i32 { (1..=NT).map(|k| (t + NT - k) % NT).find(|&i| tab_on(i)).unwrap_or(t) }
pub fn nth_tab(n: i32) -> i32 { (0..NT).filter(|&i| tab_on(i)).nth(n.max(0) as usize).unwrap_or(-1) }
pub fn next_tab(t: i32) -> i32 { (1..=NT).map(|k| (t + k) % NT).find(|&i| tab_on(i)).unwrap_or(t) }
pub const ID_NONE: i32 = 0; pub const ID_PILL: i32 = 1; pub const ID_BG: i32 = 2; pub const ID_TAB0: i32 = 10; pub const ID_M_PREV: i32 = 30; pub const ID_M_PLAY: i32 = 31; pub const ID_M_NEXT: i32 = 32;
pub const ID_TR_IN: i32 = 40; pub const ID_TR_PASTE: i32 = 41; pub const ID_TR_CLEAR: i32 = 42; pub const ID_TR_SWAP: i32 = 43; pub const ID_TR_COPY: i32 = 44; pub const ID_TR_FIX: i32 = 45; pub const ID_TR_SPELL: i32 = 46; pub const ID_LANG0: i32 = 60;
pub const ID_WIN0: i32 = 100; pub const ID_WINX0: i32 = 200; pub const ID_CLIP0: i32 = 300; pub const ID_CLIPX0: i32 = 350; pub const ID_CLIP_CLEAR: i32 = 400;
pub const ID_REC_MAIN: i32 = 410; pub const ID_REC_PAUSE: i32 = 411; pub const ID_REC_STOP: i32 = 412; pub const ID_REC_FOLDER: i32 = 413; pub const ID_REC_Q0: i32 = 420; pub const ID_REC_AUD: i32 = 430; pub const ID_REC_CUR: i32 = 431;
pub const ID_NOTE: i32 = 440; pub const ID_CALC0: i32 = 450; pub const ID_CALCH0: i32 = 470; pub const ID_SYS0: i32 = 480; pub const ID_FACE: i32 = 610; pub const ID_HELLO: i32 = 611;
pub const ID_VOLD: i32 = 495; pub const ID_VOLM: i32 = 496; pub const ID_VOLU: i32 = 497; pub const ID_TOG0: i32 = 500;
pub const ID_REC_HIDE: i32 = 436; pub const ID_GLASS0: i32 = 540; pub const ID_GLASST: i32 = 545; pub const ID_VOL_SYS: i32 = 550; pub const ID_VOL_ISL: i32 = 551; pub const ID_VOL_MUTE: i32 = 552;
pub const ID_SRCH_IN: i32 = 560; pub const ID_SRCH_GO: i32 = 561; pub const ID_SRES0: i32 = 562; pub const ID_SSUG0: i32 = 580; pub const ID_SRCH_WEB: i32 = 590; pub const ID_SRCH_BACK: i32 = 591;
pub const ID_SRCH_MODE_WEB: i32 = 592; pub const ID_SRCH_MODE_MUSIC: i32 = 593; pub const ID_MUSIC_YT0: i32 = 594;
pub const ID_CLIPS0: i32 = 620; pub const ID_CLIP_ALL: i32 = 650; pub const ID_CLIP_NONE: i32 = 651; pub const ID_CLIP_DEL: i32 = 652; pub const ID_UILANG0: i32 = 660;
pub const ID_WALL_ON: i32 = 670; pub const ID_WALL_ALBUM: i32 = 671; pub const ID_WALL_VIDEO: i32 = 672; pub const ID_WALL_FILE: i32 = 673; pub const ID_WALL_AUTO: i32 = 674;
pub const ID_RGB_AUTO: i32 = 675; pub const ID_RGB_FIXED: i32 = 676; pub const ID_RGB_OFF: i32 = 677; pub const ID_RGB_PICK: i32 = 678; pub const ID_RGB_WIDTH: i32 = 679; pub const ID_RGB_POWER: i32 = 680; pub const ID_RGB_MUSIC: i32 = 681;
pub const ID_ST_CAR: i32 = 690; pub const ID_ST_LIST: i32 = 691; pub const ID_ST_BLUR: i32 = 692; pub const ID_ST_LYR: i32 = 693; pub const ID_ST_AUTO: i32 = 694; pub const ID_SET_LANG0: i32 = 700; pub const ID_SET_ISL0: i32 = 735;
pub const ID_AI_IC0: i32 = 740; pub const ID_AI_NEW: i32 = 742; pub const ID_AI_RELOAD: i32 = 743; pub const ID_AI_EXT: i32 = 744; pub const ID_AI_CLOSE: i32 = 745;
pub const ID_RGB_SV: i32 = 750; pub const ID_RGB_HUE: i32 = 751; pub const ID_RGB_R: i32 = 752; pub const ID_RGB_G: i32 = 753; pub const ID_RGB_B: i32 = 754; pub const ID_RGB_DONE: i32 = 755; pub const ID_RGB_PRE0: i32 = 760;
pub const OP_TR: i32 = 1; pub const OP_SPELL: i32 = 2;

#[derive(Clone, Copy, Default)] pub struct Spring { pub x: f32, pub v: f32, pub t: f32 }
#[derive(Clone, Copy, Default)] pub struct Hit { pub id: i32, pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
/// Text editor state; `b` holds the text (no terminating zero); e->n is e.n().
#[derive(Default)] pub struct Ed { pub b: WS, pub all: i32, pub cur: i32, pub anc: i32, pub scroll: f32, pub multi: i32 }
pub struct WinItem { pub h: HWND, pub title: WS, pub icon: *mut GpBitmap, pub bits: Vec<u8> }
pub struct ClipItem { pub t: Option<WS>, pub tick: u32, pub img: i32, pub iw: i32, pub ih: i32, pub thumb: *mut GpBitmap, pub tbits: Vec<u8>, pub file: Option<WS>, pub big: *mut GpBitmap, pub sel: i32 }
impl Default for ClipItem { fn default() -> Self { ClipItem { t: None, tick: 0, img: 0, iw: 0, ih: 0, thumb: null_mut(), tbits: Vec::new(), file: None, big: null_mut(), sel: 0 } } }
pub struct RecQ { pub name: &'static str, pub sub: &'static str, pub h: i32, pub fps: i32, pub br: u32 }

const SP0: Spring = Spring { x: 0.0, v: 0.0, t: 0.0 };
pub static mut gW: HWND = 0; pub static mut gInst: HINSTANCE = 0; pub static mut S: f32 = 1.0; pub static mut PW: i32 = 0; pub static mut PH: i32 = 0;
pub static mut gMemDC: HDC = 0; pub static mut gDib: HBITMAP = 0; pub static mut gBits: *mut c_void = null_mut(); pub static mut gBmp: *mut GpBitmap = null_mut(); pub static mut G: *mut GpGraphics = null_mut();
pub static mut famUI: *mut GpFontFamily = null_mut(); pub static mut famSemi: *mut GpFontFamily = null_mut(); pub static mut famLight: *mut GpFontFamily = null_mut(); pub static mut famSym: *mut GpFontFamily = null_mut();
pub static mut famCn: *mut GpFontFamily = null_mut(); pub static mut famJa: *mut GpFontFamily = null_mut(); pub static mut famKo: *mut GpFontFamily = null_mut();
pub static mut gFmt: *mut GpStringFormat = null_mut(); pub static mut gA: f32 = 1.0; pub static mut gOX: f32 = 0.0; pub static mut gOY: f32 = 0.0;
pub static mut gMon: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 }; pub static mut gBXp: i32 = 0; pub static mut gBYp: i32 = 0;
pub static mut spOpen: Spring = SP0; pub static mut spHover: Spring = SP0; pub static mut spToast: Spring = SP0; pub static mut spW: Spring = SP0; pub static mut spH: Spring = SP0;
pub static mut spTabX: Spring = SP0; pub static mut spFade: Spring = SP0; pub static mut spWX: Spring = SP0; pub static mut spWY: Spring = SP0; pub static mut spDrag: Spring = SP0;
pub static mut spTog: [Spring; 10] = [SP0; 10]; pub static mut spCalc: Spring = SP0;
pub static mut gOpen: i32 = 0; pub static mut gTab: i32 = 0; pub static mut gDock: i32 = 0; pub static mut gDockPrev: i32 = 0; pub static mut gDragging: i32 = 0; pub static mut gPressed: i32 = 0; pub static mut gPressId: i32 = 0;
pub static mut gInside: i32 = 0; pub static mut gHot: i32 = 0; pub static mut gAnimOn: i32 = 0; pub static mut gAnimMs: i32 = 0; pub static mut gBlink: i32 = 0; pub static mut gHidden: i32 = 0; pub static mut gAway: i32 = 0; pub static mut gHiRes: i32 = 0;
pub static mut gAlong: f32 = 0.0; pub static mut gPressPt: POINT = POINT { x: 0, y: 0 }; pub static mut gMX: f32 = -1.0; pub static mut gMY: f32 = -1.0;
pub static mut gHits: [Hit; 400] = [Hit { id: 0, x: 0.0, y: 0.0, w: 0.0, h: 0.0 }; 400]; pub static mut gNH: i32 = 0;
pub static mut edTr: Ed = Ed { b: Vec::new(), all: 0, cur: 0, anc: 0, scroll: 0.0, multi: 0 };
pub static mut edNote: Ed = Ed { b: Vec::new(), all: 0, cur: 0, anc: 0, scroll: 0.0, multi: 0 };
pub static mut edSrch: Ed = Ed { b: Vec::new(), all: 0, cur: 0, anc: 0, scroll: 0.0, multi: 0 };
pub static mut gFocus: *mut Ed = null_mut(); pub static mut gSelDrag: i32 = 0;
pub static mut gWins: Vec<WinItem> = Vec::new(); pub static mut gNWin: i32 = 0; pub static mut gScrollWin: i32 = 0; pub static mut gScrollClip: i32 = 0;
pub static mut gClip: Vec<ClipItem> = Vec::new(); pub static mut gNClip: i32 = 0; pub static gIgnoreUntil: AtomicU32 = AtomicU32::new(0);
pub static mut gToastText: Option<WS> = None; pub static mut gToastOn: i32 = 0; pub static mut gToastKind: i32 = 0; pub static mut gToastUntil: u32 = 0;
pub static mut gTrOut: Option<WS> = None; pub static mut gTrLang: WS = Vec::new(); pub static mut gTrId: i32 = 0; pub static mut gTrLoading: i32 = 0; pub static mut gLang: i32 = 0;
pub static mut gSpFix: Option<WS> = None; pub static mut gSpN: i32 = 0; pub static gSpId: AtomicI32 = AtomicI32::new(0); pub static mut gSpLoading: i32 = 0; pub static mut gSpChecked: i32 = 0;
pub static mut gMediaAvailable: i32 = 0;
pub static mut gSpot: HWND = 0; pub static mut gSpotTitle: WS = Vec::new(); pub static mut gTrack: WS = Vec::new(); pub static mut gArtist: WS = Vec::new(); pub static mut gPlaying: i32 = 0;
pub static mut gArt: *mut GpBitmap = null_mut(); pub static mut gArtId: i32 = 0; pub static mut gArtKey: WS = Vec::new(); pub static mut gArtTries: i32 = 0; pub static mut gArtRetryAt: u32 = 0;
pub static mut optFaceId: i32 = 0; pub static mut gHasCam: i32 = -1; pub static mut gSysAnim: i32 = 0; pub static mut gFaceT0: u32 = 0;
pub static mut optAuto: i32 = 0; pub static mut optHideFS: i32 = 0; pub static mut optClipToast: i32 = 1; pub static mut optRecAudio: i32 = 1; pub static mut optRecCursor: i32 = 1; pub static mut gRecQ: i32 = 1;
pub static mut gDemo: i32 = 0; pub static mut optHideCap: i32 = 0; pub static mut gGlass: i32 = 2; pub static mut gGlassTint: i32 = 0; pub static mut gOleDrag: i32 = 0; pub static mut gScrollRes: i32 = 0; pub static mut gGlassActive: i32 = 0;
pub static mut gGlassBmp: *mut GpBitmap = null_mut(); pub static mut gGlassTex: *mut GpBitmap = null_mut(); pub static mut gGlassBrush: *mut GpTexture = null_mut(); pub static mut gGlassT0: u32 = 0; pub static mut gGlassJobId: i32 = 0;
pub static mut gFast: i32 = 0; pub static mut gShowFps: i32 = 0; pub static mut gVsync: i32 = 0; pub static mut gFrameTmr: HANDLE = 0; pub static mut gFrameNext: i64 = 0; pub static mut gFramePer: i64 = 0; pub static mut gFrameHz: i32 = 144;
pub static mut gRenderMs: f32 = 0.0; pub static mut gVol: f32 = -1.0; pub static mut gMute: i32 = 0; pub static mut gVolDrag: i32 = 0; pub static mut gVolShowUntil: u32 = 0;
pub static mut gNotesDirty: i32 = 0; pub static mut gPendingSys: i32 = -1;
pub static mut gUiDt: f32 = 0.007; pub static mut gUiLastQ: i64 = 0;
pub static mut gRipX: f32 = 0.0; pub static mut gRipY: f32 = 0.0; pub static mut gRipT: u32 = 0; pub static mut gQpf: i64 = 0; pub static mut gLastQ: i64 = 0;
pub static mut gNid: NOTIFYICONDATAW = unsafe { zeroed() }; pub static mut gTaskbarMsg: u32 = 0; pub static mut gLastMin: i32 = -1;
pub static gRecOn: AtomicI32 = AtomicI32::new(0); pub static gRecPaused: AtomicI32 = AtomicI32::new(0); pub static mut gRecBusy: i32 = 0; pub static mut gRecStartQ: i64 = 0; pub static mut gRecPauseQ: i64 = 0; pub static mut gRecPausedTotal: i64 = 0;
pub static mut gRecLast: WS = Vec::new(); pub static mut gRecDir: WS = Vec::new();
pub static mut gCalc: WS = Vec::new(); pub static mut gCalcN: i32 = 0; pub static mut gCalcHist: Vec<WS> = Vec::new(); pub static mut gNCalcHist: i32 = 0; pub static mut gCalcJust: i32 = 0;

pub static TABS: [&str; NT as usize] = ["Перевод", "Окна", "Буфер", "Запись", "Калькул.", "Заметки", "Поиск", "Система", "Обои", "Настройки"];
pub static LANGC: [&str; 40] = ["", "ru", "en", "kk", "de", "fr", "es", "it", "pt", "tr", "pl", "zh-CN", "ja", "ko", "ar", "hi", "uz", "be", "az", "hy", "ka", "ky", "tg", "tk", "mn", "fa", "iw", "nl", "sv", "fi", "cs", "ro", "hu", "el", "bg", "sr", "id", "vi", "th", "no"];
pub static LANGN: [&str; 40] = ["Авто", "RU", "EN", "KK", "DE", "FR", "ES", "IT", "PT", "TR", "PL", "ZH", "JA", "KO", "AR", "HI", "UZ", "BE", "AZ", "HY", "KA", "KY", "TG", "TK", "MN", "FA", "HE", "NL", "SV", "FI", "CS", "RO", "HU", "EL", "BG", "SR", "ID", "VI", "TH", "NO"];
pub static LANGNN: [&str; 40] = ["Auto", "Русский", "English", "Қазақша", "Deutsch", "Français", "Español", "Italiano", "Português", "Türkçe", "Polski", "中文", "日本語", "한국어", "العربية", "Hindi", "Oʻzbekcha", "Беларуская", "Azərbaycan", "Հայերեն", "ქართული", "Кыргызча", "Тоҷикӣ", "Türkmen", "Монгол", "فارسی", "עברית", "Nederlands", "Svenska", "Suomi", "Čeština", "Română", "Magyar", "Ελληνικά", "Български", "Српски", "Indonesia", "Tiếng Việt", "Thai", "Norsk"];
pub const NLANG: i32 = 40; pub const ID_LANG_MORE: i32 = 58;
pub static mut gLangGrid: i32 = 0;
pub static RQ: [RecQ; 6] = [RecQ { name: "720p · 30 к/с", sub: "Лёгкая нагрузка", h: 720, fps: 30, br: 8000000 }, RecQ { name: "1080p · 60 к/с", sub: "Плавно и чётко", h: 1080, fps: 60, br: 22000000 }, RecQ { name: "1080p · 120 fps", sub: "", h: 1080, fps: 120, br: 40000000 }, RecQ { name: "1440p · 120 fps", sub: "", h: 1440, fps: 120, br: 60000000 }, RecQ { name: "4K · 60 fps", sub: "", h: 2160, fps: 60, br: 80000000 }, RecQ { name: "4K · 120 fps", sub: "", h: 2160, fps: 120, br: 120000000 }];

pub static mut gUiLang: i32 = 0;
pub const NUI: i32 = 15;
pub static UI_LANG_NAME: [&str; 15] = ["English", "Русский", "中文", "Қазақша", "Беларуская", "Oʻzbekcha", "Deutsch", "Français", "Español", "Italiano", "Português", "Türkçe", "Polski", "日本語", "한국어"];
pub static UI_LANG_EN: [&str; 15] = ["English", "Russian", "Chinese", "Kazakh", "Belarusian", "Uzbek", "German", "French", "Spanish", "Italian", "Portuguese", "Turkish", "Polish", "Japanese", "Korean"];
pub static UI_CODE: [&str; 15] = ["en", "ru", "zh", "kk", "be", "uz", "de", "fr", "es", "it", "pt", "tr", "pl", "ja", "ko"];
pub static UI_LOCALE: [&str; 15] = ["en-US", "ru-RU", "zh-CN", "kk-KZ", "be-BY", "uz-Latn-UZ", "de-DE", "fr-FR", "es-ES", "it-IT", "pt-BR", "tr-TR", "pl-PL", "ja-JP", "ko-KR"];

static I18N_IDX: std::sync::OnceLock<std::collections::HashMap<&'static str, usize>> = std::sync::OnceLock::new();
/// tr_x: the English text in the interface language (languages 3..14 come from i18n).
pub unsafe fn tr_x(en: &'static str) -> &'static str {
    if gUiLang < 3 || gUiLang >= NUI { return en; }
    let m = I18N_IDX.get_or_init(|| strings::I18N_EN.iter().enumerate().map(|(i, s)| (*s, i)).collect());
    match m.get(en) { Some(&i) => strings::I18N_TR[(gUiLang - 3) as usize][i], None => i18n_extra::extra(gUiLang, en).unwrap_or(en) }
}
/// WL(en,ru,zh): text in the interface language.
pub unsafe fn WL(en: &'static str, ru: &'static str, zh: &'static str) -> &'static str { if gUiLang == 1 { ru } else if gUiLang == 2 { zh } else if gUiLang == 0 { en } else { tr_x(en) } }
pub static mut gMediaIn: HANDLE = 0;
pub static mut gMediaPick: WS = Vec::new();
pub static mut gShuffle: i32 = -1; pub static mut gRepeat: i32 = -1; pub static mut gSessN: i32 = 0; pub static mut gSessId: Vec<WS> = Vec::new(); pub static mut gSessName: Vec<WS> = Vec::new(); pub static mut gSessCur: WS = Vec::new();
pub static mut gMediaPosMs: f64 = -1.0; pub static mut gMediaDurMs: i32 = 0; pub static mut gMediaPosTick: u32 = 0; pub static mut gAlbum: WS = Vec::new();
pub static mut gAiWhich: i32 = 0; pub static mut gAiOpen: i32 = 0;
pub static mut gIslandMode: i32 = 0;
pub static mut gAcc: ARGB = 0xFFE8324F; pub static mut gAcc2: ARGB = 0xFF9B3CF0;
pub static mut gHv: [f32; 800] = [0.0; 800];
pub static mut gDev: i32 = 0;

/// UI(n): entry n of the interface string table.
pub unsafe fn UI(n: usize) -> &'static str { let r = &strings::UI_STRINGS[n]; if gUiLang < 3 { r[gUiLang as usize] } else { tr_x(r[0]) } }
pub unsafe fn ui_lookup(s: &'static str) -> &'static str { if gUiLang == 1 { return s; } for r in strings::UI_STRINGS.iter() { if r[1] == s { return if gUiLang < 3 { r[gUiLang as usize] } else { tr_x(r[0]) }; } } s }

pub static mut VCLK_ON: bool = false; pub static mut VCLK_MS: f64 = 0.0; pub static mut VCLK_BASE: u32 = 0; pub static mut VCLK_Q: i64 = 0;
pub fn now() -> u32 { unsafe { if VCLK_ON { VCLK_BASE.wrapping_add(VCLK_MS as u32) } else { GetTickCount() } } }
pub fn sp_set(s: &mut Spring, v: f32) { s.x = v; s.t = v; s.v = 0.0; }
pub fn sp_step(s: &mut Spring, dt: f32, k: f32, c: f32, eps: f32) -> i32 {
    if s.x == s.t && s.v == 0.0 { return 0; }
    let mut n = (dt / 0.004).ceil() as i32; if n < 1 { n = 1; } let h = dt / n as f32;
    for _ in 0..n { let a = k * (s.t - s.x) - c * s.v; s.v += a * h; s.x += s.v * h; }
    if (s.t - s.x).abs() < eps && s.v.abs() < eps * 8.0 { s.x = s.t; s.v = 0.0; return 0; }
    1
}

pub unsafe fn clip_get() -> Option<WS> {
    for _ in 0..12 { if OpenClipboard(0) != 0 { let mut r = None; let h = GetClipboardData(CF_UNICODETEXT as u32);
            if h != 0 { let p = GlobalLock(h as _) as *const u16; if !p.is_null() { r = Some(from_pw(p)); GlobalUnlock(h as _); } } CloseClipboard(); return r; } Sleep(15); }
    None
}
pub unsafe fn clip_set(s: &[u16]) {
    for _ in 0..12 { if OpenClipboard(gW) != 0 { EmptyClipboard(); let zz = z(s); let n = zz.len() * 2; let g = GlobalAlloc(GMEM_MOVEABLE, n);
            if !g.is_null() { std::ptr::copy_nonoverlapping(zz.as_ptr() as *const u8, GlobalLock(g) as *mut u8, n); GlobalUnlock(g); if SetClipboardData(CF_UNICODETEXT as u32, g as _) == 0 { GlobalFree(g); } } CloseClipboard(); return; } Sleep(15); }
}
pub static gHttpLastCode: AtomicI32 = AtomicI32::new(0);
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";
/// http(): HTTPS GET (body None) or POST; Some(answer) only for status 200.
pub unsafe fn http(host: &str, path: &[u16], body: Option<&[u8]>) -> Option<Vec<u8>> {
    /* one session for the whole run: WinHTTP keeps the TLS connections to each host alive, so a slow handshake
       (8-11 s on some networks) is paid once, not on every lyrics / cover request */
    static SESS: std::sync::atomic::AtomicPtr<c_void> = std::sync::atomic::AtomicPtr::new(null_mut());
    let mut s = SESS.load(SeqCst);
    if s.is_null() { let ua = zs(UA);
        s = WinHttpOpen(ua.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0);
        if s.is_null() { s = WinHttpOpen(ua.as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0); }
        if s.is_null() { return None; }
        WinHttpSetTimeouts(s, 15000, 20000, 20000, 25000);
        if SESS.compare_exchange(null_mut(), s, SeqCst, SeqCst).is_err() { WinHttpCloseHandle(s); s = SESS.load(SeqCst); } }
    let mut out: Option<Vec<u8>> = None;
    let hz = zs(host);
    let c = WinHttpConnect(s, hz.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT as u16, 0);
    if !c.is_null() {
        let verb = zs(if body.is_some() { "POST" } else { "GET" }); let pz = z(path);
        let r = WinHttpOpenRequest(c, verb.as_ptr(), pz.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE);
        if !r.is_null() {
            let hd = match body { Some(b) => zs(if b.first() == Some(&b'{') { "Content-Type: application/json\r\nOrigin: https://music.youtube.com\r\n" } else { "Content-Type: application/x-www-form-urlencoded; charset=UTF-8\r\n" }), None => vec![0] };
            let bl = body.map(|b| b.len() as u32).unwrap_or(0);
            let ok = WinHttpSendRequest(r, if body.is_some() { hd.as_ptr() } else { null() }, if body.is_some() { u32::MAX } else { 0 }, body.map(|b| b.as_ptr() as *const c_void).unwrap_or(null()), bl, bl, 0) != 0 && WinHttpReceiveResponse(r, null_mut()) != 0;
            if ok {
                let mut code: u32 = 0; let mut sz: u32 = 4; WinHttpQueryHeaders(r, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut code as *mut u32 as *mut c_void, &mut sz, null_mut());
                gHttpLastCode.store(code as i32, SeqCst); let mut buf: Vec<u8> = Vec::new();
                loop { let mut av: u32 = 0; if WinHttpQueryDataAvailable(r, &mut av) == 0 || av == 0 { break; } let on = buf.len(); buf.resize(on + av as usize, 0); let mut rd: u32 = 0; if WinHttpReadData(r, buf.as_mut_ptr().add(on) as *mut c_void, av, &mut rd) == 0 { buf.truncate(on); break; } buf.truncate(on + rd as usize); }
                if code == 200 { out = Some(buf); }
            }
            WinHttpCloseHandle(r);
        }
        WinHttpCloseHandle(c);
    }
    out
}
#[cfg(feature = "pro")] pub unsafe fn spell_fix(text: &[u16], nfix: &mut i32) -> Option<WS> {
    let e = logic::url_encode(&to_u8(text)); let mut body = b"text=".to_vec(); body.extend_from_slice(&e); body.extend_from_slice(b"&lang=ru,en&options=6");
    let r = http("speller.yandex.net", &w("/services/spellservice.json/checkText"), Some(&body))?;
    let wv = from_u8(&r); logic::speller_apply(text, &wv, Some(nfix))
}
pub static gLtLast: AtomicU32 = AtomicU32::new(0);
pub unsafe fn lt_fix(text: &[u16], nfix: &mut i32, skip_spell: bool, idp: Option<&AtomicI32>, myid: i32) -> Option<WS> {
    *nfix = 0;
    let n = text.len(); if n == 0 || n > 9000 { return None; }
    let t = GetTickCount(); let last = gLtLast.load(SeqCst); if last != 0 && t.wrapping_sub(last) < 3000 { Sleep(3000 - t.wrapping_sub(last)); }
    if let Some(i) = idp { if i.load(SeqCst) != myid { return None; } }
    gLtLast.store(GetTickCount(), SeqCst);
    let e = logic::url_encode(&to_u8(text)); let mut body = b"text=".to_vec(); body.extend_from_slice(&e);
    if logic::cyr_ratio_pct(text) > 50 { body.extend_from_slice(b"&language=ru-RU&level=default"); } else { body.extend_from_slice(b"&language=auto&preferredVariants=en-US,de-DE,pt-PT,ca-ES&level=default"); }
    let r = http("api.languagetool.org", &w("/v2/check"), Some(&body))?;
    let wv = from_u8(&r); logic::lt_apply(text, &wv, Some(nfix), if skip_spell { 1 } else { 0 })
}
/// spelling (Yandex) -> grammar/punctuation (LanguageTool) -> local rules; always returns text
pub unsafe fn full_fix(text: &[u16], nfix: &mut i32, idp: Option<&AtomicI32>, myid: i32) -> WS {
    let (mut n1, mut n2, mut n3) = (0, 0, 0); let mut cur = text.to_vec();
    let a = spell_fix(&cur, &mut n1); let ya = a.is_some(); if let Some(a) = a { cur = a; } else { n1 = 0; }
    if idp.map(|i| i.load(SeqCst) == myid).unwrap_or(true) { let b = lt_fix(&cur, &mut n2, ya, idp, myid); if let Some(b) = b { cur = b; } else { n2 = 0; } }
    let c = logic::grammar_local(&cur, Some(&mut n3)); cur = c;
    *nfix = if cur.as_slice() != text { if n1 + n2 + n3 > 0 { n1 + n2 + n3 } else { 1 } } else { 0 };
    cur
}
#[cfg(feature = "pro")] pub unsafe fn translate_sync(text: &[u16], tl: &str, lang: &mut WS) -> Option<WS> {
    let e = logic::url_encode(&to_u8(text)); let mut body = b"q=".to_vec(); body.extend_from_slice(&e);
    let path = w(&format!("/translate_a/single?client=gtx&sl=auto&tl={}&dt=t", tl));
    let r = http("translate.googleapis.com", &path, Some(&body)).or_else(|| http("translate.google.com", &path, Some(&body))).or_else(|| http("clients5.google.com", &path, Some(&body)))?;
    let wv = from_u8(&r); logic::gtx_parse(&wv, Some(lang))
}

pub unsafe fn key(vk: u16, up: bool) {
    let mut inp: INPUT = zeroed(); inp.r#type = INPUT_KEYBOARD; inp.Anonymous.ki.wVk = vk; inp.Anonymous.ki.wScan = MapVirtualKeyW(vk as u32, 0) as u16;
    inp.Anonymous.ki.dwFlags = if up { KEYEVENTF_KEYUP } else { 0 };
    if [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_LWIN, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PREV_TRACK, VK_VOLUME_UP, VK_VOLUME_DOWN, VK_VOLUME_MUTE].contains(&vk) { inp.Anonymous.ki.dwFlags |= KEYEVENTF_EXTENDEDKEY; }
    SendInput(1, &inp, size_of::<INPUT>() as i32);
}
pub unsafe fn tap(vk: u16) { key(vk, false); key(vk, true); }
pub unsafe fn combo(m1: u16, m2: u16, vk: u16) { if m1 != 0 { key(m1, false); } if m2 != 0 { key(m2, false); } key(vk, false); key(vk, true); if m2 != 0 { key(m2, true); } if m1 != 0 { key(m1, true); } }
pub unsafe fn wait_mods() {
    for _ in 0..120 { if (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) == 0 && (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) == 0 && (GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) == 0 && (GetAsyncKeyState(VK_LWIN as i32) as u16 & 0x8000) == 0 { break; } Sleep(12); }
    Sleep(30);
}
pub unsafe fn copy_wait() -> Option<WS> {
    let seq = GetClipboardSequenceNumber(); combo(VK_CONTROL, 0, 'C' as u16);
    for _ in 0..40 { Sleep(15); if GetClipboardSequenceNumber() != seq { Sleep(40); return clip_get(); } }
    None
}
/// post_toast: the text travels in a Box through lParam, like wd(s) in 3.13.
pub unsafe fn post_toast(s: &[u16], kind: i32) { PostMessageW(gW, WM_TOASTM, kind as usize, Box::into_raw(Box::new(s.to_vec())) as isize); }
