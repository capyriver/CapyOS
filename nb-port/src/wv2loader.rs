// WebView2Loader.dll lives inside CapyOS.exe. On first use it is written to %LOCALAPPDATA%\CapyOS\bin
// (rewritten only when its contents differ) and loaded from there; nothing has to sit next to the exe.
pub static WV2_LOADER: &[u8] = include_bytes!("../res/WebView2Loader.dll");
pub static mut gWv2Mod: HMODULE = 0; pub static mut gWv2Tried: bool = false;
pub unsafe fn wv2_module() -> HMODULE {
    if gWv2Tried { return gWv2Mod; } gWv2Tried = true;
    let mut dir = env_var("LOCALAPPDATA"); if dir.is_empty() { let mut b = [0u16; 260]; windows_sys::Win32::Storage::FileSystem::GetTempPathW(220, b.as_mut_ptr()); dir = cut0(&b).to_vec(); while dir.last() == Some(&('\\' as u16)) { dir.pop(); } }
    dir.extend(w(if gDev != 0 { "\\CapyOSDev" } else { "\\CapyOS" })); create_dir(&dir); dir.extend(w("\\bin")); create_dir(&dir);
    let mut path = dir.clone(); path.extend(w("\\WebView2Loader.dll"));
    let ps = String::from_utf16_lossy(&path);
    let same = std::fs::read(&ps).map(|b| b == WV2_LOADER).unwrap_or(false);
    if !same { let tmp = format!("{}.{}.tmp", ps, GetCurrentProcessId()); if std::fs::write(&tmp, WV2_LOADER).is_ok() { if std::fs::rename(&tmp, &ps).is_err() { let _ = std::fs::remove_file(&tmp); } } }
    let zp = z(&path); gWv2Mod = LoadLibraryW(zp.as_ptr());
    st_log(&format!("webview2 loader {} -> {}", ps, gWv2Mod != 0)); gWv2Mod
}
type CreateEnvFn = unsafe extern "system" fn(*const u16, *const u16, *mut c_void, *mut c_void) -> i32;
/// CreateCoreWebView2EnvironmentWithOptions(NULL, userData, NULL, handler) through the embedded loader.
pub unsafe fn wv2_create_env(user_data: &[u16], h: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler) -> bool {
    let m = wv2_module(); if m == 0 { return false; }
    let name = b"CreateCoreWebView2EnvironmentWithOptions\0"; let Some(f) = GetProcAddress(m, name.as_ptr()) else { return false };
    let f: CreateEnvFn = std::mem::transmute(f); let ud = z(user_data);
    f(null(), ud.as_ptr(), null_mut(), windows::core::Interface::as_raw(h)) >= 0
}
