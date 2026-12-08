from pathlib import Path
import sys
p = Path(sys.argv[1]) / 'wall_b.rs'; s = p.read_text(encoding='utf-8')
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80])
    s = s.replace(a, b, 1)

# numeric JSON field
ed("pub fn st_js(r: &[u8], a: usize, end: usize, key: &str) -> Option<WS> {",
   "/// numeric field (\"key\":123.4) inside r[a..end]\n"
   "pub fn st_jnum(r: &[u8], a: usize, end: usize, key: &str) -> f64 {\n"
   "    let pat = format!(\"\\\"{}\\\":\", key); let Some(i) = bfind_from(r, a, pat.as_bytes()) else { return 0.0 }; if i >= end { return 0.0; }\n"
   "    let mut q = i + pat.len(); while q < end && r[q] == b' ' { q += 1; } let st = q; while q < end && (r[q].is_ascii_digit() || r[q] == b'.') { q += 1; }\n"
   "    std::str::from_utf8(&r[st..q]).ok().and_then(|x| x.parse().ok()).unwrap_or(0.0)\n}\n"
   "pub fn st_js(r: &[u8], a: usize, end: usize, key: &str) -> Option<WS> {")

# collect every synced version with its length, then take the one whose length matches what is playing
ed("""ly = st_js(&raw, 0, e, "syncedLyrics"); if ly.is_none() && plain_txt.is_none()""",
   """ly = st_js(&raw, 0, e, "syncedLyrics"); if let Some(l) = &ly { cands.push((l.clone(), st_jnum(&raw, 0, e, "duration"))); } if ly.is_none() && plain_txt.is_none()""")
ed("let titles: [WS; 2] =", "let mut cands: Vec<(WS, f64)> = Vec::new();\n      /* the player reports the length a moment after the title: wait for it briefly, it picks the matching version */\n      for _ in 0..12 { if gMediaDurMs > 0 || st_stale(&j) { break; } Sleep(100); }\n      let titles: [WS; 2] =")
ed("""      if ly.is_none() && !st_stale(&j) { let q = wcap(&cf!("%ls %ls", &ca, &t2), 520);""",
   """      let md = gMediaDurMs as f64; let close = |c: &Vec<(WS, f64)>| md > 0.0 && c.iter().any(|x| (x.1 * 1000.0 - md).abs() < 2500.0);
      if (ly.is_none() || !close(&cands)) && !st_stale(&j) { let q = wcap(&cf!("%ls %ls", &ca, &t2), 520);""")
ed("""let mut pp = 0; while ly.is_none() { let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; ly = st_js(&raw, oa, oe, "syncedLyrics");""",
   """let mut pp = 0; let mut seen = 0; while seen < 20 { seen += 1; let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; let sl = st_js(&raw, oa, oe, "syncedLyrics"); if let Some(l) = &sl { cands.push((l.clone(), st_jnum(&raw, oa, oe, "duration"))); } if ly.is_none() { ly = sl; }""")
ed("""      if ly.is_none() { if let Some(p) = plain_txt.take()""",
   """      /* a music video is often longer than the song (intro scene before the music): the words then come later by that much */
      let mut shift = 0i32;
      if md > 0.0 && !cands.is_empty() { let mut bi = 0; for i in 1..cands.len() { if cands[i].1 > 0.0 && (cands[bi].1 <= 0.0 || (cands[i].1 * 1000.0 - md).abs() < (cands[bi].1 * 1000.0 - md).abs()) { bi = i; } }
          ly = Some(cands[bi].0.clone()); let delta = md - cands[bi].1 * 1000.0;
          let tl = String::from_utf16_lossy(&j.track).to_lowercase(); let video = ["video", "clip", "клип", "видео", "(mv", " mv", "[mv"].iter().any(|k| tl.contains(k));
          if cands[bi].1 > 0.0 && video && delta > 1500.0 && delta < 90000.0 { shift = delta as i32; }
          st_log(&format!("lyrics versions={} best={}s playing={}s shift={}ms", cands.len(), cands[bi].1, md / 1000.0, shift)); }
      if ly.is_none() { if let Some(p) = plain_txt.take()""")
ed("let mut r = st_res(j.gen, 1); r.lyrics = ly; r.n = plain as i32; st_post(r); }",
   "let mut r = st_res(j.gen, 1); r.lyrics = ly; r.n = plain as i32; r.idx = if plain { 0 } else { shift }; st_post(r); }")
ed("if r.kind == 1 { if r.n != 0 { st_lyrics_plain(r.lyrics.as_deref().unwrap_or(&[])); } else { st_lyrics_parse(r.lyrics.as_deref()); }",
   "if r.kind == 1 { if r.n != 0 { st_lyrics_plain(r.lyrics.as_deref().unwrap_or(&[])); } else { st_lyrics_parse(r.lyrics.as_deref()); if r.idx > 0 { for l in gSt.lines.iter_mut() { l.ms += r.idx; } } }")
p.write_text(s, encoding='utf-8')
print('ok')
