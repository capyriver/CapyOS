import sys
from pathlib import Path
D = Path(sys.argv[1])
def patch(name, pairs):
    p = D / name; s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert s.count(a) == 1, (name, s.count(a), a[:70])
        s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8')

# setting: blurred (default) or a clear, visible cover as the wallpaper background
patch('wall_a.rs', [
 ('StageCarousel", gSt.carousel as u32);', 'StageCarousel", gSt.carousel as u32); wr_dw(k, "StageBlur", gStBlur as u32);'),
 ('StageCarousel", 0) != 0) as i32;', 'StageCarousel", 0) != 0) as i32; gStBlur = (rd_dw(k, "StageBlur", 1) != 0) as i32;'),
 ('pub static mut gClk: [i32; 4] = [0; 4];', 'pub static mut gClk: [i32; 4] = [0; 4];\npub static mut gStBlur: i32 = 1;'),
])
patch('wall_c.rs', [
 ("    let mut px = vec![0u8; (sw * sh * 4) as usize];",
  "    if !gArt.is_null() && src == gArt && gStBlur == 0 { blur = false; sw = W.min(1600).max(160); sh = (sw as i64 * H as i64 / W.max(1) as i64) as i32; }\n    let mut px = vec![0u8; (sw * sh * 4) as usize];"),
])
patch('q6d.rs', [
 ("pub static mut tab_wall_tcar: f32 = 0.0;", "pub static mut tab_wall_tblur: f32 = 1.0; pub static mut tab_wall_tcar: f32 = 0.0;"),
 ("tab_wall_tlist += (gl - tab_wall_tlist) * k;", "tab_wall_tlist += (gl - tab_wall_tlist) * k; let gb = if gStBlur != 0 { 1.0 } else { 0.0 }; tab_wall_tblur += (gb - tab_wall_tblur) * k; if (gb - tab_wall_tblur).abs() > 0.003 { gSysAnim = 1; } else { tab_wall_tblur = gb; }"),
 ('    txt(WL("On the desktop: point at the right side to see albums (wheel scrolls), double-click a track or album to play it.", "На рабочем столе: наведите на правую часть — появятся обложки (колесо листает), двойной клик по треку или альбому — включить.", "在桌面上：指向右侧显示专辑（滚轮翻页），双击曲目或专辑即可播放。"), 390.0, 374.0, 290.0, 44.0, 10.5, 0, C_TXT3, 0, 0, 0);',
  '    toggle(ID_ST_BLUR, 388.0, 372.0, 292.0, 40.0, WL("Blur the background", "Размывать фон", "模糊背景"), tab_wall_tblur);'),
])
patch('q1.rs', [("pub const ID_ST_LIST: i32 = 691;", "pub const ID_ST_LIST: i32 = 691; pub const ID_ST_BLUR: i32 = 692;")])
patch('q7b.rs', [("    if id == ID_ST_LIST {", "    if id == ID_ST_BLUR { gStBlur = (gStBlur == 0) as i32; wall_save(); gSt.stillValid = 0; ws_state(true); kick(); return; }\n    if id == ID_ST_LIST {")])
patch('webstage.rs', [('j.s(",\\"hideList\\":"); j.i(gSt.hideList as i64);', 'j.s(",\\"hideList\\":"); j.i(gSt.hideList as i64); j.s(",\\"blur\\":"); j.i(gStBlur as i64);')])
print('ok')
