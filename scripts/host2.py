import sys
from pathlib import Path
D = Path(sys.argv[1])
def patch(name, pairs):
    p = D / name; s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert s.count(a) == 1, (name, s.count(a), a[:80])
        s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8')

# settings: player / lyrics positions and the lyrics style are kept like the clock
patch('wall_a.rs', [
 ('pub static mut gStBlur: i32 = 1;', 'pub static mut gStBlur: i32 = 1;\n/// scene layout chosen by dragging (0,0 = default place) and the lyrics style\npub static mut gMp: [i32; 2] = [0; 2]; pub static mut gLyPos: [i32; 2] = [0; 2]; pub static mut gLyrStyle: i32 = 0; pub const LYR_STYLES: i32 = 8;'),
 ('StageCarousel", gSt.carousel as u32); wr_dw(k, "StageBlur", gStBlur as u32);',
  'StageCarousel", gSt.carousel as u32); wr_dw(k, "StageBlur", gStBlur as u32); wr_dw(k, "StageMpX", gMp[0] as u32); wr_dw(k, "StageMpY", gMp[1] as u32); wr_dw(k, "StageLyX", gLyPos[0] as u32); wr_dw(k, "StageLyY", gLyPos[1] as u32); wr_dw(k, "StageLyrStyle", gLyrStyle as u32);'),
 ('gStBlur = (rd_dw(k, "StageBlur", 0) != 0) as i32;',
  'gStBlur = (rd_dw(k, "StageBlur", 0) != 0) as i32; gMp = [rd_dw(k, "StageMpX", 0) as i32, rd_dw(k, "StageMpY", 0) as i32]; gLyPos = [rd_dw(k, "StageLyX", 0) as i32, rd_dw(k, "StageLyY", 0) as i32]; gLyrStyle = (rd_dw(k, "StageLyrStyle", 0) as i32).rem_euclid(LYR_STYLES);'),
 # mode 2 is now "album cover" (the music-video search is gone)
 ('if gWall.mode == 2 { gWall.mode = 0; }   // the music-video mode is gone: Windows wallpaper instead', '// mode 2 = album cover (it used to be the music video)'),
])
patch('clip_web.rs', [('pub unsafe fn wall_search_tick() {\n', 'pub unsafe fn wall_search_tick() {\n    return;   // the scene no longer plays music videos\n    #[allow(unreachable_code)]\n')])
patch('webstage.rs', [
 ('j.s(",\\"edge\\":"); j.i(gEdgeMode as i64);',
  'j.s(",\\"edge\\":"); j.i(gEdgeMode as i64); j.s(",\\"lst\\":"); j.i(gLyrStyle as i64); j.s(",\\"mp\\":["); j.i(gMp[0] as i64); j.s(","); j.i(gMp[1] as i64); j.s("],\\"ly\\":["); j.i(gLyPos[0] as i64); j.s(","); j.i(gLyPos[1] as i64); j.s("]");'),
 ('        "carousel" if arg.is_some() => { gSt.carousel = (iarg() != 0) as i32; wall_save(); }',
  '        "carousel" if arg.is_some() => { gSt.carousel = (iarg() != 0) as i32; wall_save(); }\n'
  '        "mp" | "ly" if arg.is_some() => { let v: Vec<i32> = arg.unwrap().split(\',\').filter_map(|x| x.trim().parse().ok()).collect(); if v.len() >= 2 { if a == "mp" { gMp = [v[0], v[1]]; } else { gLyPos = [v[0], v[1]]; } wall_save(); } }\n'
  '        "lyrstyle" if arg.is_some() => { gLyrStyle = iarg().rem_euclid(LYR_STYLES); wall_save(); }'),
])
patch('q1.rs', [('pub const ID_ST_BLUR: i32 = 692;', 'pub const ID_ST_BLUR: i32 = 692; pub const ID_ST_LYR: i32 = 693; pub const ID_ST_AUTO: i32 = 694;')])
patch('q7b.rs', [
 ('    if id == ID_ST_BLUR {', '    if id == ID_ST_LYR { gLyrStyle = (gLyrStyle + 1) % LYR_STYLES; wall_save(); ws_state(true); kick(); return; }\n    if id == ID_ST_AUTO { optAuto = (optAuto == 0) as i32; autostart_set(optAuto); save_settings(); kick(); return; }\n    if id == ID_ST_BLUR {'),
])
p = D / 'q7b.rs'; s = p.read_text(encoding='utf-8')
i = s.index('    if id == ID_WALL_AUTO {'); j = s.index('\n', i)
s = s[:i] + '    if id == ID_WALL_AUTO { wall_cancel_search(); wall_stop_decoder(); gWall.mode = 2; wall_save(); ws_state(true); kick(); return; }   // album cover' + s[j:]
p.write_text(s, encoding='utf-8')
p = D / 'q6d.rs'; s = p.read_text(encoding='utf-8')
a = '    chip(ID_WALL_ALBUM, 43.0, 217.0, 148.0, 30.0, WL("Windows wallpaper", "Обои Windows", "Windows 壁纸"), (gWall.mode != 1) as i32);\n    chip(ID_WALL_VIDEO, 193.0, 217.0, 148.0, 30.0, WL("Photo or video", "Фото или видео", "照片或视频"), (gWall.mode == 1) as i32);'
assert s.count(a) == 1
s = s.replace(a, '    chip(ID_WALL_ALBUM, 43.0, 217.0, 98.0, 30.0, WL("Wallpaper", "Обои", "壁纸"), (gWall.mode == 0) as i32);\n    chip(ID_WALL_AUTO, 143.0, 217.0, 98.0, 30.0, WL("Cover", "Обложка", "封面"), (gWall.mode == 2) as i32);\n    chip(ID_WALL_VIDEO, 243.0, 217.0, 98.0, 30.0, WL("Photo or video", "Фото или видео", "照片或视频"), (gWall.mode == 1) as i32);', 1)
a = '        else { w(WL("Your Windows wallpaper, as it is", "Ваши обои Windows как есть", "您的 Windows 壁纸")) };'
assert s.count(a) == 1
s = s.replace(a, '        else if gWall.mode == 2 { w(WL("The album cover of the playing song", "Обложка играющей песни", "正在播放歌曲的封面")) } else { w(WL("Your Windows wallpaper, as it is", "Ваши обои Windows как есть", "您的 Windows 壁纸")) };', 1)
# right column: no more carousel / list (the scene has none) -> lyrics style and start with Windows
a = s.index('    toggle(ID_ST_CAR, 388.0, 280.0, 292.0, 40.0,'); b = s.index('\n', s.index('    toggle(ID_ST_LIST, 388.0, 326.0, 292.0, 40.0,')) + 1
s = s[:a] + '''    { let t = hv(ID_ST_LYR); reg(ID_ST_LYR, 388.0, 280.0, 292.0, 40.0); fill_rr(388.0, 280.0, 292.0, 40.0, 12.0, lerpc(C_CARD, C_CARD2, t));
      txt(WL("Lyrics style", "Стиль субтитров", "歌词样式"), 402.0, 280.0, 200.0, 40.0, 12.5, 0, C_TXT, 0, 1, 1); txt(&format!("{} / {}  \\u{203A}", gLyrStyle + 1, LYR_STYLES), 560.0, 280.0, 106.0, 40.0, 12.5, 1, C_TXT2, 2, 1, 1); }
    toggle(ID_ST_AUTO, 388.0, 326.0, 292.0, 40.0, UI(146), optAuto as f32);
''' + s[b:]
p.write_text(s, encoding='utf-8')
x = D / 'i18n_extra.rs'; t = x.read_text(encoding='utf-8')
add = '''("Lyrics style", ["歌词样式", "Мәтін стилі", "Стыль субтытраў", "Matn uslubi", "Songtext-Stil", "Style des paroles", "Estilo de letra", "Stile del testo", "Estilo da letra", "Şarkı sözü stili", "Styl tekstu", "歌詞のスタイル", "가사 스타일"]),
("Wallpaper", ["壁纸", "Тұсқағаз", "Шпалеры", "Fon rasmi", "Hintergrund", "Fond d'écran", "Fondo", "Sfondo", "Papel de parede", "Duvar kâğıdı", "Tapeta", "壁紙", "배경화면"]),
("The album cover of the playing song", ["正在播放歌曲的封面", "Ойналып тұрған әннің мұқабасы", "Вокладка песні, што грае", "Ijro etilayotgan qo‘shiq muqovasi", "Das Cover des laufenden Songs", "La pochette de la chanson en cours", "La portada de la canción que suena", "La copertina del brano in riproduzione", "A capa da música tocando", "Çalan şarkının kapağı", "Okładka odtwarzanego utworu", "再生中の曲のジャケット", "재생 중인 노래의 커버"]),
];'''
t = t.replace('\n];\n', '\n' + add + '\n', 1)
x.write_text(t, encoding='utf-8')
print('ok')
