from pathlib import Path
p = Path('src/search.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:80]; s = s.replace(a, b, 1)
rep('    o.replace("&amp;", "&")', '    let o = decode_num(&o);\n    o.replace("&amp;", "&")')
rep('fn pct_decode', r'''/// `&#246;` / `&#x27;` style entities.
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

fn pct_decode''')
rep('    if let Some(h) = get("html.duckduckgo.com", &format!("/html/?q={}&kl={}", enc(q), if ru { "ru-ru" } else { "us-en" })) {',
r'''    let hdr = format!("Content-Type: application/x-www-form-urlencoded\r\nAccept: text/html,application/xhtml+xml\r\nAccept-Language: {}\r\nReferer: https://html.duckduckgo.com/\r\n", if ru { "ru-RU,ru;q=0.9,en;q=0.8" } else { "en-US,en;q=0.9" });
    let body = format!("q={}&kl={}", enc(q), if ru { "ru-ru" } else { "us-en" });
    let ddg = crate::net::request("POST", "html.duckduckgo.com", "/html/", &hdr, Some(&body)).filter(|r| r.code == 200).map(|r| r.body);
    if let Some(h) = ddg {''')
rep('.unwrap_or("").replace("&amp;", "&");\n                let title', '.unwrap_or("").replace("&amp;", "&");\n                let url = bing_url(&url);\n                let title')
rep('get("www.bing.com", &format!("/search?q={}&setlang={}", enc(q), if ru { "ru" } else { "en" }))',
    r'''crate::net::request("GET", "www.bing.com", &format!("/search?q={}&setlang={}&cc={}", enc(q), if ru { "ru" } else { "en" }, if ru { "RU" } else { "US" }), "Accept-Language: ru-RU,ru;q=0.9,en;q=0.8\r\n", None).filter(|r| r.code == 200).map(|r| r.body)''')
rep('use crate::net::{enc, get, get_json};', 'use crate::net::{enc, get_json};')
p.write_text(s, encoding='utf-8', newline='\n'); print('search patched')
