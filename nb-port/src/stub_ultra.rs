// Free and Pro builds. The Ultra code (live wallpaper, music video, synced lyrics stage, album carousel, AI panels,
// Spotify Web API, WebView2) is NOT compiled into these executables at all. These are inert placeholders with the
// same names so the shared code links; there is nothing behind them to switch on.
pub struct Wall { pub window: HWND, pub enabled: i32, pub mode: i32, pub restore: i32, pub path: WS }
pub static mut gWall: Wall = Wall { window: 0, enabled: 0, mode: 0, restore: 0, path: Vec::new() };
pub static mut gEdgeMode: i32 = 0; pub static mut gEdgeWidth: i32 = 1; pub static mut gEdgePower: i32 = 1; pub static mut gEdgeColor: u32 = 0xE8324F;
pub static mut gWallPeak: f32 = 0.0;
pub static mut gAutoPath: WS = Vec::new(); pub static mut gAutoState: i32 = 0; pub static mut gAutoWhy: i32 = 0;
#[derive(Clone)] pub struct WallHistory { pub track: WS, pub artist: WS, pub art: *mut GpBitmap }
pub static mut gWallHistory: Vec<WallHistory> = Vec::new(); pub static mut gWallHistoryN: i32 = 0; pub static mut gWallHistoryRev: i32 = 0; pub static mut gWallResolvedArtId: i32 = -1;
pub struct Stage { pub preview: i32, pub carousel: i32, pub hideList: i32, pub stillValid: i32 }
pub static mut gSt: Stage = Stage { preview: 0, carousel: 0, hideList: 0, stillValid: 0 };
pub static mut gStBlur: i32 = 1;
pub unsafe fn ws_state(_force: bool) {}
pub struct AiState { pub wnd: HWND, pub shown: i32 }
pub static mut gAi: AiState = AiState { wnd: 0, shown: 0 };
pub struct Ws { pub failed: i32 }
pub static mut gWs: Ws = Ws { failed: 1 };

pub unsafe fn wall_save() {}
pub unsafe fn wall_load() { gWall.enabled = 0; }
pub unsafe fn wall_enable() -> bool { false }
pub unsafe fn wall_disable() {}
pub unsafe fn wall_cancel_search() {}
pub unsafe fn wall_stop_decoder() {}
pub unsafe fn wall_start_decoder() {}
pub unsafe fn wall_search_tick() {}
pub unsafe fn wall_report_error() {}
pub unsafe fn wall_history_tick() {}
pub unsafe fn wall_history_cover() {}
pub unsafe fn wall_cover_color() -> u32 { 0xE8324F }
pub unsafe fn wall_choose() {}
pub unsafe fn wall_peak() -> f32 { 0.0 }
pub unsafe fn wall_round(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, color: ARGB, edge: ARGB) {}
pub unsafe fn wall_island_streaks(gg: *mut GpGraphics, path: *mut GpPath) {}
pub unsafe fn wall_data(lp: LPARAM) {}
pub unsafe fn wall_current_history() -> bool { false }
pub unsafe fn wall_click(wp: WPARAM, lp: LPARAM) {}
pub unsafe fn wall_cleanup() {}
pub unsafe fn wall_watchdog() {}
pub fn st_log(s: &str) {}
pub unsafe fn st_open_search(title: &[u16], artist: &[u16]) {}
pub unsafe fn ws_in(k: &str, x: i32, y: i32, d: i32) {}
pub unsafe fn spa_connect() -> bool { false }
pub unsafe fn ai_sync() {}
pub unsafe fn ai_toggle(i: i32) {}
pub unsafe fn ai_reload() {}
pub unsafe fn ai_owns_fg() -> bool { false }
pub unsafe fn ai_origin(ox: f32, oy: f32) {}
pub unsafe fn ai_new_chat() {}
pub unsafe fn ai_is(h: HWND) -> bool { false }
pub unsafe fn ai_header_icons(x: f32, y: f32) {}
pub unsafe fn ai_external() {}
pub unsafe fn ai_destroy() {}
pub unsafe fn ai_bar() {}
pub unsafe fn ai_task_live() -> i32 { -1 }
pub unsafe fn agents_start() {}
pub unsafe fn agent_click(id: i32) -> bool { false }
pub unsafe fn agent_dup(aumid: &str) -> bool { false }
pub const WM_AGENT: u32 = WM_APP + 54;
pub struct AgentEv {}
pub unsafe fn agent_msg(e: Box<AgentEv>) {}
pub unsafe fn agent_tick() {}
pub unsafe fn ai_task_draw(x: f32, y: f32, w: f32, h: f32) {}
pub unsafe fn ai_open_task(i: i32) {}
pub unsafe fn ai_reply(i: i32, text: &str) -> bool { false }
pub unsafe fn ai_test_task(i: i32) {}
pub unsafe fn ai_tile_any(i: i32, x: f32, y: f32, s: f32, r: f32) { fill_rr(x, y, s, s, r, if i == 0 { 0xFFD97757 } else { 0xFFFFFFFF }); }
// window messages shared with the Ultra code (must exist in every build, or a match arm becomes a catch-all)
pub const WM_WALLERROR: u32 = WM_APP + 45; pub const WM_WALLFOUND: u32 = WM_APP + 46; pub const WM_WALLDATA: u32 = WM_APP + 47; pub const WM_WALLCLICK: u32 = WM_APP + 48; pub const WM_WSFAIL: u32 = WM_APP + 49; pub const WM_WSIN: u32 = WM_APP + 50;
pub unsafe fn webview2_loader_ok() -> bool { false }
pub static mut gLyrStyle: i32 = 0; pub const LYR_STYLES: i32 = 7;
