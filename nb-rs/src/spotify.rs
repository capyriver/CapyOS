//! Spotify Web API: double-click switches the track inside Spotify with no window at all
//! (Spotify no longer starts a track opened through a spotify: link).
//! One-time setup: an app on developer.spotify.com with redirect URI http://127.0.0.1:8721/callback,
//! its Client ID on the clipboard, then "Connect Spotify". Authorization Code + PKCE, no secret.
//! Registry values are the same as 3.13 (SpotifyClientId, SpotifyToken via DPAPI), so a login carries over.

use crate::net::{enc, request};
use crate::stage::js;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const PORT: u16 = 8721;
const REDIRECT: &str = "http://127.0.0.1:8721/callback";

struct Tok { client: String, refresh: String, access: String, until: Option<Instant> }
static TOK: Mutex<Tok> = Mutex::new(Tok { client: String::new(), refresh: String::new(), access: String::new(), until: None });
static LOADED: AtomicBool = AtomicBool::new(false);
pub static BUSY: AtomicBool = AtomicBool::new(false);

fn key_path() -> PCWSTR { if std::env::args().any(|a| a == "--dev") { w!("Software\\NotchBarDev") } else { w!("Software\\NotchBar") } }

fn b64url(d: &[u8]) -> String { crate::stage::b64(d).replace('+', "-").replace('/', "_").trim_end_matches('=').to_string() }

fn dpapi(data: &[u8], protect: bool) -> Option<Vec<u8>> {
    unsafe {
        let inb = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB::default();
        let ok = if protect { CryptProtectData(&inb, w!("NotchBar Spotify"), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).is_ok() }
                 else { CryptUnprotectData(&inb, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).is_ok() };
        if !ok { return None; }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(out.pbData as _));
        Some(v)
    }
}

fn load() {
    if LOADED.swap(true, Ordering::Relaxed) { return; }
    unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, key_path(), 0, KEY_READ, &mut k).is_err() { return; }
        let mut buf = [0u16; 64];
        let mut n = (buf.len() * 2) as u32;
        let mut t = TOK.lock().unwrap();
        if RegGetValueW(k, None, w!("SpotifyClientId"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as _), Some(&mut n)).is_ok() {
            t.client = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)]);
        }
        let mut blob = vec![0u8; 4096];
        let mut bn = blob.len() as u32;
        if RegGetValueW(k, None, w!("SpotifyToken"), RRF_RT_REG_BINARY, None, Some(blob.as_mut_ptr() as _), Some(&mut bn)).is_ok() {
            if let Some(v) = dpapi(&blob[..bn as usize], false) { t.refresh = String::from_utf8_lossy(&v).into_owned(); }
        }
        let _ = RegCloseKey(k);
    }
}

fn save() {
    unsafe {
        let mut k = HKEY::default();
        if RegCreateKeyExW(HKEY_CURRENT_USER, key_path(), 0, None, REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut k, None).is_err() { return; }
        let t = TOK.lock().unwrap();
        let cid: Vec<u16> = t.client.encode_utf16().chain(std::iter::once(0)).collect();
        let _ = RegSetValueExW(k, w!("SpotifyClientId"), 0, REG_SZ, Some(std::slice::from_raw_parts(cid.as_ptr() as *const u8, cid.len() * 2)));
        match (!t.refresh.is_empty()).then(|| dpapi(t.refresh.as_bytes(), true)).flatten() {
            Some(b) => { let _ = RegSetValueExW(k, w!("SpotifyToken"), 0, REG_BINARY, Some(&b)); }
            None => { let _ = RegDeleteValueW(k, w!("SpotifyToken")); }
        }
        let _ = RegCloseKey(k);
    }
}

pub fn connected() -> bool { load(); !TOK.lock().unwrap().refresh.is_empty() }
pub fn state() -> i32 { if connected() { 2 } else if BUSY.load(Ordering::Relaxed) { 1 } else { 0 } }

fn token(form: &str) -> bool {
    let Some(r) = request("POST", "accounts.spotify.com", "/api/token", "Content-Type: application/x-www-form-urlencoded\r\n", Some(form)) else { return false };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&r.body) else { return false };
    let Some(acc) = v["access_token"].as_str() else { return false };
    let mut t = TOK.lock().unwrap();
    t.access = acc.to_string();
    t.until = Some(Instant::now() + Duration::from_secs(v["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60)));
    let new_refresh = v["refresh_token"].as_str().map(|s| s.to_string());
    if let Some(rf) = new_refresh { t.refresh = rf; drop(t); save(); }
    true
}

fn access() -> Option<String> {
    load();
    let (client, refresh, valid) = { let t = TOK.lock().unwrap(); (t.client.clone(), t.refresh.clone(), t.until.map_or(false, |u| Instant::now() < u)) };
    if refresh.is_empty() || client.is_empty() { return None; }
    if !valid && !token(&format!("grant_type=refresh_token&refresh_token={}&client_id={}", enc(&refresh), enc(&client))) { return None; }
    Some(TOK.lock().unwrap().access.clone())
}

fn call(method: &str, path: &str, body: Option<&str>) -> Option<crate::net::Resp> {
    let a = access()?;
    request(method, "api.spotify.com", path, &format!("Authorization: Bearer {a}\r\nContent-Type: application/json\r\n"), body)
}

/// Client ID (32 hex characters) from the clipboard, if one is there.
fn clipboard_client_id() -> Option<String> {
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    unsafe {
        OpenClipboard(None).ok()?;
        let h = GetClipboardData(13); // CF_UNICODETEXT
        let mut text = String::new();
        if let Ok(h) = h {
            let p = GlobalLock(windows::Win32::Foundation::HGLOBAL(h.0)) as *const u16;
            if !p.is_null() { let mut n = 0; while *p.add(n) != 0 && n < 4096 { n += 1; } text = String::from_utf16_lossy(std::slice::from_raw_parts(p, n)); let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(h.0)); }
        }
        let _ = CloseClipboard();
        text.split(|c: char| !c.is_ascii_hexdigit()).find(|w| w.len() == 32).map(|w| w.to_ascii_lowercase())
    }
}

/// "Connect Spotify" from the scene menu.
pub fn connect() {
    load();
    if BUSY.swap(true, Ordering::Relaxed) { return; }
    if let Some(id) = clipboard_client_id() { TOK.lock().unwrap().client = id; }
    { let args: Vec<String> = std::env::args().collect(); if let Some(i) = args.iter().position(|x| x == "--spa-cid") { if let Some(c) = args.get(i + 1) { TOK.lock().unwrap().client = c.clone(); } } } // test harness
    if TOK.lock().unwrap().client.is_empty() {
        unsafe { ShellExecuteW(None, w!("open"), w!("https://developer.spotify.com/dashboard"), None, None, SW_SHOWNORMAL); }
        BUSY.store(false, Ordering::Relaxed);
        return;
    }
    save();
    std::thread::spawn(|| { login(); BUSY.store(false, Ordering::Relaxed); });
}

pub fn disconnect() { TOK.lock().unwrap().refresh.clear(); save(); }

fn login() {
    let mut rnd = [0u8; 48];
    unsafe { let _ = BCryptGenRandom(None, &mut rnd, BCRYPT_USE_SYSTEM_PREFERRED_RNG); }
    let verifier = b64url(&rnd);
    let challenge = unsafe {
        let mut h = [0u8; 32];
        let _ = BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, verifier.as_bytes(), &mut h);
        b64url(&h)
    };
    let Ok(listener) = std::net::TcpListener::bind(("127.0.0.1", PORT)) else { return };
    let _ = listener.set_nonblocking(true);
    let client = TOK.lock().unwrap().client.clone();
    let url = format!("https://accounts.spotify.com/authorize?client_id={client}&response_type=code&redirect_uri={}&code_challenge_method=S256&code_challenge={challenge}&scope=user-modify-playback-state%20user-read-playback-state", enc(REDIRECT));
    if std::env::args().any(|a| a == "--spa-test") { crate::log(&format!("spotify: would open {url}")); }
    else { unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL); } }
    let t0 = Instant::now();
    let mut code = None;
    while code.is_none() && t0.elapsed() < Duration::from_secs(300) {
        match listener.accept() {
            Ok((mut s, _)) => {
                let _ = s.set_nonblocking(false);
                let mut req = [0u8; 4096];
                let n = s.read(&mut req).unwrap_or(0);
                let req = String::from_utf8_lossy(&req[..n]).into_owned();
                let got = req.split("code=").nth(1).map(|c| c.split(['&', ' ']).next().unwrap_or("").to_string()).filter(|c| !c.is_empty() && req.starts_with("GET /callback"));
                let page = if got.is_some() { "NotchBar &#10003; Spotify connected. You can close this tab." } else { "Spotify did not grant access. Try again from NotchBar." };
                let html = format!("<!doctype html><meta charset=utf-8><title>NotchBar</title><body style='font:20px Segoe UI;background:#111;color:#eee;display:grid;place-items:center;height:90vh'>{page}</body>");
                let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len()).as_bytes());
                if req.contains("error=") { break; }
                code = got;
            }
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
    if let Some(c) = code {
        let ok = token(&format!("grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={verifier}", enc(&c), enc(REDIRECT), enc(&client)));
        crate::log(&format!("spotify: token exchange {}", if ok { "ok" } else { "failed" }));
    }
}

fn norm(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }

/// Find and play: a track (or an album as a context). false = could not (no login, no active device...).
pub fn play(title: &str, artist: &str, album: bool) -> bool {
    if !connected() { return false; }
    let q = if album { format!("album:{title} artist:{artist}") } else { format!("track:{title} artist:{artist}") };
    let kind = if album { "album" } else { "track" };
    let Some(r) = call("GET", &format!("/v1/search?q={}&type={kind}&limit=5", enc(&q)), None) else { return false };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&r.body) else { return false };
    let items = v[format!("{kind}s")]["items"].as_array().cloned().unwrap_or_default();
    let want = norm(title);
    let pick = items.iter().find(|i| { let n = norm(i["name"].as_str().unwrap_or("")); !want.is_empty() && (n.contains(&want) || want.contains(&n)) }).or(items.first());
    let Some(uri) = pick.and_then(|i| i["uri"].as_str()) else { return false };
    let body = if album { format!("{{\"context_uri\":{}}}", js(uri)) } else { format!("{{\"uris\":[{}]}}", js(uri)) };
    let res = call("PUT", "/v1/me/player/play", Some(&body));
    let code = res.map(|r| r.code).unwrap_or(0);
    crate::log(&format!("spotify: play {uri} -> http {code}"));
    matches!(code, 200 | 202 | 204)
}
