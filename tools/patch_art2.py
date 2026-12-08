from pathlib import Path
p = Path('media-session.ps1'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
rep("$artTries=0; $lastArt=''; $prevArt=''", "$artTries=0; $lastArt=''; $prevArt=''; $sameArt=''")
rep("if($key -ne $old) { $artTries=12; $prevArt=$lastArt }", "if($key -ne $old) { $artTries=12; $prevArt=$lastArt; $sameArt='' }")
rep("if($b64 -ne $lastArt -and $b64 -ne $prevArt) { $art=$b64; $lastArt=$b64; $artTries=0 }",
    "if($b64 -ne $lastArt -and $b64 -ne $prevArt) { $art=$b64; $lastArt=$b64; $artTries=0; $sameArt='' } else { $sameArt=$b64 }")
# still the same picture after the wait: same album, so it is the right cover
rep("    $old=$key\n", "    if($artTries -eq 0 -and !$art -and $sameArt) { $art=$sameArt; $lastArt=$sameArt; $sameArt='' }\n    $old=$key\n")
p.write_text(s, encoding='utf-8', newline='\n'); print('art2 ok')
