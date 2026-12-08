// ---- q5.c: calculator ----  (gCalc holds the expression, gCalcN == gCalc.len())

pub fn c_isop(c: u16) -> bool { c == '+' as u16 || c == '-' as u16 || c == 0x2212 || c == 0xD7 || c == 0xF7 || c == '*' as u16 || c == '/' as u16 }
struct CP<'a> { s: &'a [u16], p: usize, err: i32, pct: bool }
impl CP<'_> { fn c(&self) -> u16 { self.s.get(self.p).copied().unwrap_or(0) } fn ws(&mut self) { while self.c() == 32 { self.p += 1; } } }
fn c_prim(c: &mut CP) -> f64 {
    c.ws();
    if c.c() == '(' as u16 { c.p += 1; let v = c_expr(c); c.ws(); if c.c() == ')' as u16 { c.p += 1; } return v; }
    let mut v = 0.0f64; let mut any = false;
    while (48..=57).contains(&c.c()) { v = v * 10.0 + (c.c() - 48) as f64; c.p += 1; any = true; }
    if c.c() == '.' as u16 || c.c() == ',' as u16 { c.p += 1; let mut f = 0.1; while (48..=57).contains(&c.c()) { v += (c.c() - 48) as f64 * f; f /= 10.0; c.p += 1; any = true; } }
    if !any { c.err = 1; }
    v
}
fn c_fact(c: &mut CP) -> f64 {
    c.ws();
    if c.c() == '-' as u16 || c.c() == 0x2212 { c.p += 1; return -c_fact(c); }
    if c.c() == '+' as u16 { c.p += 1; return c_fact(c); }
    let mut v = c_prim(c); c.ws();
    while c.c() == '%' as u16 { v /= 100.0; c.p += 1; c.ws(); c.pct = true; }
    v
}
fn c_term(c: &mut CP) -> f64 {
    c.pct = false; let mut v = c_fact(c);
    loop { c.ws(); let o = c.c(); if o == 0xD7 || o == '*' as u16 { c.p += 1; c.pct = false; v *= c_fact(c); c.pct = false; } else if o == 0xF7 || o == '/' as u16 { c.p += 1; c.pct = false; let d = c_fact(c); c.pct = false; if d == 0.0 { c.err = 2; } else { v /= d; } } else { break; } }
    v
}
fn c_expr(c: &mut CP) -> f64 {
    let mut v = c_term(c);
    loop { c.ws(); let o = c.c(); if o == '+' as u16 { c.p += 1; let t = c_term(c); v += if c.pct { v * t } else { t }; } else if o == '-' as u16 || o == 0x2212 { c.p += 1; let t = c_term(c); v -= if c.pct { v * t } else { t }; } else { break; } }
    v
}
pub fn calc_eval(s: &[u16], out: &mut f64) -> i32 {
    let s = cut0(s); let mut tmp: Vec<u16> = s[..s.len().min(127)].to_vec();
    while let Some(&l) = tmp.last() { if c_isop(l) || l == '(' as u16 { tmp.pop(); } else { break; } }
    if tmp.is_empty() { return 0; }
    let mut open = 0; for &c in &tmp { if c == '(' as u16 { open += 1; } else if c == ')' as u16 { open -= 1; } }
    while open > 0 && tmp.len() < 126 { tmp.push(')' as u16); open -= 1; }
    let mut c = CP { s: &tmp, p: 0, err: 0, pct: false }; let v = c_expr(&mut c); c.ws();
    if c.err != 0 || c.c() != 0 { return if c.err == 2 { -1 } else { 0 }; }
    if v.is_nan() || v.is_infinite() { return -1; }
    *out = v; 1
}
pub fn calc_fmt(v: f64, n: usize) -> WS {
    if v.abs() < 1e15 && (v - (v as i64) as f64).abs() < 1e-9 { let iv = v as i64; let raw = w(&iv.unsigned_abs().to_string());
        let l = raw.len(); let mut o = WS::new(); if iv < 0 { o.push('-' as u16); } for i in 0..l { if o.len() >= n - 2 { break; } if i != 0 && (l - i) % 3 == 0 { o.push(0xA0); } o.push(raw[i]); } return o; }
    let b: WS = cf!("%.10g", v).into_iter().map(|c| if c == '.' as u16 { ',' as u16 } else { c }).collect(); wcap(&b, n)
}
pub unsafe fn calc_press(k: u16) {
    let mut k = k; let mut n = gCalc.len();
    if k == 'C' as u16 { gCalc.clear(); gCalcN = 0; gCalcJust = 0; return; }
    if k == 8 { if gCalcJust != 0 { gCalc.clear(); } else if n > 0 { gCalc.pop(); } gCalcN = gCalc.len() as i32; gCalcJust = 0; return; }
    if k == '=' as u16 { let mut v = 0.0; if !gCalc.is_empty() && calc_eval(&gCalc, &mut v) == 1 { let r = calc_fmt(v, 64);
            if gNCalcHist == 6 { gCalcHist.remove(0); gNCalcHist -= 1; }
            gCalcHist.push(wcap(&cf!("%ls = %ls", &gCalc, &r), 128)); gNCalcHist += 1;
            gCalc = r.iter().copied().filter(|&c| c != 0xA0).take(120).collect(); gCalcN = gCalc.len() as i32; gCalcJust = 1; } return; }
    if k == 0xB1 { let mut i = n; while i > 0 && ((48..=57).contains(&gCalc[i - 1]) || gCalc[i - 1] == ',' as u16 || gCalc[i - 1] == '.' as u16) { i -= 1; }
        if i > 0 && (gCalc[i - 1] == '-' as u16 || gCalc[i - 1] == 0x2212) && (i == 1 || c_isop(gCalc[i - 2]) || gCalc[i - 2] == '(' as u16) { gCalc.remove(i - 1); }
        else if n < 120 { gCalc.insert(i, '-' as u16); }
        gCalcN = gCalc.len() as i32; gCalcJust = 0; return; }
    if k == '*' as u16 { k = 0xD7; } if k == '/' as u16 { k = 0xF7; } if k == '-' as u16 { k = 0x2212; } if k == '.' as u16 { k = ',' as u16; }
    let isnum = (48..=57).contains(&k) || k == ',' as u16 || k == '(' as u16;
    if gCalcJust != 0 && isnum { gCalc.clear(); n = 0; }
    gCalcJust = 0;
    if c_isop(k) { if n == 0 && k != 0x2212 { gCalcN = gCalc.len() as i32; return; } if n > 0 && c_isop(gCalc[n - 1]) { gCalc[n - 1] = k; gCalcN = gCalc.len() as i32; return; } }
    if k == ',' as u16 { let mut i = n; while i > 0 && (48..=57).contains(&gCalc[i - 1]) { i -= 1; } if i > 0 && gCalc[i - 1] == ',' as u16 { gCalcN = gCalc.len() as i32; return; } if i == n && gCalc.len() < 120 { gCalc.push('0' as u16); } }
    if gCalc.len() < 120 { gCalc.push(k); }
    gCalcN = gCalc.len() as i32;
}
