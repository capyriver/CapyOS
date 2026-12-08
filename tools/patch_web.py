from pathlib import Path
def rep(f,a,b,cnt=1):
    p=Path(f); s=p.read_text(encoding='utf-8'); assert a in s,(f,a[:100]); s=s.replace(a,b,cnt); p.write_text(s,encoding='utf-8',newline='\n')
W='wall.inc'
# forward declarations
rep(W,"static void wall_cancel_search(void); static void wall_search_tick(void);","static int ws_is_on(void); static void ws_lyrics(void); static void ws_albums(void); static void ws_songs(void); static void ws_video(void); static int ws_hit(POINT pt,int wheel);\nstatic void wall_cancel_search(void); static void wall_search_tick(void);")
# card / song art URLs kept for the web scene; artwork downloads only for the GDI scene
rep(W,"memset(&cards[at],0,sizeof(StCard)); st_wcpy(cards[at].title,160,nm);","memset(&cards[at],0,sizeof(StCard)); st_wcpy(cards[at].title,160,nm); st_wcpy(cards[at].url,320,au);")
rep(W,"if(ok){ st_wcpy(songs[ns].title,160,nm); st_wcpy(songs[ns].sub,96,an?an:ca); st_wcpy(sarts[ns],420,au); ns++; }","if(ok){ st_wcpy(songs[ns].title,160,nm); st_wcpy(songs[ns].sub,96,an?an:ca); st_wcpy(sarts[ns],420,au); st_wcpy(songs[ns].url,320,au); ns++; }")
rep(W,"  if(sarts) for(int i=0;i<ns&&!st_stale(j);i++){","  if(ws_is_on()){ free(arts); free(sarts); free(j); return 0; }\n  if(sarts) for(int i=0;i<ns&&!st_stale(j);i++){")
rep(W,"  if(r->kind==1){ if(r->n) st_lyrics_plain(r->lyrics); else st_lyrics_parse(r->lyrics); gSt.lyricState=gSt.nLines?2:3; }","  if(r->kind==1){ if(r->n) st_lyrics_plain(r->lyrics); else st_lyrics_parse(r->lyrics); gSt.lyricState=gSt.nLines?2:3; if(ws_is_on()) ws_lyrics(); }")
rep(W,"sp_set(&gSt.spPos,(float)c); }","sp_set(&gSt.spPos,(float)c); if(ws_is_on()) ws_albums(); }")
rep(W,"memcpy(gSt.songs,r->list,sizeof(StCard)*(size_t)gSt.nSongs); }","memcpy(gSt.songs,r->list,sizeof(StCard)*(size_t)gSt.nSongs); if(ws_is_on()) ws_songs(); }")
# web scene include before the GDI frame
rep(W,"/* ---------- frame ---------- */\nstatic void st_frame(void){",'#include "webstage.inc"\nstatic int ws_is_on(void){ return gWs.on; }\n/* ---------- frame ---------- */\nstatic void st_frame(void){')
# mouse hook: web scene gets clicks/wheel inside its published rectangles
rep(W,"""  if(code==HC_ACTION&&gWall.enabled&&gSt.hcsOk){ MSLLHOOKSTRUCT* m=(MSLLHOOKSTRUCT*)lp;
    if(wp==WM_LBUTTONDOWN){""","""  if(code==HC_ACTION&&gWall.enabled&&ws_is_on()){ MSLLHOOKSTRUCT* m=(MSLLHOOKSTRUCT*)lp; int x=m->pt.x-gSt.sx, y=m->pt.y-gSt.sy;
    if(wp==WM_LBUTTONDOWN&&ws_hit(m->pt,0)){ gSt.downId=1; PostMessageW(gW,WM_WSIN,1,MAKELPARAM(x,y)); return 1; }
    if(wp==WM_LBUTTONUP&&gSt.downId){ gSt.downId=0; PostMessageW(gW,WM_WSIN,2,MAKELPARAM(x,y)); return 1; }
    if(wp==WM_LBUTTONDBLCLK&&ws_hit(m->pt,0)) return 1;
    if(wp==WM_MOUSEWHEEL&&ws_hit(m->pt,1)){ PostMessageW(gW,WM_WSIN,3|(((WPARAM)(WORD)(short)HIWORD(m->mouseData))<<8),MAKELPARAM(x,y)); return 1; }
    return CallNextHookEx(NULL,code,wp,lp); }
  if(code==HC_ACTION&&gWall.enabled&&gSt.hcsOk){ MSLLHOOKSTRUCT* m=(MSLLHOOKSTRUCT*)lp;
    if(wp==WM_LBUTTONDOWN){""")
# st_on_desktop: clicks on the WebView2 child windows count as desktop too (preview window)
rep(W,"  HWND w=WindowFromPoint(pt); if(!w) return 0; if(w==gWall.window) return 1; if(gSt.preview) return 0;","  HWND w=WindowFromPoint(pt); if(!w) return 0; if(w==gWall.window||(gWall.window&&IsChild(gWall.window,w))) return 1; if(gSt.preview) return 0;")
# clip: in the web scene the page plays the video itself
rep('clip_web.inc',"  clip_stop(); wcscpy(gMv.key,key); clip_create(); if(gMv.host) ShowWindow(gMv.host,SW_SHOWNOACTIVATE); if(gMv.state==-1){ gAutoState=4; return; }",
    "  clip_stop(); wcscpy(gMv.key,key);\n  if(!ws_is_on()){ clip_create(); if(gMv.host) ShowWindow(gMv.host,SW_SHOWNOACTIVATE); if(gMv.state==-1){ gAutoState=4; return; } }")
rep('clip_web.inc',"  wcscpy(gMv.vid,vid); WCHAR url[160];","  if(ws_is_on()){ wcscpy(gMv.vid,vid); gAutoState=1; ws_video(); return; }\n  wcscpy(gMv.vid,vid); WCHAR url[160];")
rep('clip_web.inc',"  if(gWall.initialized){ EnterCriticalSection(&gWall.cs); free(gWall.frame); gWall.frame=NULL; LeaveCriticalSection(&gWall.cs); }\n}","  if(gWall.initialized){ EnterCriticalSection(&gWall.cs); free(gWall.frame); gWall.frame=NULL; LeaveCriticalSection(&gWall.cs); }\n  if(ws_is_on()) ws_video();\n}")
# window proc / enable / disable
rep(W,"    case WM_TIMER: st_frame(); return 0;\n    case WM_PAINT: { PAINTSTRUCT ps; HDC dc=BeginPaint(h,&ps); if(gSt.dc) BitBlt(dc,0,0,gSt.W,gSt.H,gSt.dc,0,0,SRCCOPY); EndPaint(h,&ps); return 0; }",
    "    case WM_TIMER: if(gWs.on) ws_tick(); else st_frame(); return 0;\n    case WM_SIZE: if(gWs.ctl){ RECT r; GetClientRect(h,&r); ICoreWebView2Controller_put_Bounds(gWs.ctl,r); } return 0;\n    case WM_PAINT: { PAINTSTRUCT ps; HDC dc=BeginPaint(h,&ps); if(gSt.dc&&!gWs.on) BitBlt(dc,0,0,gSt.W,gSt.H,gSt.dc,0,0,SRCCOPY); EndPaint(h,&ps); return 0; }")
rep(W,"    case WM_DESTROY: KillTimer(h,1); if(gWall.window==h){","    case WM_DESTROY: KillTimer(h,1); if(gWs.on) ws_stop(); if(gWall.window==h){")
rep(W,"  gSt.preview=wcsstr(GetCommandLineW(),L\"--stage-window\")!=0; HWND host=gSt.preview?NULL:wall_host(); if(!host&&!gSt.preview) return 0;",
    "  gSt.preview=wcsstr(GetCommandLineW(),L\"--stage-window\")!=0; HWND host=gSt.preview?NULL:wall_host(); if(!host&&!gSt.preview) return 0;\n  int web=ws_available(); /* web scene: a plain child window (WebView2 does not render inside layered windows) */")
rep(W,"    DWORD ex=gWallRaised?(WS_EX_LAYERED|WS_EX_NOACTIVATE):WS_EX_NOACTIVATE;\n    gWall.window=CreateWindowExW(ex,wc.lpszClassName,L\"\",WS_CHILD|WS_CLIPSIBLINGS,x,y,w,h,host,NULL,gInst,NULL); }",
    "    DWORD ex=(gWallRaised&&!web)?(WS_EX_LAYERED|WS_EX_NOACTIVATE):WS_EX_NOACTIVATE;\n    gWall.window=CreateWindowExW(ex,wc.lpszClassName,L\"\",WS_CHILD|WS_CLIPSIBLINGS|(web?WS_CLIPCHILDREN:0),x,y,w,h,host,NULL,gInst,NULL); }")
rep(W,"    if(gWallRaised&&!SetLayeredWindowAttributes(gWall.window,0,255,LWA_ALPHA)){","    if(gWallRaised&&!web&&!SetLayeredWindowAttributes(gWall.window,0,255,LWA_ALPHA)){")
rep(W,"  SetTimer(gWall.window,1,15,NULL); wall_start_decoder(); st_frame(); return 1;",
    "  if(web&&!ws_start()){ gWs.failed=1; DestroyWindow(gWall.window); gWall.window=NULL; st_free(); return wall_enable(); }\n  SetTimer(gWall.window,1,web?16:15,NULL); if(!web){ wall_start_decoder(); st_frame(); } return 1;")
rep(W,"static void wall_disable(void){ wall_cancel_search();","static void wall_disable(void){ if(gWs.on) ws_stop(); wall_cancel_search();")
Path(W).write_text(Path(W).read_text(encoding='utf-8'),encoding='utf-8',newline='\n')
# webstage: mode/file changes, visibility message
rep('webstage.inc',"    gSt.covered=cov; if(gWs.ready&&cov!=!gWs.visSent){ gWs.visSent=!cov;","    gSt.covered=cov; if(gWs.ready&&gWs.visSent!=!cov){ gWs.visSent=!cov;")
rep('webstage.inc',"  if(!gWs.ready) return;\n  ws_state(0);","  if(!gWs.ready) return;\n  { static int lm=-1; static WCHAR lp[MAX_PATH]; if(lm!=gWall.mode||wcscmp(lp,gWall.path)){ lm=gWall.mode; wcscpy(lp,gWall.path); ws_file(); ws_state(1); ws_video(); if(gWall.mode==2) wall_search_tick(); } }\n  ws_state(0);")
rep('webstage.inc',"  if(!wcscmp(m,L\"READY\")){ gWs.ready=1; ws_file(); ws_all(); return; }","  if(!wcscmp(m,L\"READY\")){ gWs.ready=1; gWs.visSent=-1; gWs.lastX=gWs.lastY=-9999; ws_file(); ws_all(); return; }")
# messages in the main window
rep('q8.c',"  case WM_WALLDATA: wall_data((StRes*)lp); return 0;","""  case WM_WALLDATA: wall_data((StRes*)lp); return 0;
  case WM_WSIN: { int k=(int)(wp&0xFF); int d=(int)(short)(WORD)(wp>>8); ws_in(k==1?L"down":k==2?L"up":L"wheel",(short)LOWORD(lp),(short)HIWORD(lp),d); return 0; }
  case WM_WSFAIL: st_log("web scene failed, using the GDI scene"); gWs.failed=1; if(gWall.enabled){ wall_disable(); wall_enable(); } return 0;""")
# resources
rep('res.rc','411 RCDATA "fonts/Caprasimo-Regular.ttf"\n','411 RCDATA "fonts/Caprasimo-Regular.ttf"\n420 RCDATA "stage/stage.js"\n')
print('web scene integrated')
