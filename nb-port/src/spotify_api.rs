// ---- spotify_api.inc: Spotify Web API (PKCE login, refresh token under DPAPI, play by search) ----
pub struct Spa { pub clientId: String, pub refresh: String, pub access: String, pub expires: u32, pub busy: AtomicI32 }
pub static mut gSpa: Spa = Spa { clientId: String::new(), refresh: String::new(), access: String::new(), expires: 0, busy: AtomicI32::new(0) };
pub const SPA_PORT: u16 = 8721;
/// HTTP with any method and extra headers; returns the body (possibly empty) and the status code
pub unsafe fn http_ex(method: &str, host: &str, path: &[u16], headers: Option<&str>, body: Option<&[u8]>, code_out: &mut u32) -> Option<Vec<u8>> {
    let ua = zs("CapyOS"); let mut s = WinHttpOpen(ua.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0);
    if s.is_null() { s = WinHttpOpen(ua.as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0); }
    *code_out = 0; if s.is_null() { return None; } WinHttpSetTimeouts(s, 6000, 6000, 9000, 9000); let mut out = None;
    let hz = zs(host); let c = WinHttpConnect(s, hz.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT as u16, 0);
    if !c.is_null() { let mz = zs(method); let pz = z(path); let r = WinHttpOpenRequest(c, mz.as_ptr(), pz.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE);
        if !r.is_null() { let bl = body.map(|b| b.len() as u32).unwrap_or(0); let hd = headers.map(zs);
            if WinHttpSendRequest(r, hd.as_ref().map(|h| h.as_ptr()).unwrap_or(null()), if hd.is_some() { u32::MAX } else { 0 }, body.map(|b| b.as_ptr() as *const c_void).unwrap_or(null()), bl, bl, 0) != 0 && WinHttpReceiveResponse(r, null_mut()) != 0 {
                let mut code: u32 = 0; let mut sz: u32 = 4; WinHttpQueryHeaders(r, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut code as *mut u32 as *mut c_void, &mut sz, null_mut()); *code_out = code;
                let mut buf = Vec::new(); loop { let mut av = 0u32; if WinHttpQueryDataAvailable(r, &mut av) == 0 || av == 0 { break; } let on = buf.len(); buf.resize(on + av as usize, 0); let mut rd = 0u32; if WinHttpReadData(r, buf.as_mut_ptr().add(on) as *mut c_void, av, &mut rd) == 0 { buf.truncate(on); break; } buf.truncate(on + rd as usize); } out = Some(buf); }
            WinHttpCloseHandle(r); }
        WinHttpCloseHandle(c); }
    WinHttpCloseHandle(s); out
}
fn spa_b64url(d: &[u8]) -> String { media_b64_encode(d).replace('+', "-").replace('/', "_").trim_end_matches('=').to_string() }
/// first JSON string value of "key" after p (at most n-1 bytes)
pub fn js_str(r: &[u8], key: &str, n: usize) -> String { let pat = format!("\"{}\":\"", key); match bfind(r, pat.as_bytes()) { Some(k) => { let k = k + pat.len(); let mut i = 0; while k + i < r.len() && r[k + i] != b'"' && i < n - 1 { i += 1; } String::from_utf8_lossy(&r[k..k + i]).to_string() } None => String::new() } }
pub fn norm_title(s: &str, n: usize) -> String { let mut o = String::new(); for &c in s.as_bytes() { if o.len() >= n - 1 { break; } let c = if c.is_ascii_uppercase() { c + 32 } else { c }; if c.is_ascii_lowercase() || c.is_ascii_digit() || c >= 0x80 { o.push(c as char); } } o }
unsafe fn spa_save() {
    use windows_sys::Win32::Security::Cryptography::*;
    let k = open_key(); if k == 0 { return; } let cid = zs(&gSpa.clientId); let n = zs("SpotifyClientId"); RegSetValueExW(k, n.as_ptr(), 0, REG_SZ, cid.as_ptr() as *const u8, (cid.len() * 2) as u32);
    let tn = zs("SpotifyToken"); let mut done = false;
    if !gSpa.refresh.is_empty() { let mut inb = CRYPT_INTEGER_BLOB { cbData: gSpa.refresh.len() as u32, pbData: gSpa.refresh.as_ptr() as *mut u8 }; let mut outb: CRYPT_INTEGER_BLOB = zeroed(); let desc = zs("CapyOS Spotify");
        if CryptProtectData(&mut inb, desc.as_ptr(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut outb) != 0 { RegSetValueExW(k, tn.as_ptr(), 0, REG_BINARY, outb.pbData, outb.cbData); LocalFree(outb.pbData as *mut c_void); done = true; } }
    if !done { RegDeleteValueW(k, tn.as_ptr()); } RegCloseKey(k);
}
pub static mut spa_loaded: bool = false;
unsafe fn spa_load() {
    use windows_sys::Win32::Security::Cryptography::*;
    if spa_loaded { return; } spa_loaded = true; let k = open_key(); if k == 0 { return; }
    let mut cid = [0u16; 64]; let mut n: u32 = 128; let mut t = 0u32; let cn = zs("SpotifyClientId");
    if RegQueryValueExW(k, cn.as_ptr(), null(), &mut t, cid.as_mut_ptr() as *mut u8, &mut n) == ERROR_SUCCESS { gSpa.clientId = rs(&cid); }
    let mut buf = vec![0u8; 2048]; n = 2048; let tn = zs("SpotifyToken");
    if RegQueryValueExW(k, tn.as_ptr(), null(), &mut t, buf.as_mut_ptr(), &mut n) == ERROR_SUCCESS { let mut inb = CRYPT_INTEGER_BLOB { cbData: n, pbData: buf.as_mut_ptr() }; let mut outb: CRYPT_INTEGER_BLOB = zeroed();
        if CryptUnprotectData(&mut inb, null_mut(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut outb) != 0 { let l = (outb.cbData as usize).min(511); gSpa.refresh = String::from_utf8_lossy(std::slice::from_raw_parts(outb.pbData, l)).to_string(); LocalFree(outb.pbData as *mut c_void); } }
    RegCloseKey(k);
}
pub unsafe fn spa_connected() -> bool { spa_load(); !gSpa.refresh.is_empty() }
/// token endpoint: code exchange or refresh
unsafe fn spa_token(form: &str) -> bool {
    let mut code = 0; let r = match http_ex("POST", "accounts.spotify.com", &w("/api/token"), Some("Content-Type: application/x-www-form-urlencoded\r\n"), Some(form.as_bytes()), &mut code) { Some(r) => r, None => return false };
    let tok = js_str(&r, "access_token", 512); let rf = js_str(&r, "refresh_token", 512); let exp = bfind(&r, b"\"expires_in\":").map(|e| atoi(&r[e + 13..])).unwrap_or(0);
    st_log(&format!("spotify api: token http {} {}", code, if tok.is_empty() { "failed" } else { "ok" })); if tok.is_empty() { return false; }
    gSpa.access = tok; gSpa.expires = GetTickCount().wrapping_add(((if exp != 0 { exp } else { 3600 }) - 60) as u32 * 1000); if !rf.is_empty() { gSpa.refresh = rf; spa_save(); } true
}
unsafe fn spa_access() -> bool { spa_load(); if gSpa.refresh.is_empty() || gSpa.clientId.is_empty() { return false; } if !gSpa.access.is_empty() && (gSpa.expires.wrapping_sub(GetTickCount()) as i32) > 0 { return true; }
    let form = format!("grant_type=refresh_token&refresh_token={}&client_id={}", gSpa.refresh, gSpa.clientId); spa_token(&form) }
unsafe fn spa_call(method: &str, path: &[u16], body: Option<&[u8]>, code: &mut u32) -> Option<Vec<u8>> {
    if !spa_access() { return None; } let hd = format!("Authorization: Bearer {}\r\nContent-Type: application/json\r\n", gSpa.access); http_ex(method, "api.spotify.com", path, Some(&hd), body, code)
}
unsafe fn crypt_random(n: usize) -> Vec<u8> { use windows_sys::Win32::Security::Cryptography::*; let mut b = vec![0u8; n]; let mut hp: usize = 0; if CryptAcquireContextW(&mut hp, null(), null(), PROV_RSA_AES, CRYPT_VERIFYCONTEXT) != 0 { CryptGenRandom(hp, n as u32, b.as_mut_ptr()); CryptReleaseContext(hp, 0); } b }
unsafe fn sha256(d: &[u8]) -> Vec<u8> { use windows_sys::Win32::Security::Cryptography::*; let mut h = vec![0u8; 32]; let mut hl = 32u32; let mut hp: usize = 0; let mut hh: usize = 0;
    if CryptAcquireContextW(&mut hp, null(), null(), PROV_RSA_AES, CRYPT_VERIFYCONTEXT) != 0 { if CryptCreateHash(hp, CALG_SHA_256, 0, 0, &mut hh) != 0 { CryptHashData(hh, d.as_ptr(), d.len() as u32, 0); CryptGetHashParam(hh, HP_HASHVAL, h.as_mut_ptr(), &mut hl, 0); CryptDestroyHash(hh); } CryptReleaseContext(hp, 0); } h }
/// one-time login: local callback on 127.0.0.1:8721, browser to Spotify's consent page
unsafe fn spa_login_thread() {
    use std::io::{Read, Write};
    let verifier = spa_b64url(&crypt_random(48)); let challenge = spa_b64url(&sha256(verifier.as_bytes()));
    let ls = match std::net::TcpListener::bind(("127.0.0.1", SPA_PORT)) { Ok(l) => l, Err(_) => { st_log(&format!("spotify api: port {} busy", SPA_PORT)); gSpa.busy.store(0, SeqCst); return; } };
    let _ = ls.set_nonblocking(true);
    let url = format!("https://accounts.spotify.com/authorize?client_id={}&response_type=code&redirect_uri=http%3A%2F%2F127.0.0.1%3A{}%2Fcallback&code_challenge_method=S256&code_challenge={}&scope=user-modify-playback-state%20user-read-playback-state", gSpa.clientId, SPA_PORT, challenge);
    if gDev != 0 && cmd_has("--spa-cid ") { st_log(&format!("spotify api: would open {}", url)); } else { shell_open(&url, None); }
    let mut code_str = String::new(); let t0 = GetTickCount();
    while code_str.is_empty() && GetTickCount().wrapping_sub(t0) < 300000 {
        let (mut cs, _) = match ls.accept() { Ok(c) => c, Err(_) => { Sleep(200); continue; } }; let _ = cs.set_nonblocking(false);
        let mut req = vec![0u8; 2047]; let n = cs.read(&mut req).unwrap_or(0); req.truncate(n);
        let mut ok = false; if let Some(k) = bfind(&req, b"GET /callback?") { if let Some(cp) = bfind_from(&req, k, b"code=") { let cp = cp + 5; let mut i = 0; while cp + i < req.len() && req[cp + i] != b'&' && req[cp + i] != b' ' && i < 599 { i += 1; } code_str = String::from_utf8_lossy(&req[cp..cp + i]).to_string(); ok = true; } }
        let page = if ok { "<!doctype html><meta charset=utf-8><title>CapyOS</title><body style='font:20px Segoe UI;background:#111;color:#eee;display:grid;place-items:center;height:90vh'>CapyOS &#10003; Spotify connected. You can close this tab.</body>" } else { "<!doctype html><meta charset=utf-8><body style='font:20px Segoe UI;background:#111;color:#eee'>Spotify did not grant access. Try again from CapyOS.</body>" };
        let hdr = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", page.len());
        let _ = cs.write_all(hdr.as_bytes()); let _ = cs.write_all(page.as_bytes()); drop(cs); if bfind(&req, b"error=").is_some() { break; }
    }
    drop(ls);
    if !code_str.is_empty() { let form = format!("grant_type=authorization_code&code={}&redirect_uri=http%3A%2F%2F127.0.0.1%3A{}%2Fcallback&client_id={}&code_verifier={}", code_str, SPA_PORT, gSpa.clientId, verifier); if spa_token(&form) { st_log("spotify api: connected"); } }
    gSpa.busy.store(0, SeqCst);
}
/// "Connect Spotify": the Client ID comes from the clipboard (32 hex characters)
pub unsafe fn spa_connect() -> bool {
    spa_load(); if gSpa.busy.load(SeqCst) != 0 { return true; }
    let mut id = String::new(); if let Some(c) = clip_get() { let mut k = String::new(); for &ch in cut0(&c) { if k.len() >= 40 { break; } let cc = char::from_u32(ch as u32).unwrap_or(' '); if cc.is_ascii_hexdigit() { k.push(cc.to_ascii_lowercase()); } else if !k.is_empty() && k.len() < 32 { k.clear(); } else if k.len() >= 32 { break; } } if k.len() == 32 { id = k; } }
    if !id.is_empty() { gSpa.clientId = id; }
    if gDev != 0 { if let Some(f) = cmd_after("--spa-cid ") { gSpa.clientId = String::from_utf16_lossy(&f[..f.len().min(32)]); } }
    if gSpa.clientId.is_empty() { shell_open("https://developer.spotify.com/dashboard", None); return false; }
    gSpa.busy.store(1, SeqCst); spa_save(); spawn(|| unsafe { spa_login_thread() }); true
}
pub unsafe fn spa_disconnect() { gSpa.refresh.clear(); gSpa.access.clear(); spa_save(); }
/// find and play: tracks by title (+ artist), albums as a context; false = could not (no login, no device...)
pub unsafe fn spa_play(title: &[u16], artist: &[u16], album: bool) -> bool {
    if !spa_access() { return false; }
    let (t8, a8) = (rs(title), rs(artist)); let q = if album { format!("album:{} artist:{}", t8, a8) } else { format!("track:{} artist:{}", t8, a8) };
    let want = norm_title(&t8, 300);
    let qe = String::from_utf8_lossy(&logic::url_encode(q.as_bytes())).to_string(); let path = w(&format!("/v1/search?q={}&type={}&limit=5", qe, if album { "album" } else { "track" }));
    let mut code = 0; let r = spa_call("GET", &path, None, &mut code); let r = match r { Some(r) if code == 200 => r, _ => { st_log(&format!("spotify api: search http {}", code)); return false; } };
    let mut uri = String::new(); let kind = if album { "spotify:album:" } else { "spotify:track:" }; let mut p = 0;
    while let Some(i) = bfind_from(&r, p, kind.as_bytes()) { let mut e = i; while e < r.len() && r[e] != b'"' && e - i < 127 { e += 1; } let u = String::from_utf8_lossy(&r[i..e]).to_string();
        let mut nm = None; let mut q2 = 0; while let Some(j) = bfind_from(&r, q2, b"\"name\":\"") { if j >= i { break; } nm = Some(j); q2 = j + 8; }
        let nmv = nm.map(|j| js_str(&r[j..], "name", 300)).unwrap_or_default(); let nn = norm_title(&nmv, 300);
        if uri.is_empty() { uri = u.clone(); } if !nn.is_empty() && !want.is_empty() && (nn.contains(&want) || want.contains(&nn)) { uri = u; break; } p = i + 14; }
    if uri.is_empty() { st_log("spotify api: nothing found"); return false; }
    let body = if album { format!("{{\"context_uri\":\"{}\"}}", uri) } else { format!("{{\"uris\":[\"{}\"]}}", uri) };
    let _ = spa_call("PUT", &w("/v1/me/player/play"), Some(body.as_bytes()), &mut code);
    st_log(&format!("spotify api: play {} -> http {}", uri, code)); code == 204 || code == 202 || code == 200
}
pub unsafe fn spa_state() -> i32 { if spa_connected() { 2 } else if gSpa.busy.load(SeqCst) != 0 { 1 } else { 0 } }
