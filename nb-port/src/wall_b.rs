// ---- wall.inc (2): stage state, online metadata (lyrics, albums, songs), track change ----
#[derive(Clone)] pub struct StCard { pub title: WS, pub sub: WS, pub url: WS, pub art: *mut GpBitmap, pub face: *mut GpBitmap, pub facePx: Vec<u8>, pub faceOk: i32, pub warp: Vec<u8>, pub wx: i32, pub wy: i32, pub ww: i32, pub wh: i32, pub wcap: i32, pub wkey: [f32; 6] }
impl Default for StCard { fn default() -> Self { StCard { title: WS::new(), sub: WS::new(), url: WS::new(), art: null_mut(), face: null_mut(), facePx: Vec::new(), faceOk: 0, warp: Vec::new(), wx: 0, wy: 0, ww: 0, wh: 0, wcap: 0, wkey: [0.0; 6] } } }
#[derive(Clone, Copy, Default)] pub struct StLine { pub ms: i32, pub w0: i32, pub nw: i32 }
#[derive(Clone, Copy, Default)] pub struct StHit { pub id: i32, pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const ST_FW: i32 = 456; pub const ST_FH: i32 = 564; pub const ST_MAXCARD: usize = 12; pub const ST_MAXSONG: usize = 10;
pub struct Stage {
    pub preview: i32, pub carousel: i32, pub zen: i32, pub hideList: i32, pub shuffle: i32, pub repeat: i32,
    pub W: i32, pub H: i32, pub sx: i32, pub sy: i32, pub k: f32, pub Wu: f32, pub Hu: f32, pub X0: f32, pub Y0: f32,
    pub dc: HDC, pub dib: HBITMAP, pub old: HGDIOBJ, pub bits: *mut u8, pub bmp: *mut GpBitmap, pub g: *mut GpGraphics,
    pub still: Vec<u8>, pub stillSrc: *mut GpBitmap, pub stillArtId: i32, pub stillMode: i32, pub stillValid: i32,
    pub fc: *mut GpFontCollection, pub famClock: *mut GpFontFamily, pub famLyric: *mut GpFontFamily, pub famLyricAlt: *mut GpFontFamily, pub fLyric: *mut GpFont, pub fLyricAlt: *mut GpFont, pub clockPath: *mut GpPath, pub clockMin: i32, pub clockLang: i32,
    pub lastQ: i64, pub dt: f32, pub lastFrame: u32, pub coverChk: u32, pub covered: i32,
    pub accR: f32, pub accG: f32, pub accB: f32, pub accent: ARGB,
    pub spCar: Spring, pub spPos: Spring, pub spZen: Spring, pub spList: Spring, pub hv: [f32; 64], pub press: [f32; 64], pub hot: i32, pub downId: i32,
    pub key: WS, pub gen: AtomicI32, pub fallbackMs: i32, pub trackTick: u32,
    pub words: Vec<WS>, pub lines: Vec<StLine>, pub lyricState: i32,
    pub chunkLine: i32, pub chunkA: i32, pub chunkB: i32, pub prevLine: i32, pub prevA: i32, pub prevB: i32, pub prevT: u32,
    pub cards: Vec<StCard>, pub cardIdx: [i32; 8], pub songs: Vec<StCard>,
    pub hits: Vec<StHit>, pub pubh: std::sync::Mutex<Vec<StHit>>,
    pub hookThread: Option<std::thread::JoinHandle<()>>, pub hookTid: u32, pub hook: HHOOK,
}
impl Stage { pub fn nLines(&self) -> i32 { self.lines.len() as i32 } pub fn nCards(&self) -> i32 { self.cards.len() as i32 } pub fn nSongs(&self) -> i32 { self.songs.len() as i32 } }
const SPZ: Spring = Spring { x: 0.0, v: 0.0, t: 0.0 };
pub static mut gSt: Stage = Stage { preview: 0, carousel: 0, zen: 0, hideList: 0, shuffle: 0, repeat: 0, W: 0, H: 0, sx: 0, sy: 0, k: 0.0, Wu: 0.0, Hu: 0.0, X0: 0.0, Y0: 0.0,
    dc: 0, dib: 0, old: 0, bits: null_mut(), bmp: null_mut(), g: null_mut(), still: Vec::new(), stillSrc: null_mut(), stillArtId: 0, stillMode: 0, stillValid: 0,
    fc: null_mut(), famClock: null_mut(), famLyric: null_mut(), famLyricAlt: null_mut(), fLyric: null_mut(), fLyricAlt: null_mut(), clockPath: null_mut(), clockMin: 0, clockLang: 0,
    lastQ: 0, dt: 0.0, lastFrame: 0, coverChk: 0, covered: 0, accR: 0.0, accG: 0.0, accB: 0.0, accent: 0,
    spCar: SPZ, spPos: SPZ, spZen: SPZ, spList: SPZ, hv: [0.0; 64], press: [0.0; 64], hot: 0, downId: 0,
    key: Vec::new(), gen: AtomicI32::new(0), fallbackMs: 0, trackTick: 0, words: Vec::new(), lines: Vec::new(), lyricState: 0,
    chunkLine: 0, chunkA: 0, chunkB: 0, prevLine: 0, prevA: 0, prevB: 0, prevT: 0, cards: Vec::new(), cardIdx: [0; 8], songs: Vec::new(),
    hits: Vec::new(), pubh: std::sync::Mutex::new(Vec::new()), hookThread: None, hookTid: 0, hook: 0 };

// ---------- online metadata ----------
fn st_hex4(p: &[u8]) -> i32 { if p.len() < 4 { return -1; } let mut v = 0; for &c in &p[..4] { let d = if c.is_ascii_digit() { (c - b'0') as i32 } else if (b'a'..=b'f').contains(&c) { (c - b'a' + 10) as i32 } else if (b'A'..=b'F').contains(&c) { (c - b'A' + 10) as i32 } else { -1 }; if d < 0 { return -1; } v = v * 16 + d; } v }
/// value of "key":"..." inside r[a..end] as a wide string
/// numeric field ("key":123.4) inside r[a..end]
pub fn st_jnum(r: &[u8], a: usize, end: usize, key: &str) -> f64 {
    let pat = format!("\"{}\":", key); let Some(i) = bfind_from(r, a, pat.as_bytes()) else { return 0.0 }; if i >= end { return 0.0; }
    let mut q = i + pat.len(); while q < end && r[q] == b' ' { q += 1; } let st = q; while q < end && (r[q].is_ascii_digit() || r[q] == b'.') { q += 1; }
    std::str::from_utf8(&r[st..q]).ok().and_then(|x| x.parse().ok()).unwrap_or(0.0)
}
pub fn st_js(r: &[u8], a: usize, end: usize, key: &str) -> Option<WS> {
    let k = key.as_bytes(); let kl = k.len(); let mut p = a;
    while p + kl + 3 < end {
        if r[p] != b'"' || &r[p + 1..p + 1 + kl] != k || r[p + kl + 1] != b'"' { p += 1; continue; }
        let mut q = p + kl + 2; while q < end && (r[q] == b' ' || r[q] == b':') { q += 1; } if q >= end || r[q] != b'"' { p += 1; continue; } q += 1;
        let mut u: Vec<u8> = Vec::new();
        while q < end && r[q] != b'"' {
            if r[q] == b'\\' && q + 1 < end { let e = r[q + 1]; q += 2;
                if e == b'n' { u.push(b'\n'); } else if e == b't' { u.push(b' '); } else if e == b'r' {}
                else if e == b'u' && q + 4 <= end { let mut c = st_hex4(&r[q..end]); q += 4; if (0xD800..0xDC00).contains(&c) && q + 6 <= end && r[q] == b'\\' && r[q + 1] == b'u' { let d = st_hex4(&r[q + 2..end]); if (0xDC00..0xE000).contains(&d) { c = 0x10000 + ((c - 0xD800) << 10) + (d - 0xDC00); q += 6; } } if c > 0 { if let Some(ch) = char::from_u32(c as u32) { let mut b = [0u8; 4]; u.extend_from_slice(ch.encode_utf8(&mut b).as_bytes()); } } }
                else { u.push(e); } }
            else { u.push(r[q]); q += 1; } }
        return Some(from_u8(&u));
    }
    None
}
pub fn bstr(r: &[u8], from: usize, n: &str) -> Option<usize> { bfind_from(r, from, n.as_bytes()) }
pub struct StRes { pub gen: i32, pub kind: i32, pub lyrics: Option<WS>, pub idx: i32, pub n: i32, pub art: *mut GpBitmap, pub list: Option<Vec<StCard>>, pub url: Option<WS> }
pub struct StJob { pub gen: i32, pub artist: WS, pub track: WS }
pub unsafe fn st_post(r: Box<StRes>) { let p = Box::into_raw(r); if gW == 0 || PostMessageW(gW, WM_WALLDATA, 0, p as isize) == 0 { let r = Box::from_raw(p); if !r.art.is_null() { dispose_img(r.art as *mut GpImage); } } }
fn st_res(gen: i32, kind: i32) -> Box<StRes> { Box::new(StRes { gen, kind, lyrics: None, idx: 0, n: 0, art: null_mut(), list: None, url: None }) }
unsafe fn st_stale(j: &StJob) -> bool { j.gen != gSt.gen.load(SeqCst) }
unsafe fn st_get_wide(host: &str, fmt: &str, a: &[u16], b: Option<&[u16]>) -> Option<Vec<u8>> {
    let ea = String::from_utf8_lossy(&logic::url_encode(&to_u8(a))).to_string(); let eb = b.map(|b| String::from_utf8_lossy(&logic::url_encode(&to_u8(b))).to_string()).unwrap_or_default();
    let path = cf!(fmt, ea.as_str(), eb.as_str());
    let r = http(host, &path, None); st_log(&format!("http {}{} -> {} bytes", host, String::from_utf16_lossy(&path[..path.len().min(60)]), r.as_ref().map(|r| r.len() as i64).unwrap_or(-1))); r
}
/// next {...} object inside a JSON array; *p advances past it. Strings are skipped correctly.
pub fn st_obj(r: &[u8], p: &mut usize, end: usize) -> Option<(usize, usize)> {
    let mut q = *p; while q < end && r[q] != b'{' && r[q] != b']' { q += 1; } if q >= end || r[q] == b']' { return None; }
    let (mut depth, mut str_) = (0, false); let a = q;
    while q < end { let c = r[q]; if str_ { if c == 92 { q += 1; } else if c == b'"' { str_ = false; } q += 1; continue; } if c == b'"' { str_ = true; } else if c == b'{' { depth += 1; } else if c == b'}' { depth -= 1; if depth == 0 { *p = q + 1; return Some((a, q + 1)); } } q += 1; }
    None
}
pub unsafe fn art_from_url_w(url: &[u16]) -> *mut GpBitmap { if url.is_empty() { return null_mut(); } art_from_url(&to_u8(url)) }
fn wieq_s(a: &[u16], b: &[u16]) -> bool { wieq(cut0(a), cut0(b)) }
/// "Artist - Title (Official Video) ft. X" -> (artist before the dash, clean title): the shape video sites use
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
/// %LOCALAPPDATA%\CapyOS\Lyrics\<hash>.lrc for this artist + title
fn lyr_cache_path(artist: &[u16], track: &[u16]) -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?; let dir = std::path::PathBuf::from(base).join("CapyOS").join("Lyrics"); std::fs::create_dir_all(&dir).ok()?;
    let mut h: u64 = 0xcbf29ce484222325; for &c in artist.iter().chain([0x1Fu16].iter()).chain(track.iter()) { h ^= c as u64; h = h.wrapping_mul(0x100000001b3); }
    Some(dir.join(format!("{:016x}.lrc", h)))
}
fn lnorm(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }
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
unsafe fn st_job_thread(j: Box<StJob>) {
    let ct = nb_lookup_title(&j.track, &j.artist, 256);
    let mut ca = WS::new(); { let a = &j.artist; let mut k = 0; while k < a.len() && ca.len() < 255 { if a[k] == ',' as u16 || (a[k] == 32 && a.get(k + 1) == Some(&('&' as u16))) { break; } ca.push(a[k]); k += 1; } while ca.last() == Some(&32) { ca.pop(); } }
    // 1. lyrics (lrclib.net): synced if possible, plain text spread over the track otherwise
    /* lyrics found before are on disk: shown at once, no network */
    let cache = lyr_cache_path(&j.artist, &j.track);
    if let Some(c) = cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) { if let Some((head, body)) = c.split_once('\n') { let h: Vec<&str> = head.split(' ').collect();
        if h.len() == 3 && h[0] == "CAPYLRC" { let mut r = st_res(j.gen, 1); r.lyrics = Some(w(body)); r.n = (h[1] == "1") as i32; r.idx = h[2].parse().unwrap_or(0); st_log("lyrics from cache"); st_post(r); }
        else { let _ = std::fs::remove_file(cache.as_ref().unwrap()); } } }
    let cached = cache.as_ref().map(|p| p.exists()).unwrap_or(false);
    if !cached { let mut ly: Option<WS> = None; let mut plain = false; let mut t2 = wcap(if !ct.is_empty() { &ct } else { &j.track }, 256); if let Some(d) = wfinds(&t2, " - ") { t2.truncate(d); }
      let mut cands: Vec<(WS, f64)> = Vec::new();
      /* the player reports the length a moment after the title: wait for it briefly, it picks the matching version */
      for _ in 0..12 { if gMediaDurMs > 0 || st_stale(&j) { break; } Sleep(100); }
      let titles: [WS; 2] = [if !ct.is_empty() { ct.clone() } else { j.track.clone() }, t2.clone()]; let mut plain_txt: Option<WS> = None;
      for v in 0..2 { if ly.is_some() || st_stale(&j) { break; } if v == 1 && titles[0] == titles[1] { break; }
          if let Some(raw) = st_get_wide("lrclib.net", "/api/get?artist_name=%hs&track_name=%hs", &ca, Some(&titles[v])) { let e = raw.len(); if bfind(&raw, b"\"instrumental\":true").is_none() { ly = st_js(&raw, 0, e, "syncedLyrics"); if let Some(l) = &ly { cands.push((l.clone(), st_jnum(&raw, 0, e, "duration"))); } if ly.is_none() && plain_txt.is_none() { plain_txt = st_js(&raw, 0, e, "plainLyrics"); } } } }
      { let (pa, pt) = split_title(&String::from_utf16_lossy(&j.track)); let pa = pa.unwrap_or_else(|| String::from_utf16_lossy(&ca));
        if !st_stale(&j) && (ly.is_none() || cands.is_empty()) && !pt.is_empty() {
          if let Some(raw) = st_get_wide("lrclib.net", "/api/get?artist_name=%hs&track_name=%hs", &w(&pa), Some(&w(&pt))) { let e = raw.len(); if bfind(&raw, b"\"instrumental\":true").is_none() { if let Some(l) = st_js(&raw, 0, e, "syncedLyrics") { cands.push((l.clone(), st_jnum(&raw, 0, e, "duration"))); if ly.is_none() { ly = Some(l); } } else if plain_txt.is_none() { plain_txt = st_js(&raw, 0, e, "plainLyrics"); } } }
          if ly.is_none() && !st_stale(&j) { let q = w(&format!("{} {}", pa, pt));
            if let Some(raw) = st_get_wide("lrclib.net", "/api/search?q=%hs%hs", &q, Some(&[])) { let end = raw.len(); let mut pp = 0; let mut seen = 0; while seen < 20 { seen += 1; let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; if st_js(&raw, oa, oe, "trackName").map(|t| lnorm(&String::from_utf16_lossy(&t)) != lnorm(&pt)).unwrap_or(true) { continue; } if let Some(l) = st_js(&raw, oa, oe, "syncedLyrics") { cands.push((l.clone(), st_jnum(&raw, oa, oe, "duration"))); if ly.is_none() { ly = Some(l); } } else if plain_txt.is_none() { plain_txt = st_js(&raw, oa, oe, "plainLyrics"); } } } } } }
      let md = gMediaDurMs as f64; let close = |c: &Vec<(WS, f64)>| md > 0.0 && c.iter().any(|x| (x.1 * 1000.0 - md).abs() < 2500.0);
      if (ly.is_none() || !close(&cands)) && !st_stale(&j) { let q = wcap(&cf!("%ls %ls", &ca, &t2), 520);
          if let Some(raw) = st_get_wide("lrclib.net", "/api/search?q=%hs%hs", &q, Some(&[])) { let end = raw.len(); let mut pp = 0; let mut seen = 0; while seen < 20 { seen += 1; let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; { let want = lnorm(&split_title(&String::from_utf16_lossy(&j.track)).1); let tn = st_js(&raw, oa, oe, "trackName").map(|t| lnorm(&String::from_utf16_lossy(&t))).unwrap_or_default(); if tn != want && tn != lnorm(&String::from_utf16_lossy(&t2)) { continue; } } let sl = st_js(&raw, oa, oe, "syncedLyrics"); if let Some(l) = &sl { cands.push((l.clone(), st_jnum(&raw, oa, oe, "duration"))); } if ly.is_none() { ly = sl; } if ly.is_none() && plain_txt.is_none() { plain_txt = st_js(&raw, oa, oe, "plainLyrics"); } } } }
      /* second source when lrclib has no synced text (leaks, remixes, regional releases): NetEase Cloud Music, matched strictly by title and artist */
      if cands.is_empty() && !st_stale(&j) { if let Some((l, dur)) = netease_lyrics(&String::from_utf16_lossy(&j.track), &String::from_utf16_lossy(&ca)) { st_log("lyrics from netease"); cands.push((l.clone(), dur)); ly = Some(l); } }
      /* a music video is often longer than the song (intro scene before the music): the words then come later by that much */
      let mut shift = 0i32;
      if md > 0.0 && !cands.is_empty() { let mut bi = 0; for i in 1..cands.len() { if cands[i].1 > 0.0 && (cands[bi].1 <= 0.0 || (cands[i].1 * 1000.0 - md).abs() < (cands[bi].1 * 1000.0 - md).abs()) { bi = i; } }
          ly = Some(cands[bi].0.clone()); let delta = md - cands[bi].1 * 1000.0;
          let tl = String::from_utf16_lossy(&j.track).to_lowercase(); let video = ["video", "clip", "клип", "видео", "(mv", " mv", "[mv"].iter().any(|k| tl.contains(k));
          if cands[bi].1 > 0.0 && video && delta > 1500.0 && delta < 90000.0 { shift = delta as i32; }
          st_log(&format!("lyrics versions={} best={}s playing={}s shift={}ms", cands.len(), cands[bi].1, md / 1000.0, shift)); }
      if ly.is_none() { if let Some(p) = plain_txt.take().filter(|p| !p.is_empty()) { ly = Some(p); plain = true; } }
      st_log(&format!("lyrics {} stale={}", if ly.is_some() { if plain { "plain" } else { "synced" } } else { "none" }, st_stale(&j) as i32));
      if let (Some(l), Some(p)) = (ly.as_ref(), cache.as_ref()) { if !st_stale(&j) && !l.is_empty() { let _ = std::fs::write(p, format!("CAPYLRC {} {}\n{}", plain as i32, if plain { 0 } else { shift }, String::from_utf16_lossy(cut0(l)))); } }
      let mut r = st_res(j.gen, 1); r.lyrics = ly; r.n = plain as i32; r.idx = if plain { 0 } else { shift }; st_post(r); }
    // 2. albums and top songs of the artist (Deezer public API, no key)
    let mut cards: Vec<StCard> = Vec::new(); let mut arts: Vec<WS> = Vec::new(); let mut years: Vec<i32> = Vec::new();
    let mut songs: Vec<StCard> = Vec::new(); let mut sarts: Vec<WS> = Vec::new();
    let mut aid: i64 = 0;
    if !ca.is_empty() && !st_stale(&j) { if let Some(raw) = st_get_wide("api.deezer.com", "/search/artist?q=%hs&limit=3%hs", &ca, Some(&[])) {
        let end = raw.len(); let mut p = bstr(&raw, 0, "\"data\"").and_then(|p| bstr(&raw, p, "["));
        while let Some(pp) = p.as_mut() { let Some((oa, oe)) = st_obj(&raw, pp, end) else { break }; let nm = st_js(&raw, oa, oe, "name"); let idp = bstr(&raw, oa, "\"id\":"); let ok = nm.is_some() && idp.map(|i| i < oe).unwrap_or(false) && wieq_s(nm.as_ref().unwrap(), &ca);
            if ok || aid == 0 { if let Some(i) = idp { if i < oe { let s = &raw[i + 5..]; let mut v: i64 = 0; let mut k = 0; let neg = s.first() == Some(&b'-'); if neg { k = 1; } while k < s.len() && s[k].is_ascii_digit() { v = v * 10 + (s[k] - b'0') as i64; k += 1; } aid = if neg { -v } else { v }; } } }
            if ok { break; } } } }
    if aid != 0 && !st_stale(&j) { let path = w(&format!("/artist/{}/albums?limit=60", aid)); let raw = http("api.deezer.com", &path, None); st_log(&format!("deezer albums {} bytes", raw.as_ref().map(|r| r.len() as i64).unwrap_or(-1)));
        if let Some(raw) = raw { let end = raw.len();
            let mut pass = 0; while pass < 2 && cards.len() < 4 { let mut p = bstr(&raw, 0, "\"data\"").and_then(|p| bstr(&raw, p, "[")); if pass != 0 { cards.clear(); arts.clear(); years.clear(); }
                while let Some(pp) = p.as_mut() { if cards.len() >= ST_MAXCARD { break; } let Some((oa, oe)) = st_obj(&raw, pp, end) else { break };
                    let (nm, dt, au, rt) = (st_js(&raw, oa, oe, "title"), st_js(&raw, oa, oe, "release_date"), st_js(&raw, oa, oe, "cover_big"), st_js(&raw, oa, oe, "record_type"));
                    let mut ok = nm.is_some() && au.is_some() && (pass != 0 || rt.is_none() || rt.as_deref() == Some(&w("album")[..]));
                    if ok { for c in cards.iter() { if wieq_s(&c.title, nm.as_ref().unwrap()) { ok = false; } } }
                    if ok { let y = dt.as_ref().map(|d| wtoi(d)).unwrap_or(0); let mut at = cards.len(); while at > 0 && years[at - 1] > y { at -= 1; }
                        let mut c = StCard::default(); c.title = wcap(nm.as_ref().unwrap(), 160); c.url = wcap(au.as_ref().unwrap(), 320);
                        let kind = if rt.as_deref() == Some(&w("single")[..]) { WL("Single", "Сингл", "单曲") } else if rt.as_deref() == Some(&w("ep")[..]) { "EP" } else { WL("Album", "Альбом", "专辑") };
                        c.sub = if y != 0 { wcap(&cf!("%d · %ls", y, kind), 96) } else { wcap(&w(kind), 96) };
                        cards.insert(at, c); arts.insert(at, wcap(au.as_ref().unwrap(), 420)); years.insert(at, y); } }
                pass += 1; } } }
    st_log(&format!("albums n={} stale={}", cards.len(), st_stale(&j) as i32));
    let nc = cards.len();
    if !st_stale(&j) { let mut r = st_res(j.gen, 2); r.n = nc as i32; r.list = Some(cards.clone()); st_post(r); }
    if aid != 0 && !st_stale(&j) { let path = w(&format!("/artist/{}/top?limit=25", aid));
        if let Some(raw) = http("api.deezer.com", &path, None) { let end = raw.len(); let mut p = bstr(&raw, 0, "\"data\"").and_then(|p| bstr(&raw, p, "["));
            while let Some(pp) = p.as_mut() { if songs.len() >= ST_MAXSONG { break; } let Some((oa, oe)) = st_obj(&raw, pp, end) else { break };
                let nm = st_js(&raw, oa, oe, "title"); let au = st_js(&raw, oa, oe, "cover_medium"); let ar = bstr(&raw, oa, "\"artist\""); let an = match ar { Some(a) if a < oe => st_js(&raw, a, oe, "name"), _ => None };
                let mut ok = nm.is_some() && au.is_some() && !wieq_s(nm.as_ref().unwrap(), &j.track) && !wieq_s(nm.as_ref().unwrap(), &ct); for s in songs.iter() { if ok && wieq_s(&s.title, nm.as_ref().unwrap()) { ok = false; } }
                if ok { let mut c = StCard::default(); c.title = wcap(nm.as_ref().unwrap(), 160); c.sub = wcap(an.as_ref().unwrap_or(&ca), 96); c.url = wcap(au.as_ref().unwrap(), 320); songs.push(c); sarts.push(wcap(au.as_ref().unwrap(), 420)); } } } }
    st_log(&format!("songs n={} stale={}", songs.len(), st_stale(&j) as i32));
    let ns = songs.len();
    if !st_stale(&j) { let mut r = st_res(j.gen, 4); r.n = ns as i32; r.list = Some(songs); st_post(r); }
    // 3. artwork, nearest to the centre first
    if ws_is_on() { return; }
    for i in 0..ns { if st_stale(&j) { break; } let b = art_from_url_w(&sarts[i]); if !b.is_null() { let mut r = st_res(j.gen, 5); r.idx = i as i32; r.art = b; st_post(r); } }
    let mid = (nc / 2) as i32; for s in 0..nc as i32 { if st_stale(&j) { break; } let i = mid + if s & 1 != 0 { (s + 1) / 2 } else { -(s / 2) }; if i < 0 || i >= nc as i32 { continue; } let b = art_from_url_w(&arts[i as usize]); if !b.is_null() { let mut r = st_res(j.gen, 3); r.idx = i; r.art = b; st_post(r); } }
}
pub unsafe fn st_cards_free(c: &mut Vec<StCard>) { for x in c.iter() { if !x.art.is_null() { dispose_img(x.art as *mut GpImage); } if !x.face.is_null() { dispose_img(x.face as *mut GpImage); } } c.clear(); }
pub unsafe fn st_lyrics_free() { gSt.words.clear(); gSt.lines.clear(); gSt.chunkLine = -1; gSt.prevLine = -1; }
fn wtof(s: &[u16]) -> f64 { let st: String = String::from_utf16_lossy(s).chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+').collect(); st.parse().unwrap_or(0.0) }
/// LRC: "[mm:ss.xx] words" per line
pub unsafe fn st_lyrics_parse(s: Option<&[u16]>) {
    st_lyrics_free(); let s = match s { Some(s) => cut0(s), None => return };
    for line in s.split(|&c| c == 10) {
        if line.first() != Some(&('[' as u16)) { continue; }
        let q0 = &line[1..]; let mm = wtoi(q0); let mut q = 0; while q < q0.len() && q0[q] != ':' as u16 && q0[q] != ']' as u16 { q += 1; }
        if q < q0.len() && q0[q] == ':' as u16 { let ss = wtof(&q0[q + 1..]); while q < q0.len() && q0[q] != ']' as u16 { q += 1; }
            if q < q0.len() && q0[q] == ']' as u16 { q += 1;
                let mut l = StLine { ms: (mm as f64 * 60000.0 + ss * 1000.0) as i32, w0: gSt.words.len() as i32, nw: 0 };
                for wd in q0[q..].split(|&c| c == 32).filter(|w| !w.is_empty()) { gSt.words.push(wd.to_vec()); l.nw += 1; }
                if l.nw != 0 { gSt.lines.push(l); } } }
    }
}
pub unsafe fn st_lyrics_plain(s: &[u16]) {
    let s = cut0(s); let dur = if gMediaDurMs > 0 { gMediaDurMs as f64 } else { 200000.0 };
    let nonblank: Vec<&[u16]> = s.split(|&c| c == 10).filter(|l| l.iter().any(|&c| c > 32)).collect(); let lines = nonblank.len();
    if lines == 0 { st_lyrics_free(); return; }
    let mut lrc = WS::new();
    for (k, l) in nonblank.iter().enumerate() { let ms = dur * (0.08 + 0.84 * k as f64 / lines as f64); let mm = (ms / 60000.0) as i32; let ss = (ms - mm as f64 * 60000.0) / 1000.0; lrc.extend(cf!("[%02d:%05.2f] ", mm, ss)); lrc.extend_from_slice(l); lrc.push(10); }
    st_lyrics_parse(Some(&lrc));
}
pub unsafe fn st_track_changed() {
    st_thumbs_reset();
    gSt.gen.fetch_add(1, SeqCst); st_lyrics_free(); gSt.lyricState = if !gTrack.is_empty() { 1 } else { 0 }; gSt.fallbackMs = 0; if let Some(v) = cmd_after("--stage-pos ") { gSt.fallbackMs = wtoi(&v) * 1000; } gSt.trackTick = now();
    st_cards_free(&mut gSt.cards); st_cards_free(&mut gSt.songs); sp_set(&mut gSt.spPos, 0.0);
    if gTrack.is_empty() { if gWall.mode == 2 { wall_cancel_search(); } return; }
    wall_search_tick();
    let j = Box::new(StJob { gen: gSt.gen.load(SeqCst), artist: wcap(&gArtist, 256), track: wcap(&gTrack, 256) });
    let p = SendPtr(Box::into_raw(j)); spawn(move || { let p = p; st_job_thread(Box::from_raw(p.0)) });
}
pub unsafe fn wall_data(lp: LPARAM) {
    let mut r = Box::from_raw(lp as *mut StRes);
    st_thumbs_reset();
    st_log(&format!("data kind={} n={} idx={} gen={}/{}", r.kind, r.n, r.idx, r.gen, gSt.gen.load(SeqCst)));
    if r.kind == 6 { if r.n == 1 && r.url.is_some() && r.lyrics.as_ref().map(|l| l.is_empty()).unwrap_or(true) { clip_found_url(r.gen, r.url.as_ref().unwrap()); } else { clip_found(r.gen, r.lyrics.as_deref()); } return; }
    if r.gen != gSt.gen.load(SeqCst) || gWall.enabled == 0 { if !r.art.is_null() { dispose_img(r.art as *mut GpImage); } if let Some(mut l) = r.list.take() { st_cards_free(&mut l); } return; }
    if r.kind == 1 { if r.n != 0 { st_lyrics_plain(r.lyrics.as_deref().unwrap_or(&[])); } else { st_lyrics_parse(r.lyrics.as_deref()); if r.idx > 0 { for l in gSt.lines.iter_mut() { l.ms += r.idx; } } } gSt.lyricState = if gSt.nLines() != 0 { 2 } else { 3 }; if ws_is_on() { ws_lyrics(); } }
    else if r.kind == 2 { st_cards_free(&mut gSt.cards); let mut l = r.list.take().unwrap_or_default(); l.truncate(ST_MAXCARD); gSt.cards = l;
        let mut c = gSt.nCards() / 2; if !gAlbum.is_empty() { for i in 0..gSt.cards.len() { if wieq_s(&gSt.cards[i].title, &gAlbum) { c = i as i32; } } } sp_set(&mut gSt.spPos, c as f32); if ws_is_on() { ws_albums(); } }
    else if r.kind == 4 { st_cards_free(&mut gSt.songs); let mut l = r.list.take().unwrap_or_default(); l.truncate(ST_MAXSONG); gSt.songs = l; if ws_is_on() { ws_songs(); } }
    else if r.kind == 3 && r.idx < gSt.nCards() { let c = &mut gSt.cards[r.idx as usize]; if !c.art.is_null() { dispose_img(c.art as *mut GpImage); } c.art = r.art; r.art = null_mut(); c.faceOk = 0; }
    else if r.kind == 5 && r.idx < gSt.nSongs() { let c = &mut gSt.songs[r.idx as usize]; if !c.art.is_null() { dispose_img(c.art as *mut GpImage); } c.art = r.art; r.art = null_mut(); }
    if !r.art.is_null() { dispose_img(r.art as *mut GpImage); }
}
