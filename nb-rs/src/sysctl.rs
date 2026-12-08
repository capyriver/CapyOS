//! System tab: master volume (Core Audio) and quick actions.

use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::UI::Input::KeyboardAndMouse::{keybd_event, KEYEVENTF_KEYUP, VK_D, VK_LWIN};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, HWND_BROADCAST, SC_MONITORPOWER, SMTO_ABORTIFHUNG, SW_SHOWNORMAL, WM_SYSCOMMAND};

fn endpoint() -> Option<IAudioEndpointVolume> {
    unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok()
    }
}

pub fn volume() -> Option<(f32, bool)> {
    let e = endpoint()?;
    unsafe { Some((e.GetMasterVolumeLevelScalar().ok()?, e.GetMute().ok()?.as_bool())) }
}

pub fn set_volume(v: f32) {
    if let Some(e) = endpoint() { unsafe { let _ = e.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null()); if v > 0.0 { let _ = e.SetMute(false, std::ptr::null()); } } }
}

pub fn toggle_mute() {
    if let Some(e) = endpoint() { unsafe { if let Ok(m) = e.GetMute() { let _ = e.SetMute(!m.as_bool(), std::ptr::null()); } } }
}

fn open(t: &str) { unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(t), None, None, SW_SHOWNORMAL); } }

/// 0 screenshot, 1 lock, 2 display off, 3 show desktop, 4 task manager, 5 file explorer
pub fn action(i: usize) {
    unsafe {
        match i {
            0 => open("ms-screenclip:"),
            1 => { let _ = windows::Win32::System::Shutdown::LockWorkStation(); }
            2 => { let _ = SendMessageTimeoutW(HWND_BROADCAST, WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(2), SMTO_ABORTIFHUNG, 500, None); }
            3 => { keybd_event(VK_LWIN.0 as u8, 0, Default::default(), 0); keybd_event(VK_D.0 as u8, 0, Default::default(), 0); keybd_event(VK_D.0 as u8, 0, KEYEVENTF_KEYUP, 0); keybd_event(VK_LWIN.0 as u8, 0, KEYEVENTF_KEYUP, 0); }
            4 => open("taskmgr.exe"),
            _ => open("explorer.exe"),
        }
    }
}
