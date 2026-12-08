import sys
from pathlib import Path
D = Path(sys.argv[1])
def patch(name, pairs):
    p = D / name; s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert s.count(a) == 1, (name, s.count(a), a[:80])
        s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8')

ST = D.parent.parent / 'nb' / 'src' / 'stage' / 'stage.js'
t = ST.read_text(encoding='utf-8'); t = t.replace("  el.bgi && 0;\n", ""); ST.write_text(t, encoding='utf-8')

BS = chr(92)
patch('webstage.rs', [
 # background file: the Windows wallpaper (default) or the user's own photo / video
 ("unsafe fn ws_file() {\n    use windows::core::Interface;\n    gWs.fileUrl.clear(); if gWall.mode != 1 || gWall.path.is_empty() { return; } let Some(wv) = &gWs.wv else { return };",
  "pub static mut WS_BGK: &str = \"img\"; pub static mut WS_WALLSIG: u64 = 0;\n"
  "/// the current Windows wallpaper file\n"
  "pub unsafe fn wallpaper_path() -> WS { let mut p = [0u16; 520]; SystemParametersInfoW(SPI_GETDESKWALLPAPER, 520, p.as_mut_ptr() as *mut c_void, 0); cut0(&p).to_vec() }\n"
  "fn file_mtime(p: &[u16]) -> u64 { std::fs::metadata(String::from_utf16_lossy(p)).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0) }\n"
  "/// changes when the background file or its contents change (Windows keeps one file name for a new wallpaper)\n"
  "pub unsafe fn ws_bg_sig() -> u64 { let p = if gWall.mode == 1 && !gWall.path.is_empty() { gWall.path.clone() } else { wallpaper_path() }; let mut h: u64 = file_mtime(&p) ^ (gWall.mode as u64) << 40; for &c in &p { h = h.wrapping_mul(31).wrapping_add(c as u64); } h }\n"
  "unsafe fn ws_file() {\n    use windows::core::Interface;\n    gWs.fileUrl.clear(); WS_BGK = \"img\"; WS_WALLSIG = ws_bg_sig();\n"
  "    let own = gWall.mode == 1 && !gWall.path.is_empty(); let path = if own { gWall.path.clone() } else { wallpaper_path() }; if path.is_empty() { return; } let Some(wv) = &gWs.wv else { return };"),
 ("    let p = &gWall.path; let i = p.iter().rposition(|&c| c == '" + BS + BS + "' as u16 || c == '/' as u16).unwrap_or(0);",
  "    let p = &path; let i = p.iter().rposition(|&c| c == '" + BS + BS + "' as u16 || c == '/' as u16).unwrap_or(0);"),
 ("    if w3.SetVirtualHostNameToFolderMapping(&windows::core::HSTRING::from(\"nbvideo.local\"), &hsw(&dir), sw2::COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW).is_ok() {\n"
  "        let e = String::from_utf8_lossy(&logic::url_encode(&to_u8(&file))).to_string(); gWs.fileUrl = wcap(&w(&format!(\"https://nbvideo.local/{}\", e)), 400); }",
  "    let hn = if own { \"nbvideo.local\" } else { \"nbwall.local\" };\n"
  "    let ext = String::from_utf16_lossy(&file).to_lowercase(); let ext = ext.rsplit('.').next().unwrap_or(\"\").to_string();\n"
  "    WS_BGK = if [\"mp4\", \"m4v\", \"mov\", \"wmv\", \"webm\", \"mkv\", \"avi\"].contains(&ext.as_str()) { \"video\" } else { \"img\" };\n"
  "    if w3.SetVirtualHostNameToFolderMapping(&windows::core::HSTRING::from(hn), &hsw(&dir), sw2::COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW).is_ok() {\n"
  "        let e = String::from_utf8_lossy(&logic::url_encode(&to_u8(&file))).to_string(); gWs.fileUrl = wcap(&w(&format!(\"https://{}/{}?v={}\", hn, e, file_mtime(&path))), 400); }"),
 # state: background kind, bar glass, edge light mode
 ("j.s(\",\\\"blur\\\":\"); j.i(gStBlur as i64);",
  "j.s(\",\\\"blur\\\":\"); j.i(gStBlur as i64); j.s(\",\\\"bgk\\\":\"); j.qs(WS_BGK); j.s(\",\\\"glass\\\":\"); j.i((gGlass != 0) as i64); j.s(\",\\\"edge\\\":\"); j.i(gEdgeMode as i64);"),
 # background re-read when the Windows wallpaper changes; cover sent as soon as it changes
 ("        if wst_lm != gWall.mode || wst_lp != gWall.path {",
  "        if gWs.artSent != gArt || gWs.artIdSent != gArtId { ws_state(false); }\n"
  "        if now().wrapping_sub(WS_WALLT) > 4000 { WS_WALLT = now(); if ws_bg_sig() != WS_WALLSIG { ws_file(); ws_state(true); } }\n"
  "        if wst_lm != gWall.mode || wst_lp != gWall.path {"),
 ("pub static mut wst_nocover: i32 = -1;", "pub static mut WS_WALLT: u32 = 0; pub static mut wst_nocover: i32 = -1;"),
])
print('ok')
