// ---- q6b.c: search tab (in-app results) ----
#[cfg(feature = "pro")] pub unsafe fn tab_search() {
    let foc = gFocus == addr_of_mut!(edSrch); let hot = reg(ID_SRCH_IN, 24.0, 124.0, 428.0, 40.0);
    fill_rr(24.0, 124.0, 428.0, 40.0, 20.0, C_CARD); if foc { stroke_rr(24.5, 124.5, 427.0, 39.0, 20.0, 0x40FFFFFF, 1.0); } else if hot { stroke_rr(24.5, 124.5, 427.0, 39.0, 20.0, 0x1CFFFFFF, 1.0); }
    ic_search(46.0, 144.0, 16.0, C_TXT2);
    {
        let (ix, iw) = (64.0f32, 367.0f32); let st = save_g(); clip_rect(ix, 124.0, iw + 8.0, 40.0);
        let n = edSrch.n();
        if n == 0 { txt(if gSearchMusic != 0 { WL("Track or artist", "Трек или исполнитель", "歌曲或歌手") } else { UI(124) }, ix, 124.0, iw, 40.0, 14.0, 0, C_TXT3, 0, 1, 1); }
        else { let (a, b) = ed_sel(&edSrch); let tw = ed_measure(&edSrch, 0, n, 14.0); let off = if tw > iw - 6.0 { tw - (iw - 6.0) } else { 0.0 };
            if b > a { let x1 = ix - off + ed_measure(&edSrch, 0, a, 14.0); let x2 = ix - off + ed_measure(&edSrch, 0, b, 14.0); fill_rr(x1, 132.0, x2 - x1, 24.0, 3.0, 0x553A74C6); }
            txt(&edSrch.b, ix - off, 124.0, tw + 40.0, 40.0, 14.0, 0, C_TXT, 0, 1, 1);
            if foc && gBlink != 0 { let cx = ix - off + ed_measure(&edSrch, 0, ed_caret(&edSrch), 14.0); fill_rr(cx, 134.0, 1.7, 20.0, 0.8, 0xFFFFFFFF); } }
        if n == 0 && foc && gBlink != 0 { fill_rr(ix, 134.0, 1.7, 20.0, 0.8, 0xFFFFFFFF); }
        rest_g(st);
        gLayEd = addr_of_mut!(edSrch); gLayNL = 1; gLayStart[0] = 0;
        gLayIx = ix - if n != 0 { let m = ed_measure(&edSrch, 0, n, 14.0); if m > iw - 6.0 { m - (iw - 6.0) } else { 0.0 } } else { 0.0 };
        gLayIy = 132.0; gLayIw = iw; gLayFs = 14.0; gLayLineH = 24.0; gLayScroll = 0.0; gLayOX = gOX; gLayOY = gOY;
    }
    button(ID_SRCH_GO, 460.0, 124.0, 80.0, 40.0, UI(125), 1);
    chip(ID_SRCH_MODE_WEB, 546.0, 124.0, 66.0, 40.0, WL("Web", "Веб", "网页"), (gSearchMusic == 0) as i32);
    chip(ID_SRCH_MODE_MUSIC, 615.0, 124.0, 81.0, 40.0, WL("Music", "Музыка", "音乐"), gSearchMusic);
    let y0 = 174.0f32;
    if gSrchLoading != 0 { shimmer(32.0, y0 + 10.0, 640.0); txt(UI(126), 24.0, y0 + 100.0, 672.0, 30.0, 12.0, 0, C_TXT3, 1, 1, 1); return; }
    if gNRes != 0 {
        let hb = wcap(&cf!(if gSearchMusic != 0 { WL("Tracks: %ls", "Треки: %ls", "曲目：%ls") } else { UI(127) }, &gResQuery), 300); txt(&hb, 26.0, y0, 450.0, 22.0, 12.0, 1, C_TXT2, 0, 1, 1);
        if gSearchMusic == 0 { button(ID_SRCH_WEB, 520.0, y0 - 2.0, 100.0, 24.0, UI(128), 0); } button(ID_SRCH_BACK, 626.0, y0 - 2.0, 70.0, 24.0, UI(129), 0);
        let mut ii = 0; while ii < 4 && gScrollRes + ii < gNRes { let i = gScrollRes + ii; let y = y0 + 28.0 + ii as f32 * 56.0; let h = reg(ID_SRES0 + i, 24.0, y, 672.0, 52.0);
            let r = &gRes[i as usize];
            fill_rr(24.0, y, 672.0, 52.0, 12.0, if h { C_CARD2 } else { C_CARD });
            txt(&r.title, 38.0, y + 5.0, if gSearchMusic != 0 { 500.0 } else { 640.0 }, 20.0, 13.0, 1, 0xFF8AB4F8, 0, 1, 1);
            if gSearchMusic != 0 { txt(&r.snip, 38.0, y + 25.0, 500.0, 22.0, 11.5, 0, C_TXT2, 0, 1, 1); button(ID_MUSIC_YT0 + i, 566.0, y + 8.0, 119.0, 34.0, "YouTube Music", 0); ii += 1; continue; }
            let mut host = WS::new(); { let u = cut0(&r.url); let p = wfinds(u, "://").map(|i| i + 3).unwrap_or(0); let mut k = p; while k < u.len() && u[k] != '/' as u16 && host.len() < 118 { host.push(u[k]); k += 1; } }
            let ln: WS = wcap(&cf!("%ls — %ls", &host, &r.snip), 400).into_iter().map(|c| if c == 10 { 32 } else { c }).collect();
            txt(&ln, 38.0, y + 25.0, 640.0, 22.0, 11.5, 0, C_TXT2, 0, 1, 1); ii += 1; }
        if gSearchMusic != 0 { let hint = wcap(&cf!(WL("Click a track to open it in %ls · the button searches YouTube Music", "Клик — открыть трек в %ls · кнопка — поиск в YouTube Music", "点击曲目在 %ls 中打开 · 按钮搜索 YouTube Music"), platform_name(gPlatform)), 160); txt(&hint, 24.0, 426.0, 672.0, 14.0, 10.0, 0, C_TXT3, 1, 1, 1); }
        if gNRes > 4 { let th = 224.0 * 4.0 / gNRes as f32; let ty = y0 + 28.0 + (224.0 - th) * gScrollRes as f32 / (gNRes - 4) as f32; fill_rr(700.0, ty, 3.0, th, 1.5, 0x40FFFFFF); }
        return;
    }
    if gSearchMusic != 0 {
        let msg = if gMusicState == 2 { WL("Search failed. Check network or try again.", "Ошибка поиска. Проверьте сеть и повторите.", "搜索失败。请检查网络并重试。") }
            else if gMusicState == 1 { WL("No tracks found. Try another query.", "Треки не найдены. Измените запрос.", "未找到歌曲，请更换关键词。") }
            else { WL("Find any track. Click a result to open it in your player (the service follows what is playing).", "Найдите любой трек. Клик по результату откроет его в вашем плеере (сервис подстраивается под то, что играет).", "查找任意曲目，点击结果即可在播放器中打开。") };
        txt(msg, 36.0, y0 + 24.0, 648.0, 100.0, 13.0, 0, C_TXT3, 1, 1, 0); return;
    }
    if gNSug != 0 {
        let mut i = 0; while i < gNSug && i < 6 { let y = y0 + i as f32 * 40.0; let h = reg(ID_SSUG0 + i, 24.0, y, 672.0, 36.0);
            fill_rr(24.0, y, 672.0, 36.0, 12.0, if h { C_CARD2 } else { C_CARD }); ic_search(44.0, y + 18.0, 12.0, C_TXT3); txt(&gSug[i as usize], 60.0, y, 620.0, 36.0, 13.0, 0, C_TXT, 0, 1, 1); i += 1; }
        return;
    }
    txt(UI(130), 24.0, y0 + 30.0, 672.0, 60.0, 12.5, 0, C_TXT3, 1, 1, 0);
}
