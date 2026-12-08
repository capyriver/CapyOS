//! Double-click on a track in the scene: start it in the service that is playing.

use crate::net::enc;
use std::os::windows::process::CommandExt;
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

const YTM_APP: &str = "cinhimbnkkaeohfgghhklpknlkffjgod";

pub fn open(target: &str) -> bool {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL).0 as isize > 32 }
}

/// chrome_proxy.exe and the Chrome profile that has the YouTube Music app installed.
fn ytm_app() -> Option<(String, String)> {
    unsafe {
        let mut buf = [0u16; 400];
        let mut n = (buf.len() * 2) as u32;
        let key = w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\chrome.exe");
        let ok = RegGetValueW(HKEY_LOCAL_MACHINE, key, PCWSTR::null(), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as _), Some(&mut n)).is_ok()
            || { n = (buf.len() * 2) as u32; RegGetValueW(HKEY_CURRENT_USER, key, PCWSTR::null(), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as _), Some(&mut n)).is_ok() };
        if !ok { return None; }
        let chrome = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)]);
        let proxy = std::path::Path::new(&chrome).with_file_name("chrome_proxy.exe");
        if !proxy.exists() { return None; }
        let base = std::env::var("LOCALAPPDATA").ok()? + "\\Google\\Chrome\\User Data\\";
        let profiles = std::iter::once("Default".to_string()).chain((0..20).map(|i| format!("Profile {i}")));
        for p in profiles {
            if std::path::Path::new(&format!("{base}{p}\\Web Applications\\Manifest Resources\\{YTM_APP}")).exists() {
                return Some((proxy.to_string_lossy().into_owned(), p));
            }
        }
        None
    }
}

/// Visible top-level windows of the YouTube Music app (title starts with "YouTube Music").
fn ytm_windows() -> Vec<(HWND, String)> {
    unsafe extern "system" fn each(h: HWND, lp: LPARAM) -> windows::Win32::Foundation::BOOL {
        let v = &mut *(lp.0 as *mut Vec<(HWND, String)>);
        if IsWindowVisible(h).as_bool() {
            let mut c = [0u16; 64];
            let n = GetClassNameW(h, &mut c) as usize;
            if String::from_utf16_lossy(&c[..n]) == "Chrome_WidgetWin_1" {
                let mut t = [0u16; 200];
                let k = GetWindowTextW(h, &mut t) as usize;
                let title = String::from_utf16_lossy(&t[..k]);
                if title.starts_with("YouTube Music") { v.push((h, title)); }
            }
        }
        true.into()
    }
    let mut v: Vec<(HWND, String)> = vec![];
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize)); }
    v
}

fn launch(proxy: &str, args: &str) {
    let _ = std::process::Command::new(proxy).raw_arg(args).spawn();
}

/// The app opens the track in a new window: keep it behind the user's work, close the old one once the new one plays.
fn ytm_play(url: &str) -> bool {
    let Some((proxy, profile)) = ytm_app() else { return false };
    let mut old = ytm_windows();
    if old.is_empty() {
        // with no window the app ignores the link: start it first
        launch(&proxy, &format!("--profile-directory=\"{profile}\" --app-id={YTM_APP}"));
        let t0 = Instant::now();
        while old.is_empty() && t0.elapsed() < Duration::from_secs(15) { std::thread::sleep(Duration::from_millis(250)); old = ytm_windows(); }
        std::thread::sleep(Duration::from_millis(2500));
        old = ytm_windows();
    }
    let fg = unsafe { GetForegroundWindow() };
    let was_fg = old.iter().any(|(h, _)| *h == fg);
    launch(&proxy, &format!("--profile-directory=\"{profile}\" --app-id={YTM_APP} --app-launch-url-for-shortcuts-menu-item=\"{url}\""));
    let t0 = Instant::now();
    let mut pushed = false;
    while t0.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(250));
        let now = ytm_windows();
        let Some((nw, title)) = now.into_iter().find(|(h, _)| !old.iter().any(|(o, _)| o == h)) else { continue };
        unsafe {
            if !pushed && !was_fg { pushed = true; let _ = SetWindowPos(nw, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); let _ = SetForegroundWindow(fg); }
            if title.starts_with("YouTube Music - ") {
                std::thread::sleep(Duration::from_secs(10)); // closing the old window earlier stops the new one
                for (o, _) in &old { let _ = PostMessageW(*o, WM_CLOSE, WPARAM(0), LPARAM(0)); }
                if !was_fg { let _ = ShowWindow(nw, SW_SHOWMINNOACTIVE); }
                return true;
            }
        }
    }
    true
}

pub fn play(svc: &str, title: &str, artist: &str, album: bool) {
    let (svc, title, artist) = (svc.to_string(), title.to_string(), artist.to_string());
    std::thread::spawn(move || {
        let q = format!("{artist} {title}");
        match svc.as_str() {
            "spotify" => { if !crate::spotify::play(&title, &artist, album) { open(&format!("spotify:search:{}", enc(&q))); } }
            "apple" => { open(&format!("https://music.apple.com/search?term={}", enc(&q))); }
            "amazon" => { open(&format!("https://music.amazon.com/search/{}", enc(&q))); }
            _ => {
                let id = if album { None } else { crate::content::ytm_song(&artist, &title) };
                let url = match id { Some(v) => format!("https://music.youtube.com/watch?v={v}"), None => format!("https://music.youtube.com/search?q={}", enc(&q)) };
                if !ytm_play(&url) { open(&url); }
            }
        }
    });
}
