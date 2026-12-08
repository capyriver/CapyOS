from pathlib import Path
p = Path('src/stage/stage.js'); lines = p.read_text(encoding='utf-8').split('\n')
new = {
 "  #nbs .glass .gsh{": "  #nbs .glass .gsh{background:rgba(0,0,0,.16);transform:translate(0,5px);filter:blur(9px)}",
 "  #nbs .glass .gfill{": "  #nbs .glass .gfill{-webkit-backdrop-filter:blur(7px) saturate(1.9) brightness(1.32) contrast(1.06);backdrop-filter:blur(7px) saturate(1.9) brightness(1.32) contrast(1.06);",
 "    background:linear-gradient(180deg,rgba(235,242,255": "    background:linear-gradient(180deg,rgba(255,255,255,.16) 0%,rgba(255,255,255,.05) 45%,rgba(255,255,255,.02) 70%,rgba(255,255,255,.08) 100%)}",
 "  #nbs .glass .ghi{": "  #nbs .glass .ghi{background:linear-gradient(165deg,#fff 0%,rgba(255,255,255,.9) 35%,rgba(255,255,255,.35) 75%,rgba(255,255,255,.6) 100%);opacity:.95}",
 "  #nbs .glass .gdk{": "  #nbs .glass .gdk{background:rgba(10,14,30,.9);opacity:.22;mix-blend-mode:multiply}",
 "  #nbs .glass .gshine{": "  #nbs .glass .gshine{background:linear-gradient(118deg,transparent 22%,rgba(255,255,255,.22) 36%,rgba(255,255,255,.05) 46%,transparent 54%,transparent 74%,rgba(255,255,255,.10) 82%,transparent 90%)}",
 "  #nbs .glass .glow2{": "  #nbs .glass .glow2{display:none}",
}
done = set()
for i, l in enumerate(lines):
    for k, v in new.items():
        if k not in done and l.startswith(k):
            lines[i] = v; done.add(k); break
assert len(done) == len(new), set(new) - done
p.write_text('\n'.join(lines), encoding='utf-8', newline='\n'); print('clear clock ok')
