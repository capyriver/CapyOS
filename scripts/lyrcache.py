import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
a = "    { let mut ly: Option<WS> = None; let mut plain = false;"
assert s.count(a) == 1, s.count(a)
s = s.replace(a, r'''    /* lyrics found before are on disk: shown at once, no network */
    let cache = lyr_cache_path(&j.artist, &j.track);
    if let Some(c) = cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) { if let Some((head, body)) = c.split_once('\n') { let h: Vec<&str> = head.split(' ').collect();
        if h.len() == 3 && h[0] == "CAPYLRC" { let mut r = st_res(j.gen, 1); r.lyrics = Some(w(body)); r.n = (h[1] == "1") as i32; r.idx = h[2].parse().unwrap_or(0); st_log("lyrics from cache"); st_post(r); }
        else { let _ = std::fs::remove_file(cache.as_ref().unwrap()); } } }
    let cached = cache.as_ref().map(|p| p.exists()).unwrap_or(false);
    if !cached { let mut ly: Option<WS> = None; let mut plain = false;''', 1)
a = "let mut r = st_res(j.gen, 1); r.lyrics = ly; r.n = plain as i32; r.idx = if plain { 0 } else { shift }; st_post(r); }"
assert s.count(a) == 1, s.count(a)
s = s.replace(a, r'''if let (Some(l), Some(p)) = (ly.as_ref(), cache.as_ref()) { if !st_stale(&j) && !l.is_empty() { let _ = std::fs::write(p, format!("CAPYLRC {} {}\n{}", plain as i32, if plain { 0 } else { shift }, String::from_utf16_lossy(cut0(l)))); } }
      let mut r = st_res(j.gen, 1); r.lyrics = ly; r.n = plain as i32; r.idx = if plain { 0 } else { shift }; st_post(r); }''', 1)
a = "fn lnorm(s: &str) -> String {"
s = s.replace(a, r'''/// %LOCALAPPDATA%\CapyOS\Lyrics\<hash>.lrc for this artist + title
fn lyr_cache_path(artist: &[u16], track: &[u16]) -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?; let dir = std::path::PathBuf::from(base).join("CapyOS").join("Lyrics"); std::fs::create_dir_all(&dir).ok()?;
    let mut h: u64 = 0xcbf29ce484222325; for &c in artist.iter().chain([0x1Fu16].iter()).chain(track.iter()) { h ^= c as u64; h = h.wrapping_mul(0x100000001b3); }
    Some(dir.join(format!("{:016x}.lrc", h)))
}
''' + a, 1)
open(p, 'w', encoding='utf-8').write(s); print('ok')
