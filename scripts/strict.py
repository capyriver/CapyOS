import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
# parsed-title search
a = '''let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; if let Some(l) = st_js(&raw, oa, oe, "syncedLyrics") {'''
assert s.count(a) == 1, s.count(a)
s = s.replace(a, '''let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; if st_js(&raw, oa, oe, "trackName").map(|t| lnorm(&String::from_utf16_lossy(&t)) != lnorm(&pt)).unwrap_or(true) { continue; } if let Some(l) = st_js(&raw, oa, oe, "syncedLyrics") {''', 1)
# original free-text search: same title or the result is skipped
a = '''let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; let sl = st_js(&raw, oa, oe, "syncedLyrics");'''
assert s.count(a) == 1, s.count(a)
s = s.replace(a, '''let Some((oa, oe)) = st_obj(&raw, &mut pp, end) else { break }; { let want = lnorm(&split_title(&String::from_utf16_lossy(&j.track)).1); let tn = st_js(&raw, oa, oe, "trackName").map(|t| lnorm(&String::from_utf16_lossy(&t))).unwrap_or_default(); if tn != want && tn != lnorm(&String::from_utf16_lossy(&t2)) { continue; } } let sl = st_js(&raw, oa, oe, "syncedLyrics");''', 1)
open(p, 'w', encoding='utf-8').write(s); print('ok')
