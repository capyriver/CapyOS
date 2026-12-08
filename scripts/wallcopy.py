import sys
from pathlib import Path
D = Path(sys.argv[1])
p = D / 'nb-port' / 'src' / 'webstage.rs'; s = p.read_text(encoding='utf-8')
a = "    let own = gWall.mode == 1 && !gWall.path.is_empty(); let path = if own { gWall.path.clone() } else { wallpaper_path() }; if path.is_empty() { return; } let Some(wv) = &gWs.wv else { return };"
assert s.count(a) == 1
s = s.replace(a, """    let own = gWall.mode == 1 && !gWall.path.is_empty(); let mut path = if own { gWall.path.clone() } else { wallpaper_path() }; if path.is_empty() { return; } let Some(wv) = &gWs.wv else { return };
    /* Windows keeps the current wallpaper in a file with no extension (TranscodedWallpaper): a copy with a picture extension in our own folder */
    if !own { let src = String::from_utf16_lossy(cut0(&path)); let ext = std::path::Path::new(&src).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !["jpg", "jpeg", "png", "webp", "bmp", "gif"].contains(&ext.as_str()) { let mut d = env_var("LOCALAPPDATA"); d.extend(w(if gDev != 0 { "\\\\CapyOSDev\\\\Stage\\\\bg" } else { "\\\\CapyOS\\\\Stage\\\\bg" }));
            let ds = String::from_utf16_lossy(&d); let _ = std::fs::create_dir_all(&ds); let dst = format!("{}\\\\wall.jpg", ds);
            if std::fs::copy(&src, &dst).is_ok() { path = w(&dst); } } }""", 1)
p.write_text(s, encoding='utf-8')
st = D / 'nb' / 'src' / 'stage' / 'stage.js'; t = st.read_text(encoding='utf-8')
a = "    if (img) { if (el.bgi.getAttribute('src') !== S.file) el.bgi.src = S.file; el.bgi.classList.add('on'); } else { el.bgi.classList.remove('on'); }"
assert t.count(a) == 1
t = t.replace(a, "    if (img) { if (el.bgi.getAttribute('src') !== S.file) { el.bgi.classList.remove('on'); el.bgi.onload = () => { el.bgi.classList.add('on'); el.bgc.classList.remove('on'); }; el.bgi.onerror = () => { el.bgi.classList.remove('on'); el.bgc.classList.add('on'); }; el.bgi.src = S.file; } } else { el.bgi.classList.remove('on'); }", 1)
a = "    el.bgc.classList.toggle('on', !S.file);"
assert t.count(a) == 1
t = t.replace(a, "    el.bgc.classList.toggle('on', !S.file || (img && !el.bgi.complete));", 1)
t = t.replace("  #nbx .bgi,#nbx .bgv{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;opacity:0;transition:opacity .6s}",
              "  #nbx .bgi,#nbx .bgv{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;opacity:0;transition:opacity .6s;color:transparent}", 1)
st.write_text(t, encoding='utf-8')
print('ok')
