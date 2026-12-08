from pathlib import Path
p=Path('src/stage/stage.js'); s=p.read_text(encoding='utf-8')
def rep(a,b):
    global s
    assert a in s,a[:90]; s=s.replace(a,b,1)
rep("  ytd-app,#masthead-container,ytd-popup-container,tp-yt-iron-overlay-backdrop,ytd-consent-bump-v2-lightbox{visibility:hidden!important}",
    "  body>*:not(#nbx):not(ytd-app):not(script):not(style):not(link){display:none!important}\n  ytd-app,ytd-app *{visibility:hidden!important}\n  #masthead-container,ytd-popup-container,tp-yt-iron-overlay-backdrop,ytd-consent-bump-v2-lightbox,ytd-miniplayer{display:none!important}")
rep("      c.classList.toggle('c0', a < .5);","      c.classList.toggle('c0', a < .5); c.classList.toggle('run', a < .5);")
rep("  #nbs .card.c0{","  #nbs .card.run::before{border-radius:24px}\n  #nbs .card.c0{")
p.write_text(s,encoding='utf-8',newline='\n')
q=Path('src/webstage.inc'); t=q.read_text(encoding='utf-8')
a="  if(wcsncmp(m,L\"A|\",2)) return;"
assert a in t
t=t.replace(a,a+"\n  if(gDev&&wcsstr(GetCommandLineW(),L\"--stage-noexec\")) return; /* test harness: log actions only */")
a="    if(gDev){ WCHAR* v=wcsstr(GetCommandLineW(),L\"--stage-ptr \"); if(v) swscanf(v+12,L\"%d,%d\",&x,&y); } /* test harness: fixed pointer */"
assert a in t
t=t.replace(a,a+"""
    if(gDev){ static int done; WCHAR* v=wcsstr(GetCommandLineW(),L"--stage-dblclick "); static DWORD t0; if(!t0) t0=t; if(v&&!done&&t-t0>14000){ int cx=0,cy=0; swscanf(v+17,L"%d,%d",&cx,&cy); done=1; ws_in(L"move",cx,cy,0); ws_in(L"down",cx,cy,0); ws_in(L"up",cx,cy,0); ws_in(L"down",cx,cy,0); ws_in(L"up",cx,cy,0); st_log("test dblclick at %d,%d",cx,cy); } }""")
q.write_text(t,encoding='utf-8',newline='\n'); print('ok')
