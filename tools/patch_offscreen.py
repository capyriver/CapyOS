from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
i = s.index('static void spotify_restore(WinKeep* w){'); j = s.index('static DWORD WINAPI ws_playtrack_thread(void* p){')
s = s[:i] + r'''/* Spotify shows its window when it takes a link, and minimizing it at once can stop it from switching the track.
   So the window is parked off-screen (still "open" for Spotify, invisible for the user) until the new track plays,
   then minimized and put back in its usual place for next time. */
static void spotify_restore(WinKeep* w,const WCHAR* wantTitle){
  WINDOWPLACEMENT keep={sizeof keep}; HWND parked=NULL; DWORD t0=GetTickCount();
  for(;;){ Sleep(25); DWORD el=GetTickCount()-t0; WinKeep now; spotify_keep(&now);
    int switched=wantTitle&&wantTitle[0]&&nb_contains_ci(gTrack,wantTitle);
    if(now.app&&!parked){ HWND fg=GetForegroundWindow(); int jumped=(w->iconic||!w->app)?!IsIconic(now.app):(fg==now.app&&w->fg!=now.app);
      if(jumped){ if(w->iconic||!w->app){ GetWindowPlacement(now.app,&keep); parked=now.app; SetWindowPos(now.app,HWND_BOTTOM,-32000,-32000,0,0,SWP_NOSIZE|SWP_NOACTIVATE); }
        else SetWindowPos(now.app,HWND_BOTTOM,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); } }
    else if(parked&&IsWindow(parked)&&!IsIconic(parked)){ RECT r; GetWindowRect(parked,&r); if(r.left>-30000) SetWindowPos(parked,HWND_BOTTOM,-32000,-32000,0,0,SWP_NOSIZE|SWP_NOACTIVATE); }
    if((switched&&el>600)||el>7000) break; }
  if(parked&&IsWindow(parked)){ ShowWindow(parked,SW_SHOWMINNOACTIVE); keep.showCmd=SW_SHOWMINIMIZED; keep.flags=0; SetWindowPlacement(parked,&keep); }
  st_log("spotify window %s, track %s",parked?"parked then minimized":"untouched",(wantTitle&&nb_contains_ci(gTrack,wantTitle))?"switched":"not confirmed"); }

''' + s[j:]
a = 'spotify_restore(&w);'
assert a in s; s = s.replace(a, 'spotify_restore(&w,job->title);', 1)
p.write_text(s, encoding='utf-8', newline='\n'); print('offscreen ok')
