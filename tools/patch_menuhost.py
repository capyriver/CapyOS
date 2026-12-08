from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
# state: media apps for the "..." menu and which one is picked
rep('  { WCHAR run[64]; svc_running(run,64); jb_s(&j,L",\\"svc\\":"); jb_q(&j,svc_now()); jb_s(&j,L",\\"svcs\\":"); jb_q(&j,run); }',
    '  { WCHAR run[64]; svc_running(run,64); jb_s(&j,L",\\"svc\\":"); jb_q(&j,svc_now()); jb_s(&j,L",\\"svcs\\":"); jb_q(&j,run);\n'
    '    int pk=-1; jb_s(&j,L",\\"sessions\\":["); for(int i=0;i<gSessN&&i<8;i++){ if(i) jb_s(&j,L","); jb_s(&j,L"["); jb_q(&j,gSessName[i]); jb_s(&j,L","); jb_q(&j,svc_key(gSessId[i])); jb_s(&j,L","); jb_i(&j,!wcscmp(gSessId[i],gSessCur)); jb_s(&j,L"]"); if(gMediaPick[0]&&!wcscmp(gMediaPick,gSessId[i])) pk=i; }\n'
    '    jb_s(&j,L"],\\"pick\\":"); jb_i(&j,pk); }')
rep("static const WCHAR* svc_now(void); static void svc_running(WCHAR* out,int n);", "static const WCHAR* svc_now(void); static void svc_running(WCHAR* out,int n); static const WCHAR* svc_key(const WCHAR* id);")
rep('  else if(!wcscmp(a,L"svc")&&arg){ ws_svc(arg); ws_state(1); }',
    '  else if(!wcscmp(a,L"svc")&&arg){ ws_svc(arg); ws_state(1); }\n'
    '  else if(!wcscmp(a,L"pick")&&arg){ int i=_wtoi(arg); if(i>=0&&i<gSessN){ wcsncpy(gMediaPick,gSessId[i],199); gMediaPick[199]=0; media_pick_send(gMediaPick); platform_auto(gSessId[i],gSessName[i]); } else { gMediaPick[0]=0; media_pick_send(L""); } ws_state(1); }')
# albums: play the album's first track
rep('  st_log("play \'%ls\' in %ls",job->q,svk);',
    r'''  if(job->album){ /* an album: its first track */
    char* u0=to_u8(job->q); char* e0=url_encode(u0); free(u0); WCHAR p0[1400]; _snwprintf(p0,1400,L"/search/album?q=%hs&limit=1",e0); p0[1399]=0; free(e0);
    char* r0=http(L"api.deezer.com",p0,0,0); long long aid=0; if(r0){ const char* k=strstr(r0,"\"id\":"); if(k) aid=_atoi64(k+5); free(r0); }
    if(aid){ _snwprintf(p0,1400,L"/album/%lld/tracks?limit=1",aid); char* r1=http(L"api.deezer.com",p0,0,0); char t8[300]=""; if(r1){ js_str(r1,"title",t8,300); free(r1); }
      if(t8[0]){ WCHAR* tw=from_u8(t8); if(tw){ wcsncpy(job->title,tw,299); job->title[299]=0; _snwprintf(job->q,600,L"%ls %ls",job->artist,tw); job->q[599]=0; free(tw); } } }
    st_log("album -> first track '%ls'",job->title); }
  st_log("play '%ls' in %ls",job->q,svk);''')
# focus back from Spotify: a key event gives this process the right to set the foreground window
rep("AttachThreadInput(me,ft,TRUE); SetForegroundWindow(w.fg); SetFocus(w.fg); AttachThreadInput(me,ft,FALSE); }",
    "AttachThreadInput(me,ft,TRUE); keybd_event(VK_MENU,0,0,0); keybd_event(VK_MENU,0,KEYEVENTF_KEYUP,0); SetForegroundWindow(w.fg); SetFocus(w.fg); AttachThreadInput(me,ft,FALSE); st_log(\"focus back: %d\",GetForegroundWindow()==w.fg); }")
p.write_text(s, encoding='utf-8', newline='\n'); print('menu host ok')
