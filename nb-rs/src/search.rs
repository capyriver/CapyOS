//! Search tab: web results (DuckDuckGo, Bing when DuckDuckGo shows its anti-bot page) and music (Deezer).

use crate::net::{enc, get_json};

#[derive(Clone)]
pub struct Hit { pub title: String, pub sub: String, pub url: String, pub artist: String }

fn strip_tags(s: &str) -> String {
    let mut o = String::new();
    let mut tag = false;
    for ch in s.chars() { match ch { '<' => tag = true, '>' => tag = false, c if !tag => o.push(c), _ => {} } }
    let o = decode_num(&o);
    o.replace("&amp;", "&").replace("&quot;", "\"").replace("&#x27;", "'").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").trim().to_string()
}

/// `&#246;` / `&#x27;` style entities.
fn decode_num(s: &str) -> String {
    let mut o = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("&#") {
        o.push_str(&rest[..i]);
        let tail = &rest[i + 2..];
        let end = tail.find(';').filter(|e| *e <= 7);
        let v = end.and_then(|e| if tail.starts_with('x') || tail.starts_with('X') { u32::from_str_radix(&tail[1..e], 16).ok() } else { tail[..e].parse().ok() }).and_then(char::from_u32);
        match (v, end) { (Some(ch), Some(e)) => { o.push(ch); rest = &tail[e + 1..]; } _ => { o.push_str("&#"); rest = tail; } }
    }
    o.push_str(rest);
    o
}

/// Bing wraps results as bing.com/ck/a?...&u=a1<base64url of the address>.
fn bing_url(u: &str) -> String {
    let Some(b) = u.split("&u=a1").nth(1).map(|x| x.split('&').next().unwrap_or("")) else { return u.to_string() };
    let tbl = |c: u8| -> Option<u32> { Some(match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'-' | b'+' => 62, b'_' | b'/' => 63, _ => return None } as u32) };
    let (mut acc, mut bits, mut out) = (0u32, 0, Vec::new());
    for c in b.bytes() { let Some(v) = tbl(c) else { break }; acc = acc << 6 | v; bits += 6; if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); acc &= (1 << bits) - 1; } }
    String::from_utf8(out).ok().filter(|x| x.starts_with("http")).unwrap_or_else(|| u.to_string())
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() { if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) { o.push(v); i += 3; continue; } }
        o.push(if b[i] == b'+' { b' ' } else { b[i] }); i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

pub fn web(q: &str, ru: bool) -> Vec<Hit> {
    let mut out = vec![];
    let hdr = format!("Content-Type: application/x-www-form-urlencoded\r\nAccept: text/html,application/xhtml+xml\r\nAccept-Language: {}\r\nReferer: https://html.duckduckgo.com/\r\n", if ru { "ru-RU,ru;q=0.9,en;q=0.8" } else { "en-US,en;q=0.9" });
    let body = format!("q={}&kl={}", enc(q), if ru { "ru-ru" } else { "us-en" });
    let ddg = crate::net::request("POST", "html.duckduckgo.com", "/html/", &hdr, Some(&body)).filter(|r| r.code == 200).map(|r| r.body);
    if let Some(h) = ddg {
        for part in h.split("class=\"result__a\"").skip(1).take(8) {
            let href = part.split("href=\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("");
            let url = href.split("uddg=").nth(1).map(|u| pct_decode(u.split('&').next().unwrap_or(""))).unwrap_or_else(|| href.to_string());
            let title = strip_tags(part.split('>').skip(1).collect::<Vec<_>>().join(">").split("</a>").next().unwrap_or(""));
            let snip = part.split("result__snippet").nth(1).map(|x| strip_tags(x.split_once('>').map(|y| y.1).unwrap_or("").split("</a>").next().unwrap_or(""))).unwrap_or_default();
            if url.starts_with("http") && !title.is_empty() { out.push(Hit { title, sub: snip, url, artist: String::new() }); }
        }
    }
    if out.is_empty() {
        if let Some(h) = crate::net::request("GET", "www.bing.com", &format!("/search?q={}&setlang={}", enc(q), if ru { "ru" } else { "en" }), "Accept-Language: ru-RU,ru;q=0.9,en;q=0.8\r\n", None).filter(|r| r.code == 200).map(|r| r.body) {
            for part in h.split("<li class=\"b_algo\"").skip(1).take(8) {
                let a = part.split("<h2").nth(1).unwrap_or("");
                let url = a.split("href=\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("").replace("&amp;", "&");
                let url = bing_url(&url);
                let title = strip_tags(a.split_once('>').map(|y| y.1).unwrap_or("").split("</h2>").next().unwrap_or(""));
                let snip = part.split("<p").nth(1).map(|x| strip_tags(x.split_once('>').map(|y| y.1).unwrap_or("").split("</p>").next().unwrap_or(""))).unwrap_or_default();
                if url.starts_with("http") && !title.is_empty() { out.push(Hit { title, sub: snip, url, artist: String::new() }); }
            }
        }
    }
    out
}

pub fn music(q: &str) -> Vec<Hit> {
    let Some(v) = get_json("api.deezer.com", &format!("/search?q={}&limit=8", enc(q))) else { return vec![] };
    v["data"].as_array().cloned().unwrap_or_default().iter().map(|t| {
        let artist = t["artist"]["name"].as_str().unwrap_or("").to_string();
        Hit { title: t["title"].as_str().unwrap_or("").to_string(), sub: format!("{} · {}", artist, t["album"]["title"].as_str().unwrap_or("")), url: String::new(), artist }
    }).filter(|h| !h.title.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    #[test] #[ignore] fn ddg() {
        for (path, al) in [("/search?q=Rust%20programming%20language&setlang=ru&cc=RU", "Accept-Language: ru-RU,ru;q=0.9,en;q=0.8\r\n"), ("/search?q=Rust%20programming%20language&setlang=ru", ""), ("/search?q=Rust%20programming%20language", "")] {
            match crate::net::request("GET", "www.bing.com", path, al, None) { Some(r) => println!("{path} code {} len {} algo {}", r.code, r.body.len(), r.body.matches("b_algo").count()), None => println!("none") }
        }
        for h in super::web("Rust programming language", true) { println!("{} | {}", h.title, h.url); }
        for h in super::web("погода в Москве", true) { println!("{} | {}", h.title, h.url); }
    }
}
