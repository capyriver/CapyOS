// Free build: the Pro features (translation, spell check, clipboard history, screen recording, search, window list)
// are NOT compiled into this executable. Inert stand-ins with the same names keep the shared code linking.
pub unsafe fn translate_sync(text: &[u16], tl: &str, lang: &mut WS) -> Option<WS> { Default::default() }
pub unsafe fn spell_fix(text: &[u16], nfix: &mut i32) -> Option<WS> { Default::default() }
pub unsafe fn start_spell() {}
pub unsafe fn start_translate() {}
pub unsafe fn refresh_wins() {}
pub unsafe fn clip_hist_add(s: &[u16]) {}
pub unsafe fn clip_hist_add_img(full: *mut GpBitmap) {}
pub unsafe fn capture_clip_image() {}
pub unsafe fn drag_clip_multi(idx: &[usize]) {}
pub unsafe fn drag_clip_item(i: i32, _mx: i32, _my: i32) {}
pub unsafe fn set_clip_image(it: &ClipItem) {}
pub unsafe fn start_suggest() {}
pub unsafe fn srch_open_browser(q: &[u16]) {}
pub unsafe fn tab_search() {}
pub unsafe fn tab_tr() {}
pub unsafe fn tab_win() {}
pub unsafe fn tab_clip() {}
pub unsafe fn tab_rec() {}
pub unsafe fn srch_submit() {}
pub unsafe fn rec_secs() -> u32 { 0 }
pub unsafe fn rec_start() {}
pub unsafe fn rec_pause() {}
pub unsafe fn rec_stop() {}
pub unsafe fn rec_wait_saved(max_ms: u32) {}
pub unsafe fn rec_done(lp: LPARAM) {}
pub unsafe fn rec_shutdown() {}
