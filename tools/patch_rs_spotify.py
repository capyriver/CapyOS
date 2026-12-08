from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('src/main.rs', [
 ("mod settings;\n", "mod settings;\nmod spotify;\n"),
 ("thread_local! { static APP: RefCell<Option<App>> = RefCell::new(None); }",
  "thread_local! { static APP: RefCell<Option<App>> = RefCell::new(None); }\n\n"
  "/// --dev log in %TEMP%\\nb_rs.log\n"
  "pub fn log(s: &str) {\n    if !std::env::args().any(|a| a == \"--dev\") { return; }\n"
  "    let _ = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join(\"nb_rs.log\")).and_then(|mut f| { use std::io::Write; writeln!(f, \"{s}\") });\n}"),
 ("\\\"pick\\\":-1,\\\"spapi\\\":0\",", "\\\"pick\\\":-1,\\\"spapi\\\":{}\","),
 ("stage::js(svc_key(&t.app)), stage::js(&svcs.join(\",\")), sessions.join(\",\")\n        )",
  "stage::js(svc_key(&t.app)), stage::js(&svcs.join(\",\")), sessions.join(\",\"), spotify::state()\n        )"),
 ("        if a == \"playtrack\" || a == \"playalbum\" {",
  "        if a == \"spconnect\" { if arg == \"off\" && spotify::connected() { spotify::disconnect(); } else { spotify::connect(); } self.last_state.clear(); return; }\n"
  "        if a == \"playtrack\" || a == \"playalbum\" {"),
])
edit('src/play.rs', [
 ('            "spotify" => { open(&format!("spotify:search:{}", enc(&q))); }',
  '            "spotify" => { if !crate::spotify::play(&title, &artist, album) { open(&format!("spotify:search:{}", enc(&q))); } }'),
])
print('spotify wired')
