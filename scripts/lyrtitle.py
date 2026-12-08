import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
a = "unsafe fn st_job_thread(j: Box<StJob>) {"
assert s.count(a) == 1
s = s.replace(a, r'''/// "Artist - Title (Official Video) ft. X" -> (artist before the dash, clean title): the shape video sites use
fn split_title(t: &str) -> (Option<String>, String) {
    let mut art = None; let mut ti = t.to_string();
    for sep in [" - ", " – ", " — "] { if let Some(i) = ti.find(sep) { art = Some(ti[..i].trim().to_string()); ti = ti[i + sep.len()..].to_string(); break; } }
    let mut out = String::new(); let mut depth = 0;
    for c in ti.chars() { match c { '(' | '[' => depth += 1, ')' | ']' => { if depth > 0 { depth -= 1; } } _ => { if depth == 0 { out.push(c); } } } }
    let low = out.to_lowercase(); let mut cut = out.len();
    for k in [" ft. ", " ft ", " feat. ", " feat ", " featuring ", " prod. ", " prod ", " | ", " official", " lyric", " music video", " mv"] { if let Some(i) = low.find(k) { if i < cut { cut = i; } } }
    let title = out[..cut.min(out.len())].trim().trim_matches(|c: char| c == '"' || c == '*' || c == '\u{201c}' || c == '\u{201d}').trim().to_string();
    let art = art.map(|a| { let l = a.to_lowercase(); let mut e = a.len(); for k in [" ft. ", " ft ", " feat. ", " feat ", " x ", " & ", ", "] { if let Some(i) = l.find(k) { if i < e { e = i; } } } a[..e].trim().to_string() }).filter(|a| !a.is_empty());
    (art, if title.is_empty() { t.trim().to_string() } else { title })
}
unsafe fn st_job_thread(j: Box<StJob>) {''', 1)
# extra lrclib attempt with the parsed artist/title, before the free-text search
a = "      let md = gMediaDurMs as f64;"
assert s.count(a) == 1
s = s.replace(a, r'''      { let (pa, pt) = split_title(&String::from_utf16_lossy(&j.track)); let pa = pa.unwrap_or_else(|| String::from_utf16_lossy(&ca));
        if !st_stale(&j) && (ly.is_none() || cands.is_empty()) && !pt.is_empty() {
          if let Some(raw) = st_get_wide("lrclib.net", "/api/get?artist_name=%hs&track_name=%hs", &w(&pa), Some(&w(&pt))) { let e = raw.len(); if bfind(&raw, b"\"instrumental\":true").is_none() { if let Some(l) = st_js(&raw, 0, e, "syncedLyrics") { cands.push((l.clone(), st_jnum(&raw, 0, e, "duration"))); if ly.is_none() { ly = Some(l); } } else if plain_txt.is_none() { plain_txt = st_js(&raw, 0, e, "plainLyrics"); } } }
          if ly.is_none() && !st_stale(&j) { let q = w(&format!("{} {}", pa, pt));
            if let Some(raw) = st_get_wide("lrclib.net", "/api/search?q=%hs%hs", &q, Some(&[])) { let end = raw.len(); let mut pp = 0; let mut seen = 0; while seen < 20 { seen += 1; let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; if let Some(l) = st_js(&raw, oa, oe, "syncedLyrics") { cands.push((l.clone(), st_jnum(&raw, oa, oe, "duration"))); if ly.is_none() { ly = Some(l); } } else if plain_txt.is_none() { plain_txt = st_js(&raw, oa, oe, "plainLyrics"); } } } } } }
      let md = gMediaDurMs as f64;''', 1)
open(p, 'w', encoding='utf-8').write(s); print('ok')
