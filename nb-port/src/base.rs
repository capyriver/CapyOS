// C runtime equivalents used by the port: UTF-16 strings (WCHAR*), printf-style formatting, small libc helpers.
// Strings are Vec<u16> without a terminating zero, as WCHAR text is in 3.13; `z()` adds the zero for API calls.

use std::borrow::Cow;

pub type WS = Vec<u16>;

/// UTF-16 text of a Rust string (no terminating zero).
pub fn w(s: &str) -> WS { s.encode_utf16().collect() }
/// Zero-terminated copy for Win32 calls.
pub fn z(s: &[u16]) -> WS { let mut v = Vec::with_capacity(s.len() + 1); v.extend_from_slice(s); v.push(0); v }
pub fn zs(s: &str) -> WS { let mut v = w(s); v.push(0); v }
/// Text up to the first zero (for fixed WCHAR buffers filled by the system).
pub fn cut0(s: &[u16]) -> &[u16] { match s.iter().position(|&c| c == 0) { Some(i) => &s[..i], None => s } }
pub unsafe fn from_pw(p: *const u16) -> WS { if p.is_null() { return WS::new(); } let mut n = 0; while *p.add(n) != 0 { n += 1; } std::slice::from_raw_parts(p, n).to_vec() }
pub fn rs(s: &[u16]) -> String { String::from_utf16_lossy(cut0(s)) }

/// Anything usable where 3.13 passes a `const WCHAR*`.
pub trait AsW { fn as_w(&self) -> Cow<'_, [u16]>; }
impl AsW for str { fn as_w(&self) -> Cow<'_, [u16]> { Cow::Owned(w(self)) } }
impl AsW for &str { fn as_w(&self) -> Cow<'_, [u16]> { Cow::Owned(w(self)) } }
impl AsW for String { fn as_w(&self) -> Cow<'_, [u16]> { Cow::Owned(w(self)) } }
impl AsW for [u16] { fn as_w(&self) -> Cow<'_, [u16]> { Cow::Borrowed(cut0(self)) } }
impl AsW for WS { fn as_w(&self) -> Cow<'_, [u16]> { Cow::Borrowed(cut0(self)) } }
impl AsW for &[u16] { fn as_w(&self) -> Cow<'_, [u16]> { Cow::Borrowed(cut0(self)) } }
impl AsW for &WS { fn as_w(&self) -> Cow<'_, [u16]> { Cow::Borrowed(cut0(self)) } }

// ---- wcs* ----
pub fn wfind(h: &[u16], n: &[u16]) -> Option<usize> { if n.is_empty() { return Some(0); } if n.len() > h.len() { return None; } (0..=h.len() - n.len()).find(|&i| &h[i..i + n.len()] == n) }
pub fn wfinds(h: &[u16], n: &str) -> Option<usize> { wfind(h, &w(n)) }
pub fn wcontains(h: &[u16], n: &str) -> bool { wfinds(h, n).is_some() }
pub fn wtolower(c: u16) -> u16 { char::from_u32(c as u32).map(|ch| { let mut l = ch.to_lowercase(); match (l.next(), l.next()) { (Some(x), None) if (x as u32) < 0x10000 => x as u32 as u16, _ => c } }).unwrap_or(c) }
pub fn wtoupper(c: u16) -> u16 { char::from_u32(c as u32).map(|ch| { let mut l = ch.to_uppercase(); match (l.next(), l.next()) { (Some(x), None) if (x as u32) < 0x10000 => x as u32 as u16, _ => c } }).unwrap_or(c) }
pub fn wieq(a: &[u16], b: &[u16]) -> bool { a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| wtolower(x) == wtolower(y)) }
pub fn wfind_ci(h: &[u16], n: &[u16]) -> Option<usize> { if n.is_empty() || n.len() > h.len() { return None; } (0..=h.len() - n.len()).find(|&i| wieq(&h[i..i + n.len()], n)) }
pub fn wtoi(s: &[u16]) -> i32 { let s = cut0(s); let mut i = 0; while i < s.len() && (s[i] == 32 || s[i] == 9) { i += 1; } let mut neg = false; if i < s.len() && (s[i] == '-' as u16 || s[i] == '+' as u16) { neg = s[i] == '-' as u16; i += 1; } let mut v: i64 = 0; while i < s.len() && s[i] >= 48 && s[i] <= 57 { v = v * 10 + (s[i] - 48) as i64; if v > i32::MAX as i64 { break; } i += 1; } (if neg { -v } else { v }) as i32 }
pub fn atoi(s: &[u8]) -> i32 { let mut i = 0; while i < s.len() && (s[i] == b' ' || s[i] == b'\t' || s[i] == b'\n' || s[i] == b'\r') { i += 1; } let mut neg = false; if i < s.len() && (s[i] == b'-' || s[i] == b'+') { neg = s[i] == b'-'; i += 1; } let mut v: i64 = 0; while i < s.len() && s[i].is_ascii_digit() { v = v * 10 + (s[i] - b'0') as i64; if v > i32::MAX as i64 { break; } i += 1; } (if neg { -v } else { v }) as i32 }
pub fn bfind(h: &[u8], n: &[u8]) -> Option<usize> { if n.is_empty() { return Some(0); } if n.len() > h.len() { return None; } (0..=h.len() - n.len()).find(|&i| &h[i..i + n.len()] == n) }
pub fn bfind_from(h: &[u8], from: usize, n: &[u8]) -> Option<usize> { if from > h.len() { return None; } bfind(&h[from..], n).map(|i| i + from) }
/// wcsncpy into a fixed-capacity buffer: keeps at most cap-1 units, like `wcsncpy(d,s,cap-1); d[cap-1]=0`.
pub fn wcap(s: &[u16], cap: usize) -> WS { let s = cut0(s); s[..s.len().min(cap.saturating_sub(1))].to_vec() }
pub fn wtrim(s: &[u16]) -> &[u16] { let mut a = 0; let mut b = s.len(); while a < b && (s[a] == 32 || s[a] == 9 || s[a] == 10 || s[a] == 13) { a += 1; } while b > a && (s[b - 1] == 32 || s[b - 1] == 9 || s[b - 1] == 10 || s[b - 1] == 13) { b -= 1; } &s[a..b] }

// ---- UTF-8 ----
pub fn to_u8(s: &[u16]) -> Vec<u8> { String::from_utf16_lossy(cut0(s)).into_bytes() }
pub fn from_u8(s: &[u8]) -> WS { let s = match s.iter().position(|&c| c == 0) { Some(i) => &s[..i], None => s }; w(&String::from_utf8_lossy(s)) }

// ---- printf ----
pub enum A<'a> { I(i64), U(u64), F(f64), S(Cow<'a, [u16]>) }
impl From<i32> for A<'_> { fn from(v: i32) -> Self { A::I(v as i64) } }
impl From<i64> for A<'_> { fn from(v: i64) -> Self { A::I(v) } }
impl From<u32> for A<'_> { fn from(v: u32) -> Self { A::U(v as u64) } }
impl From<u64> for A<'_> { fn from(v: u64) -> Self { A::U(v) } }
impl From<usize> for A<'_> { fn from(v: usize) -> Self { A::U(v as u64) } }
impl From<f32> for A<'_> { fn from(v: f32) -> Self { A::F(v as f64) } }
impl From<f64> for A<'_> { fn from(v: f64) -> Self { A::F(v) } }
impl<'a> From<&'a str> for A<'a> { fn from(v: &'a str) -> Self { A::S(Cow::Owned(w(v))) } }
impl<'a> From<&'a String> for A<'a> { fn from(v: &'a String) -> Self { A::S(Cow::Owned(w(v))) } }
impl<'a> From<&'a [u16]> for A<'a> { fn from(v: &'a [u16]) -> Self { A::S(Cow::Borrowed(cut0(v))) } }
impl<'a> From<&'a WS> for A<'a> { fn from(v: &'a WS) -> Self { A::S(Cow::Borrowed(cut0(v))) } }
impl<'a, const N: usize> From<&'a [u16; N]> for A<'a> { fn from(v: &'a [u16; N]) -> Self { A::S(Cow::Borrowed(cut0(v))) } }

/// swprintf with the conversions 3.13 uses: %d %i %u %x %X %ld %lu %lld %llu %f %.Nf %g %s %ls %hs %S %c %%, flags 0 - + and width.
pub fn cfmt(fmt: &[u16], args: &[A]) -> WS {
    let mut out = WS::new(); let f = cut0(fmt); let mut i = 0; let mut ai = 0;
    while i < f.len() {
        let c = f[i];
        if c != '%' as u16 { out.push(c); i += 1; continue; }
        i += 1; if i >= f.len() { break; }
        if f[i] == '%' as u16 { out.push(c); i += 1; continue; }
        let (mut zero, mut left, mut plus) = (false, false, false);
        while i < f.len() && matches!(f[i], 0x30 | 0x2D | 0x2B | 0x20) { match f[i] { 0x30 => zero = true, 0x2D => left = true, 0x2B => plus = true, _ => {} } i += 1; }
        let mut width = 0usize; while i < f.len() && f[i] >= 48 && f[i] <= 57 { width = width * 10 + (f[i] - 48) as usize; i += 1; }
        let mut prec: Option<usize> = None;
        if i < f.len() && f[i] == '.' as u16 { i += 1; let mut p = 0; while i < f.len() && f[i] >= 48 && f[i] <= 57 { p = p * 10 + (f[i] - 48) as usize; i += 1; } prec = Some(p); }
        while i < f.len() && matches!(f[i], 0x6C | 0x68 | 0x49 | 0x36 | 0x34 | 0x7A) { i += 1; } // l h I64 z
        if i >= f.len() { break; }
        let conv = f[i] as u8 as char; i += 1;
        let arg = args.get(ai); ai += 1;
        let body: WS = match (conv, arg) {
            ('d' | 'i', Some(a)) => { let v = match a { A::I(v) => *v, A::U(v) => *v as i64, A::F(v) => *v as i64, _ => 0 }; w(&if plus && v >= 0 { format!("+{}", v) } else { v.to_string() }) }
            ('u', Some(a)) => { let v = match a { A::I(v) => *v as u32 as u64, A::U(v) => *v, A::F(v) => *v as u64, _ => 0 }; w(&v.to_string()) }
            ('x', Some(a)) => { let v = match a { A::I(v) => *v as u64, A::U(v) => *v, _ => 0 }; w(&format!("{:x}", v)) }
            ('X', Some(a)) => { let v = match a { A::I(v) => *v as u64, A::U(v) => *v, _ => 0 }; w(&format!("{:X}", v)) }
            ('f' | 'F', Some(a)) => { let v = match a { A::F(v) => *v, A::I(v) => *v as f64, A::U(v) => *v as f64, _ => 0.0 }; let p = prec.unwrap_or(6); w(&if plus && v >= 0.0 { format!("+{:.*}", p, v) } else { format!("{:.*}", p, v) }) }
            ('g', Some(a)) => { let v = match a { A::F(v) => *v, A::I(v) => *v as f64, A::U(v) => *v as f64, _ => 0.0 }; w(&fmt_g(v, prec.unwrap_or(6))) }
            ('s' | 'S', Some(A::S(s))) => { let s = s.as_ref(); match prec { Some(p) if p < s.len() => s[..p].to_vec(), _ => s.to_vec() } }
            ('c', Some(a)) => { let v = match a { A::I(v) => *v as u16, A::U(v) => *v as u16, _ => 0 }; vec![v] }
            _ => WS::new(),
        };
        if body.len() < width { let pad = width - body.len(); if left { out.extend_from_slice(&body); out.extend(std::iter::repeat(32).take(pad)); } else if zero && !matches!(conv, 's' | 'S' | 'c') { let (sign, rest) = if !body.is_empty() && (body[0] == '-' as u16 || body[0] == '+' as u16) { (Some(body[0]), &body[1..]) } else { (None, &body[..]) }; if let Some(s) = sign { out.push(s); } out.extend(std::iter::repeat(48).take(pad)); out.extend_from_slice(rest); } else { out.extend(std::iter::repeat(32).take(pad)); out.extend_from_slice(&body); } } else { out.extend_from_slice(&body); }
    }
    out
}
fn fmt_g(v: f64, p: usize) -> String {
    if v == 0.0 { return "0".into(); } let p = if p == 0 { 1 } else { p };
    let e = v.abs().log10().floor() as i32;
    let s = if e < -4 || e >= p as i32 { let s = format!("{:.*e}", p - 1, v); let (m, ex) = s.split_once('e').unwrap(); let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m }; let ex: i32 = ex.parse().unwrap(); format!("{}e{}{:02}", m, if ex < 0 { '-' } else { '+' }, ex.abs()) }
    else { let s = format!("{:.*}", (p as i32 - 1 - e).max(0) as usize, v); if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s } };
    s
}
/// cfmt with a Rust format string literal: `cf!("%d items", n)`.
#[macro_export]
macro_rules! cf { ($f:expr $(, $a:expr)* $(,)?) => { $crate::base::cfmt(&$crate::base::AsW::as_w(&$f), &[$($crate::base::A::from($a)),*]) }; }
/// sprintf into bytes (UTF-8), for the char* formats.
pub fn cfmt8(fmt: &str, args: &[A]) -> Vec<u8> { to_u8(&cfmt(&w(fmt), args)) }
#[macro_export]
macro_rules! cf8 { ($f:expr $(, $a:expr)* $(,)?) => { $crate::base::cfmt8($f, &[$($crate::base::A::from($a)),*]) }; }

pub fn clampf(v: f32, a: f32, b: f32) -> f32 { if v < a { a } else if v > b { b } else { v } }
pub fn c01(v: f32) -> f32 { clampf(v, 0.0, 1.0) }
