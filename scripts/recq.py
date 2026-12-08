from pathlib import Path
import sys, re
S = Path(sys.argv[1])
def ed(f, a, b, n=1):
    p = S / f; s = p.read_text(encoding='utf-8'); assert s.count(a) >= 1, (f, a[:60]); p.write_text(s.replace(a, b, n), encoding='utf-8')
q1 = (S / 'q1.rs').read_text(encoding='utf-8')
i = q1.index('pub static RQ: [RecQ; 4] = ['); j = q1.index('}];', i) + 3
new = ('pub static RQ: [RecQ; 6] = [RecQ { name: "720p · 30 к/с", sub: "Лёгкая нагрузка", h: 720, fps: 30, br: 8000000 }, '
       'RecQ { name: "1080p · 60 к/с", sub: "Плавно и чётко", h: 1080, fps: 60, br: 22000000 }, '
       'RecQ { name: "1080p · 120 fps", sub: "", h: 1080, fps: 120, br: 40000000 }, '
       'RecQ { name: "1440p · 120 fps", sub: "", h: 1440, fps: 120, br: 60000000 }, '
       'RecQ { name: "4K · 60 fps", sub: "", h: 2160, fps: 60, br: 80000000 }, '
       'RecQ { name: "4K · 120 fps", sub: "", h: 2160, fps: 120, br: 120000000 }];')
q1 = q1[:i] + new + q1[j:]; (S / 'q1.rs').write_text(q1, encoding='utf-8')
ed('q3.rs', 'gRecQ = (rd_dw(k, "RecQ", 1) % 4) as i32', 'gRecQ = (rd_dw(k, "RecQ", 1) % RQ.len() as u32) as i32')
ed('q7b.rs', 'id >= ID_REC_Q0 && id < ID_REC_Q0 + 4', 'id >= ID_REC_Q0 && id < ID_REC_Q0 + RQ.len() as i32')
# compact list: 6 rows of 29 px, name + size on one line
old = ('    for i in 0..4 { let y = 148.0 + i as f32 * 44.0; let sel = gRecQ == i; let h = reg(ID_REC_Q0 + i, 366.0, y, 330.0, 40.0);\n'
       '        fill_rr(366.0, y, 330.0, 40.0, 13.0, if sel { C_CARD2 } else if h { 0xFF242426 } else { C_CARD });\n'
       '        if sel { circle(386.0, y + 20.0, 8.0, 0xFFFFFFFF); circle(386.0, y + 20.0, 3.5, 0xFF000000); } else { ring(386.0, y + 20.0, 7.5, 0xFF636366, 1.5); }\n'
       '        txt(ui_lookup(RQ[i as usize].name), 404.0, y + 3.0, 200.0, 18.0, 13.0, 1, C_TXT, 0, 1, 1); txt(ui_lookup(RQ[i as usize].sub), 404.0, y + 20.0, 200.0, 16.0, 11.5, 0, C_TXT2, 0, 1, 1);\n'
       '        txt(&wcap(&cf!(UI(85), rq_mb(i)), 96), 560.0, y, 124.0, 40.0, 11.5, 0, if i >= 2 { C_ORANGE } else { C_TXT2 }, 2, 1, 1); }')
new = ('    for i in 0..RQ.len() as i32 { let y = 148.0 + i as f32 * 29.0; let sel = gRecQ == i; let h = reg(ID_REC_Q0 + i, 366.0, y, 330.0, 26.0);\n'
       '        fill_rr(366.0, y, 330.0, 26.0, 10.0, if sel { C_CARD2 } else if h { 0xFF242426 } else { C_CARD });\n'
       '        if sel { circle(384.0, y + 13.0, 7.0, 0xFFFFFFFF); circle(384.0, y + 13.0, 3.0, 0xFF000000); } else { ring(384.0, y + 13.0, 6.5, 0xFF636366, 1.5); }\n'
       '        txt(ui_lookup(RQ[i as usize].name), 400.0, y, 170.0, 26.0, 12.5, 1, C_TXT, 0, 1, 1);\n'
       '        txt(&wcap(&cf!(UI(85), rq_mb(i)), 96), 560.0, y, 124.0, 26.0, 11.0, 0, if i >= 2 { C_ORANGE } else { C_TXT2 }, 2, 1, 1); }')
ed('q6c.rs', old, new)
print('ok')
