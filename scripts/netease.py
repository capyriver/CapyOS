import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
a = "      /* a music video is often longer than the song"
assert s.count(a) == 1
s = s.replace(a, r'''      /* second source when lrclib has no synced text (leaks, remixes, regional releases): NetEase Cloud Music, matched strictly by title and artist */
      if cands.is_empty() && !st_stale(&j) { if let Some((l, dur)) = netease_lyrics(&String::from_utf16_lossy(&j.track), &String::from_utf16_lossy(&ca)) { st_log("lyrics from netease"); cands.push((l.clone(), dur)); ly = Some(l); } }
''' + a, 1)
a = "unsafe fn st_job_thread(j: Box<StJob>) {"
s = s.replace(a, r'''fn lnorm(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }
/// NetEase search by "artist title", then the song whose title is the same and one of whose artists is the track's artist or a featured one
unsafe fn netease_lyrics(full: &str, artist: &str) -> Option<(WS, f64)> {
    let (pa, pt) = split_title(full); let pa = pa.unwrap_or_else(|| artist.to_string());
    let low = full.to_lowercase(); let mut names: Vec<String> = vec![lnorm(&pa), lnorm(artist)];
    for k in [" ft. ", " feat. ", " ft ", " feat ", " featuring "] { if let Some(i) = low.find(k) { let rest = &low[i + k.len()..]; let e = rest.find(|c: char| c == ')' || c == ']' || c == '(').unwrap_or(rest.len()); for n in rest[..e].split(|c: char| c == ',' || c == '&') { let n = lnorm(n); if !n.is_empty() { names.push(n); } } } }
    names.retain(|n| n.len() >= 2); let want = lnorm(&pt); if want.is_empty() { return None; }
    let q = String::from_utf8_lossy(&logic::url_encode(format!("{} {}", pa, pt).as_bytes())).to_string();
    let raw = http("music.163.com", &w(&format!("/api/search/get?s={}&type=1&limit=12", q)), None)?;
    let v: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    let songs = v.get("result")?.get("songs")?.as_array()?;
    for sg in songs {
        let name = lnorm(sg.get("name").and_then(|x| x.as_str()).unwrap_or(""));
        if name != want { continue; }
        let arts: Vec<String> = sg.get("artists").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|x| x.get("name").and_then(|n| n.as_str()).map(lnorm)).collect()).unwrap_or_default();
        if !arts.iter().any(|a| names.iter().any(|n| a == n || (a.len() > 3 && n.contains(a.as_str())) || (n.len() > 3 && a.contains(n.as_str())))) { continue; }
        let id = sg.get("id").and_then(|x| x.as_i64())?; let dur = sg.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0) / 1000.0;
        let lr = http("music.163.com", &w(&format!("/api/song/lyric?id={}&lv=1", id)), None)?;
        let lv: serde_json::Value = serde_json::from_slice(&lr).ok()?;
        let text = lv.get("lrc").and_then(|x| x.get("lyric")).and_then(|x| x.as_str()).unwrap_or("");
        /* drop the credit lines ("作词 : …") NetEase puts at 0:00 */
        let clean: String = text.lines().filter(|l| !(l.contains(" : ") && l.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)))).collect::<Vec<_>>().join("\n");
        if clean.matches('[').count() >= 5 { return Some((w(&clean), dur)); }
    }
    None
}
''' + a, 1)
open(p, 'w', encoding='utf-8').write(s); print('ok')
