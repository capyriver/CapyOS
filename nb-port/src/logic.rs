// Port of 3.13 logic.c: text helpers, layout switch, typography, Google/Yandex/LanguageTool answers, local grammar rules.
// Text is UTF-16 (&[u16]); reading past the end yields 0 like the C string terminator.
#![allow(dead_code)]
use crate::base::*;

type WCH = u16;
#[inline] fn at(s: &[u16], i: i32) -> u16 { if i >= 0 && (i as usize) < s.len() { s[i as usize] } else { 0 } }
#[inline] fn atu(s: &[u16], i: usize) -> u16 { if i < s.len() { s[i] } else { 0 } }
const fn c(ch: char) -> u16 { ch as u32 as u16 }

pub fn is_cyr(c: WCH) -> bool { (0x410..=0x44F).contains(&c) || c == 0x401 || c == 0x451 }
pub fn is_lat(c: WCH) -> bool { (c >= 97 && c <= 122) || (c >= 65 && c <= 90) }
pub fn is_letter(c: WCH) -> bool { is_cyr(c) || is_lat(c) || (0xC0..=0x24F).contains(&c) }
pub fn up(c: WCH) -> WCH { if (97..=122).contains(&c) { return c - 32; } if (0x430..=0x44F).contains(&c) { return c - 0x20; } if c == 0x451 { return 0x401; } if (0xE0..=0xFE).contains(&c) && c != 0xF7 { return c - 32; } c }
pub fn lo(c: WCH) -> WCH { if (65..=90).contains(&c) { return c + 32; } if (0x410..=0x42F).contains(&c) { return c + 0x20; } if c == 0x401 { return 0x451; } if (0xC0..=0xDE).contains(&c) && c != 0xD7 { return c + 32; } c }
pub fn cyr_ratio_pct(s: &[u16]) -> i32 { let (mut cy, mut l) = (0, 0); for &ch in cut0(s) { if is_cyr(ch) { cy += 1; } else if is_lat(ch) { l += 1; } } if cy + l == 0 { 0 } else { cy * 100 / (cy + l) } }

const EN: &str = "`qwertyuiop[]asdfghjkl;'zxcvbnm,./~QWERTYUIOP{}ASDFGHJKL:\"ZXCVBNM<>?@#$^&";
const RU: &str = "ёйцукенгшщзхъфывапролджэячсмитьбю.ЁЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭЯЧСМИТЬБЮ,\"№;:?";

pub fn layout_convert(s: &[u16], to_ru: Option<&mut i32>) -> WS {
    let (en, ru) = (w(EN), w(RU)); let (mut cy, mut l) = (0, 0);
    for &ch in s { if is_cyr(ch) { cy += 1; } else if is_lat(ch) { l += 1; } }
    let dir = l >= cy; if let Some(t) = to_ru { *t = dir as i32; }
    let mut r = s.to_vec(); let (from, to) = if dir { (&en, &ru) } else { (&ru, &en) };
    for ch in r.iter_mut() { if let Some(j) = from.iter().position(|&f| f == *ch) { *ch = to[j]; } }
    r
}

fn is_sp(c: WCH) -> bool { c == 32 || c == 9 || c == 0xA0 }

pub fn typograph(s: &[u16]) -> WS {
    let mut o: WS = Vec::new(); let n = s.len() as i32; let mut q = false; let mut i = 0i32;
    while i < n {
        let mut ch = s[i as usize];
        if ch == c('.') && i + 2 < n && at(s, i + 1) == c('.') && at(s, i + 2) == c('.') { ch = 0x2026; i += 2; }
        if is_sp(ch) {
            let mut j = i; while j < n && is_sp(s[j as usize]) { j += 1; }
            let nx = if j < n { s[j as usize] } else { 0 };
            if nx == 0 || nx == 10 || nx == 13 { i = j; continue; }
            if o.is_empty() || *o.last().unwrap() == 10 { i = j; continue; }
            if nx == c(',') || nx == c('.') || nx == c('!') || nx == c('?') || nx == c(';') || nx == c(':') || nx == c(')') || nx == 0x2026 || nx == 0xBB { i = j; continue; }
            let last = *o.last().unwrap(); if last == c('(') || last == 0xAB { i = j; continue; }
            if (nx == c('-') && j + 1 < n && is_sp(at(s, j + 1))) || (nx == c('-') && j + 2 < n && at(s, j + 1) == c('-') && is_sp(at(s, j + 2))) {
                o.push(0xA0); o.push(0x2014); j += if at(s, j + 1) == c('-') { 2 } else { 1 }; i = j; continue;
            }
            o.push(32); i = j; continue;
        }
        if ch == c('"') {
            let pv = o.last().copied().unwrap_or(0);
            if !q && (pv == 0 || is_sp(pv) || pv == 10 || pv == c('(') || pv == 0xA0) { ch = 0xAB; q = true; } else if q { ch = 0xBB; q = false; } else { ch = 0xAB; q = true; }
        }
        o.push(ch);
        if (ch == c(',') || ch == c(';') || ch == c(':') || ch == c('!') || ch == c('?') || ch == c('.') || ch == 0x2026) && i + 1 < n && is_letter(at(s, i + 1)) {
            let nx = at(s, i + 1);
            if ch == c('.') || ch == 0x2026 { if up(nx) == nx && lo(nx) != nx && i > 0 && is_letter(at(s, i - 1)) { o.push(32); } }
            else if ch == c(':') && i + 2 < n && nx == c('/') {}
            else { o.push(32); }
        }
        i += 1;
    }
    o
}

pub fn sentence_case(s: &[u16]) -> WS {
    let mut r = s.to_vec(); let mut cap = true;
    for ch in r.iter_mut() { let x = *ch; if is_letter(x) { if cap { *ch = up(x); } cap = false; } else if x == c('.') || x == c('!') || x == c('?') || x == 0x2026 || x == 10 { cap = true; } else if (48..=57).contains(&x) { cap = false; } }
    r
}
pub fn toggle_case(s: &[u16]) -> WS { let any_low = s.iter().any(|&x| up(x) != x); s.iter().map(|&x| if any_low { up(x) } else { lo(x) }).collect() }

// ---- tiny JSON helpers on UTF-16 ----
fn jws(s: &[u16], mut p: usize) -> usize { while matches!(atu(s, p), 32 | 10 | 13 | 9) { p += 1; } p }
fn hexv(ch: WCH) -> i32 { if (48..=57).contains(&ch) { return (ch - 48) as i32; } if (97..=102).contains(&ch) { return (ch - 97 + 10) as i32; } if (65..=70).contains(&ch) { return (ch - 65 + 10) as i32; } -1 }
fn jstr(s: &[u16], mut p: usize, mut out: Option<&mut WS>) -> usize {
    p += 1;
    while atu(s, p) != 0 && atu(s, p) != c('"') {
        let mut ch = atu(s, p); p += 1;
        if ch == c('\\') {
            let e = atu(s, p); p += 1; if e == 0 { break; }
            ch = match e { 0x6E => 10, 0x74 => 9, 0x72 => 13, 0x62 => 8, 0x66 => 12,
                0x75 => { let mut v = 0i32; let mut k = 0; while k < 4 && atu(s, p) != 0 { let h = hexv(atu(s, p)); p += 1; if h < 0 { break; } v = v * 16 + h; k += 1; } v as u16 }
                _ => e };
        }
        if let Some(o) = out.as_deref_mut() { o.push(ch); }
    }
    if atu(s, p) == c('"') { p += 1; }
    p
}
fn jskip(s: &[u16], p: usize) -> usize {
    let mut p = jws(s, p);
    if atu(s, p) == c('"') { return jstr(s, p, None); }
    if atu(s, p) == c('[') || atu(s, p) == c('{') {
        let mut d = 0;
        while atu(s, p) != 0 {
            let ch = atu(s, p);
            if ch == c('"') { p = jstr(s, p, None); continue; }
            if ch == c('[') || ch == c('{') { d += 1; } else if ch == c(']') || ch == c('}') { d -= 1; if d == 0 { p += 1; break; } }
            p += 1;
        }
        return p;
    }
    while atu(s, p) != 0 && atu(s, p) != c(',') && atu(s, p) != c(']') && atu(s, p) != c('}') { p += 1; }
    p
}

/// Google gtx answer -> translated text; `lang` gets the detected source language (at most 15 units).
pub fn gtx_parse(s: &[u16], lang: Option<&mut WS>) -> Option<WS> {
    let mut o = WS::new(); let mut p = jws(s, 0);
    let mut lang = lang; if let Some(l) = lang.as_deref_mut() { l.clear(); }
    if atu(s, p) != c('[') { return None; } p = jws(s, p + 1);
    if atu(s, p) != c('[') { return None; } p = jws(s, p + 1);
    while atu(s, p) != 0 {
        p = jws(s, p);
        let ch = atu(s, p);
        if ch == c('[') {
            p = jws(s, p + 1);
            if atu(s, p) == c('"') { p = jstr(s, p, Some(&mut o)); }
            while atu(s, p) != 0 { p = jws(s, p); if atu(s, p) == c(',') { p = jskip(s, p + 1); continue; } if atu(s, p) == c(']') { p += 1; break; } p += 1; }
        } else if ch == c(',') { p += 1; } else if ch == c(']') { p += 1; break; } else { p = jskip(s, p); }
    }
    p = jws(s, p);
    if atu(s, p) == c(',') { p = jskip(s, p + 1); p = jws(s, p); if atu(s, p) == c(',') { p = jws(s, p + 1); if atu(s, p) == c('"') { let mut l = WS::new(); let _ = jstr(s, p, Some(&mut l)); if let Some(lg) = lang.as_deref_mut() { if !l.is_empty() { *lg = l.iter().take(15).copied().collect(); } } } } }
    Some(o)
}

struct Fix { pos: i32, len: i32, s: Option<WS> }
fn apply_fixes(orig: &[u16], fx: &mut Vec<Fix>, skip_same: bool) -> (WS, i32) {
    fx.sort_by_key(|f| f.pos); // qsort by pos (stable enough: equal positions keep relative order as glibc/mingw merge sort)
    let mut o = WS::new(); let n = orig.len() as i32; let mut i = 0i32; let mut applied = 0;
    for f in fx.iter() {
        let fs = f.s.as_ref().unwrap();
        if f.pos < i || f.pos + f.len > n { continue; }
        if skip_same && fs.len() as i32 == f.len && (0..f.len).all(|q| fs[q as usize] == orig[(f.pos + q) as usize]) { continue; }
        while i < f.pos { o.push(orig[i as usize]); i += 1; }
        o.extend_from_slice(fs); i += f.len; applied += 1;
    }
    while i < n { o.push(orig[i as usize]); i += 1; }
    (o, applied)
}
pub fn speller_apply(orig: &[u16], json: &[u16], nfix: Option<&mut i32>) -> Option<WS> {
    let mut nfix = nfix; if let Some(n) = nfix.as_deref_mut() { *n = 0; }
    let mut fx: Vec<Fix> = Vec::new(); let mut p = jws(json, 0);
    if atu(json, p) != c('[') { return None; }
    p += 1;
    while atu(json, p) != 0 {
        p = jws(json, p);
        let ch = atu(json, p);
        if ch == c('{') {
            let mut f = Fix { pos: -1, len: 0, s: None }; p += 1;
            while atu(json, p) != 0 {
                p = jws(json, p);
                if atu(json, p) == c('}') { p += 1; break; }
                if atu(json, p) == c(',') { p += 1; continue; }
                if atu(json, p) == c('"') {
                    let mut k = WS::new(); p = jstr(json, p, Some(&mut k)); p = jws(json, p); if atu(json, p) == c(':') { p += 1; } p = jws(json, p);
                    if k == w("pos") { f.pos = 0; while (48..=57).contains(&atu(json, p)) { f.pos = f.pos * 10 + (atu(json, p) - 48) as i32; p += 1; } }
                    else if k == w("len") { f.len = 0; while (48..=57).contains(&atu(json, p)) { f.len = f.len * 10 + (atu(json, p) - 48) as i32; p += 1; } }
                    else if k == w("s") && atu(json, p) == c('[') {
                        p = jws(json, p + 1);
                        if atu(json, p) == c('"') { let mut v = WS::new(); p = jstr(json, p, Some(&mut v)); f.s = Some(v); }
                        while atu(json, p) != 0 && atu(json, p) != c(']') { if atu(json, p) == c('"') { p = jstr(json, p, None); continue; } p += 1; }
                        if atu(json, p) == c(']') { p += 1; }
                    } else { p = jskip(json, p); }
                } else { p += 1; }
            }
            if f.pos >= 0 && f.s.is_some() && fx.len() < 512 { fx.push(f); }
        } else if ch == c(']') { break; } else { p += 1; }
    }
    let (o, applied) = apply_fixes(orig, &mut fx, false);
    if let Some(n) = nfix { *n = applied; }
    Some(o)
}

pub fn url_encode(s: &[u8]) -> Vec<u8> {
    let hx = b"0123456789ABCDEF"; let mut r = Vec::with_capacity(s.len() * 3);
    for &ch in s { if ch == 0 { break; } if ch.is_ascii_alphanumeric() || ch == b'-' || ch == b'_' || ch == b'.' || ch == b'~' { r.push(ch); } else { r.push(b'%'); r.push(hx[(ch >> 4) as usize]); r.push(hx[(ch & 15) as usize]); } }
    r
}

// ===== LanguageTool /v2/check response -> apply replacements (flags&1: skip pure spelling rules) =====
fn sbeq(k: &[u16], s: &str) -> bool { k == w(s).as_slice() }
fn sbpre(k: &[u16], s: &str) -> bool { k.starts_with(&w(s)) }
fn sbhas(k: &[u16], s: &str) -> bool { wfinds(k, s).is_some() && !s.is_empty() }
fn jnum(s: &[u16], p: usize, v: &mut i32) -> usize {
    let mut p = jws(s, p); let mut neg = false; let mut x = 0i32;
    if atu(s, p) == c('-') { neg = true; p += 1; }
    while (48..=57).contains(&atu(s, p)) { x = x.wrapping_mul(10).wrapping_add((atu(s, p) - 48) as i32); p += 1; }
    while matches!(atu(s, p), 0x2E | 0x65 | 0x45 | 0x2B | 0x2D) || (48..=57).contains(&atu(s, p)) { p += 1; }
    *v = if neg { -x } else { x }; p
}
fn jkey(s: &[u16], p: usize, k: &mut WS) -> usize { let mut p = jstr(s, p, Some(k)); p = jws(s, p); if atu(s, p) == c(':') { p += 1; } jws(s, p) }
fn obj_iter(s: &[u16], mut p: usize, mut f: impl FnMut(&WS, usize) -> usize) -> usize {
    // walks `{ "key": value, ... }` starting after '{'; `f` consumes the value and returns the new position
    while atu(s, p) != 0 {
        p = jws(s, p);
        if atu(s, p) == c('}') { p += 1; break; }
        if atu(s, p) == c(',') { p += 1; continue; }
        if atu(s, p) != c('"') { p += 1; continue; }
        let mut k = WS::new(); p = jkey(s, p, &mut k); p = f(&k, p);
    }
    p
}
fn lt_match(s: &[u16], p: usize, f: &mut Fix, rule: &mut WS, cat: &mut WS) -> usize {
    obj_iter(s, p + 1, |k, mut p| {
        if sbeq(k, "offset") { jnum(s, p, &mut f.pos) }
        else if sbeq(k, "length") { jnum(s, p, &mut f.len) }
        else if sbeq(k, "replacements") && atu(s, p) == c('[') {
            p = jws(s, p + 1);
            if atu(s, p) == c('{') {
                p = obj_iter(s, p + 1, |k2, p| { if sbeq(k2, "value") && atu(s, p) == c('"') && f.s.is_none() { let mut v = WS::new(); let q = jstr(s, p, Some(&mut v)); f.s = Some(v); q } else { jskip(s, p) } });
            }
            let mut d = 1; while atu(s, p) != 0 && d > 0 { let ch = atu(s, p); if ch == c('"') { p = jstr(s, p, None); continue; } if ch == c('[') || ch == c('{') { d += 1; } else if ch == c(']') || ch == c('}') { d -= 1; } p += 1; }
            p
        }
        else if sbeq(k, "rule") && atu(s, p) == c('{') {
            obj_iter(s, p + 1, |k2, p| {
                if sbeq(k2, "id") && atu(s, p) == c('"') { jstr(s, p, Some(rule)) }
                else if sbeq(k2, "category") && atu(s, p) == c('{') { obj_iter(s, p + 1, |k3, p| if sbeq(k3, "id") && atu(s, p) == c('"') { jstr(s, p, Some(cat)) } else { jskip(s, p) }) }
                else { jskip(s, p) }
            })
        }
        else { jskip(s, p) }
    })
}
pub fn lt_apply(orig: &[u16], json: &[u16], nfix: Option<&mut i32>, flags: i32) -> Option<WS> {
    let mut nfix = nfix; if let Some(n) = nfix.as_deref_mut() { *n = 0; }
    let mut fx: Vec<Fix> = Vec::new(); let mut p = jws(json, 0);
    if atu(json, p) != c('{') { return None; }
    p += 1;
    while atu(json, p) != 0 {
        p = jws(json, p);
        if atu(json, p) == c('}') { break; }
        if atu(json, p) == c(',') { p += 1; continue; }
        if atu(json, p) != c('"') { p += 1; continue; }
        let mut k = WS::new(); p = jkey(json, p, &mut k);
        if sbeq(&k, "matches") && atu(json, p) == c('[') {
            p += 1;
            while atu(json, p) != 0 {
                p = jws(json, p);
                if atu(json, p) == c(']') { p += 1; break; }
                if atu(json, p) == c(',') { p += 1; continue; }
                if atu(json, p) == c('{') {
                    let mut f = Fix { pos: -1, len: 0, s: None }; let (mut rule, mut cat) = (WS::new(), WS::new());
                    p = lt_match(json, p, &mut f, &mut rule, &mut cat);
                    let mut ok = f.pos >= 0 && f.len >= 0 && f.s.is_some() && fx.len() < 256;
                    if ok && ["STYLE", "REDUNDANCY", "PLAIN_ENGLISH", "WIKIPEDIA", "GENDER_NEUTRALITY", "COLLOQUIALISMS", "REPETITIONS_STYLE", "SEMANTICS"].iter().any(|x| sbeq(&cat, x)) { ok = false; }
                    if ok && sbeq(&rule, "Comma_before_kak") { ok = false; }
                    if ok && (flags & 1) != 0 && (sbpre(&rule, "MORFOLOGIK") || sbpre(&rule, "HUNSPELL") || sbhas(&rule, "SPELLER") || sbhas(&rule, "SPELLING_RULE")) { ok = false; }
                    if ok { fx.push(f); }
                } else { p = jskip(json, p); }
            }
        } else { p = jskip(json, p); }
    }
    let (o, applied) = apply_fixes(orig, &mut fx, true);
    if let Some(n) = nfix { *n = applied; }
    Some(o)
}

// ===== local grammar & punctuation rules (RU + EN), conservative =====
fn gl_lw(ch: WCH) -> WCH { let x = lo(ch); if x == 0x451 { 0x435 } else { x } }
fn gl_wc(ch: WCH) -> bool { is_letter(ch) || (48..=57).contains(&ch) }
fn gl_sp(ch: WCH) -> bool { ch == 32 || ch == 9 || ch == 0xA0 }
fn gl_islow(ch: WCH) -> bool { is_letter(ch) && up(ch) != ch }
fn gl_isup(ch: WCH) -> bool { is_letter(ch) && lo(ch) != ch }
#[derive(Clone, Copy)] struct GT { s: i32, e: i32, prot: bool }
fn gl_eq(t: &[u16], k: &GT, wd: &str) -> bool { let wv = w(wd); let len = (k.e - k.s) as usize; if wv.len() != len { return false; } (0..len).all(|i| gl_lw(t[k.s as usize + i]) == gl_lw(wv[i])) }
fn gl_in(t: &[u16], k: &GT, l: &[&str]) -> bool { l.iter().any(|x| gl_eq(t, k, x)) }

const GL_SUB: &[&str] = &["что","чтобы","чтоб","если","когда","хотя","будто","словно","поскольку","ибо","где","куда","откуда","почему","зачем","отчего","зато","однако","но","а","как",
  "кто","кого","кому","кем","чего","чему","чем","чём","который","которая","которое","которые","которого","которой","котором","которому","которым","которыми","которых","которую",
  "чей","чья","чьё","чьи","чьего","чьей"];
const GL_REL: &[&str] = &["который","которая","которое","которые","которого","которой","котором","которому","которым","которыми","которых","которую",
  "что","чего","чему","чем","чём","кто","кого","кому","кем","ком","чей","чья","чьё","чьи","чьего","чьей"];
const GL_PREP: &[&str] = &["в","во","на","с","со","о","об","обо","к","ко","по","у","из","за","для","от","до","при","про","через","без","над","под","перед","между","из-за","из-под","около","после","ради"];
const GL_NOPREV: &[&str] = &["и","или","либо","а","но","да","не","ни","же","ли","бы","вот","только","лишь","именно","даже","ещё","уже","просто","особенно","тем","чем","так","потому","оттого","затем","того","тому","ну","хоть","хотя",
  "что","как","когда","если","чтобы","где","кто","однако","зато","будто","словно","раз","пока","причём","притом","это","всё","все","почти","ровно","точно"];
const GL_KAK_PREV: &[&str] = &["также","тогда","совсем","совершенно"];
const GL_KAK_NEXT: &[&str] = &["раз","можно","минимум","максимум","следует","нельзя","бы","никогда","всегда","обычно","правило","ни","нибудь","то"];
const GL_MW: &[&[&str]] = &[&["потому","что"],&["потому","как"],&["так","как"],&["так","что"],&["тогда","как"],&["для","того","чтобы"],&["с","тем","чтобы"],&["несмотря","на","то","что"],&["в","то","время","как"],
  &["после","того","как"],&["до","того","как"],&["перед","тем","как"],&["с","тех","пор","как"],&["прежде","чем"],&["вместо","того","чтобы"],&["в","случае","если"],&["при","условии","что"],&["из-за","того","что"],
  &["благодаря","тому","что"],&["оттого","что"],&["тем","более","что"],&["так","же","как"],&["то","есть"]];
const GL_INTRO1: &[&str] = &["конечно","наверное","наверно","кстати","например","во-первых","во-вторых","в-третьих","видимо","впрочем","вероятно","разумеется","безусловно","пожалуйста","по-моему","по-твоему","по-вашему","по-видимому","пожалуй","итак"];
const GL_INTRO2: &[[&str; 2]] = &[["к","сожалению"],["к","счастью"],["в","общем"],["честно","говоря"],["между","прочим"],["скорее","всего"],["в","принципе"],["кроме","того"],["как","правило"],["как","обычно"],["в","частности"]];
const GL_CONJ: &[&str] = &["и","а","но","или","да","ну","же","and","but","or"];
const GL_GREET: &[&str] = &["привет","приветик","приветствую","здравствуй","здравствуйте","здорово","ок","окей","ладно","hi","hello","hey","ok","okay","yes","yeah"];
const GL_GREET2: &[[&str; 2]] = &[["доброе","утро"],["добрый","день"],["добрый","вечер"],["доброй","ночи"],["good","morning"],["good","evening"],["good","afternoon"]];
const GL_DA_NEXT: &[&str] = &["ладно","нет","ну","уж","и","ещё","вот","так","же","ли","здравствует","будет","разве"];
const GL_BUT_NOPREV: &[&str] = &["and","or","not","nothing","anything","all","everything","everyone","nobody","last","but"];
const GL_Q_RU: &[&str] = &["как","что","где","когда","почему","зачем","кто","куда","откуда","сколько","отчего","чей","чья","чьё","чьи","который","которая","кого","кому","чего","чем","разве","неужели","доколе"];
const GL_Q_ADJ: &[&str] = &["какой","какая","какое","какие","каких","каким","какую","какого","какому","каком","какими"];
const GL_Q_VERB: &[&str] = &["можешь","можете","сможешь","сможете","хочешь","хотите","знаешь","знаете","помнишь","помните","будешь","будете","пойдёшь","пойдете","придёшь","придёте","понимаешь","понимаете","слышишь","слышите","видишь","видите"];
const GL_Q_ANY: &[&str] = &["разве","неужели"];
const GL_EXCL: &[&str] = &["хорошо","здорово","прекрасно","красиво","классно","круто","интересно","приятно","жаль","странно","плохо","ужасно","страшно","весело","грустно","обидно","удивительно","замечательно","чудесно","мило","же"];
const GL_PRON: &[&str] = &["ты","вы","а","он","она","оно","они","мы","и"];
const GL_Q_END: &[&str] = &["как","где","что","куда","когда","почему","зачем","сколько","кто","откуда"];
const GL_ROLE: &[&str] = &["работа","выступа","использ","рассматрива","восприн","извест","служ","подходит","годится","работу"];
const GL_PRON2: &[&str] = &["я","ты","вы","он","она","оно","они","мы"];
const GL_Q_EN: &[&str] = &["what","why","how","who","whom","whose","where","when","which"];
const GL_AUX_EN: &[&str] = &["is","are","am","was","were","do","does","did","can","could","will","would","should","shall","may","might","have","has","had","isn't","aren't","wasn't","weren't","don't","doesn't","didn't","can't","couldn't","won't","wouldn't","shouldn't","haven't","hasn't"];
const GL_SUBJ_EN: &[&str] = &["i","you","we","they","he","she","it","there","this","that","these","those","someone","somebody","anyone","anybody","everyone","everybody","your","my","his","her","their","our","its","u"];
const GL_LEAD: &[&str] = &["привет","приветик","здравствуй","здравствуйте","ну","а","и","слушай","слушайте","кстати","ладно","ок","окей","так","hi","hello","hey","so","and","but","ok","okay","well","oh"];
const GL_ABBR: &[&str] = &["etc","vs","ул","руб","тыс","млн","млрд","см","им","стр","рис","гл","др","пр","проф","акад","кв","корп","обл","тел","мин","сек","коп","доп","англ","рус","напр","jr","sr","dr","mr","mrs","ms","no"];

fn gl_tok(t: &[u16], n: i32, max: i32) -> Vec<GT> {
    let mut v = Vec::new(); let mut i = 0i32;
    while i < n && (v.len() as i32) < max {
        if !gl_wc(at(t, i)) { i += 1; continue; }
        let s = i;
        while i < n && (gl_wc(at(t, i)) || ((at(t, i) == c('-') || at(t, i) == c('\'') || at(t, i) == 0x2019) && i > s && i + 1 < n && gl_wc(at(t, i + 1)))) { i += 1; }
        let (mut a, mut b) = (s, i);
        while a > 0 && !gl_sp(at(t, a - 1)) && at(t, a - 1) != 10 && at(t, a - 1) != 13 { a -= 1; }
        while b < n && !gl_sp(at(t, b)) && at(t, b) != 10 && at(t, b) != 13 { b += 1; }
        let mut prot = false;
        for k in a..b { let ch = at(t, k);
            if "@/\\_#=<>{}[]|~$%^&*+".encode_utf16().any(|x| x == ch) { prot = true; }
            if ch == c('.') && k + 1 < b && gl_wc(at(t, k + 1)) && k > a && gl_wc(at(t, k - 1)) { prot = true; }
            if ch == c(':') && k + 1 < b && gl_wc(at(t, k + 1)) { prot = true; } }
        v.push(GT { s, e: i, prot });
    }
    v
}
fn gl_term_at(t: &[u16], n: i32, p: i32, tk: &[GT]) -> bool {
    let ch = at(t, p);
    if !(ch == c('.') || ch == c('!') || ch == c('?') || ch == 0x2026) { return false; }
    let nx = at(t, p + 1);
    if p + 1 < n && !gl_sp(nx) && nx != 10 && nx != 13 && nx != c('"') && nx != 0xBB && nx != c(')') && nx != c('.') && nx != c('!') && nx != c('?') { return false; }
    if ch == c('.') {
        if p + 1 < n && nx == c('.') { return false; }
        if p > 0 && at(t, p - 1) == c('.') { let mut q = p; while q > 0 && at(t, q - 1) == c('.') { q -= 1; } if p - q >= 2 { return false; } }
        for k in tk { if k.e == p { if k.prot { return false; } let len = k.e - k.s; if len <= 1 && is_letter(at(t, k.s)) { return false; } if gl_in(t, k, GL_ABBR) { return false; } if len == 2 && gl_isup(at(t, k.s)) && gl_islow(at(t, k.s + 1)) && is_lat(at(t, k.s)) { return false; } break; } }
    }
    if ch == 0x2026 { return false; }
    true
}
fn gl_ctx(t: &[u16], n: i32, s: i32, tk: &[GT]) -> i32 {
    let mut p = s - 1;
    while p >= 0 && { let x = at(t, p); gl_sp(x) || x == 0xAB || x == c('"') || x == c('(') || x == 0x201C || x == 0x201E || x == c('\'') } { p -= 1; }
    if p < 0 { return 2; }
    let x = at(t, p);
    if x == 10 || x == 13 { return 2; }
    if gl_term_at(t, n, p, tk) { return 2; }
    if x == c('-') || x == 0x2014 || x == 0x2013 { let mut q = p - 1; while q >= 0 && gl_sp(at(t, q)) { q -= 1; } if q < 0 || at(t, q) == 10 { return 2; } return 1; }
    if x == c(',') || x == c(';') || x == c(':') || x == c('(') || x == c('.') || x == c('!') || x == c('?') || x == 0x2026 || x == c(')') || x == c('"') || x == 0xBB { return 1; }
    0
}
fn gl_gap_sp(t: &[u16], a: i32, b: i32) -> bool { if b <= a { return false; } (a..b).all(|i| gl_sp(at(t, i))) }

fn gl_spacing(s: &[u16], cnt: &mut i32) -> WS {
    let mut o: WS = Vec::new(); let n = s.len() as i32; let mut i = 0i32;
    let last = |o: &WS| o.last().copied().unwrap_or(0);
    while i < n {
        let ch = at(s, i);
        if ch == 32 || ch == 9 {
            let mut j = i; while j < n && (at(s, j) == 32 || at(s, j) == 9) { j += 1; }
            let nx = if j < n { at(s, j) } else { 0 }; let ls = o.is_empty() || last(&o) == 10;
            if nx == 0 || nx == 10 || nx == 13 { i = j; continue; }
            if ls { while i < j { o.push(at(s, i)); i += 1; } i = j; continue; }
            if (nx == c(',') || nx == c('.') || nx == c('!') || nx == c('?') || nx == c(';')) && !o.is_empty() && gl_wc(last(&o)) && !(nx == c('.') && j + 1 < n && (at(s, j + 1) == c('.') || gl_wc(at(s, j + 1)))) && !(j + 1 < n && at(s, j + 1) == nx) && !(nx != c(',') && nx != c(';') && j + 1 < n && gl_wc(at(s, j + 1))) { *cnt += 1; i = j; continue; }
            if nx == c('-') && j + 1 < n && at(s, j + 1) == 32 && !o.is_empty() && gl_wc(last(&o)) && j + 2 < n && gl_wc(at(s, j + 2)) { o.push(32); o.push(0x2014); *cnt += 1; i = j + 1; continue; }
            if j - i > 1 { o.push(32); i = j; continue; }
            o.push(ch); i += 1; continue;
        }
        o.push(ch);
        if (ch == c(',') || ch == c(';')) && o.len() >= 2 && i + 1 < n && is_letter(o[o.len() - 2]) && is_letter(at(s, i + 1)) {
            let mut a = i; while a > 0 && !gl_sp(at(s, a - 1)) && at(s, a - 1) != 10 { a -= 1; } let mut b = i; while b < n && !gl_sp(at(s, b)) && at(s, b) != 10 { b += 1; }
            let mut code = false; for k in a..b { let x = at(s, k); if x == c('/') || x == c('@') || x == c('=') || x == c('(') || x == c('_') || x == c('.') { code = true; } }
            if !code { o.push(32); *cnt += 1; }
        } else if (ch == c('.') || ch == c('!') || ch == c('?')) && i >= 2 && i + 2 < n && gl_islow(at(s, i - 1)) && gl_islow(at(s, i - 2)) && gl_isup(at(s, i + 1)) && gl_islow(at(s, i + 2)) {
            let mut b = i + 1; let mut code = false; while b < n && !gl_sp(at(s, b)) && at(s, b) != 10 { let x = at(s, b); if x == c('/') || x == c('@') || x == c('.') || x == c('=') || x == c('_') { code = true; } b += 1; }
            let mut a = i; while a > 0 && !gl_sp(at(s, a - 1)) && at(s, a - 1) != 10 { let x = at(s, a - 1); if x == c('/') || x == c('@') || x == c('.') || x == c('_') { code = true; } a -= 1; }
            if !code { o.push(32); *cnt += 1; }
        } else if (ch == c('.') || ch == c('!') || ch == c('?')) && i >= 3 && i + 3 < n && is_cyr(at(s, i - 1)) && is_cyr(at(s, i - 2)) && is_cyr(at(s, i - 3)) && is_cyr(at(s, i + 1)) && is_cyr(at(s, i + 2)) && is_cyr(at(s, i + 3)) {
            let mut a = i; while a > 0 && is_cyr(at(s, a - 1)) { a -= 1; } let mut ok = a == 0 || gl_sp(at(s, a - 1)) || at(s, a - 1) == 10 || at(s, a - 1) == c('(') || at(s, a - 1) == c(',');
            let mut b = i + 1; while b < n && is_cyr(at(s, b)) { b += 1; }
            if b < n { let x = at(s, b); if !(gl_sp(x) || x == 10 || x == c(',') || x == c('.') || x == c('!') || x == c('?') || x == c(':') || x == c(';')) { ok = false; } }
            if ok { o.push(32); *cnt += 1; }
        }
        i += 1;
    }
    o
}
fn gl_bullet(t: &[u16], ls: i32, le: i32) -> bool {
    let mut p = ls; while p < le && gl_sp(at(t, p)) { p += 1; }
    if p >= le { return false; }
    let ch = at(t, p);
    if ch == c('-') || ch == 0x2014 || ch == 0x2013 || ch == 0x2022 || ch == c('*') || ch == 0xB7 || ch == c('>') || ch == 0x2023 || ch == 0x25CF { return true; }
    if (48..=57).contains(&ch) { while p < le && (48..=57).contains(&at(t, p)) { p += 1; } if p < le && (at(t, p) == c('.') || at(t, p) == c(')')) { return true; } }
    false
}
fn gl_is_cont(t: &[u16], ls: i32, prev_ls: i32, prev_le: i32) -> bool {
    if prev_ls < 0 { return false; }
    let mut q = prev_le - 1; while q >= prev_ls && gl_sp(at(t, q)) { q -= 1; }
    if q < prev_ls { return false; }
    if prev_le - prev_ls < 70 { return false; }
    if !(gl_wc(at(t, q)) || at(t, q) == c(',') || at(t, q) == c('-')) { return false; }
    let mut p = ls; while at(t, p) != 0 && gl_sp(at(t, p)) { p += 1; }
    gl_islow(at(t, p))
}
fn gl_terminal(s: &[u16], cnt: &mut i32) -> WS {
    let n = s.len() as i32; let tk = gl_tok(s, n, n / 2 + 4); let nt = tk.len() as i32;
    let mut add = vec![0u16; (n + 1) as usize];
    let mut ls = 0i32;
    while ls <= n {
        let mut le = ls; while le < n && at(s, le) != 10 { le += 1; }
        let mut line_end = le; if line_end > ls && at(s, line_end - 1) == 13 { line_end -= 1; }
        let mut q = line_end - 1; while q >= ls && gl_sp(at(s, q)) { q -= 1; }
        if q >= ls && gl_wc(at(s, q)) && !gl_bullet(s, ls, line_end) {
            let mut cont = false; if le < n { let nl = le + 1; if gl_is_cont(s, nl, ls, line_end) { cont = true; } }
            let mut ss = ls; for p in ls..q { if gl_term_at(s, n, p, &tk) { ss = p + 1; } }
            let (mut k0, mut k1) = (-1i32, -1i32); for k in 0..nt { let t = tk[k as usize]; if t.s >= ss && t.e <= q + 1 { if k0 < 0 { k0 = k; } k1 = k; } }
            if !cont && k0 >= 0 && !tk[k1 as usize].prot && tk[k1 as usize].e == q + 1 {
                let tt = |k: i32| &tk[k as usize];
                let nw = k1 - k0 + 1; let mut k = k0;
                loop { if k < k1 && gl_in(s, tt(k), GL_LEAD) { k += 1; continue; } let mut g2 = false; for g in GL_GREET2 { if k + 1 < k1 && gl_eq(s, tt(k), g[0]) && gl_eq(s, tt(k + 1), g[1]) { g2 = true; } } if g2 { k += 2; continue; } break; }
                let mut comma = false; for p in tt(k).s..=q { let x = at(s, p); if x == c(',') || x == c(';') || x == c(':') || x == 0x2014 { comma = true; } }
                let rest = k1 - k + 1; let mut isq = false;
                if gl_in(s, tt(k), GL_Q_RU) && !comma { isq = true; }
                if gl_in(s, tt(k), GL_Q_ADJ) && !comma && rest >= 3 { isq = true; }
                if gl_in(s, tt(k), GL_Q_VERB) && !comma && rest >= 2 { isq = true; }
                if rest >= 2 && gl_eq(s, tt(k + 1), "ли") && !comma && !gl_eq(s, tt(k), "вряд") && !gl_eq(s, tt(k), "едва") { isq = true; }
                if isq && gl_eq(s, tt(k), "как") && rest >= 2 && gl_in(s, tt(k + 1), GL_EXCL) { isq = false; }
                if !isq && !comma && nw <= 4 && nw >= 2 && gl_in(s, tt(k0), GL_PRON) && gl_in(s, tt(k1), GL_Q_END) { isq = true; }
                for j in k0..=k1 { if gl_in(s, tt(j), GL_Q_ANY) { isq = true; } }
                if gl_in(s, tt(k), GL_Q_EN) && !comma && !(rest >= 2 && (gl_eq(s, tt(k + 1), "a") || gl_eq(s, tt(k + 1), "an"))) { isq = true; }
                if gl_in(s, tt(k), GL_AUX_EN) && rest >= 2 && gl_in(s, tt(k + 1), GL_SUBJ_EN) && !comma { isq = true; }
                let mut greet = (k0..=k1).all(|j| gl_in(s, tt(j), GL_GREET));
                if nw == 2 && !greet { for g in GL_GREET2 { if gl_eq(s, tt(k0), g[0]) && gl_eq(s, tt(k0 + 1), g[1]) { greet = true; } } }
                if isq { add[(q + 1) as usize] = c('?'); *cnt += 1; } else if nw >= 3 && !greet { add[(q + 1) as usize] = c('.'); *cnt += 1; }
            }
        }
        ls = le + 1;
    }
    let mut o = WS::new();
    for i in 0..=n { if add[i as usize] != 0 { o.push(add[i as usize]); } if i < n { o.push(s[i as usize]); } }
    o
}
fn gl_commas(s: &[u16], cnt: &mut i32) -> WS {
    let n = s.len() as i32; let tk = gl_tok(s, n, n / 2 + 4); let nt = tk.len() as i32;
    let mut ins = vec![false; (n + 2) as usize]; let mut blk = vec![false; (nt + 2) as usize];
    let tt = |k: i32| &tk[k as usize];
    let mut kn = 0i32;
    while kn < nt {
        let k = kn; kn += 1; // C: for(k..) with `k=last` jumps via kn
        let tkk = tt(k);
        if tkk.prot { continue; }
        let cyr = is_cyr(at(s, tkk.s));
        let ctx = gl_ctx(s, n, tkk.s, &tk);
        if cyr {
            for mw in GL_MW { let l = mw.len() as i32; if k + l > nt { continue; } let mut ok = true;
                for j in 0..l { if !ok { break; } if !gl_eq(s, tt(k + j), mw[j as usize]) { ok = false; } if j > 0 && !gl_gap_sp(s, tt(k + j - 1).e, tt(k + j).s) { ok = false; } }
                if !ok { continue; }
                for j in 1..l { blk[(k + j) as usize] = true; }
                if ctx == 0 && k > 0 && !blk[k as usize] && gl_gap_sp(s, tt(k - 1).e, tkk.s) && !gl_in(s, tt(k - 1), GL_CONJ) && !gl_in(s, tt(k - 1), GL_NOPREV) && !gl_in(s, tt(k - 1), GL_PREP) { ins[tt(k - 1).e as usize] = true; }
                break; }
        }
        if blk[k as usize] { continue; }
        if ctx == 2 && k + 1 < nt && gl_gap_sp(s, tkk.e, tt(k + 1).s) {
            let mut g = gl_in(s, tkk, GL_GREET);
            if gl_eq(s, tkk, "да") && cyr && !gl_in(s, tt(k + 1), GL_DA_NEXT) { g = true; }
            if g && (gl_eq(s, tkk, "ладно") || gl_eq(s, tkk, "ок") || gl_eq(s, tkk, "ok")) && gl_in(s, tt(k + 1), GL_CONJ) { g = false; }
            if g { ins[tkk.e as usize] = true; continue; }
            for g2 in GL_GREET2 { if k + 2 < nt && gl_eq(s, tkk, g2[0]) && gl_eq(s, tt(k + 1), g2[1]) && gl_gap_sp(s, tkk.e, tt(k + 1).s) && gl_gap_sp(s, tt(k + 1).e, tt(k + 2).s) { ins[tt(k + 1).e as usize] = true; blk[(k + 1) as usize] = true; } }
            if blk[(k + 1) as usize] { continue; }
        }
        if !cyr {
            if gl_eq(s, tkk, "but") && ctx == 0 && k > 0 && gl_gap_sp(s, tt(k - 1).e, tkk.s) && !gl_in(s, tt(k - 1), GL_BUT_NOPREV) && k + 1 < nt { ins[tt(k - 1).e as usize] = true; }
            continue;
        }
        {
            let mut l = 0;
            if gl_in(s, tkk, GL_INTRO1) { l = 1; } else { for q2 in GL_INTRO2 { if k + 1 < nt && gl_eq(s, tkk, q2[0]) && gl_eq(s, tt(k + 1), q2[1]) && gl_gap_sp(s, tkk.e, tt(k + 1).s) { l = 2; break; } } }
            if l > 0 {
                let last = k + l - 1;
                if ctx == 0 && k > 0 && gl_gap_sp(s, tt(k - 1).e, tkk.s) && !gl_in(s, tt(k - 1), GL_CONJ) && !gl_eq(s, tt(k - 1), "ну") { ins[tt(k - 1).e as usize] = true; }
                if last + 1 < nt && gl_gap_sp(s, tt(last).e, tt(last + 1).s) && !(gl_eq(s, tkk, "пожалуйста") && ctx == 0 && gl_in(s, tt(last + 1), GL_CONJ)) { ins[tt(last).e as usize] = true; }
                for j in k + 1..=last { blk[j as usize] = true; }
                kn = last + 1;
                continue;
            }
        }
        if ctx != 0 || k == 0 { continue; }
        if !gl_in(s, tkk, GL_SUB) { continue; }
        if !gl_gap_sp(s, tt(k - 1).e, tkk.s) { continue; }
        if gl_eq(s, tkk, "как") {
            if gl_in(s, tt(k - 1), GL_KAK_PREV) { continue; }
            let mut role = false; for r in GL_ROLE { let wv = w(r); let pk = tt(k - 1); let mut i = 0usize; while i < wv.len() && pk.s + (i as i32) < pk.e && gl_lw(at(s, pk.s + i as i32)) == gl_lw(wv[i]) { i += 1; } if i == wv.len() { role = true; } }
            if role { continue; }
            if k + 1 < nt && gl_in(s, tt(k + 1), GL_KAK_NEXT) { continue; }
            if k + 1 >= nt { continue; }
        }
        if (gl_eq(s, tkk, "а") || gl_eq(s, tkk, "но") || gl_eq(s, tkk, "однако") || gl_eq(s, tkk, "зато")) && k + 1 >= nt { continue; }
        if gl_in(s, tt(k - 1), GL_PREP) {
            if !gl_in(s, tkk, GL_REL) { continue; }
            if k - 2 < 0 || !gl_gap_sp(s, tt(k - 2).e, tt(k - 1).s) { continue; }
            if gl_ctx(s, n, tt(k - 1).s, &tk) != 0 { continue; }
            if gl_in(s, tt(k - 2), GL_NOPREV) || gl_in(s, tt(k - 2), GL_PREP) { continue; }
            ins[tt(k - 2).e as usize] = true; continue;
        }
        if gl_in(s, tt(k - 1), GL_NOPREV) { continue; }
        if gl_eq(s, tt(k - 1), "то") && k >= 2 && (gl_eq(s, tt(k - 2), "не") || gl_eq(s, tt(k - 2), "а") || gl_eq(s, tt(k - 2), "и")) { continue; }
        { let mut lastw = true; if k + 1 < nt { lastw = false; for i in tkk.e..tt(k + 1).s { let x = at(s, i); if x == c('?') || x == c('!') || x == c('.') || x == 10 { lastw = true; } } }
          if lastw && gl_in(s, tt(k - 1), GL_PRON2) { continue; } }
        if ["чем", "чего", "кого", "кому", "кем", "чему", "чём"].iter().any(|x| gl_eq(s, tkk, x)) && k + 1 >= nt { continue; }
        ins[tt(k - 1).e as usize] = true;
    }
    let mut o = WS::new();
    for i in 0..=n { if ins[i as usize] && i > 0 && gl_wc(at(s, i - 1)) { o.push(c(',')); *cnt += 1; } if i < n { o.push(s[i as usize]); } }
    o
}
fn gl_caps(s: &[u16], cnt: &mut i32) -> WS {
    let n = s.len() as i32; let mut r = s.to_vec(); let tk = gl_tok(s, n, n / 2 + 4); let nt = tk.len() as i32;
    let mut cont = vec![false; (n + 2) as usize];
    { let (mut ls, mut pls, mut ple) = (0i32, -1i32, -1i32); while ls <= n { let mut le = ls; while le < n && at(s, le) != 10 { le += 1; } if gl_is_cont(s, ls, pls, ple) { cont[ls as usize] = true; } pls = ls; ple = le; ls = le + 1; } }
    for k in 0..nt {
        let t = tk[k as usize];
        if t.prot { continue; }
        let ch = at(s, t.s);
        let lat = (k > 0 && is_lat(at(s, tk[(k - 1) as usize].s))) || (k + 1 < nt && is_lat(at(s, tk[(k + 1) as usize].s))) || nt == 1;
        if lat && (gl_eq(s, &t, "i") || ((t.e - t.s) >= 3 && ch == c('i') && (at(s, t.s + 1) == c('\'') || at(s, t.s + 1) == 0x2019))) { if ch == c('i') { r[t.s as usize] = c('I'); *cnt += 1; } continue; }
        if !gl_islow(ch) { continue; }
        let inner = (t.s + 1..t.e).any(|i| gl_isup(at(s, i)) || (48..=57).contains(&at(s, i)));
        if inner { continue; }
        if t.e < n && at(s, t.e) == c(')') { continue; }
        let mut p = t.s - 1; while p >= 0 && { let x = at(s, p); gl_sp(x) || x == 0xAB || x == c('"') || x == c('(') || x == 0x201C || x == 0x201E } { p -= 1; }
        let c2 = p >= 0 && at(s, p) == 10 && cont[(p + 1) as usize];
        if p < 0 || (at(s, p) == 10 && !c2) || gl_term_at(s, n, p, &tk) { r[t.s as usize] = up(ch); *cnt += 1; }
    }
    r
}
pub fn grammar_local(s: &[u16], nfix: Option<&mut i32>) -> WS {
    let mut cnt = 0;
    let a = gl_spacing(s, &mut cnt); let b = gl_terminal(&a, &mut cnt); let d = gl_commas(&b, &mut cnt); let e = gl_caps(&d, &mut cnt);
    if let Some(n) = nfix { *n = cnt; }
    e
}
