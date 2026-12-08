from pathlib import Path
import sys
S = Path(sys.argv[1])
def ed(f, a, b):
    p = S / f; s = p.read_text(encoding='utf-8'); assert a in s, (f, a[:70]); p.write_text(s.replace(a, b, 1), encoding='utf-8')
ed('q7a.rs', r'if !dump_dir.is_empty() && now().wrapping_sub(dump_last) >= 400 && dump_n < 600 { dump_last = now(); let f = cf!("%ls\\p%04d.png", &dump_dir, dump_n);',
   r'if !dump_dir.is_empty() && gTourT0 != 0 && dump_n < 6000 { let f = cf!("%ls\\t%07d.png", &dump_dir, now().wrapping_sub(gTourT0) as i32); dump_n += 1; let zf = z(&f); GdipSaveImageToFile(gBmp as *mut GpImage, zf.as_ptr(), dump_png.as_ref().unwrap(), null()); }' + '\n        ' +
   r'else if !dump_dir.is_empty() && gTourT0 == 0 && now().wrapping_sub(dump_last) >= 400 && dump_n < 600 { dump_last = now(); let f = cf!("%ls\\p%04d.png", &dump_dir, dump_n);')
ed('q8.rs', '            else if wp == 12 {', '            else if wp == 77 { tour_step(); }\n            else if wp == 12 {')
ed('main.rs', 'include!("license.rs");', 'include!("license.rs");\ninclude!("tour.rs");')
print('ok')
