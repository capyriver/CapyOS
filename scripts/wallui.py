import sys
from pathlib import Path
D = Path(sys.argv[1])
def patch(name, pairs):
    p = D / name; s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert s.count(a) == 1, (name, s.count(a), a[:80])
        s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8')
patch('wall_a.rs', [
 ('gWall.mode = (rd_dw(k, "WallMode", 2) % 3) as i32;', 'gWall.mode = (rd_dw(k, "WallMode", 0) % 3) as i32; if gWall.mode == 2 { gWall.mode = 0; }   // the music-video mode is gone: Windows wallpaper instead'),
 ('gStBlur = (rd_dw(k, "StageBlur", 1) != 0) as i32;', 'gStBlur = (rd_dw(k, "StageBlur", 0) != 0) as i32;'),
])
p = D / 'q6d.rs'; s = p.read_text(encoding='utf-8')
i = s.index('    chip(ID_WALL_AUTO, 43.0, 217.0, 98.0, 30.0,')
j = s.index('    button(ID_WALL_ON, 40.0, 374.0,', i)
s = s[:i] + '''    chip(ID_WALL_ALBUM, 43.0, 217.0, 148.0, 30.0, WL("Windows wallpaper", "Обои Windows", "Windows 壁纸"), (gWall.mode != 1) as i32);
    chip(ID_WALL_VIDEO, 193.0, 217.0, 148.0, 30.0, WL("Photo or video", "Фото или видео", "照片或视频"), (gWall.mode == 1) as i32);
    button(ID_WALL_FILE, 40.0, 260.0, 304.0, 34.0, WL("Choose photo or video…", "Выбрать фото или видео…", "选择照片或视频…"), 0);
    let status: WS = if gWall.mode == 1 { if !gWall.path.is_empty() { let p = &gWall.path; let i = p.iter().rposition(|&c| c == '\\\\' as u16 || c == '/' as u16).map(|i| i + 1).unwrap_or(0); p[i..].to_vec() } else { w(WL("No file chosen", "Файл не выбран", "未选择文件")) } }
        else { w(WL("Your Windows wallpaper, as it is", "Ваши обои Windows как есть", "您的 Windows 壁纸")) };
    txt(&status, 42.0, 300.0, 300.0, 18.0, 11.5, 0, C_TXT2, 0, 1, 1);
    txt(WL("A clock, a mini-player and lyrics over your desktop. Your Windows wallpaper is not changed.", "Часы, мини-плеер и субтитры поверх рабочего стола. Обои Windows не меняются.", "桌面上的时钟、迷你播放器和歌词。不会更改 Windows 壁纸。"), 42.0, 322.0, 300.0, 44.0, 10.5, 0, C_TXT3, 0, 0, 0);
''' + s[j:]
p.write_text(s, encoding='utf-8')
patch('wall_e.rs', [
 ('"Video (*.mp4;*.wmv;*.m4v;*.mov)\\0*.mp4;*.wmv;*.m4v;*.mov\\0All files (*.*)\\0*.*\\0\\0"',
  '"Photo or video\\0*.jpg;*.jpeg;*.png;*.webp;*.bmp;*.gif;*.mp4;*.wmv;*.m4v;*.mov;*.webm\\0All files (*.*)\\0*.*\\0\\0"'),
])
x = D / 'i18n_extra.rs'; t = x.read_text(encoding='utf-8')
add = '''("Windows wallpaper", ["Windows 壁纸", "Windows тұсқағазы", "Шпалеры Windows", "Windows foni", "Windows-Hintergrund", "Fond d'écran Windows", "Fondo de Windows", "Sfondo di Windows", "Papel de parede do Windows", "Windows duvar kâğıdı", "Tapeta Windows", "Windows の壁紙", "Windows 배경화면"]),
("Photo or video", ["照片或视频", "Фото не бейне", "Фота ці відэа", "Rasm yoki video", "Foto oder Video", "Photo ou vidéo", "Foto o vídeo", "Foto o video", "Foto ou vídeo", "Fotoğraf veya video", "Zdjęcie lub wideo", "写真または動画", "사진 또는 동영상"]),
("Choose photo or video…", ["选择照片或视频…", "Фото не бейне таңдау…", "Выбраць фота ці відэа…", "Rasm yoki video tanlash…", "Foto oder Video wählen…", "Choisir une photo ou une vidéo…", "Elegir foto o vídeo…", "Scegli foto o video…", "Escolher foto ou vídeo…", "Fotoğraf veya video seç…", "Wybierz zdjęcie lub wideo…", "写真または動画を選択…", "사진 또는 동영상 선택…"]),
("Your Windows wallpaper, as it is", ["您的 Windows 壁纸", "Windows тұсқағазыңыз өзгеріссіз", "Вашы шпалеры Windows як ёсць", "Windows foningiz o‘zgarishsiz", "Dein Windows-Hintergrund, unverändert", "Votre fond d'écran Windows, tel quel", "Tu fondo de Windows, tal cual", "Il tuo sfondo di Windows, così com'è", "Seu papel de parede do Windows, como está", "Windows duvar kâğıdınız olduğu gibi", "Twoja tapeta Windows bez zmian", "Windows の壁紙そのまま", "Windows 배경화면 그대로"]),
("A clock, a mini-player and lyrics over your desktop. Your Windows wallpaper is not changed.", ["桌面上的时钟、迷你播放器和歌词。不会更改 Windows 壁纸。", "Жұмыс үстеліндегі сағат, шағын ойнатқыш және мәтін. Windows тұсқағазы өзгермейді.", "Гадзіннік, міні-плэер і тэксты на працоўным стале. Шпалеры Windows не мяняюцца.", "Ish stolida soat, mini pleer va qo‘shiq matni. Windows foni o‘zgarmaydi.", "Uhr, Mini-Player und Songtexte auf dem Desktop. Dein Windows-Hintergrund bleibt unverändert.", "Une horloge, un mini-lecteur et les paroles sur votre bureau. Votre fond d'écran Windows n'est pas modifié.", "Un reloj, un minirreproductor y la letra sobre el escritorio. Tu fondo de Windows no cambia.", "Un orologio, un mini-player e i testi sul desktop. Lo sfondo di Windows non cambia.", "Um relógio, um miniplayer e a letra sobre a área de trabalho. Seu papel de parede do Windows não muda.", "Masaüstünde saat, mini oynatıcı ve şarkı sözleri. Windows duvar kâğıdınız değişmez.", "Zegar, miniodtwarzacz i tekst na pulpicie. Tapeta Windows się nie zmienia.", "デスクトップに時計、ミニプレーヤー、歌詞。Windows の壁紙は変わりません。", "바탕 화면에 시계, 미니 플레이어, 가사. Windows 배경화면은 바뀌지 않습니다."]),
];'''
t = t.replace('\n];\n', '\n' + add + '\n', 1)
x.write_text(t, encoding='utf-8')
print('ok')
