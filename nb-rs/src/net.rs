//! HTTPS through WinHTTP (system proxy settings, no extra TLS library).

use windows::core::HSTRING;
use windows::Win32::Networking::WinHttp::*;

pub struct Resp {
    pub code: u32,
    pub body: String,
}

/// `method` GET/POST/PUT; `headers` CRLF-separated, may be empty.
pub fn request(method: &str, host: &str, path: &str, headers: &str, body: Option<&str>) -> Option<Resp> {
    unsafe {
        let ua = HSTRING::from("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36");
        let s = WinHttpOpen(&ua, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0);
        if s.is_null() { return None; }
        let _ = WinHttpSetTimeouts(s, 6000, 6000, 9000, 9000);
        let c = WinHttpConnect(s, &HSTRING::from(host), INTERNET_DEFAULT_HTTPS_PORT, 0);
        let mut out = None;
        if !c.is_null() {
            let r = WinHttpOpenRequest(c, &HSTRING::from(method), &HSTRING::from(path), None, None, std::ptr::null_mut(), WINHTTP_FLAG_SECURE);
            if !r.is_null() {
                let hw: Vec<u16> = headers.encode_utf16().collect();
                let b = body.unwrap_or("").as_bytes();
                let sent = WinHttpSendRequest(r, if hw.is_empty() { None } else { Some(&hw) }, if b.is_empty() { None } else { Some(b.as_ptr() as _) }, b.len() as u32, b.len() as u32, 0).is_ok();
                if sent && WinHttpReceiveResponse(r, std::ptr::null_mut()).is_ok() {
                    let mut code = 0u32;
                    let mut sz = 4u32;
                    let _ = WinHttpQueryHeaders(r, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut u32 as _), &mut sz, std::ptr::null_mut());
                    let mut data = Vec::new();
                    loop {
                        let mut av = 0u32;
                        if WinHttpQueryDataAvailable(r, &mut av).is_err() || av == 0 { break; }
                        let start = data.len();
                        data.resize(start + av as usize, 0);
                        let mut rd = 0u32;
                        if WinHttpReadData(r, data[start..].as_mut_ptr() as _, av, &mut rd).is_err() { data.truncate(start); break; }
                        data.truncate(start + rd as usize);
                    }
                    out = Some(Resp { code, body: String::from_utf8_lossy(&data).into_owned() });
                }
                let _ = WinHttpCloseHandle(r);
            }
            let _ = WinHttpCloseHandle(c);
        }
        let _ = WinHttpCloseHandle(s);
        out
    }
}

/// GET returning the body of a 200 response.
pub fn get(host: &str, path: &str) -> Option<String> {
    request("GET", host, path, "", None).filter(|r| r.code == 200).map(|r| r.body)
}

pub fn get_json(host: &str, path: &str) -> Option<serde_json::Value> {
    get(host, path).and_then(|b| serde_json::from_str(&b).ok())
}

/// Percent-encoding for query values.
pub fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o.push_str(&format!("%{b:02X}")),
        }
    }
    o
}
