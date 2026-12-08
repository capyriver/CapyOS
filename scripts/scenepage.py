import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
BS = chr(92)
# 1. the scene is a real page on its own https origin (a folder of ours), so local pictures and videos may load
a = s.index("    let _ = wv.NavigateToString(&windows::core::HSTRING::from(\"<!doctype html>")
b = s.index("\n", a)
s = s[:a] + '''    let pdir = ws_page_dir(); let _ = std::fs::create_dir_all(&pdir);
    let _ = std::fs::write(format!("{}''' + BS + BS + '''index.html", pdir), "<!doctype html><html><head><meta charset='utf-8'><title>CapyOS</title></head><body style='margin:0;background:#000'></body></html>");
    let mapped = wv.cast::<sw2::ICoreWebView2_3>().ok().map(|w3| w3.SetVirtualHostNameToFolderMapping(&windows::core::HSTRING::from("capyos.scene"), &windows::core::HSTRING::from(pdir.as_str()), sw2::COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW).is_ok()).unwrap_or(false);
    if mapped { let _ = wv.Navigate(&windows::core::HSTRING::from("https://capyos.scene/index.html")); }
    else { let _ = wv.NavigateToString(&windows::core::HSTRING::from("<!doctype html><html><head><meta charset='utf-8'><title>CapyOS</title></head><body style='margin:0;background:#000'></body></html>")); }''' + s[b:]
# 2. folder of the scene page; the Windows wallpaper copy lives in it
s = s.replace("pub static mut WS_BGK: &str = \"img\";", "/// %LOCALAPPDATA%" + BS + BS + "CapyOS" + BS + BS + "Stage" + BS + BS + "page: the scene page and its copy of the wallpaper\npub unsafe fn ws_page_dir() -> String { let mut d = env_var(\"LOCALAPPDATA\"); d.extend(w(if gDev != 0 { \"" + BS + BS + "CapyOSDev" + BS + BS + "Stage" + BS + BS + "page\" } else { \"" + BS + BS + "CapyOS" + BS + BS + "Stage" + BS + BS + "page\" })); String::from_utf16_lossy(&d) }\npub static mut WS_BGK: &str = \"img\";", 1)
old_copy_start = s.index('        if !["jpg", "jpeg", "png", "webp", "bmp", "gif"].contains(&ext.as_str()) {')
old_copy_end = s.index("if std::fs::copy(&src, &dst).is_ok() { path = w(&dst); } } }", old_copy_start) + len("if std::fs::copy(&src, &dst).is_ok() { path = w(&dst); } } }")
s = s[:old_copy_start] + '''        { let _ = ext; let ds = format!("{}''' + BS + BS + '''bg", ws_page_dir()); let _ = std::fs::create_dir_all(&ds); let dst = format!("{}''' + BS + BS + '''wall.jpg", ds);
            if std::fs::copy(&src, &dst).is_ok() { gWs.fileUrl = wcap(&w(&format!("https://capyos.scene/bg/wall.jpg?v={}", file_mtime(&path))), 400); WS_BGK = "img"; } return; } }''' + s[old_copy_end:]
open(p, 'w', encoding='utf-8').write(s); print('ok')
