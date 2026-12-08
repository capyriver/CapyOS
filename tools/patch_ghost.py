from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
# instead of moving it away (Spotify then pauses its page and ignores the link), make it invisible in place
rep("      if(jumped){ if(w->iconic||!w->app){ GetWindowPlacement(now.app,&keep); parked=now.app; SetWindowPos(now.app,HWND_BOTTOM,-32000,-32000,0,0,SWP_NOSIZE|SWP_NOACTIVATE); }",
    "      if(jumped){ if(w->iconic||!w->app){ GetWindowPlacement(now.app,&keep); parked=now.app; exs=GetWindowLongPtrW(now.app,GWL_EXSTYLE); SetWindowLongPtrW(now.app,GWL_EXSTYLE,exs|WS_EX_LAYERED|WS_EX_TRANSPARENT); SetLayeredWindowAttributes(now.app,0,0,LWA_ALPHA); }")
rep("    else if(parked&&IsWindow(parked)&&!IsIconic(parked)){ RECT r; GetWindowRect(parked,&r); if(r.left>-30000) SetWindowPos(parked,HWND_BOTTOM,-32000,-32000,0,0,SWP_NOSIZE|SWP_NOACTIVATE); }",
    "")
rep("    if((switched&&el>600)||el>7000) break; }", "    if((switched&&el>600)||(parked&&el>3500)||el>7000) break; }")
rep("  if(parked&&IsWindow(parked)){ ShowWindow(parked,SW_SHOWMINNOACTIVE);",
    "  if(parked&&IsWindow(parked)){ ShowWindow(parked,SW_SHOWMINNOACTIVE); SetWindowLongPtrW(parked,GWL_EXSTYLE,exs); SetWindowPos(parked,NULL,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE|SWP_FRAMECHANGED);")
rep("  WINDOWPLACEMENT keep={sizeof keep}; HWND parked=NULL; DWORD t0=GetTickCount();", "  WINDOWPLACEMENT keep={sizeof keep}; HWND parked=NULL; LONG_PTR exs=0; DWORD t0=GetTickCount();")
s = s.replace('st_log("spotify window %s, track %s",parked?"parked then minimized":"untouched"', 'st_log("spotify window %s, track %s",parked?"invisible, then minimized":"untouched"')
p.write_text(s, encoding='utf-8', newline='\n'); print('ghost ok')
