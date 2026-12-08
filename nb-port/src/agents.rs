// ---- agents.rs (Ultra): Claude / Codex tasks found on this PC, no sign-in needed ----
// Claude (desktop app + Claude Code) writes every session to %USERPROFILE%\.claude\projects\**\*.jsonl and Codex to
// %USERPROFILE%\.codex\sessions\**\*.jsonl. A thread waits for writes there (ReadDirectoryChangesW, no polling) and reads
// only the tail of the changed file: working / done, the task title and what it is doing right now (last tool call or text).
// The Claude and ChatGPT tabs of the panel list these tasks; a finished task pops a card out of the island.
pub const WM_AGENT: u32 = WM_APP + 54;
pub const AGENT_AUMID: [&str; 2] = ["Claude_pzs8sxrjxfjjc!Claude", "OpenAI.Codex_2p2nqsd0c76g0!App"];
pub struct AgentEv { pub path: String, pub brand: i32, pub busy: bool, pub start_ms: i64, pub last_ms: i64, pub title: String, pub act: String, pub kind: i32, pub initial: bool, pub link: String, pub quiet: bool }
pub struct Agent { pub path: String, pub brand: i32, pub busy: bool, pub t0: u32, pub title: WS, pub act: WS, pub kind: i32, pub seen: u32, pub done_at: u32, pub last_ms: i64, pub link: String, pub card_due: u32 }
/// a finished turn waits this long before the "done" card: Claude often ends a turn and goes on right away
const AGENT_CARD_DELAY: u32 = 6000; const AGENT_TIMER: usize = 26;
pub static mut gAgents: Vec<Agent> = Vec::new(); pub static mut gAgentDoneAt: [u32; 2] = [0, 0];

fn utc_ms() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0) }
/// "2026-11-23T04:21:10.123Z" -> unix ms
fn iso_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes(); if b.len() < 19 { return None; } let n = |a: usize, l: usize| -> Option<i64> { s.get(a..a + l)?.parse::<i64>().ok() };
    let (y, mo, d, h, mi, se) = (n(0, 4)?, n(5, 2)?, n(8, 2)?, n(11, 2)?, n(14, 2)?, n(17, 2)?);
    let ms = if b.len() > 20 && b[19] == b'.' { s[20..].chars().take_while(|c| c.is_ascii_digit()).take(3).collect::<String>().parse::<i64>().unwrap_or(0) } else { 0 };
    let (yy, mm) = if mo <= 2 { (y - 1, mo + 9) } else { (y, mo - 3) }; let era = yy.div_euclid(400); let yoe = yy - era * 400; let doy = (153 * mm + 2) / 5 + d - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468; Some(((days * 86400 + h * 3600 + mi * 60 + se) * 1000) + ms)
}
fn tail_lines(path: &str, max: u64) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom}; let Ok(mut f) = std::fs::File::open(path) else { return Vec::new() }; let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let from = len.saturating_sub(max); if f.seek(SeekFrom::Start(from)).is_err() { return Vec::new(); } let mut b = Vec::new(); let _ = f.read_to_end(&mut b);
    let s = String::from_utf8_lossy(&b); let mut v: Vec<String> = s.split('\n').map(|l| l.to_string()).collect(); if from > 0 && !v.is_empty() { v.remove(0); } v
}
fn one_line(s: &str, n: usize) -> String { let t: String = s.split_whitespace().collect::<Vec<_>>().join(" "); t.chars().take(n).collect() }
fn text_of(c: &serde_json::Value) -> Option<String> {
    if let Some(s) = c.as_str() { return Some(s.to_string()); }
    if let Some(a) = c.as_array() { for x in a { if x["type"] == "tool_result" { return None; } if let Some(t) = x["text"].as_str() { return Some(t.to_string()); } if let Some(t) = x["input_text"].as_str() { return Some(t.to_string()); } } }
    None
}
fn base_name(p: &str) -> String { p.rsplit(['\\', '/']).next().unwrap_or(p).to_string() }
/// "what it is doing": a tool call in plain words
unsafe fn tool_words(name: &str, inp: &serde_json::Value) -> String {
    let arg = |k: &str| inp[k].as_str().map(|s| s.to_string());
    let cmd = arg("command").or_else(|| arg("cmd")).or_else(|| inp["command"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ")));
    let file = arg("file_path").or_else(|| arg("path")).or_else(|| arg("notebook_path")).map(|p| base_name(&p));
    let low = name.to_ascii_lowercase();
    let (verb, what): (&str, Option<String>) = if low == "bash" || low == "powershell" || low == "shell" || low.contains("exec") || low == "local_shell" { (WL("Terminal", "Терминал", "终端"), cmd.or_else(|| arg("description"))) }
        else if ["edit", "write", "multiedit", "apply_patch", "notebookedit"].contains(&low.as_str()) { (WL("Editing", "Правит", "编辑"), file.or(Some("код".into()))) }
        else if low == "read" || low == "view" { (WL("Reading", "Читает", "阅读"), file) }
        else if low == "grep" || low == "glob" || low.contains("search") && !low.contains("web") { (WL("Searching", "Ищет", "搜索"), arg("pattern").or_else(|| arg("query"))) }
        else if low.contains("web") || low.contains("fetch") { (WL("Browsing", "Смотрит в сети", "浏览"), arg("url").or_else(|| arg("query"))) }
        else if low == "agent" || low == "task" { (WL("Helper", "Помощник", "助手"), arg("description")) }
        else if low.contains("todo") || low.contains("plan") { (WL("Planning", "Планирует", "规划"), None) }
        else { (name, arg("description").or(cmd).or(file)) };
    match what { Some(w) if !w.trim().is_empty() => format!("{}: {}", verb, one_line(&w, 90)), _ => verb.to_string() }
}
/// state of one session file
fn file_stem(p: &str) -> String { let b = base_name(p); b.trim_end_matches(".jsonl").to_string() }
/// Claude Desktop: (app session id, title) for a CLI session id
fn claude_desk(cli: &str) -> Option<(String, String)> {
    let mut roots = Vec::new();
    if let Ok(la) = std::env::var("LOCALAPPDATA") { if let Ok(rd) = std::fs::read_dir(format!("{}\\Claude-Data", la)) { for e in rd.flatten() { roots.push(e.path().join("claude-code-sessions")); } } }
    if let Ok(ad) = std::env::var("APPDATA") { roots.push(std::path::PathBuf::from(format!("{}\\Claude\\claude-code-sessions", ad))); }
    fn walk(d: &std::path::Path, cli: &str, depth: i32) -> Option<(String, String)> {
        let rd = std::fs::read_dir(d).ok()?;
        for e in rd.flatten() { let p = e.path();
            if p.is_dir() { if depth < 3 { if let Some(r) = walk(&p, cli, depth + 1) { return Some(r); } } continue; }
            let n = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(); if !n.starts_with("local_") || !n.ends_with(".json") { continue; }
            let Ok(s) = std::fs::read_to_string(&p) else { continue }; if !s.contains(cli) { continue; }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) else { continue };
            if v["cliSessionId"].as_str() == Some(cli) || v["lastAssistantCliSessionId"].as_str() == Some(cli) { return Some((v["sessionId"].as_str().unwrap_or("").to_string(), v["title"].as_str().unwrap_or("").to_string())); } }
        None
    }
    for r in roots { if let Some(x) = walk(&r, cli, 0) { return Some(x); } } None
}
/// Codex: thread name from ~/.codex/session_index.jsonl (the last line for an id wins)
fn codex_name(id: &str) -> String {
    let Ok(h) = std::env::var("USERPROFILE") else { return String::new() }; let Ok(s) = std::fs::read_to_string(format!("{}\\.codex\\session_index.jsonl", h)) else { return String::new() };
    let mut name = String::new(); for l in s.lines() { if !l.contains(id) { continue; } if let Ok(v) = serde_json::from_str::<serde_json::Value>(l) { if v["id"].as_str() == Some(id) { if let Some(n) = v["thread_name"].as_str() { if !n.is_empty() { name = n.to_string(); } } } } }
    name
}
/// text between <tag> and </tag>, every occurrence
fn tag_vals(s: &str, tag: &str) -> Vec<String> {
    let (o, c) = (format!("<{}>", tag), format!("</{}>", tag)); let mut v = Vec::new(); let mut r = s;
    while let Some(i) = r.find(&o) { let a = &r[i + o.len()..]; let Some(j) = a.find(&c) else { break }; v.push(a[..j].trim().to_string()); r = &a[j + c.len()..]; }
    v
}
/// Claude: work still running after the turn ended — background commands / helpers (run_in_background) that have not
/// sent their <task-notification> yet, or a ScheduleWakeup. Claude comes back by itself when they finish, so the task is not done.
/// Returns (how many, what the newest one is).
unsafe fn claude_pending(path: &str) -> (i32, String) {
    // launches can be far back (long renders): read a big tail, but parse only the lines that can matter
    let lines = tail_lines(path, 6 * 1024 * 1024);
    let mut bg: Vec<(String, String, String)> = Vec::new(); // (tool_use id, task id, what)
    let mut wake = String::new();
    for l in &lines {
        let notif = l.contains("<task-notification>");
        if !(l.contains("run_in_background") || l.contains("in background with ID") || l.contains("moved to the background") || notif || l.contains("ScheduleWakeup") || l.contains("TaskStop") || l.contains("KillShell") || l.contains("KillBash") || (!wake.is_empty() && l.contains("\"type\":\"user\""))) { continue; }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(l) else { continue }; if v["isSidechain"] == true { continue; }
        let ty = v["type"].as_str().unwrap_or(""); let c = &v["message"]["content"];
        if ty == "assistant" { if let Some(a) = c.as_array() { for x in a { if x["type"] != "tool_use" { continue; } let inp = &x["input"]; let nm = x["name"].as_str().unwrap_or("");
            if inp["run_in_background"] == true { let what = match inp["description"].as_str() { Some(d) if !d.trim().is_empty() => one_line(d, 90), _ => tool_words(nm, inp) };
                bg.push((x["id"].as_str().unwrap_or("").to_string(), String::new(), what)); }
            else if nm == "ScheduleWakeup" { wake = if inp["stop"] == true { String::new() } else { WL("Will continue later", "Продолжит позже", "稍后继续").to_string() }; }
            else if nm == "TaskStop" || nm == "KillShell" || nm == "KillBash" { let id = inp["task_id"].as_str().or(inp["shell_id"].as_str()).or(inp["bash_id"].as_str()).unwrap_or(""); if !id.is_empty() { bg.retain(|b| b.1 != id); } } } } }
        else if ty == "user" {
            if let Some(a) = c.as_array() { for x in a { if x["type"] != "tool_result" { continue; } let tid = x["tool_use_id"].as_str().unwrap_or("");
                let s = x["content"].as_str().map(|s| s.to_string()).or_else(|| text_of(&x["content"])).unwrap_or_default();
                // a normal command that ran past its timeout keeps running in the background
                if let Some(i) = s.find("moved to the background (ID: ") { let id: String = s[i + 29..].chars().take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-').collect();
                    if !id.is_empty() && !bg.iter().any(|b| b.0 == tid) { bg.push((tid.to_string(), id, WL("Terminal", "Терминал", "终端").to_string())); } continue; }
                let Some(k) = bg.iter().position(|b| b.0 == tid) else { continue };
                if x["is_error"] == true { bg.remove(k); continue; }
                if let Some(i) = s.find("with ID: ") { bg[k].1 = s[i + 9..].chars().take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-').collect(); }
                else if let Some(i) = s.find("agentId: ") { bg[k].1 = s[i + 9..].chars().take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-').collect(); } } }
            else if let Some(s) = c.as_str() { if !s.trim_start().starts_with("<task-notification>") { wake.clear(); } }
        }
        if notif && (ty == "user" || ty == "queue-operation") {
            let s = if ty == "user" { text_of(c).unwrap_or_default() } else { v["content"].as_str().unwrap_or("").to_string() };
            if s.trim_start().starts_with("<task-notification>") { let (uids, tids) = (tag_vals(&s, "tool-use-id"), tag_vals(&s, "task-id")); bg.retain(|b| !uids.contains(&b.0) && (b.1.is_empty() || !tids.contains(&b.1))); }
        }
    }
    let n = bg.len() as i32 + (!wake.is_empty()) as i32;
    let what = if let Some(b) = bg.last() { format!("{} \u{00B7} {}", WL("Waiting for a background task", "Ждёт фоновую задачу", "等待后台任务"), b.2) } else { wake };
    (n, what)
}
/// background helper sessions of plugins (claude-mem observer etc.) are not the user's tasks
fn agent_skip(p: &str) -> bool { let l = p.to_ascii_lowercase(); l.contains("observer-sessions") || l.contains("claude-mem") || l.contains("subagents") }
unsafe fn agent_state(path: &str) -> Option<AgentEv> {
    if agent_skip(path) { return None; }
    let codex = path.to_ascii_lowercase().contains("\\.codex\\"); let lines = tail_lines(path, 384 * 1024);
    let (mut busy, mut decided, mut start, mut last, mut title, mut prompt, mut act) = (false, false, 0i64, 0i64, String::new(), String::new(), String::new());
    for l in lines.iter().rev() {
        if l.len() < 2 { continue; } let Ok(v) = serde_json::from_str::<serde_json::Value>(l) else { continue; }; let ty = v["type"].as_str().unwrap_or("");
        let ts = iso_ms(v["timestamp"].as_str().unwrap_or("")).unwrap_or(0); if last == 0 && ts > 0 { last = ts; }
        if codex {
            let p = &v["payload"]; let pt = p["type"].as_str().unwrap_or("");
            if act.is_empty() { if ty == "response_item" && (pt == "function_call" || pt == "custom_tool_call" || pt == "local_shell_call") { let args = p["arguments"].as_str().and_then(|a| serde_json::from_str::<serde_json::Value>(a).ok()).unwrap_or_else(|| p["input"].clone()); act = tool_words(p["name"].as_str().unwrap_or("shell"), &args); }
                else if (ty == "event_msg" && pt == "agent_message") { act = one_line(p["message"].as_str().unwrap_or(""), 110); } else if ty == "response_item" && pt == "message" && p["role"] == "assistant" { act = one_line(&text_of(&p["content"]).unwrap_or_default(), 110); } }
            if !decided && ty == "event_msg" && (pt == "task_started" || pt == "task_complete" || pt == "turn_aborted") { decided = true; busy = pt == "task_started"; start = ts; if pt == "task_complete" && act.is_empty() { act = one_line(p["last_agent_message"].as_str().unwrap_or(""), 110); } }
            if prompt.is_empty() && ((ty == "event_msg" && pt == "user_message") || (ty == "response_item" && pt == "message" && p["role"] == "user")) {
                let t = p["message"].as_str().map(|s| s.to_string()).or_else(|| text_of(&p["content"])).unwrap_or_default(); if !t.trim().is_empty() && !t.trim_start().starts_with('<') { prompt = t; } }
            if decided && !prompt.is_empty() && !act.is_empty() { break; }
        } else {
            if v["isSidechain"] == true { continue; }
            if title.is_empty() && ty == "custom-title" { title = v["customTitle"].as_str().unwrap_or("").to_string(); }
            if prompt.is_empty() && ty == "last-prompt" { prompt = v["lastPrompt"].as_str().unwrap_or("").to_string(); }
            if act.is_empty() && ty == "assistant" { if let Some(a) = v["message"]["content"].as_array() {
                if let Some(t) = a.iter().rev().find(|x| x["type"] == "tool_use") { act = tool_words(t["name"].as_str().unwrap_or(""), &t["input"]); }
                else if let Some(t) = a.iter().rev().find(|x| x["type"] == "text") { act = one_line(t["text"].as_str().unwrap_or(""), 110); } } }
            if !decided && (ty == "assistant" || ty == "user") {
                decided = true;
                if ty == "assistant" { let sr = v["message"]["stop_reason"].as_str().unwrap_or(""); busy = sr == "tool_use" || sr.is_empty(); } else { busy = true; }
                start = ts; }
            if decided && busy && ty == "user" { if let Some(t) = text_of(&v["message"]["content"]) { if !t.trim_start().starts_with('<') { start = ts; if prompt.is_empty() { prompt = t; } } } }
            if decided && !title.is_empty() && !act.is_empty() && (!busy || !prompt.is_empty()) { break; }
        }
    }
    if !decided { return None; }
    // the turn ended but background work is still running: Claude will come back by itself -> still working, no card
    let mut wait = 0;
    if !codex && !busy && (last == 0 || utc_ms() - last < 6 * 3600 * 1000) { let (n, what) = claude_pending(path); if n > 0 { wait = n; busy = true; if !what.is_empty() { act = what; } } }
    // a session nobody wrote to for a long time is not running any more (closed window, crash): drop it silently, no card
    let mut quiet = false; let limit = if wait > 0 { 6 * 3600 * 1000 } else { 20 * 60 * 1000 };
    if busy && last > 0 && utc_ms() - last > limit { busy = false; quiet = true; }
    let stem = file_stem(path); let mut link = String::new();
    if codex { let id = if stem.len() >= 36 { stem[stem.len() - 36..].to_string() } else { stem.clone() }; let n = codex_name(&id); if !n.is_empty() { title = n; } link = format!("codex://threads/{}", id); }
    else if let Some((local, t)) = claude_desk(&stem) { if !t.is_empty() { title = t; } if local.starts_with("local_") { link = format!("claude://code/continue?session={}", local); } }
    let t = if !title.is_empty() { title } else { prompt };
    Some(AgentEv { path: path.to_string(), brand: codex as i32, busy, start_ms: start, last_ms: last, title: one_line(&t, 120), act, kind: 1, initial: false, link, quiet })
}
pub unsafe fn agents_start() {
    // dev: --agent-probe <file.jsonl> (last argument) -> %TEMP%\nb_agent.log: what CapyOS thinks about that session
    if gDev != 0 { if let Some(r) = cmd_after("--agent-probe ") { let p = String::from_utf16_lossy(&r).trim().trim_matches('"').to_string();
        let t = std::time::Instant::now(); let st = agent_state(&p); let us = t.elapsed().as_micros(); let (pn, pw) = claude_pending(&p);
        let s = match st { Some(e) => format!("busy={} quiet={} pending={} us={}\nact={}\ntitle={}\nwait={}\n", e.busy, e.quiet, pn, us, e.act, e.title, pw), None => "none\n".into() };
        let _ = std::fs::write(format!("{}\\nb_agent.log", std::env::var("TEMP").unwrap_or_default()), s); ExitProcess(0); } }
    if cmd_has("--offscreen") && !cmd_has("--agents-live") { return; }
    let home = String::from_utf16_lossy(&env_var("USERPROFILE"));
    // dev: CAPYOS_AGENTS_ROOT = a test folder instead of the real Claude/Codex logs
    let test = if gDev != 0 { std::env::var("CAPYOS_AGENTS_ROOT").ok() } else { None };
    let roots = match test { Some(t) => vec![t], None => vec![format!("{}\\.claude\\projects", home), format!("{}\\.codex\\sessions", home)] };
    for root in roots { if std::path::Path::new(&root).is_dir() { spawn(move || unsafe { agent_watch(root) }); } }
    // dev: CAPYOS_FAKE_APP_TOAST = "brand:ms,ms,..." -> the app's own "finished" toast arrives at these times after start
    if gDev != 0 { if let Ok(s) = std::env::var("CAPYOS_FAKE_APP_TOAST") { if let Some((b, ts)) = s.split_once(':') { let b: i32 = b.parse().unwrap_or(1);
        let ts: Vec<u64> = ts.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        spawn(move || unsafe { let t0 = std::time::Instant::now(); for t in ts { let el = t0.elapsed().as_millis() as u64; if t > el { Sleep((t - el) as u32); }
            agent_post(AgentEv { path: String::new(), brand: b, busy: false, start_ms: 0, last_ms: 0, title: "fake app toast".into(), act: String::new(), kind: 99, initial: false, link: String::new(), quiet: false }); } }); } } }
}
unsafe fn agent_post(e: AgentEv) { PostMessageW(gW, WM_AGENT, 0, Box::into_raw(Box::new(e)) as isize); }
fn recent_files(root: &str, within_s: u64, out: &mut Vec<String>, depth: i32) {
    let Ok(rd) = std::fs::read_dir(root) else { return }; let now = std::time::SystemTime::now();
    for e in rd.flatten() { let p = e.path(); let Ok(m) = e.metadata() else { continue };
        if m.is_dir() { if depth < 4 && p.file_name().map(|n| n != "subagents" && n != "tool-results").unwrap_or(true) { recent_files(&p.to_string_lossy(), within_s, out, depth + 1); } }
        else if p.extension().map(|x| x == "jsonl").unwrap_or(false) { if let Ok(t) = m.modified() { if now.duration_since(t).map(|d| d.as_secs() < within_s).unwrap_or(true) { out.push(p.to_string_lossy().to_string()); } } } }
}
unsafe fn agent_watch(root: String) {
    use windows_sys::Win32::Storage::FileSystem::*;
    // sessions of the last 12 hours, so the tabs are not empty after a start
    { let mut v = Vec::new(); recent_files(&root, 12 * 3600, &mut v, 0); for p in v { if let Some(mut e) = agent_state(&p) { e.initial = true; agent_post(e); } } }
    let rz = zs(&root); let h = CreateFileW(rz.as_ptr(), FILE_LIST_DIRECTORY, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, null(), OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, 0);
    if h == INVALID_HANDLE_VALUE { return; }
    let mut buf = vec![0u8; 64 * 1024]; let mut pending: std::collections::HashSet<String> = std::collections::HashSet::new();
    loop {
        let mut got = 0u32;
        let ok = ReadDirectoryChangesW(h, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, 1, FILE_NOTIFY_CHANGE_SIZE | FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME, &mut got, null_mut(), None);
        if ok == 0 { Sleep(3000); continue; }
        let mut off = 0usize;
        while got > 0 && off < got as usize { let fi = &*(buf.as_ptr().add(off) as *const FILE_NOTIFY_INFORMATION); let nl = fi.FileNameLength as usize / 2;
            let name = String::from_utf16_lossy(std::slice::from_raw_parts(fi.FileName.as_ptr(), nl)); if name.ends_with(".jsonl") && !name.contains("subagents") { pending.insert(format!("{}\\{}", root, name)); }
            if fi.NextEntryOffset == 0 { break; } off += fi.NextEntryOffset as usize; }
        // writes come in bursts: settle 200 ms, then read each changed file once
        Sleep(200); for p in pending.drain() { if let Some(e) = agent_state(&p) { agent_post(e); } }
    }
}
/// UI thread: a session changed
pub unsafe fn agent_msg(e: Box<AgentEv>) {
    if e.kind == 99 { agent_log("APP TOAST in");
        let it = NfItem { kind: 0, nid: 1, aumid: AGENT_AUMID[e.brand as usize & 1].to_string(), app: WS::new(), sub: WS::new(), title: w(&e.title), body: w("app"), icon: null_mut(), avatar: null_mut(),
            launch: String::new(), proto: false, input: String::new(), reply_args: String::new(), mode: 0, task: 0, acc: 0xFF3FD3A6 };
        nf_push(Box::new(it)); return; }
    agent_log(&format!("EV busy={} quiet={} act={}", e.busy, e.quiet, e.act));
    let n = now(); let el = (utc_ms() - e.start_ms).clamp(0, 12 * 3600 * 1000) as u32; let t0 = if e.start_ms > 0 { n.wrapping_sub(el) } else { n };
    let ago = (utc_ms() - e.last_ms).clamp(0, 12 * 3600 * 1000) as u32;
    match gAgents.iter().position(|a| a.path == e.path) {
        Some(i) => { let a = &mut gAgents[i]; let was = a.busy; a.seen = n; if !e.title.is_empty() { a.title = w(&e.title); } if !e.act.is_empty() { a.act = w(&e.act); } a.last_ms = e.last_ms; if !e.link.is_empty() { a.link = e.link.clone(); }
            // busy again before the card went out = only a stage ended: no card, keep the original start time
            if e.busy { if !was && a.card_due == 0 { a.t0 = t0; } a.busy = true; a.card_due = 0; }
            else if was { a.busy = false; a.done_at = n;
                // the card goes out only if the session stays finished for AGENT_CARD_DELAY (agent_tick)
                if !e.quiet && n.wrapping_sub(a.t0) > 4000 { a.card_due = n.wrapping_add(AGENT_CARD_DELAY); SetTimer(gW, AGENT_TIMER, AGENT_CARD_DELAY + 50, None); } } }
        None => { gAgents.push(Agent { path: e.path.clone(), brand: e.brand, busy: e.busy, t0, title: w(&e.title), act: w(&e.act), kind: e.kind, seen: n, done_at: if e.busy { 0 } else { n.wrapping_sub(ago) }, last_ms: e.last_ms, link: e.link.clone(), card_due: 0 }); }
    }
    // keep the newest 30 sessions
    if gAgents.len() > 30 { gAgents.sort_by(|a, b| b.last_ms.cmp(&a.last_ms)); gAgents.truncate(30); }
    kick();
}
/// timer AGENT_TIMER: send the "done" cards of sessions that stayed finished
pub unsafe fn agent_tick() {
    KillTimer(gW, AGENT_TIMER); let n = now(); let mut next = 0u32; let mut cards = Vec::new();
    for a in gAgents.iter_mut() { if a.card_due == 0 { continue; } if a.busy { a.card_due = 0; continue; }
        let left = a.card_due.wrapping_sub(n) as i32; if left > 0 { next = if next == 0 { left as u32 } else { next.min(left as u32) }; continue; }
        a.card_due = 0;
        // the app already showed its own toast for this end (it came before our card was due): no second sound
        let at = gAgentAppToastAt[a.brand as usize]; if at != 0 && at.wrapping_sub(a.done_at.wrapping_sub(8000)) as i32 >= 0 && (n.wrapping_sub(at) as i32) < 20000 { agent_log("SKIP card, app toast first"); continue; }
        cards.push((a.brand, a.done_at.wrapping_sub(a.t0), a.title.clone(), a.act.clone(), a.link.clone())); }
    for (b, d, t, ac, l) in cards { agent_done_card(b, d, &t, &ac, &l); }
    if next > 0 { SetTimer(gW, AGENT_TIMER, next + 50, None); }
}
/// dev log %TEMP%\nb_agent.log
unsafe fn agent_log(s: &str) { if gDev == 0 { return; } use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}\\nb_agent.log", std::env::var("TEMP").unwrap_or_default())) { let _ = writeln!(f, "{} {}", now(), s); } }
unsafe fn agent_done_card(brand: i32, dur: u32, title: &[u16], act: &[u16], link: &str) {
    agent_log(&format!("CARD {} {}", String::from_utf16_lossy(title), dur));
    gAgentDoneAt[brand as usize] = now(); let s = dur / 1000; let aumid = AGENT_AUMID[brand as usize];
    let (name, px) = app_info(aumid); let icon = px.as_ref().map(|p| bmp_from_px(p)).unwrap_or(null_mut()); let acc = px.as_ref().map(px_accent).unwrap_or(if brand == 0 { 0xFFE8916F } else { 0xFF3FD3A6 });
    let nm = String::from_utf16_lossy(&name);
    let body = if !act.is_empty() { act.to_vec() } else if !title.is_empty() { title.to_vec() } else { w(WL("Finished", "Завершено", "已完成")) };
    let head = if title.is_empty() { format!("{}: {}", nm, WL("task done", "задача готова", "任务完成")) } else { format!("{} \u{2713} {}", nm, String::from_utf16_lossy(title)) };
    let it = NfItem { kind: 0, nid: 0, aumid: aumid.to_string(), app: w(&format!("{}:{:02}", s / 60, s % 60)), sub: WS::new(), title: w(&head),
        body, icon, avatar: null_mut(), launch: link.to_string(), proto: !link.is_empty(), input: String::new(), reply_args: String::new(), mode: 0, task: 1, acc };
    nf_push(Box::new(it));
}
/// the app's own "finished" toast (Codex sends one at every task end) next to our card would be a second sound:
/// it is dropped while our card is waiting (card_due) or was just shown; if it came first, our card is skipped (agent_tick)
pub static mut gAgentAppToastAt: [u32; 2] = [0, 0];
pub unsafe fn agent_dup(aumid: &str) -> bool { for b in 0..2 { if aumid != AGENT_AUMID[b] { continue; }
    if gAgentDoneAt[b] != 0 && now().wrapping_sub(gAgentDoneAt[b]) < 12000 { agent_log("DUP app toast after card"); return true; }
    if gAgents.iter().any(|a| a.brand == b as i32 && a.card_due != 0) { agent_log("DUP app toast while card waits"); return true; }
    gAgentAppToastAt[b] = now(); } false }
pub unsafe fn agent_live() -> Option<(i32, u32, WS, i32, i32)> { None }

// ---------- the Claude / ChatGPT tab: a clean list of tasks ----------
pub static mut gAgRows: Vec<String> = Vec::new();
pub const ID_AG_ROW0: i32 = 778; pub const ID_AG_OPEN: i32 = 790 - 2;   // 778..787 rows, 788 open app
fn ago_txt(ms: u32) -> String { let s = ms / 1000; unsafe { if s < 60 { WL("just now", "только что", "刚刚").to_string() } else if s < 3600 { format!("{} {}", s / 60, WL("min ago", "мин назад", "分钟前")) } else { format!("{} {}", s / 3600, WL("h ago", "ч назад", "小时前")) } } }
pub unsafe fn agent_panel(brand: i32) {
    const NM: [&str; 2] = ["Claude", "ChatGPT"]; let n = now(); let ph = (n % 100000) as f32 / 1000.0; let a0 = gA;
    let mut list: Vec<&Agent> = gAgents.iter().filter(|a| a.brand == brand).collect();
    list.sort_by(|a, b| b.busy.cmp(&a.busy).then(b.last_ms.cmp(&a.last_ms)));
    let running = list.iter().filter(|a| a.busy).count();
    ai_tile(brand, 24.0, 126.0, 26.0, 8.0);
    txt(NM[brand as usize], 58.0, 124.0, 160.0, 30.0, 15.0, 1, C_TXT, 0, 1, 1);
    { let lab = if running > 0 { format!("{} {}", running, WL("running", "в работе", "进行中")) } else { WL("idle", "ничего не делает", "空闲").to_string() };
      let x0 = 64.0 + txt_w(NM[brand as usize], 15.0, 1) + 8.0; let cw = txt_w(&lab, 11.5, 1) + 30.0;
      if running > 0 { gSysAnim = 1; run_frame(x0, 127.0, cw, 24.0, 12.0, 0x18FFFFFF, 0xC0FFFFFF, 1.2, ph / 2.2); } else { fill_rr(x0, 127.0, cw, 24.0, 12.0, C_CARD); }
      circle(x0 + 13.0, 139.0, 3.5, if running > 0 { lerpc(0x60FFFFFF, 0xFF30D158, (ph * std::f32::consts::TAU).sin() * 0.5 + 0.5) } else { 0x50FFFFFF }); txt(&lab, x0 + 22.0, 127.0, cw - 26.0, 24.0, 11.5, 1, C_TXT2, 0, 1, 1); }
    button(ID_AG_OPEN, 520.0, 124.0, 130.0, 30.0, if brand == 0 { WL("Open Claude", "Открыть Claude", "打开 Claude") } else { WL("Open Codex", "Открыть Codex", "打开 Codex") }, 0);
    { let x = 656.0f32; reg(ID_AI_CLOSE, x, 124.0, 40.0, 30.0); let t = hv(ID_AI_CLOSE); fill_rr(x, 124.0, 40.0, 30.0, 15.0, lerpc(C_CARD, C_CARD2, t)); ic_x(x + 20.0, 139.0, 9.0, lerpc(C_TXT2, C_TXT, t)); }
    let (y0, rh, gap) = (164.0f32, 48.0f32, 5.0f32);
    if list.is_empty() {
        fill_rr(20.0, y0, 680.0, EXH as f32 - y0 - 12.0, 18.0, C_CARD);
        ai_tile(brand, 340.0, 236.0, 40.0, 12.0);
        txt(if brand == 0 { WL("No Claude tasks yet. Start a task in Claude and you will see here what it is doing.", "Задач Claude пока нет. Запусти задачу в Claude, и здесь будет видно, что он делает.", "暂无 Claude 任务") } else { WL("No Codex tasks yet. Start a task in Codex and you will see here what it is doing.", "Задач ChatGPT (Codex) пока нет. Запусти задачу, и здесь будет видно, что он делает.", "暂无 Codex 任务") }, 80.0, 290.0, 560.0, 50.0, 13.0, 0, C_TXT2, 1, 1, 0);
        return;
    }
    let fe = c01(spFade.x); gAgRows = list.iter().take(5).map(|a| a.link.clone()).collect();
    for (k, a) in list.iter().take(5).enumerate() {
        let y = y0 + k as f32 * (rh + gap); let id = ID_AG_ROW0 + k as i32; let hot = reg(id, 20.0, y, 680.0, rh); let t = hv(id);
        { let st = ease_out(c01((fe - k as f32 * 0.08) / 0.6)); if st < 1.0 { gSysAnim = 1; } gA = a0 * st; }
        fill_rr(20.0, y, 680.0, rh, 16.0, lerpc(C_CARD, C_CARD2, t));
        if a.busy { run_frame(20.5, y + 0.5, 679.0, rh - 1.0, 16.0, 0x10FFFFFF, if brand == 0 { 0x90E8916F } else { 0x903FD3A6 }, 1.2, ph / 3.0 + k as f32 * 0.17); }
        let (cx, cy) = (44.0f32, y + rh / 2.0);
        if a.busy { gSysAnim = 1; arc(cx, cy, 9.0, ph * 320.0, 110.0, if brand == 0 { 0xFFE8916F } else { 0xFF3FD3A6 }, 2.2); let sa = gA; gA = sa * 0.3; ring(cx, cy, 9.0, 0xFFFFFFFF, 1.2); gA = sa; }
        else { circle(cx, cy, 9.0, 0xFF1F3A27); ic_check(cx, cy, 9.0, 0xFF30D158); }
        let title: WS = if a.title.is_empty() { w(WL("Task", "Задача", "任务")) } else { a.title.clone() };
        let right = if a.busy { let el = n.wrapping_sub(a.t0) / 1000; format!("{}:{:02}", el / 60, el % 60) } else { ago_txt(n.wrapping_sub(a.done_at)) };
        let rw = txt_w(&right, 11.5, 1) + 6.0;
        txt(&title, 64.0, y + 5.0, 680.0 - 64.0 - rw - 20.0, 20.0, 13.0, 1, C_TXT, 0, 1, 1);
        let act: WS = if a.act.is_empty() { w(if a.busy { WL("Working…", "Работает…", "工作中…") } else { WL("Done", "Готово", "完成") }) } else { a.act.clone() };
        txt(&act, 64.0, y + 24.0, 600.0, 18.0, 11.5, 0, if a.busy { C_TXT2 } else { C_TXT3 }, 0, 1, 1);
        txt(&right, 700.0 - 14.0 - rw, y + 5.0, rw, 20.0, 11.5, 1, if a.busy { C_TXT2 } else { C_TXT3 }, 2, 1, 1);
        let _ = hot;
    }
    gA = a0;
    if list.len() > 5 { txt(&format!("+{}", list.len() - 5), 20.0, y0 + 5.0 * (rh + gap) - 2.0, 680.0, 14.0, 10.5, 1, C_TXT3, 1, 1, 1); }
}
pub unsafe fn agent_click(id: i32) -> bool {
    let b = gAiWhich.clamp(0, 1) as usize;
    if id >= ID_AG_ROW0 && id < ID_AG_ROW0 + 5 { let k = (id - ID_AG_ROW0) as usize; let l = gAgRows.get(k).cloned().unwrap_or_default();
        AllowSetForegroundWindow(ASFW_ANY); if !l.is_empty() { shell_open(&l, None); } else { shell_open(&format!("shell:AppsFolder\\{}", AGENT_AUMID[b]), None); } set_open(0); return true; }
    if id == ID_AG_OPEN { AllowSetForegroundWindow(ASFW_ANY); shell_open(&format!("shell:AppsFolder\\{}", AGENT_AUMID[b]), None); set_open(0); return true; }
    false
}
