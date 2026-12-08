import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
BS = chr(92)
a = s.index("    let Ok(w3) = wv.cast::<sw2::ICoreWebView2_3>() else { return };\n    let p = &path;")
b = s.index("// ---------- page -> CapyOS ----------", a)
s = s[:a] + '''    /* the user's own photo / video is served from the scene's own address (a second local address does not load):
       a hard link in the scene folder (instant, no extra space) or, on another drive, a copy */
    let _ = wv; let src = String::from_utf16_lossy(cut0(&path)); let ext = std::path::Path::new(&src).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    WS_BGK = if ["mp4", "m4v", "mov", "wmv", "webm", "mkv", "avi"].contains(&ext.as_str()) { "video" } else { "img" };
    let ds = format!("{}''' + BS + BS + '''media", ws_page_dir()); let _ = std::fs::remove_dir_all(&ds); let _ = std::fs::create_dir_all(&ds);
    let name = format!("own.{}", if ext.is_empty() { "bin".to_string() } else { ext.clone() }); let dst = format!("{}''' + BS + BS + '''{}", ds, name);
    let ok = std::fs::hard_link(&src, &dst).is_ok() || std::fs::copy(&src, &dst).is_ok();
    if ok { gWs.fileUrl = wcap(&w(&format!("https://capyos.scene/media/{}?v={}", name, file_mtime(&path))), 400); }
    st_log(&format!("bg own file '{}' -> {} ({})", src, if ok { "linked" } else { "FAILED" }, WS_BGK));
}
''' + s[b:]
open(p, 'w', encoding='utf-8').write(s); print('ok')
