//! Settings in HKCU\Software\NotchBar — the same values 3.13 writes, so moving to the Rust build keeps them.

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{RegCloseKey, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ};

#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub ui_language: u32,
    pub island_mode: u32,
    pub dock: u32,
    pub wall_mode: u32,
    pub edge_mode: u32,
    pub edge_color: u32,
    pub media_pick: String,
}

impl Settings {
    pub fn load() -> Self {
        let key = if std::env::args().any(|a| a == "--dev") { w!("Software\\NotchBarDev") } else { w!("Software\\NotchBar") };
        unsafe {
            let mut k = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, key, 0, KEY_READ, &mut k).is_err() {
                return Settings { wall_mode: 2, edge_mode: 3, edge_color: 0xE8324F, ..Default::default() };
            }
            let s = Settings {
                ui_language: dword(k, w!("UILanguage"), 0),
                island_mode: dword(k, w!("IslandMode"), 0) & 1,
                dock: dword(k, w!("Dock"), 0) % 3,
                wall_mode: dword(k, w!("WallMode"), 2) % 3,
                edge_mode: dword(k, w!("EdgeMode"), 3) % 4,
                edge_color: dword(k, w!("EdgeColor"), 0xE8324F) & 0xFFFFFF,
                media_pick: string(k, w!("MediaPick")),
            };
            let _ = RegCloseKey(k);
            s
        }
    }
}

unsafe fn dword(k: HKEY, name: PCWSTR, def: u32) -> u32 {
    let mut v = 0u32;
    let mut n = 4u32;
    if RegGetValueW(k, None, name, RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as _), Some(&mut n)).is_ok() { v } else { def }
}

unsafe fn string(k: HKEY, name: PCWSTR) -> String {
    let mut buf = [0u16; 400];
    let mut n = (buf.len() * 2) as u32;
    if RegGetValueW(k, None, name, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as _), Some(&mut n)).is_ok() {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
        String::from_utf16_lossy(&buf[..len])
    } else {
        String::new()
    }
}

/// Writes one DWORD value (the panel changes settings one at a time).
pub fn set_dword(name: &str, v: u32) {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{RegCreateKeyExW, RegSetValueExW, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE};
    let key = if std::env::args().any(|a| a == "--dev") { w!("Software\\NotchBarDev") } else { w!("Software\\NotchBar") };
    unsafe {
        let mut k = HKEY::default();
        if RegCreateKeyExW(HKEY_CURRENT_USER, key, 0, None, REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut k, None).is_ok() {
            let _ = RegSetValueExW(k, &HSTRING::from(name), 0, REG_DWORD, Some(&v.to_le_bytes()));
            let _ = RegCloseKey(k);
        }
    }
}
