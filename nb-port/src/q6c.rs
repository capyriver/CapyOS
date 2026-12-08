// ---- q6.c (2/3): tab contents: translate, windows, clipboard, record, calculator, notes ----

#[cfg(feature = "pro")] pub unsafe fn tab_tr() {
    { const FAV: [i32; 8] = [0, 1, 2, 3, 4, 5, 6, 11]; let mut x = 24.0f32; let mut in_fav = false;
      for &i in FAV.iter() { let w = if i == 0 { 54.0 } else { 44.0 }; chip(ID_LANG0 + i, x, 124.0, w, 26.0, ui_lookup(LANGN[i as usize]), (gLang == i && gLangGrid == 0) as i32); x += w + 4.0; if i == gLang { in_fav = true; } }
      if !in_fav { chip(ID_LANG0 + gLang, x, 124.0, 44.0, 26.0, LANGN[gLang as usize], (gLangGrid == 0) as i32); x += 48.0; }
      chip(ID_LANG_MORE, x, 124.0, 96.0, 26.0, if gLangGrid != 0 { WL("Close", "Закрыть", "关闭") } else { WL("More…", "Ещё…", "更多…") }, gLangGrid); }
    if gLangGrid != 0 {
        fill_rr(24.0, 158.0, 672.0, 268.0, 18.0, C_CARD); stroke_rr(24.5, 158.5, 671.0, 267.0, 18.0, 0x14FFFFFF, 1.0);
        for i in 1..NLANG { let k = i - 1; let x = 34.0 + (k % 6) as f32 * 110.5; let y = 168.0 + (k / 6) as f32 * 36.5; let (w, h) = (104.0f32, 32.0f32); let id = ID_LANG0 + i; reg(id, x, y, w, h); let t = hv(id); let sel = gLang == i;
            fill_rr(x, y, w, h, 10.0, if sel { lerpc(C_CARD2, gAcc, 0.35) } else { lerpc(C_CARD, C_CARD2, t) }); if sel { stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 10.0, acc_a(0xC0), 1.0); }
            txt(LANGN[i as usize], x + 8.0, y, 26.0, h, 10.5, 1, if sel { C_TXT } else { C_TXT3 }, 0, 1, 1);
            let ln = LANGN[i as usize]; let st = if ln == "ZH" { 5 } else if ln == "JA" { 6 } else if ln == "KO" { 7 } else { 0 }; txt(LANGNN[i as usize], x + 34.0, y, w - 38.0, h, 11.5, st, C_TXT, 0, 1, 1); }
        return;
    }
    if !gTrLang.is_empty() && gTrOut.is_some() { let tl = if gLang != 0 { LANGC[gLang as usize] } else if logic::cyr_ratio_pct(&edTr.b) > 50 { "en" } else { "ru" };
        let mut b = wcap(&cf!("%ls → %hs", &gTrLang, tl), 48); b.push(0); CharUpperW(b.as_mut_ptr()); b.pop(); txt(&b, 600.0, 124.0, 96.0, 26.0, 11.5, 1, C_TXT2, 2, 1, 1); }
    let sug = gSpFix.is_some() && gSpN > 0;
    ed_draw(addr_of_mut!(edTr), ID_TR_IN, 24.0, 158.0, 330.0, 214.0, UI(52), 15.0);
    if sug {
        let sy = 158.0 + 214.0 - 44.0; let hot = reg(ID_TR_FIX, 32.0, sy, 314.0, 36.0);
        fill_rr(32.0, sy, 314.0, 36.0, 12.0, if hot { C_CARD3 } else { C_CARD2 });
        circle(50.0, sy + 18.0, 9.0, C_GREEN); ic_check(50.0, sy + 18.0, 9.0, 0xFF000000);
        let pv: WS = gSpFix.as_ref().unwrap().iter().take(190).map(|&c| if c == 10 { 32 } else { c }).collect();
        let lb = wcap(&cf!(if gSpN == 1 { UI(53) } else { UI(54) }, gSpN), 48);
        txt(&lb, 66.0, sy + 2.0, 272.0, 17.0, 11.0, 1, C_GREEN, 0, 1, 1);
        txt(&pv, 66.0, sy + 17.0, 272.0, 17.0, 11.5, 0, C_TXT, 0, 1, 1);
    } else if gSpLoading != 0 && edTr.n() != 0 { spinner(338.0, 360.0, 5.0, C_TXT3); }
    else if gSpChecked != 0 && edTr.n() != 0 { circle(42.0, 360.0, 3.0, C_GREEN); txt(UI(55), 50.0, 352.0, 120.0, 16.0, 11.5, 0, C_TXT3, 0, 1, 1); }
    fill_rr(366.0, 158.0, 330.0, 214.0, 16.0, C_CARD);
    if gTrLoading != 0 { shimmer(382.0, 174.0, 298.0); }
    else if gTrOut.as_ref().map(|o| !o.is_empty()).unwrap_or(false) { let st = save_g(); clip_rect(380.0, 168.0, 302.0, 196.0); txt(gTrOut.as_ref().unwrap(), 382.0, 171.0, 298.0, 192.0, 15.0, 0, C_TXT, 0, 0, 0); rest_g(st); }
    else { txt(UI(0), 382.0, 171.0, 298.0, 192.0, 15.0, 0, C_TXT3, 0, 0, 0); }
    button(ID_TR_PASTE, 24.0, 382.0, 100.0, 34.0, UI(56), 0);
    button(ID_TR_CLEAR, 130.0, 382.0, 100.0, 34.0, UI(57), 0);
    button(ID_TR_SWAP, 236.0, 382.0, 50.0, 34.0, "", 0); line(250.0, 394.0, 272.0, 394.0, C_TXT, 1.6); line(267.0, 390.0, 272.0, 394.0, C_TXT, 1.6); line(267.0, 398.0, 272.0, 394.0, C_TXT, 1.6); line(272.0, 404.0, 250.0, 404.0, C_TXT, 1.6); line(255.0, 400.0, 250.0, 404.0, C_TXT, 1.6); line(255.0, 408.0, 250.0, 404.0, C_TXT, 1.6);
    txt(UI(58), 296.0, 382.0, 264.0, 34.0, 11.5, 0, C_TXT3, 0, 1, 0);
    button(ID_TR_COPY, 566.0, 382.0, 130.0, 34.0, UI(59), 1);
}
#[cfg(feature = "pro")] pub unsafe fn tab_win() {
    if gNWin == 0 { txt(UI(60), 24.0, 124.0, 672.0, 296.0, 14.0, 0, C_TXT3, 1, 1, 0); return; }
    let rows = (gNWin + 3) / 4;
    for i in 0..gNWin {
        let r = i / 4 - gScrollWin; let c = i % 4; if r < 0 || r > 3 { continue; }
        let (x, y, w, h) = (24.0 + c as f32 * 170.0, 124.0 + r as f32 * 76.0, 162.0f32, 68.0f32);
        let hot = reg(ID_WIN0 + i, x, y, w, h) | (gHot == ID_WINX0 + i);
        fill_rr(x, y, w, h, 16.0, if hot { C_CARD2 } else { C_CARD });
        let it = &gWins[i as usize];
        if !it.icon.is_null() { GdipSetInterpolationMode(G, InterpolationModeHighQualityBicubic); GdipDrawImageRect(G, it.icon as *mut GpImage, x + 12.0, y + 19.0, 30.0, 30.0); }
        else { fill_rr(x + 12.0, y + 19.0, 30.0, 30.0, 9.0, C_CARD3); let l: WS = it.title.iter().take(1).copied().collect(); txt(&l, x + 12.0, y + 19.0, 30.0, 30.0, 14.0, 1, C_TXT, 1, 1, 1); }
        txt(&it.title, x + 50.0, y + 8.0, w - 50.0 - if hot { 28.0 } else { 12.0 }, h - 16.0, 12.0, 0, C_TXT, 0, 1, 0);
        if hot { let hx = reg(ID_WINX0 + i, x + w - 26.0, y + 6.0, 20.0, 20.0); circle(x + w - 16.0, y + 16.0, 10.0, if hx { C_RED } else { C_CARD3 }); ic_x(x + w - 16.0, y + 16.0, 6.0, C_TXT); }
    }
    if rows > 4 { let th = 296.0 * 4.0 / rows as f32; let ty = 124.0 + (296.0 - th) * gScrollWin as f32 / (rows - 4) as f32; fill_rr(700.0, ty, 3.0, th, 1.5, 0x40FFFFFF); }
}
pub fn ru_plural(n: i32, one: &'static str, few: &'static str, many: &'static str) -> &'static str { let m = n % 100; let k = n % 10; if (11..=14).contains(&m) { return many; } if k == 1 { return one; } if (2..=4).contains(&k) { return few; } many }
#[cfg(feature = "pro")] pub unsafe fn tab_clip() {
    let ns = clip_nsel();
    if ns != 0 {
        let (mut ni, mut nt) = (0, 0); for c in gClip.iter() { if c.sel != 0 { if c.img != 0 { ni += 1; } else { nt += 1; } } }
        txt(&cf!(UI(61), ns), 26.0, 124.0, 200.0, 28.0, 15.0, 1, C_TXT, 0, 1, 1);
        let b = if ni != 0 && nt != 0 { cf!(UI(62), ni, nt, ru_plural(nt, UI(63), UI(64), UI(65))) } else if ni != 0 { cf!(if ni > 1 { UI(66) } else { UI(67) }, ni) } else { cf!(UI(68), nt, ru_plural(nt, UI(63), UI(64), UI(65))) };
        txt(&wcap(&b, 128), 150.0, 124.0, 292.0, 28.0, 11.5, 0, C_TXT3, 2, 1, 1);
        if ns < gNClip { button(ID_CLIP_ALL, 450.0, 124.0, 60.0, 28.0, UI(69), 0); }
        button(ID_CLIP_DEL, 516.0, 124.0, 86.0, 28.0, UI(70), 0);
        button(ID_CLIP_NONE, 608.0, 124.0, 88.0, 28.0, UI(71), 0);
    } else {
        txt(&cf!(UI(72), gNClip), 26.0, 124.0, 400.0, 28.0, 15.0, 1, C_TXT, 0, 1, 1);
        if gNClip != 0 { button(ID_CLIP_CLEAR, 606.0, 124.0, 90.0, 28.0, UI(57), 0); }
    }
    if gNClip == 0 { txt(UI(73), 24.0, 160.0, 672.0, 240.0, 13.5, 0, C_TXT3, 1, 1, 0); return; }
    if ns == 0 { txt(UI(74), 200.0, 124.0, 400.0, 28.0, 11.5, 0, C_TXT3, 2, 1, 1); }
    let mut i = gScrollClip;
    while i < gNClip && i < gScrollClip + 6 {
        let y = 160.0 + (i - gScrollClip) as f32 * 44.0; let it = &gClip[i as usize];
        let hot = reg(ID_CLIP0 + i, 24.0, y, 672.0, 38.0) | (gHot == ID_CLIPX0 + i) | (gHot == ID_CLIPS0 + i);
        let hc = reg(ID_CLIPS0 + i, 24.0, y, 42.0, 38.0);
        fill_rr(24.0, y, 672.0, 38.0, 12.0, if hot { C_CARD2 } else { C_CARD });
        if it.sel != 0 { fill_rr(24.0, y, 672.0, 38.0, 12.0, 0x2E0A84FF); stroke_rr(24.5, y + 0.5, 671.0, 37.0, 12.0, 0x8C0A84FF, 1.0); }
        { let (cx, cy) = (45.0f32, y + 19.0);
          if it.sel != 0 { circle(cx, cy, 10.0, C_BLUE); txt(&cf!("%d", it.sel), cx - 12.0, cy - 10.0, 24.0, 20.0, if it.sel > 9 { 10.0 } else { 11.0 }, 1, C_TXT, 1, 1, 1); }
          else { if hc { circle(cx, cy, 10.0, 0x24FFFFFF); } ring(cx, cy, 9.0, if hc { 0xD9FFFFFF } else if hot || ns != 0 { 0x8CFFFFFF } else { 0x4DFFFFFF }, 1.5); } }
        let tx = 66.0f32; let t = it.t.clone().unwrap_or_default();
        if it.img != 0 { if !it.thumb.is_null() { let (tw, th) = img_size(it.thumb); let hh2 = 30.0f32; let mut ww2 = if th != 0 { hh2 * tw as f32 / th as f32 } else { hh2 }; if ww2 > 60.0 { ww2 = 60.0; } image_rr(it.thumb, tx, y + 4.0, ww2, hh2, 6.0); txt(&t, tx + ww2 + 12.0, y, 400.0, 38.0, 13.0, 0, C_TXT, 0, 1, 1); } else { txt(&t, tx, y, 400.0, 38.0, 13.0, 0, C_TXT, 0, 1, 1); } }
        else { let mut pv = WS::new(); for &c in t.iter() { if pv.len() >= 160 { break; } if c == 13 { continue; } pv.push(if c == 10 || c == 9 { 32 } else { c }); }
            txt(&pv, tx, y, (if hot { 542.0 } else { 572.0 }) - tx, 38.0, 13.0, 0, C_TXT, 0, 1, 1); }
        let m = now().wrapping_sub(it.tick) / 60000;
        let b = if m == 0 { cf!(UI(75)) } else if m < 60 { cf!(UI(76), m) } else { cf!(UI(77), m / 60) };
        txt(&b, 24.0 + 672.0 - if hot { 146.0 } else { 116.0 }, y, 100.0, 38.0, 11.5, 0, C_TXT3, 2, 1, 1);
        if hot { let hx = reg(ID_CLIPX0 + i, 24.0 + 672.0 - 32.0, y + 8.0, 22.0, 22.0); circle(24.0 + 672.0 - 21.0, y + 19.0, 10.0, if hx { C_RED } else { C_CARD3 }); ic_x(24.0 + 672.0 - 21.0, y + 19.0, 6.0, C_TXT); }
        i += 1;
    }
}
pub fn rq_mb(i: i32) -> i32 { ((RQ[i as usize].br as f64 + 192000.0) * 60.0 / 8.0 / 1000000.0 + 0.5) as i32 }
#[cfg(feature = "pro")] pub unsafe fn tab_rec() {
    fill_rr(24.0, 124.0, 330.0, 296.0, 18.0, C_CARD);
    let (cx, cy) = (189.0f32, 218.0f32); let hot = reg(ID_REC_MAIN, cx - 50.0, cy - 50.0, 100.0, 100.0); let rec = gRecOn.load(SeqCst) != 0; let paused = gRecPaused.load(SeqCst) != 0;
    ring(cx, cy, 46.0, if rec { 0x66FFFFFF } else { 0xFFFFFFFF }, 3.5);
    if rec { fill_rr(cx - 15.0, cy - 15.0, 30.0, 30.0, 7.0, C_RED); } else { circle(cx, cy, if hot { 39.0 } else { 37.0 }, if hot { 0xFFFF6961 } else { C_RED }); }
    if rec { txt(&rec_time_str(), 24.0, 276.0, 330.0, 40.0, 30.0, 1, C_TXT, 1, 1, 1);
        let bl = (0.55 + 0.45 * (GetTickCount() as f64 / 260.0).sin()) as f32;
        if paused { txt(UI(29), 24.0, 314.0, 330.0, 20.0, 12.5, 1, C_ORANGE, 1, 1, 1); }
        else { circle(152.0, 324.0, 4.0, lerpc(0x60FF453A, C_RED, bl)); txt(UI(78), 162.0, 314.0, 120.0, 20.0, 12.5, 1, C_TXT2, 0, 1, 1); }
        button(ID_REC_PAUSE, 104.0, 350.0, 170.0, 36.0, if paused { UI(79) } else { UI(29) }, 0); }
    else { txt(UI(80), 24.0, 280.0, 330.0, 24.0, 15.0, 1, C_TXT, 1, 1, 1);
        txt(&wcap(&cf!(UI(81), ui_lookup(RQ[gRecQ as usize].name), rq_mb(gRecQ)), 96), 24.0, 306.0, 330.0, 20.0, 12.0, 0, C_TXT2, 1, 1, 1);
        button(ID_REC_FOLDER, 104.0, 350.0, 170.0, 36.0, UI(82), 0); }
    txt(UI(83), 24.0, 392.0, 330.0, 20.0, 11.5, 0, C_TXT3, 1, 1, 1);
    txt(UI(84), 368.0, 124.0, 200.0, 22.0, 13.0, 1, C_TXT2, 0, 1, 1);
    for i in 0..RQ.len() as i32 { let y = 148.0 + i as f32 * 29.0; let sel = gRecQ == i; let h = reg(ID_REC_Q0 + i, 366.0, y, 330.0, 26.0);
        fill_rr(366.0, y, 330.0, 26.0, 10.0, if sel { C_CARD2 } else if h { 0xFF242426 } else { C_CARD });
        if sel { circle(384.0, y + 13.0, 7.0, 0xFFFFFFFF); circle(384.0, y + 13.0, 3.0, 0xFF000000); } else { ring(384.0, y + 13.0, 6.5, 0xFF636366, 1.5); }
        txt(ui_lookup(RQ[i as usize].name), 400.0, y, 170.0, 26.0, 12.5, 1, C_TXT, 0, 1, 1);
        txt(&wcap(&cf!(UI(85), rq_mb(i)), 96), 560.0, y, 124.0, 26.0, 11.0, 0, if i >= 2 { C_ORANGE } else { C_TXT2 }, 2, 1, 1); }
    toggle(ID_REC_AUD, 366.0, 326.0, 161.0, 34.0, UI(86), spTog[3].x);
    toggle(ID_REC_CUR, 535.0, 326.0, 161.0, 34.0, UI(87), spTog[4].x);
    toggle(ID_REC_HIDE, 366.0, 365.0, 330.0, 34.0, UI(88), spTog[5].x);
    let b = if !gRecLast.is_empty() { let f = gRecLast.iter().rposition(|&c| c == '\\' as u16).map(|i| &gRecLast[i + 1..]).unwrap_or(&gRecLast[..]); cf!(UI(89), f) } else { cf!(UI(90)) };
    txt(&wcap(&b, 96), 366.0, 402.0, 330.0, 18.0, 11.5, 0, C_TXT3, 0, 1, 1);
}
pub static CK: [&str; 19] = ["AC", "±", "%", "÷", "7", "8", "9", "×", "4", "5", "6", "−", "1", "2", "3", "+", "0", ",", "="];
pub static CKV: [u16; 19] = ['C' as u16, 0xB1, '%' as u16, 0xF7, '7' as u16, '8' as u16, '9' as u16, 0xD7, '4' as u16, '5' as u16, '6' as u16, 0x2212, '1' as u16, '2' as u16, '3' as u16, '+' as u16, '0' as u16, ',' as u16, '=' as u16];
pub unsafe fn tab_calc() {
    fill_rr(24.0, 124.0, 364.0, 296.0, 18.0, C_CARD);
    let mut i = 0; while i < gNCalcHist && i < 5 { let idx = gNCalcHist - 1 - i; let y = 134.0 + i as f32 * 24.0; let h = reg(ID_CALCH0 + idx, 36.0, y, 300.0, 22.0);
        txt(&gCalcHist[idx as usize], 36.0, y, 340.0, 22.0, 12.5, 0, if h { C_TXT } else { C_TXT3 }, 2, 1, 1); i += 1; }
    let hb = reg(ID_CALCH0 + 9, 340.0, 262.0, 40.0, 30.0); txt("⌫", 340.0, 262.0, 40.0, 30.0, 16.0, 2, if hb { C_TXT } else { C_TXT2 }, 1, 1, 1);
    let mut v = 0.0; let ok = if gCalcN != 0 { calc_eval(&gCalc, &mut v) } else { 0 }; let mut pr = WS::new();
    let mut hasop = false; for i in 1..gCalc.len() { if c_isop(gCalc[i]) || gCalc[i] == '%' as u16 { hasop = true; } }
    if ok == 1 && hasop && gCalcJust == 0 { let r = calc_fmt(v, 60); pr = wcap(&cf!("= %ls", &r), 64); } else if ok == -1 { pr = w(UI(91)); }
    txt(&pr, 36.0, 262.0, 300.0, 30.0, 17.0, 0, if ok == -1 { C_RED } else { C_TXT2 }, 2, 1, 1);
    let big: WS = if gCalcN != 0 { gCalc.clone() } else { w("0") }; let mut fs = 46.0f32; while fs > 20.0 && txt_w(&big, fs, 3) > 336.0 { fs -= 4.0; }
    txt(&big, 36.0, 296.0, 340.0, 110.0, fs, 3, C_TXT, 2, 1, 1);
    for i in 0..19 {
        let (r, c) = (i / 4, i % 4); let (mut x, mut w) = (0.0f32, 68.0f32); let y = 124.0 + r as f32 * 59.0; let h = 52.0f32;
        if i < 16 { x = 400.0 + c as f32 * 76.0; } else if i == 16 { x = 400.0; w = 144.0; } else { x = 400.0 + (i - 15) as f32 * 76.0; }
        let hot = reg(ID_CALC0 + i, x, y, w, h);
        let mut bg: ARGB = if i < 3 { 0xFFA5A5A5 } else if (i + 1) % 4 == 0 || i == 18 { C_ORANGE } else { 0xFF333333 }; if i == 15 { bg = C_ORANGE; }
        let fg: ARGB = if i < 3 { 0xFF000000 } else { C_TXT };
        fill_rr(x, y, w, h, h / 2.0, if hot { lerpc(bg, 0xFFFFFFFF, 0.18) } else { bg });
        txt(CK[i as usize], x, y, w, h, if i < 3 { 18.0 } else { 22.0 }, if i < 3 { 1 } else { 0 }, fg, 1, 1, 1);
    }
}
pub unsafe fn tab_note() {
    ed_draw(addr_of_mut!(edNote), ID_NOTE, 24.0, 124.0, 672.0, 296.0, UI(92), 15.0);
    if edNote.n() != 0 { let (a, b) = ed_sel(&edNote); let s = if b > a { cf!(UI(93), b - a) } else { cf!(UI(94), edNote.n()) }; txt(&wcap(&s, 64), 24.0, 398.0, 662.0, 20.0, 11.5, 0, C_TXT3, 2, 1, 1); }
}
