// NVENC structures from mini-nvcodec 0.1.0 (MIT, see LICENSE-MIT here): only the plain declarations,
// the driver library itself is loaded by CapyOS (rec_nvenc.rs) with LoadLibrary/GetProcAddress.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_macros, clippy::all)]
use std::marker::{PhantomData, PhantomPinned};
macro_rules! opaque_handle {
    ($(#[$meta:meta])* $vis:vis $name:ident) => {
        $(#[$meta])*
        #[repr(C)]
        // Opaque handles are never inspected — they only exist as the
        // pointee of `*mut <Opaque>`; callers debug-print the pointer.
        #[allow(missing_debug_implementations)]
        $vis struct $name {
            _data:   [u8; 0],
            _marker: PhantomData<(*mut u8, PhantomPinned)>,
        }
    };
}

/// Shift/mask accessors for C bitfield words declared as plain integer
/// fields (`bit_fields: u32` / `u8`). Getter returns the raw field value
/// zero-extended to `u32`; setter masks the value into the word. `$lo` is
/// the LSB offset within the word, `$w` the field width in bits — exactly
/// the little-endian layout clang allocates for the C bitfields on both
/// supported targets (cross-checked against bindgen output; the word
/// *offsets* are pinned by the abi-check).
macro_rules! bitfield_accessors {
    ($T:ty { $( $(#[$m:meta])* $get:ident / $set:ident : $word:ident [$lo:expr, $w:expr] );+ $(;)? }) => {
        impl $T {
            $(
                $(#[$m])*
                #[inline]
                pub fn $get(&self) -> u32 {
                    ((self.$word as u32) >> $lo) & (((1u64 << $w) - 1) as u32)
                }

                $(#[$m])*
                #[inline]
                pub fn $set(&mut self, value: u32) {
                    let mask = (((1u64 << $w) - 1) as u32) << $lo;
                    let word = ((self.$word as u32) & !mask) | ((value << $lo) & mask);
                    self.$word = word as _;
                }
            )+
        }
    };
}

// ============================================================================
// Modules
// ============================================================================

pub mod nvenc_sys;
pub mod nvenc_ver;
pub mod guids;
