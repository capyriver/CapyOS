from pathlib import Path
import sys
p = Path(sys.argv[1]); s = p.read_text(encoding='utf-8')
marks = [('    load_settings(); optAuto = autostart_get(); wall_load();\n', 'A before settings'),
         ('    if let Some(v) = cmd_after("--lang ") {', 'B settings loaded'),
         ('    let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; let mut ap = POINT { x: gAlong as i32, y: 0 };', 'C clips cleaned'),
         ('    frame_hz_update();\n', 'D before frame hz'),
         ('    let (mut cw, mut ch) = (0.0, 0.0); collapsed_dims(', 'E after frame hz'),
         ('    let cls = zs(if gDev != 0 { "NotchBarDevWnd" }', 'F before window'),
         ('    let tm = zs("TaskbarCreated");', 'G window created'),
         ('    SetWinEventHook(EVENT_SYSTEM_FOREGROUND', 'H rendered')]
for a, m in marks:
    assert a in s, a[:50]
    s = s.replace(a, '    lic_log("%s");\n' % m + a, 1)
p.write_text(s, encoding='utf-8'); print('ok')
