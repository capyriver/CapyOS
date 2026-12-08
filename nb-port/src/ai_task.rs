// ---- ai_task.rs (Ultra): tasks of the built-in Claude / ChatGPT panels ----
// The pages report "generating / done" (AI_JS, injected into both WebViews). While a task runs, the closed island shows it
// (icon with a spinning ring, a running-light frame, what it does, elapsed time); when it ends a card pops out of the
// island and the reply typed there goes straight into that page's message box.
pub struct AiTask { pub busy: i32, pub t0: u32, pub seen: u32, pub title: WS, pub kind: i32, pub test: i32 }
pub static mut gAiTask: [AiTask; 2] = [AiTask { busy: 0, t0: 0, seen: 0, title: Vec::new(), kind: 0, test: 0 }, AiTask { busy: 0, t0: 0, seen: 0, title: Vec::new(), kind: 0, test: 0 }];
pub const AI_JS: &str = r#"(()=>{if(window.__capyT)return;window.__capyT=1;
const C=location.hostname.indexOf('claude')>=0;const Q=s=>document.querySelector(s),QA=s=>document.querySelectorAll(s);
const busy=()=>C?!!Q('[data-is-streaming="true"],button[aria-label="Stop response"],button[aria-label="Остановить ответ"]'):!!Q('button[data-testid="stop-button"],[data-testid="stop-button"]');
const last=s=>{const a=QA(s);return a.length?a[a.length-1]:null;};
const userTxt=()=>{const e=last(C?'[data-testid="user-message"]':'[data-message-author-role="user"]');return e?(e.innerText||'').replace(/\s+/g,' ').trim().slice(0,160):'';};
const kindOf=t=>{t=(t||'').toLowerCase();
 if(/(нарису|рисун|картин|изображ|фото|фотк|image|picture|photo|draw|paint|logo|логотип|аватар|обои|wallpaper|illustr|иллюстр|постер|poster)/.test(t))return 2;
 if(/(код|code|скрипт|script|функци|function|класс|python|питон|rust|javascript|typescript|\bjs\b|html|css|sql|bash|powershell|c\+\+|golang|баг|bug|ошибк|error|исправ|\bfix|рефактор|refactor|программ|program|приложени|\bapp\b|\bapi\b|бот|\bbot\b|regex|регуляр|алгоритм|algorithm|сайт|website)/.test(t))return 1;
 return 0;};
let was=false,title='',k=0,lastPost=0;
const tick=()=>{let b=false;try{b=busy();}catch(e){}
 if(b&&!was){title=userTxt();k=kindOf(title);}
 if(b&&k!==2){const a=last(C?'[data-is-streaming="true"]':'[data-message-author-role="assistant"]');if(a&&k===0&&a.querySelector('pre'))k=1;
  if(!C&&(Q('[data-testid*="image-gen"]')||/creating image|создание изображения|создаю изображение/i.test(a?a.innerText:'')))k=2;}
 const n=Date.now();if(b!==was||(b&&n-lastPost>2000)){lastPost=n;try{chrome.webview.postMessage(JSON.stringify({t:'task',busy:b,title:title||userTxt(),kind:k}));}catch(e){}}
 was=b;};
const go=()=>{try{new MutationObserver(tick).observe(document.documentElement,{childList:true,subtree:true,attributes:true,attributeFilter:['data-is-streaming','data-testid','aria-label','disabled']});}catch(e){}setInterval(tick,700);};
if(document.documentElement)go();else document.addEventListener('DOMContentLoaded',go);
window.__capySend=txt=>{const ed=Q(C?'div.ProseMirror[contenteditable="true"],div[contenteditable="true"]':'#prompt-textarea,div.ProseMirror[contenteditable="true"],textarea');if(!ed)return false;ed.focus();
 if(ed.tagName==='TEXTAREA'){Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(ed,txt);ed.dispatchEvent(new Event('input',{bubbles:true}));}
 else{document.execCommand('selectAll',false,null);document.execCommand('insertText',false,txt);}
 setTimeout(()=>{const b=Q(C?'button[aria-label="Send message"],button[aria-label="Send Message"],button[aria-label="Отправить сообщение"],fieldset button[type="submit"]':'button[data-testid="send-button"],#composer-submit-button');
  if(b&&!b.disabled)b.click();else ed.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',code:'Enter',keyCode:13,which:13,bubbles:true}));},300);
 return true;};
})();"#;
pub unsafe fn ai_hook(i: usize, wv: &wv2::ICoreWebView2) {
    let mut tok = zeroed();
    let _ = wv.add_WebMessageReceived(&webview2_com::WebMessageReceivedEventHandler::create(Box::new(move |_s, a| { if let Some(a) = a { let mut m = windows::core::PWSTR::null(); if a.TryGetWebMessageAsString(&mut m).is_ok() && !m.is_null() { let s = webview2_com::take_pwstr(m); ai_task_msg(i, &s); } } Ok(()) })), &mut tok);
    let _ = wv.AddScriptToExecuteOnDocumentCreated(&hs(AI_JS), None);
}
pub unsafe fn ai_task_msg(i: usize, s: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(s) else { return; }; if v["t"] != "task" { return; }
    let b = v["busy"].as_bool().unwrap_or(false); let title = v["title"].as_str().unwrap_or("").to_string(); let kind = v["kind"].as_i64().unwrap_or(0) as i32; let n = now();
    let t = &mut gAiTask[i]; t.seen = n;
    if b { if t.busy == 0 { t.busy = 1; t.t0 = n; } if !title.is_empty() { t.title = w(&title); } t.kind = kind; }
    else if t.busy != 0 { t.busy = 0; let dur = n.wrapping_sub(t.t0); let looking = gOpen != 0 && gAiOpen != 0 && gAiWhich == i as i32;
        if dur > 2500 && !looking { ai_done_card(i, dur); } }
    kick();
}
pub unsafe fn ai_kind_label(i: usize, k: i32, done: bool) -> &'static str {
    match (k, done) { (2, false) => WL("Drawing an image", "Рисует фото", "正在生成图片"), (1, false) => WL("Writing code", "Пишет код", "正在写代码"), (_, false) => if i == 0 { WL("Thinking", "Думает", "正在思考") } else { WL("Answering", "Отвечает", "正在回答") },
        (2, true) => WL("image is ready", "фото готово", "图片已完成"), (1, true) => WL("code is ready", "код готов", "代码已完成"), (_, true) => WL("answered", "ответил", "已回答") }
}
pub unsafe fn ai_done_card(i: usize, dur: u32) {
    const NM: [&str; 2] = ["Claude", "ChatGPT"]; let t = &gAiTask[i]; let s = dur / 1000;
    let it = NfItem { kind: i as i32 + 1, nid: 0, aumid: String::new(), app: w(&format!("{} \u{00B7} {}:{:02}", NM[i], s / 60, s % 60)), sub: WS::new(),
        title: w(&format!("{}: {}", NM[i], ai_kind_label(i, t.kind, true))), body: if t.title.is_empty() { w(WL("Task finished", "Задача завершена", "任务完成")) } else { t.title.clone() },
        icon: null_mut(), avatar: null_mut(), launch: String::new(), proto: false, input: String::new(), reply_args: String::new(), mode: 0, task: t.kind, acc: if i == 0 { 0xFFE8916F } else { 0xFF3FD3A6 } };
    nf_push(Box::new(it));
}
pub unsafe fn ai_task_live() -> i32 { if let Some(a) = agent_live() { return a.0; } ai_web_live() }
pub unsafe fn ai_web_live() -> i32 {
    let n = now(); let mut best = -1; let mut bt = 0u32;
    for i in 0..2 { let t = &gAiTask[i]; if t.busy == 0 { continue; } if t.test == 0 && (gAi.wv[i].is_none() || n.wrapping_sub(t.seen) > 120000) { continue; } if best < 0 || t.t0.wrapping_sub(bt) as i32 > 0 { best = i as i32; bt = t.t0; } }
    best
}
pub unsafe fn ai_tile_any(i: i32, x: f32, y: f32, s: f32, r: f32) { ai_tile(i, x, y, s, r); }
pub unsafe fn ai_open_task(i: i32) { if !(0..=1).contains(&i) { return; } if agent_live().map(|a| a.0 == i).unwrap_or(false) { shell_open(&format!("shell:AppsFolder\\{}", AGENT_AUMID[i as usize]), None); return; } gAiOpen = 1; ai_select(i); set_open(1); force_fg(); }
pub unsafe fn ai_reply(i: i32, text: &str) -> bool {
    if !(0..=1).contains(&i) { return false; } let Some(wv) = gAi.wv[i as usize].clone() else { return false; };
    let js = format!("(window.__capySend?window.__capySend({}):false)", serde_json::to_string(text).unwrap_or_default());
    let h = webview2_com::ExecuteScriptCompletedHandler::create(Box::new(|r, res: String| { unsafe { PostMessageW(gW, WM_NFSENT, (r.is_ok() && res.trim() == "true") as usize, 0); } Ok(()) }));
    wv.ExecuteScript(&hs(&js), &h).is_ok()
}
pub unsafe fn ai_test_task(i: i32) { if !(0..=1).contains(&i) { return; } let t = &mut gAiTask[i as usize]; t.busy = 1; t.test = 1; t.t0 = now().wrapping_sub(42000); t.seen = now(); t.kind = if i == 0 { 1 } else { 2 }; t.title = w(if i == 0 { "Напиши парсер логов на Rust" } else { "Нарисуй капибару в стиле аниме" }); kick(); }
pub unsafe fn ai_task_chip() {
    const NM: [&str; 2] = ["Claude", "ChatGPT"]; let i = gAiWhich as usize; let t = &gAiTask[i]; if t.busy == 0 { return; }
    let el = now().wrapping_sub(t.t0) / 1000; let lab = format!("{} \u{00B7} {}:{:02}", ai_kind_label(i, t.kind, false), el / 60, el % 60);
    let x0 = 64.0 + txt_w(NM[i], 15.0, 1) + 8.0; let cw = txt_w(&lab, 11.5, 1) + 30.0; gSysAnim = 1; let ph = (now() % 100000) as f32 / 1000.0;
    run_frame(x0, 127.0, cw, 24.0, 12.0, 0x18FFFFFF, 0xC0FFFFFF, 1.2, ph / 2.2);
    circle(x0 + 13.0, 139.0, 3.5, lerpc(0x60FFFFFF, 0xFFFFFFFF, (ph * std::f32::consts::TAU).sin() * 0.5 + 0.5));
    txt(&lab, x0 + 22.0, 127.0, cw - 26.0, 24.0, 11.5, 1, C_TXT2, 0, 1, 1);
}
/// the task in the closed island: icon with a spinning ring, a running-light frame, label, elapsed time
pub unsafe fn ai_task_draw(x: f32, y: f32, w: f32, h: f32) {
    let (i, t0, title, kind, cnt) = match agent_live() { Some(a) => a, None => { let i = ai_web_live(); if i < 0 { return; } let t = &gAiTask[i as usize]; (i, t.t0, t.title.clone(), t.kind, 1) } }; let n = now(); let el = n.wrapping_sub(t0) / 1000; let ph = (n % 100000) as f32 / 1000.0; let a0 = gA; gSysAnim = 1;
    let brand: ARGB = if i == 0 { 0xFFE8916F } else { 0xFF3FD3A6 };
    // only the app icon opens Claude / Codex; the rest of the island opens the panel as usual
    if w >= h { reg(ID_AI_LIVE, x + 6.0, y + 2.0, 38.0, h - 4.0); } else { reg(ID_AI_LIVE, x + 2.0, y + 8.0, w - 4.0, 36.0); }
    if w >= h {
        if w < 150.0 { return; } let cy = y + h / 2.0;
        run_frame(x + 4.5, y + 4.5, w - 9.0, h - 9.0, (h - 9.0) / 2.0, 0x16FFFFFF, lerpc(brand, 0xFFFFFFFF, 0.25), 1.4, ph / 2.2);
        let s = 19.0f32; let (icx, icy) = (x + 24.0, cy); ai_tile(i, icx - s / 2.0, icy - s / 2.0, s, 6.0);
        arc(icx, icy, 13.0, ph * 300.0, 100.0, lerpc(brand, 0xFFFFFFFF, 0.2), 1.8); gA = a0 * 0.35; arc(icx, icy, 13.0, ph * 300.0 + 180.0, 60.0, 0xFFFFFFFF, 1.4); gA = a0;
        let hov = c01(spHover.x); let lx = x + 44.0; let lw = w - 44.0 - 58.0;
        gA = a0 * (1.0 - hov); let lab = ai_kind_label(i as usize, kind, false); txt(lab, lx, y, lw, h, 12.5, 1, C_TXT, 0, 1, 1);
        let dx = lx + txt_w(lab, 12.5, 1) + 4.0; for k in 0..3 { let p = ((ph * 2.2 - k as f32 * 0.18).fract() * std::f32::consts::TAU).sin() * 0.5 + 0.5; circle(dx + 3.0 + k as f32 * 6.0, cy + 3.5 - 2.5 * p, 1.6, (((0x60 as f32 + 0x9F as f32 * p) as u32) << 24) | 0xFFFFFF); }
        gA = a0 * hov; txt(&title, lx, y, lw, h, 12.0, 0, C_TXT2, 0, 1, 1); gA = a0;
        txt(&cf!("%d:%02d", (el / 60) as i32, (el % 60) as i32), x + w - 60.0, y, 44.0, h, 12.0, 1, C_TXT2, 2, 1, 1);
        if cnt > 1 { let lb = cf!("+%d", cnt - 1); let bw = 10.0 + txt_w(&lb, 9.5, 1); let bx = x + w - 62.0 - bw; fill_rr(bx, y + h / 2.0 - 8.0, bw, 16.0, 8.0, 0x30FFFFFF); txt(&lb, bx, y + h / 2.0 - 8.0, bw, 16.0, 9.5, 1, C_TXT, 1, 1, 1); }
    } else {
        if h < 110.0 { return; } let cx = x + w / 2.0;
        run_frame(x + 4.5, y + 4.5, w - 9.0, h - 9.0, (w - 9.0) / 2.0, 0x16FFFFFF, lerpc(brand, 0xFFFFFFFF, 0.25), 1.4, ph / 2.2);
        let s = 20.0f32; ai_tile(i, cx - s / 2.0, y + 18.0, s, 6.0); arc(cx, y + 28.0, 14.0, ph * 300.0, 100.0, lerpc(brand, 0xFFFFFFFF, 0.2), 1.8);
        txt(&cf!("%02d", (el / 60) as i32), x, y + h / 2.0 - 4.0, w, 18.0, 12.0, 1, C_TXT, 1, 1, 1); txt(&cf!("%02d", (el % 60) as i32), x, y + h / 2.0 + 13.0, w, 18.0, 12.0, 1, C_TXT2, 1, 1, 1);
    }
}
