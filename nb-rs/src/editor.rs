//! Text fields for the panel (a layered window cannot host Windows edit controls): text, caret, selection,
//! keyboard and clipboard. Drawing and hit testing use DirectWrite text layouts, so the caret sits exactly between letters.

use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Default, Clone)]
pub struct Editor {
    pub text: Vec<u16>,
    pub cur: usize,
    pub anc: usize,
    pub multi: bool,
    pub changed: bool,
}

pub enum KeyResult { None, Changed, Enter, Escape }

impl Editor {
    pub fn new(multi: bool) -> Self { Editor { multi, ..Default::default() } }
    pub fn string(&self) -> String { String::from_utf16_lossy(&self.text) }
    pub fn set(&mut self, s: &str) { self.text = s.encode_utf16().collect(); self.cur = self.text.len(); self.anc = self.cur; self.changed = true; }
    fn sel(&self) -> (usize, usize) { (self.cur.min(self.anc), self.cur.max(self.anc)) }
    pub fn selection(&self) -> Option<(usize, usize)> { let (a, b) = self.sel(); (a != b).then_some((a, b)) }
    fn del_sel(&mut self) -> bool { let (a, b) = self.sel(); if a == b { return false; } self.text.drain(a..b); self.cur = a; self.anc = a; true }
    pub fn insert(&mut self, s: &[u16]) {
        self.del_sel();
        let s: Vec<u16> = if self.multi { s.iter().copied().filter(|&c| c != '\r' as u16).collect() } else { s.iter().map(|&c| if c == '\n' as u16 || c == '\r' as u16 { ' ' as u16 } else { c }).collect() };
        for (i, c) in s.iter().enumerate() { self.text.insert(self.cur + i, *c); }
        self.cur += s.len(); self.anc = self.cur; self.changed = true;
    }
    fn word_left(&self, mut i: usize) -> usize { while i > 0 && self.text[i - 1] == ' ' as u16 { i -= 1; } while i > 0 && self.text[i - 1] != ' ' as u16 && self.text[i - 1] != '\n' as u16 { i -= 1; } i }
    fn word_right(&self, mut i: usize) -> usize { let n = self.text.len(); while i < n && self.text[i] != ' ' as u16 && self.text[i] != '\n' as u16 { i += 1; } while i < n && self.text[i] == ' ' as u16 { i += 1; } i }

    pub fn char(&mut self, ch: u16) -> KeyResult {
        match ch {
            8 => { if !self.del_sel() && self.cur > 0 { self.cur -= 1; self.text.remove(self.cur); self.anc = self.cur; } self.changed = true; KeyResult::Changed }
            13 => if self.multi { self.insert(&['\n' as u16]); KeyResult::Changed } else { KeyResult::Enter },
            27 => KeyResult::Escape,
            c if c >= 32 => { self.insert(&[c]); KeyResult::Changed }
            _ => KeyResult::None,
        }
    }

    pub fn key(&mut self, vk: u16) -> KeyResult {
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        let n = self.text.len();
        let mv = |e: &mut Editor, to: usize| { e.cur = to.min(n); if !shift { e.anc = e.cur; } };
        match VIRTUAL_KEY(vk) {
            VK_LEFT => { let t = if ctrl { self.word_left(self.cur) } else { self.cur.saturating_sub(1) }; mv(self, t); }
            VK_RIGHT => { let t = if ctrl { self.word_right(self.cur) } else { self.cur + 1 }; mv(self, t); }
            VK_HOME => { let mut i = self.cur; while i > 0 && self.text[i - 1] != '\n' as u16 { i -= 1; } mv(self, if ctrl { 0 } else { i }); }
            VK_END => { let mut i = self.cur; while i < n && self.text[i] != '\n' as u16 { i += 1; } mv(self, if ctrl { n } else { i }); }
            VK_DELETE => { if !self.del_sel() && self.cur < n { self.text.remove(self.cur); } self.changed = true; return KeyResult::Changed; }
            k if ctrl && k == VK_A => { self.anc = 0; self.cur = n; }
            k if ctrl && (k == VK_C || k == VK_X) => {
                if let Some((a, b)) = self.selection() { crate::clip::set_text(&String::from_utf16_lossy(&self.text[a..b])); if k == VK_X { self.del_sel(); self.changed = true; return KeyResult::Changed; } }
            }
            k if ctrl && k == VK_V => { if let Some(s) = crate::clip::get_text() { let w: Vec<u16> = s.encode_utf16().collect(); self.insert(&w); return KeyResult::Changed; } }
            _ => return KeyResult::None,
        }
        KeyResult::None
    }
}
