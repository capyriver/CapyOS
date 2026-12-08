from pathlib import Path
import sys
p = Path(sys.argv[1]) / 'q7a.rs'; s = p.read_text(encoding='utf-8')
def ed(a, b):
    global s; assert a in s, a[:60]; s = s.replace(a, b, 1)
ed('    wall_island_streaks(G, p);\n    let st0 = save_g();', '    let pq1 = qpc(); wall_island_streaks(G, p);\n    let st0 = save_g();')
ed('        gGlassActive = glass_on as i32; draw_header(); draw_tabs();',
   '        gGlassActive = glass_on as i32; let pq2 = qpc(); draw_header(); let pq3 = qpc(); draw_tabs(); let pq4 = qpc();')
ed('        rest_g(st2); gOY = oy; gA = al;\n',
   '        rest_g(st2); gOY = oy; gA = al; let pq5 = qpc();\n        if gShowFps != 0 { let ms = |a: i64, b: i64| (b - a) as f64 * 1000.0 / gQpf as f64; PROF = [ms(rq0, pq1), ms(pq2, pq3), ms(pq3, pq4), ms(pq4, pq5)]; }\n')
ed('lic_log(&format!("fps {:.0} render {:.2} ms tab {} open {}", fps_val, gRenderMs, gTab, gOpen));',
   'lic_log(&format!("fps {:.0} render {:.2} ms tab {} open {} | bg {:.1} header {:.1} tabs {:.1} content {:.1}", fps_val, gRenderMs, gTab, gOpen, PROF[0], PROF[1], PROF[2], PROF[3]));')
s = s.replace('pub unsafe fn render() {', 'pub static mut PROF: [f64; 4] = [0.0; 4];\npub unsafe fn render() {', 1)
p.write_text(s, encoding='utf-8'); print('ok')
