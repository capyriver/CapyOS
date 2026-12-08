//! What the scene shows around a track: synced lyrics (lrclib), albums and top songs (Deezer),
//! and the official music video (YouTube Music catalogue, type OMV only). Same sources as 3.13.

use crate::net::{enc, get, get_json, request};
use crate::stage::js;
use serde_json::Value;

pub struct Card { pub title: String, pub sub: String, pub img: String }

/// Lyrics as the page expects them: state 2 = found, 3 = none; lines of (ms, words).
pub fn lyrics(artist: &str, title: &str, album: &str, dur_ms: i64) -> (i32, Vec<(i64, Vec<String>)>) {
    let mut path = format!("/api/get?artist_name={}&track_name={}", enc(artist), enc(title));
    if !album.is_empty() { path += &format!("&album_name={}", enc(album)); }
    if dur_ms > 0 { path += &format!("&duration={}", dur_ms / 1000); }
    let mut v = get_json("lrclib.net", &path);
    if v.as_ref().map_or(true, |v| v.get("syncedLyrics").and_then(|s| s.as_str()).is_none() && v.get("plainLyrics").and_then(|s| s.as_str()).is_none()) {
        // free-text search as a second try
        v = get_json("lrclib.net", &format!("/api/search?q={}", enc(&format!("{artist} {title}"))))
            .and_then(|a| a.as_array().and_then(|a| a.iter().find(|x| x.get("syncedLyrics").and_then(|s| s.as_str()).is_some()).cloned()));
    }
    let Some(v) = v else { return (3, vec![]) };
    if v.get("instrumental").and_then(|b| b.as_bool()) == Some(true) { return (3, vec![]); }
    if let Some(s) = v.get("syncedLyrics").and_then(|s| s.as_str()) {
        let mut lines = vec![];
        for l in s.lines() {
            let l = l.trim();
            if !l.starts_with('[') { continue; }
            let Some(end) = l.find(']') else { continue };
            let ts = &l[1..end];
            let mut p = ts.split(':');
            let (Some(m), Some(sec)) = (p.next().and_then(|x| x.parse::<f64>().ok()), p.next().and_then(|x| x.parse::<f64>().ok())) else { continue };
            let words: Vec<String> = l[end + 1..].split_whitespace().map(|w| w.to_string()).collect();
            lines.push((((m * 60.0 + sec) * 1000.0) as i64, words));
        }
        if !lines.is_empty() { return (2, lines); }
    }
    if let Some(s) = v.get("plainLyrics").and_then(|s| s.as_str()) {
        // unsynced: spread the lines over the song
        let ls: Vec<&str> = s.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        if !ls.is_empty() {
            let dur = if dur_ms > 0 { dur_ms } else { 200_000 };
            let step = dur * 85 / 100 / ls.len() as i64;
            return (2, ls.iter().enumerate().map(|(i, l)| (dur * 8 / 100 + i as i64 * step, l.split_whitespace().map(|w| w.to_string()).collect())).collect());
        }
    }
    (3, vec![])
}

fn deezer_artist(artist: &str) -> Option<u64> {
    let first = artist.split([',', '&']).next().unwrap_or(artist).trim();
    get_json("api.deezer.com", &format!("/search/artist?q={}&limit=3", enc(first)))?["data"][0]["id"].as_u64()
}

pub fn albums(artist: &str) -> Vec<Card> {
    let Some(id) = deezer_artist(artist) else { return vec![] };
    let Some(v) = get_json("api.deezer.com", &format!("/artist/{id}/albums?limit=60")) else { return vec![] };
    let mut out: Vec<Card> = vec![];
    for a in v["data"].as_array().cloned().unwrap_or_default() {
        let t = a["title"].as_str().unwrap_or("").to_string();
        if t.is_empty() || out.iter().any(|c| c.title.eq_ignore_ascii_case(&t)) { continue; }
        let year = a["release_date"].as_str().unwrap_or("").get(..4).unwrap_or("").to_string();
        let kind = match a["record_type"].as_str().unwrap_or("album") { "single" => "Single", "ep" => "EP", _ => "Album" };
        out.push(Card { title: t, sub: if year.is_empty() { kind.into() } else { format!("{year} · {kind}") }, img: a["cover_xl"].as_str().or(a["cover_big"].as_str()).unwrap_or("").to_string() });
        if out.len() >= 15 { break; }
    }
    out
}

pub fn songs(artist: &str) -> Vec<Card> {
    let Some(id) = deezer_artist(artist) else { return vec![] };
    let Some(v) = get_json("api.deezer.com", &format!("/artist/{id}/top?limit=10")) else { return vec![] };
    v["data"].as_array().cloned().unwrap_or_default().iter().map(|s| Card {
        title: s["title"].as_str().unwrap_or("").to_string(),
        sub: s["artist"]["name"].as_str().unwrap_or("").to_string(),
        img: s["album"]["cover_medium"].as_str().unwrap_or("").to_string(),
    }).filter(|c| !c.title.is_empty()).collect()
}

/// YouTube Music search; returns (first song, first official video), each with its row text.
fn ytm_search(q: &str) -> Option<Value> {
    let body = format!("{{\"context\":{{\"client\":{{\"clientName\":\"WEB_REMIX\",\"clientVersion\":\"1.20241106.01.00\",\"hl\":\"en\"}}}},\"query\":{}}}", js(q));
    let r = request("POST", "music.youtube.com", "/youtubei/v1/search?prettyPrint=false", "Content-Type: application/json\r\nOrigin: https://music.youtube.com\r\n", Some(&body))?;
    (r.code == 200).then(|| serde_json::from_str(&r.body).ok()).flatten()
}

/// Every result row: (videoId, musicVideoType, all text runs).
fn ytm_rows(v: &Value) -> Vec<(String, String, Vec<String>)> {
    fn walk(v: &Value, out: &mut Vec<(String, String, Vec<String>)>) {
        match v {
            Value::Object(m) => {
                if let Some(row) = m.get("musicResponsiveListItemRenderer").or(m.get("musicCardShelfRenderer")) {
                    let s = row.to_string();
                    let id = s.split("\"videoId\":\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("").to_string();
                    let ty = s.split("\"musicVideoType\":\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("").to_string();
                    let texts: Vec<String> = s.split("\"text\":\"").skip(1).filter_map(|x| x.split('"').next()).map(|x| x.to_string()).collect();
                    if !id.is_empty() { out.push((id, ty, texts)); }
                }
                for (_, x) in m { walk(x, out); }
            }
            Value::Array(a) => for x in a { walk(x, out) },
            _ => {}
        }
    }
    let mut out = vec![];
    walk(v, &mut out);
    out
}

fn norm(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }

/// The track's official music video (what YouTube Music shows in video mode).
pub fn clip(artist: &str, title: &str) -> Option<String> {
    let v = ytm_search(&format!("{artist} {title}"))?;
    let rows = ytm_rows(&v);
    let t = norm(title);
    rows.iter().find(|(_, ty, tx)| ty.ends_with("OMV") && tx.iter().any(|x| { let n = norm(x); !t.is_empty() && (n.contains(&t) || t.contains(&n) && n.len() > 2) }))
        .or_else(|| rows.iter().find(|(_, ty, _)| ty.ends_with("OMV")))
        .map(|r| r.0.clone())
}

/// The song itself for double-click: song type, exact title and the artist; never a karaoke or cover first.
pub fn ytm_song(artist: &str, title: &str) -> Option<String> {
    let v = ytm_search(&format!("{artist} {title}"))?;
    let (t, a) = (norm(title), norm(artist.split([',', '&']).next().unwrap_or(artist)));
    let mut best: Option<(i32, String)> = None;
    for (id, ty, tx) in ytm_rows(&v) {
        if !tx.iter().any(|x| norm(x).starts_with(&t)) { continue; }
        let mut sc = 2;
        if ty.ends_with("ATV") { sc += 4 } else if ty.ends_with("OMV") { sc += 3 }
        if !a.is_empty() && tx.iter().any(|x| norm(x).contains(&a)) { sc += 2 }
        if best.as_ref().map_or(true, |b| sc > b.0) { best = Some((sc, id)); }
    }
    best.filter(|b| b.0 >= 5).map(|b| b.1)
}

pub fn cards_json(kind: &str, cards: &[Card], center: usize) -> String {
    let items: Vec<String> = cards.iter().map(|c| format!("{{\"t\":{},\"s\":{},\"img\":{}}}", js(&c.title), js(&c.sub), js(&c.img))).collect();
    format!("{{\"type\":{},\"center\":{center},\"items\":[{}]}}", js(kind), items.join(","))
}

pub fn lyrics_json(state: i32, lines: &[(i64, Vec<String>)]) -> String {
    let l: Vec<String> = lines.iter().map(|(t, w)| format!("{{\"t\":{t},\"w\":[{}]}}", w.iter().map(|x| js(x)).collect::<Vec<_>>().join(","))).collect();
    format!("{{\"type\":\"lyrics\",\"state\":{state},\"lines\":[{}]}}", l.join(","))
}

#[allow(dead_code)]
pub fn ping() -> bool { get("lrclib.net", "/").is_some() }
