from pathlib import Path
p=Path('src/stage/stage.js'); s=p.read_text(encoding='utf-8')
def rep(a,b):
    global s
    assert a in s,a[:90]; s=s.replace(a,b,1)
rep(".ytp-bezel,.ytp-overlay-bottom-right{display:none!important}",".ytp-bezel,.ytp-overlay-bottom-right,.ytp-caption-window-container,.caption-window,.ytp-iv-video-content,.annotation{display:none!important}")
rep("      if (++ytQ % 3 === 1 && p.getAvailableQualityLevels) {","      if (ytQ % 10 === 0 && p.getPlaybackQuality) send('L|quality ' + p.getPlaybackQuality() + ' of ' + (p.getAvailableQualityLevels ? p.getAvailableQualityLevels().join(',') : '?'));\n      try { p.unloadModule && p.unloadModule('captions'); } catch (e) {}\n      if (++ytQ % 3 === 1 && p.getAvailableQualityLevels) {")
p.write_text(s,encoding='utf-8',newline='\n')
q=Path('src/webstage.inc'); t=q.read_text(encoding='utf-8')
a="  { POINT pt; GetCursorPos(&pt); int x=-1,y=-1; if(st_on_desktop(pt)){ x=pt.x-gSt.sx; y=pt.y-gSt.sy; }"
assert a in t
t=t.replace(a,"  { POINT pt; GetCursorPos(&pt); int x=-1,y=-1; if(st_on_desktop(pt)){ x=pt.x-gSt.sx; y=pt.y-gSt.sy; }\n    if(gDev){ WCHAR* v=wcsstr(GetCommandLineW(),L\"--stage-ptr \"); if(v) swscanf(v+12,L\"%d,%d\",&x,&y); } /* test harness: fixed pointer */")
q.write_text(t,encoding='utf-8',newline='\n'); print('ok')
