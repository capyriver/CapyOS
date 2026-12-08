import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80]); s = s.replace(a, b, 1)
# room around the text so glows and shadows are not cut off by the box edge (the "stripe" on the left)
ed("#nbs .lbox{position:absolute;left:0;right:0;top:0;bottom:60px;", "#nbs .lbox{position:absolute;left:-44px;right:-44px;top:-44px;bottom:16px;padding:44px;box-sizing:border-box;")
# neon removed: the list of styles skips it
ed("LSTYLES = ['Karaoke', 'Messages', 'Wave', 'Typewriter', 'Neon', 'Cinema', 'Pop', 'Apple Music'];",
   "LSTYLES = ['Karaoke', 'Messages', 'Wave', 'Typewriter', 'Cinema', 'Pop', 'Apple Music'], LSTY = [0, 1, 2, 3, 5, 6, 7];")
ed("    const L = S.lyrics, ms = posNow(), st = S.lst | 0;", "    const L = S.lyrics, ms = posNow(), st = LSTY[((S.lst | 0) % LSTY.length + LSTY.length) % LSTY.length];")
ed("el.lyr.classList.add('st' + st); el.lbtn.textContent = LSTYLES[st];", "el.lyr.classList.add('st' + st); el.lbtn.textContent = LSTYLES[LSTY.indexOf(st)];")
ed("el.ltoast.textContent = LSTYLES[S.lst | 0];", "el.ltoast.textContent = LSTYLES[((S.lst | 0) % LSTY.length + LSTY.length) % LSTY.length];")
open(p, 'w', encoding='utf-8').write(s); print('ok')
