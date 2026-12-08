from pathlib import Path
p = Path('media-session.ps1'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
rep("$old=''; $pick=''; $lastSess=''; $next=[DateTime]::MinValue", "$old=''; $pick=''; $lastSess=''; $next=[DateTime]::MinValue; $artTries=0; $lastArt=''; $prevArt=''")
# players update the cover a moment after the title: keep reading it for a few seconds after a track change,
# and never send the previous track's picture for the new one
rep("    $art=''\n    if($key -ne $old -and $p.Thumbnail) {",
    "    $art=''\n    if($key -ne $old) { $artTries=12; $prevArt=$lastArt }\n    if($artTries -gt 0 -and $p.Thumbnail) { $artTries--;")
rep("$r.ReadBytes($bytes); $art=[Convert]::ToBase64String($bytes) } finally {$r.Dispose()} }",
    "$r.ReadBytes($bytes); $b64=[Convert]::ToBase64String($bytes); if($b64 -ne $lastArt -and $b64 -ne $prevArt) { $art=$b64; $lastArt=$b64; $artTries=0 } } finally {$r.Dispose()} }")
# while a new cover is awaited, poll faster
rep("  $next=[DateTime]::UtcNow.AddMilliseconds(1000)", "  $next=[DateTime]::UtcNow.AddMilliseconds($(if($artTries -gt 0){400}else{1000}))")
p.write_text(s, encoding='utf-8', newline='\n'); print('art ok')
