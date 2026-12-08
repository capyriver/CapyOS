// CapyOS 3.13 ported to Rust one-to-one. The C translation unit (q1.c..q8.c + *.inc) maps to the included files below,
// sharing one namespace and the same globals as in C.
#![windows_subsystem = "windows"]
#![deny(unreachable_patterns)] // a missing constant in a match arm silently becomes a catch-all
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, static_mut_refs, dead_code, unused_variables, unused_mut, unused_unsafe, clippy::all)]

#[macro_use]
pub mod base;
pub mod logic;
pub mod strings;
pub mod i18n_extra;

pub use base::*;
pub use core::ffi::c_void;
pub use core::mem::{size_of, zeroed};
pub use core::ptr::{addr_of_mut, null, null_mut};
pub use core::result::Result::Ok;
pub use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::SeqCst};
pub use windows_sys::Win32::Foundation::*;
pub use windows_sys::Win32::Graphics::Dwm::*;
pub use windows_sys::Win32::Graphics::Gdi::*;
pub use windows_sys::Win32::Graphics::GdiPlus::*;
pub use windows_sys::Win32::Networking::WinHttp::*;
pub use windows_sys::Win32::System::DataExchange::*;
pub use windows_sys::Win32::System::Environment::*;
pub use windows_sys::Win32::System::LibraryLoader::*;
pub use windows_sys::Win32::System::Memory::*;
pub use windows_sys::Win32::System::Ole::*;
pub use windows_sys::Win32::System::Registry::*;
pub use windows_sys::Win32::System::SystemInformation::*;
pub use windows_sys::Win32::System::Threading::*;
pub use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
pub use windows_sys::Win32::UI::Shell::*;
pub use windows_sys::Win32::UI::Controls::{MEASUREITEMSTRUCT, DRAWITEMSTRUCT, ODT_MENU, ODS_SELECTED};
pub use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
pub use windows_sys::Win32::UI::WindowsAndMessaging::*;
pub type ARGB = u32;
pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub use windows_sys::core::GUID;
pub const PixelFormat32bppARGB: i32 = 0x26200A; pub const PixelFormat32bppPARGB: i32 = 0xE200B; pub const PixelFormat32bppRGB: i32 = 0x22009; pub const PixelFormat24bppRGB: i32 = 0x21808;
pub const APPCOMMAND_MEDIA_NEXTTRACK: u32 = 11; pub const APPCOMMAND_MEDIA_PREVIOUSTRACK: u32 = 12; pub const APPCOMMAND_MEDIA_PLAY_PAUSE: u32 = 14;
pub const DRAGDROP_S_DROP: windows::core::HRESULT = windows::core::HRESULT(0x40100); pub const DRAGDROP_S_CANCEL: windows::core::HRESULT = windows::core::HRESULT(0x40101); pub const DRAGDROP_S_USEDEFAULTCURSORS: windows::core::HRESULT = windows::core::HRESULT(0x40102);
pub const CLSID_DragDropHelper: windows::core::GUID = windows::core::GUID::from_u128(0x4657278A_411B_11D2_839A_00C04FD918D0);

include!("q1.rs");
include!("q2.rs");
include!("q3.rs");
include!("q3b.rs");
include!("q5.rs");
include!("q6a.rs");
include!("q6b.rs");
include!("q6c.rs");
include!("q6d.rs");
include!("q7a.rs");
include!("q7b.rs");
include!("media_bridge.rs");
include!("q8.rs");
include!("tray_menu.rs");
include!("notif.rs");
include!("nf_sound.rs");
include!("rgb.rs");
include!("platform.rs");
#[cfg(feature = "ultra")] include!("ai.rs");
#[cfg(feature = "ultra")] include!("ai_task.rs");
#[cfg(feature = "ultra")] include!("agents.rs");
#[cfg(feature = "ultra")] include!("wall_a.rs");
#[cfg(feature = "ultra")] include!("wall_b.rs");
#[cfg(feature = "ultra")] include!("wall_c.rs");
#[cfg(feature = "ultra")] include!("wall_d.rs");
#[cfg(feature = "ultra")] include!("wall_e.rs");
#[cfg(feature = "ultra")] include!("clip_web.rs");
#[cfg(feature = "ultra")] include!("spotify_api.rs");
#[cfg(feature = "ultra")] include!("webstage.rs");
#[cfg(feature = "pro")] include!("q4.rs");
#[cfg(feature = "pro")] mod nvsys;
#[cfg(feature = "pro")] include!("rec_nvenc.rs");
#[cfg(feature = "ultra")] include!("wv2loader.rs");
include!("app.rs");
include!("tour.rs");

#[cfg(not(feature = "ultra"))] include!("stub_ultra.rs");
#[cfg(not(feature = "pro"))] include!("stub_pro.rs");

fn main() { unsafe { std::process::exit(win_main()); } }
