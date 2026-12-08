/* ---------- window proc ---------- */
#include <psapi.h>
#include "media_bridge.inc"
static void tray_menu(void){
  HMENU m=CreatePopupMenu();
  AppendMenuW(m,MF_STRING,1,UI(142));
  AppendMenuW(m,MF_STRING,6,gRecOn?UI(143):UI(144));
  AppendMenuW(m,MF_STRING,7,UI(145));
  AppendMenuW(m,MF_SEPARATOR,0,0);
  AppendMenuW(m,MF_STRING|(optAuto?MF_CHECKED:0),2,UI(146));
  AppendMenuW(m,MF_STRING|(optHideFS?MF_CHECKED:0),3,UI(147));
  AppendMenuW(m,MF_STRING|(optClipToast?MF_CHECKED:0),4,UI(148));
  AppendMenuW(m,MF_STRING|(optHideCap?MF_CHECKED:0),8,UI(149));
  AppendMenuW(m,MF_STRING,5,UI(150));
  AppendMenuW(m,MF_SEPARATOR,0,0);
  AppendMenuW(m,MF_STRING,9,UI(151));
  POINT p; GetCursorPos(&p); SetForegroundWindow(gW);
  int c=TrackPopupMenu(m,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,gW,0); DestroyMenu(m);
  if(c==1){ set_open(1); force_fg(); }
  else if(c==2){ optAuto=!optAuto; autostart_set(optAuto); }
  else if(c==3){ optHideFS=!optHideFS; save_settings(); }
  else if(c==4){ optClipToast=!optClipToast; save_settings(); }
  else if(c==5){ MONITORINFO mi={sizeof mi}; GetMonitorInfoW(MonitorFromPoint((POINT){0,0},MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; gDock=0; gAlong=(gMon.left+gMon.right)/2.0f; save_settings(); upd_win_target(); }
  else if(c==6){ if(gRecOn) rec_stop(); else rec_start(); }
  else if(c==7){ rec_dir(); ShellExecuteW(0,L"open",gRecDir,0,0,SW_SHOW); }
  else if(c==8){ optHideCap=!optHideCap; save_settings(); apply_capture_hide(); }
  else if(c==9){ if(gRecOn){ rec_stop(); SetTimer(gW,11,300,0); } else DestroyWindow(gW); }
  kick();
}
static void add_tray(void){
  memset(&gNid,0,sizeof gNid); gNid.cbSize=sizeof gNid; gNid.hWnd=gW; gNid.uID=1; gNid.uFlags=NIF_ICON|NIF_MESSAGE|NIF_TIP; gNid.uCallbackMessage=WM_TRAY;
  gNid.hIcon=(HICON)LoadImageW(gInst,MAKEINTRESOURCEW(1),IMAGE_ICON,GetSystemMetrics(SM_CXSMICON),GetSystemMetrics(SM_CYSMICON),0);
  wcscpy(gNid.szTip,L"NotchBar — Ctrl+Alt+N"); Shell_NotifyIconW(NIM_ADD,&gNid);
}
static void drag_update(void){
  POINT pt; GetCursorPos(&pt);
  MONITORINFO mi={sizeof mi}; GetMonitorInfoW(MonitorFromPoint(pt,MONITOR_DEFAULTTONEAREST),&mi); gMon=mi.rcMonitor;
  float edge=150*S;
  gDockPrev = pt.x<gMon.left+edge?1:(pt.x>gMon.right-edge?2:0);
  float w=spW.x,h=spH.x,cx,cy,off=8;
  if(gDockPrev==0){cx=WW/2.0f;cy=off+h/2;} else if(gDockPrev==1){cx=off+w/2;cy=WH/2.0f;} else {cx=WW-off-w/2;cy=WH/2.0f;}
  sp_set(&spWX,pt.x-cx*S); sp_set(&spWY,pt.y-cy*S);
}
static void CALLBACK fg_hook(HWINEVENTHOOK hk,DWORD ev,HWND h,LONG o,LONG c,DWORD th,DWORD t){
  if(!gW||h==gW) return;
  if(optHideFS&&!gOpen){ int fs=is_fullscreen_fg(); if(fs&&!gHidden){ ShowWindow(gW,SW_HIDE); gHidden=1; return; } if(!fs&&gHidden){ ShowWindow(gW,SW_SHOWNOACTIVATE); gHidden=0; kick(); } }
  if(!gHidden&&!gDragging) SetWindowPos(gW,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER);
  if(gAi.shown) SetWindowPos(gAi.wnd,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); /* the chat stays above the panel */
}
static LRESULT CALLBACK wndproc(HWND h,UINT m,WPARAM wp,LPARAM lp){
  if(m==gTaskbarMsg&&gTaskbarMsg){ add_tray(); if(gWall.restore){ wall_disable(); SetTimer(gW,22,3000,0); } return 0; }
  switch(m){
  case WM_TIMER:
    if(wp==1){ if(!gFast) tick(); else { LARGE_INTEGER q; QueryPerformanceCounter(&q); if(q.QuadPart-gLastQ.QuadPart>gFramePer*2) tick(); } }
    else if(wp==2){
      int ch=(gMediaAvailable||gDemo)?0:upd_spotify(); wall_history_tick(); wall_search_tick();
      { static DWORD vt; if(!gHidden&&(gOpen||live_music()||gVol<0)&&now()-vt>900){ vt=now(); float ov=gVol; int om=gMute; vol_sync(); if(ov!=gVol||om!=gMute) ch=1; } }
      if(live_music()&&!gArt&&gArtTries>=4&&now()>gArtRetryAt){ gArtTries=2; gArtRetryAt=now()+30000; request_art_now(); }
      SYSTEMTIME st; GetLocalTime(&st);
      if(!optHideFS&&gHidden){ ShowWindow(gW,SW_SHOWNOACTIVATE); gHidden=0; }
      ai_sync();
      if(gOpen&&!gOleDrag&&!gDemo&&GetForegroundWindow()!=gW&&!ai_owns_fg()){ POINT p; GetCursorPos(&p); RECT r; GetWindowRect(gW,&r); if(!PtInRect(&r,p)){ if(++gAway>=2) set_open(0);} else gAway=0; }
      if(ch) kick(); else if(st.wMinute!=gLastMin&&!gAnimOn) render();
      gLastMin=st.wMinute;
    }
    else if(wp==23){ if(!gWall.enabled) wall_peak(); if(gEdgeMode&&!gHidden&&!gAnimOn&&(gWallPeak>0.005f||gEdgeMode==1)) render(); }
    else if(wp==3){ gBlink=!gBlink; if(gFocus) redraw(); }
    else if(wp==4){ KillTimer(h,4); start_translate(); }
    else if(wp==5){ KillTimer(h,5); if(gPendingSys>=0) sys_action(gPendingSys); gPendingSys=-1; }
    else if(wp==20){ if(gGlassBusy&&now()-gGlassBusyT>4000) gGlassBusy=0; /* never stay blocked */
      if(gOpen&&gGlass&&!gDragging&&!gOleDrag&&!gGlassBusy&&spOpen.x>=1.0f){ DWORD age=now()-gGlassLastCap; unsigned sg=behind_sig();
        if((sg!=gBehindSig&&age>=3000)||age>=10000) glass_capture_x(1); } }
    else if(wp==21){ KillTimer(h,21); drop_paste_tick(); }
    else if(wp==22){ static int tries; if(!gWall.restore){ KillTimer(h,22); tries=0; } else if(wall_enable()){ KillTimer(h,22); tries=0; kick(); } else if(++tries>=5){ KillTimer(h,22); tries=0; toast(WL("Desktop layer could not start","Не удалось включить оформление рабочего стола","无法启动桌面图层"),3); } }
    else if(wp==6||wp==7){ KillTimer(h,wp); if(!gMediaAvailable&&upd_spotify()) kick(); }
    else if(wp==8){ KillTimer(h,8); refresh_wins(); redraw(); }
    else if(wp==9){ KillTimer(h,9); if(!gOpen){ glass_drop_shown(); SetProcessWorkingSetSize(GetCurrentProcess(),(SIZE_T)-1,(SIZE_T)-1); } }
    else if(wp==10){ KillTimer(h,10); rec_start(); }
    else if(wp==11){ if(!gRecBusy){ KillTimer(h,11); DestroyWindow(gW); } }
    else if(wp==12){ KillTimer(h,12); if(gTab==T_SRCH&&!gNRes) start_suggest(); }
    else if(wp==13){ KillTimer(h,13); if(gTrack[0]) request_art_now(); }
    else if(wp==14){ KillTimer(h,14); rec_stop(); }
    else if(wp==16){ static int st=0; st++; /* --stress (demo only): cycle open/close, tabs, toasts; log handles+memory */
      if(st%5==0) set_open(!gOpen); else if(gOpen) set_tab((gTab+1)%NT); else gInside=!gInside;
      if(st%7==0) toast(UI(152),0);
      if(st%10==0){ FILE* lf=_wfopen(L"C:\\nb_stress.log",L"a"); if(lf){ PROCESS_MEMORY_COUNTERS_EX pm; memset(&pm,0,sizeof pm); pm.cb=sizeof pm; K32GetProcessMemoryInfo(GetCurrentProcess(),(PROCESS_MEMORY_COUNTERS*)&pm,sizeof pm);
          fprintf(lf,"%d gdi=%lu user=%lu priv=%lluKB ms=%.1f\n",st,GetGuiResources(GetCurrentProcess(),0),GetGuiResources(GetCurrentProcess(),1),(unsigned long long)pm.PrivateUsage/1024,gRenderMs); fclose(lf);} } }
    else if(wp==15){ KillTimer(h,15); if(gRecOn){ rec_stop(); SetTimer(gW,11,300,0); } else DestroyWindow(gW); }
    return 0;
  case WM_HOTKEY:
    switch(wp){
      case 1: if(gOpen) set_open(0); else { set_open(1); force_fg(); } break;
      case 2: run_inplace(OP_TR); break;
      case 4: run_inplace(OP_SPELL); break;
      case 5: set_tab(T_CLIP); set_open(1); force_fg(); break;
      case 6: set_tab(T_WIN); set_open(1); force_fg(); break;
      case 7: if(gRecOn) rec_stop(); else rec_start(); break;
      case 8: rec_pause(); break;
      case 9: set_tab(T_SRCH); set_open(1); force_fg(); break;
    }
    return 0;
  case WM_CLIPBOARDUPDATE:
    if(now()<gIgnoreUntil) return 0;
    { WCHAR* s=IsClipboardFormatAvailable(CF_UNICODETEXT)?clip_get():0; if(s&&*s){ int was=gNClip&&!gClip[0].img&&!wcscmp(gClip[0].t,s); clip_hist_add(s);
        if(!was&&optClipToast&&!gOpen&&!gRecOn){ WCHAR b[64]; _snwprintf(b,64,UI(153),wl(s)); toast(b,0); } else redraw(); }
      else if(clipboard_has_image()){ int before=gNClip; DWORD tk=gNClip?gClip[0].tick:0; capture_clip_image(); if(gNClip&&gClip[0].img&&(gNClip!=before||gClip[0].tick!=tk)){ if(optClipToast&&!gOpen&&!gRecOn){ WCHAR b[64]; _snwprintf(b,64,UI(154),gClip[0].iw,gClip[0].ih); toast(b,0); } else redraw(); } }
      free(s); }
    return 0;
  case WM_ACTIVATE:
    if(LOWORD(wp)==WA_INACTIVE&&gOpen&&!gDragging&&!gDemo&&!ai_is((HWND)lp)) set_open(0);
    return 0;
  case WM_MOUSEMOVE: {
    float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S; gMX=x; gMY=y;
    if(!gInside){ TRACKMOUSEEVENT t={sizeof t,TME_LEAVE,h,0}; TrackMouseEvent(&t); gInside=1; kick(); }
    if(gPressed&&!gDragging&&(gPressId==ID_PILL||gPressId==ID_BG)){
      POINT p; GetCursorPos(&p); if(abs(p.x-gPressPt.x)+abs(p.y-gPressPt.y)>6*S){ gDragging=1; gDockPrev=gDock; if(gOpen) set_open(0); kick(); } }
    if(gDragging){ drag_update(); kick(); return 0; }
    if(gVolDrag){ vol_from_mouse(gVolDrag,x,y); kick(); return 0; }
    if(gRgbDrag){ rgb_from_mouse(gRgbDrag,x,y); return 0; }
    if(gSelDrag&&gFocus&&gLayEd==gFocus){ int k=ed_hit(x-gLayOX,y-gLayOY); if(k!=gFocus->cur){ gFocus->cur=k; gBlink=1; redraw(); } return 0; }
    if(gPressed&&((gPressId>=ID_CLIP0&&gPressId<ID_CLIP0+30)||(gPressId>=ID_CLIPS0&&gPressId<ID_CLIPS0+30))){ POINT p; GetCursorPos(&p); if(abs(p.x-gPressPt.x)+abs(p.y-gPressPt.y)>8*S){ int i=gPressId>=ID_CLIPS0?gPressId-ID_CLIPS0:gPressId-ID_CLIP0; gPressed=0; gPressId=0; ReleaseCapture(); gOleDrag=1; drag_clip_item(i,p.x,p.y); gOleDrag=0; gHot=0; kick(); return 0; } }
    int hh=hit_at(x,y); if(hh!=gHot){ gHot=hh; redraw(); }
    return 0; }
  case WM_MOUSELEAVE: if(!gDragging){ gInside=0; gMX=gMY=-1; gHot=0; kick(); } return 0;
  case WM_LBUTTONDBLCLK: { float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S; int id=hit_at(x,y); Ed* e=id==ID_NOTE?&edNote:(id==ID_TR_IN?&edTr:(id==ID_SRCH_IN?&edSrch:0));
      if(e&&gLayEd==e&&e->n){ int k=ed_hit(x-gLayOX,y-gLayOY); int a=k,b=k; while(a>0&&e->b[a-1]!=' '&&e->b[a-1]!='\n') a--; while(b<e->n&&e->b[b]!=' '&&e->b[b]!='\n') b++; e->all=0; e->anc=a; e->cur=b; gFocus=e; gBlink=1; redraw(); return 0; } }
    /* fall through: fast clicks on buttons count as normal presses */
  case WM_LBUTTONDOWN: { float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S; gPressId=hit_at(x,y); gPressed=1; GetCursorPos(&gPressPt); SetCapture(h);
    if(gPressId>=ID_RGB_SV&&gPressId<=ID_RGB_B){ gRgbDrag=gPressId; rgb_from_mouse(gPressId,x,y); return 0; }
    if(gPressId==ID_VOL_SYS||gPressId==ID_VOL_ISL){ gVolDrag=gPressId; vol_from_mouse(gPressId,x,y); kick(); return 0; }
    { Ed* e=gPressId==ID_NOTE?&edNote:(gPressId==ID_TR_IN?&edTr:(gPressId==ID_SRCH_IN?&edSrch:0));
      if(e){ gFocus=e; e->multi=0; if(gLayEd==e){ int k=ed_hit(x-gLayOX,y-gLayOY); if(e->all){ e->all=0; } if(GetKeyState(VK_SHIFT)&0x8000) e->cur=k; else e->cur=e->anc=k; gSelDrag=1; gBlink=1; redraw(); } } }
    return 0; }
  case WM_LBUTTONUP: {
    float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S;
    if(gDragging){ POINT p; GetCursorPos(&p); gDragging=0; gDock=gDockPrev; gAlong=(float)(gDock==0?p.x:p.y); save_settings(); upd_win_target(); frame_hz_update(); kick(); }
    else if(gPressed){ int id=hit_at(x,y); if(id&&id==gPressId){ if(id>=10){ gRipX=x; gRipY=y; gRipT=now(); } on_click(id); } }
    if(gVolDrag){ gVolDrag=0; kick(); }
    if(gRgbDrag){ gRgbDrag=0; wall_save(); kick(); }
    gSelDrag=0; gPressed=0; ReleaseCapture(); return 0; }
  case WM_CAPTURECHANGED: if(gDragging&&(HWND)lp!=h){ gDragging=0; gDock=gDockPrev; upd_win_target(); kick(); } return 0;
  case WM_RBUTTONUP: { Ed* e=gHot==ID_NOTE?&edNote:(gHot==ID_TR_IN?&edTr:(gHot==ID_SRCH_IN?&edSrch:0));
    if(gOpen&&e){ gFocus=e; int a,b; ed_sel(e,&a,&b); HMENU m=CreatePopupMenu();
      AppendMenuW(m,MF_STRING|(b>a?0:MF_GRAYED),1,UI(155)); AppendMenuW(m,MF_STRING|(b>a?0:MF_GRAYED),2,UI(156));
      AppendMenuW(m,MF_STRING|(IsClipboardFormatAvailable(CF_UNICODETEXT)?0:MF_GRAYED),3,UI(157)); AppendMenuW(m,MF_SEPARATOR,0,0);
      AppendMenuW(m,MF_STRING|(e->n?0:MF_GRAYED),4,UI(158)); AppendMenuW(m,MF_STRING|(e->n?0:MF_GRAYED),5,UI(159));
      POINT p; GetCursorPos(&p); int c=TrackPopupMenu(m,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,gW,0); DestroyMenu(m);
      if(c==1) on_char(3); else if(c==2) on_char(0x18); else if(c==3) on_char(0x16); else if(c==4) on_char(1); else if(c==5){ clip_set(e->b); toast(UI(160),0); }
      redraw(); return 0; }
    tray_menu(); return 0; }
  case WM_MOUSEWHEEL: {
    int d=GET_WHEEL_DELTA_WPARAM(wp)>0?-1:1;
    if(!gOpen){ vol_nudge(d<0?0.04f:-0.04f); kick(); return 0; }
    { POINT pt={GET_X_LPARAM(lp),GET_Y_LPARAM(lp)}; ScreenToClient(h,&pt); float mx=(pt.x+gBXp)/S,my=(pt.y+gBYp)/S; int hid=hit_at(mx,my); if(hid==ID_VOL_SYS||hid==ID_VOL_MUTE){ vol_nudge(d<0?0.04f:-0.04f); kick(); return 0; } }
    if(gTab==T_NOTE&&gLayEd==&edNote){ edNote.multi=1; edNote.scroll+=d*gLayLineH*3; if(edNote.scroll<0) edNote.scroll=0; redraw(); return 0; }
    if(gTab==T_SRCH&&gNRes>4){ gScrollRes=(int)clampf((float)(gScrollRes+d),0,(float)(gNRes-4)); redraw(); return 0; }
    if(gTab==T_WIN){ int rows=(gNWin+3)/4; gScrollWin=(int)clampf((float)(gScrollWin+d),0,(float)(rows>4?rows-4:0)); }
    else if(gTab==T_CLIP){ gScrollClip=(int)clampf((float)(gScrollClip+d),0,(float)(gNClip>6?gNClip-6:0)); }
    redraw(); return 0; }
  case WM_SETCURSOR:
    if(LOWORD(lp)==HTCLIENT){ LPCWSTR c=IDC_ARROW;
      if(gDragging) c=IDC_SIZEALL; else if(gHot==ID_TR_IN||gHot==ID_NOTE||gHot==ID_SRCH_IN) c=IDC_IBEAM; else if(gHot>=10||gHot==ID_PILL) c=IDC_HAND;
      SetCursor(LoadCursorW(0,c)); return TRUE; }
    break;
  case WM_KEYDOWN:
    if(wp==VK_ESCAPE){ if(gTab==T_CALC&&gOpen&&gCalcN){ calc_press('C'); redraw(); } else if(gFocus&&(gFocus->all||gFocus->cur!=gFocus->anc)){ gFocus->all=0; gFocus->anc=gFocus->cur; redraw(); } else if(gTab==T_SRCH&&(gNRes||gNSug)){ ++gResId; ++gSugId; gSrchLoading=0; gMusicState=0; srch_clear_res(); srch_clear_sug(); gResQuery[0]=0; redraw(); } else if(gTab==T_CLIP&&gOpen&&clip_nsel()){ clip_sel_none(); redraw(); } else set_open(0); return 0; }
    if(gFocus&&gTab!=T_CALC&&ed_key(gFocus,wp)) return 0;
    if(wp==VK_DELETE&&gTab==T_CALC){ calc_press('C'); redraw(); return 0; }
    if(wp==VK_DELETE&&gTab==T_CLIP&&gOpen&&clip_nsel()){ on_click(ID_CLIP_DEL); return 0; }
    if(GetKeyState(VK_CONTROL)&0x8000){
      if(wp==VK_TAB){ set_tab((gTab+((GetKeyState(VK_SHIFT)&0x8000)?NT-1:1))%NT); return 0; }
      if(wp>='1'&&wp<='8'){ set_tab((int)wp-'1'); return 0; }
      if(wp=='A'&&gTab==T_CLIP&&gOpen&&gNClip){ clip_sel_all(); redraw(); return 0; }
    }
    return 0;
  case WM_CHAR: on_char((WCHAR)wp); return 0;
  case WM_TRAY:
    if(LOWORD(lp)==WM_RBUTTONUP||LOWORD(lp)==WM_CONTEXTMENU) tray_menu();
    else if(LOWORD(lp)==WM_LBUTTONUP){ if(gOpen) set_open(0); else { set_open(1); force_fg(); } }
    return 0;
  case WM_TOGGLE: if(gOpen) set_open(0); else { set_open(1); force_fg(); } return 0;
  case WM_TRDONE: { TrJob* j=(TrJob*)lp;
    if(j->id==gTrId){ gTrLoading=0; if(j->out){ free(gTrOut); gTrOut=j->out; j->out=0; memcpy(gTrLang,j->lang,sizeof gTrLang); } else { free(gTrOut); gTrOut=wd(j->nf==429?WL("Google Translate is refusing requests from your network right now (error 429, “unusual traffic”). It usually helps to wait or switch VPN off/on.","Google Переводчик сейчас отклоняет запросы с вашей сети (ошибка 429, «необычный трафик»). Обычно помогает подождать или выключить/сменить VPN.","Google 翻译暂时拒绝来自您网络的请求（429）。请稍后重试或切换 VPN。"):UI(161)); gTrLang[0]=0; } kick(); }
    free(j->out); free(j->text); free(j); return 0; }
  case WM_SPDONE: { TrJob* j=(TrJob*)lp;
    if(j->id==gSpId){ gSpLoading=0; if(j->out){ gSpChecked=1; if(j->nf>0&&edTr.b&&wcscmp(j->out,edTr.b)){ free(gSpFix); gSpFix=j->out; j->out=0; gSpN=j->nf; } } kick(); }
    free(j->out); free(j->text); free(j); return 0; }
  case WM_MEDIASESSION: { MediaMsg* j=(MediaMsg*)lp;
    if(j->valid==3){ gSessN=j->nsess; for(int i=0;i<gSessN;i++){ wcscpy(gSessId[i],j->sessId[i]); wcscpy(gSessName[i],j->sessName[i]); } wcscpy(gSessCur,j->cur);
      for(int i=0;i<gSessN;i++) if(!wcscmp(gSessId[i],gSessCur)) platform_auto(gSessCur,gSessName[i]);
      { WCHAR all[600]=L""; for(int i=0;i<gSessN;i++){ wcsncat(all,gSessName[i],100); wcsncat(all,L"; ",4); } st_log("sessions n=%d cur=%ls names=%ls platform=%d",gSessN,gSessCur,all,gPlatform); }
      free(j); kick(); return 0; }
    if(j->valid==1){ gShuffle=j->shuffle; gRepeat=j->repeat; }
    static WCHAR lastSource[256]; gMediaAvailable=1; gSpot=0;
    int changed=(j->valid==2 ? gTrack[0]!=0 : wcscmp(gTrack,j->title)||wcscmp(gArtist,j->artist)||wcscmp(lastSource,j->source));
    if(j->valid==1){wcsncpy(lastSource,j->source,255);lastSource[255]=0;}else lastSource[0]=0;
    int play=(j->valid==1&&j->playing);
    int update=changed || gPlaying!=play;
    if(changed){ ++gArtId; KillTimer(gW,13); gArtKey[0]=0; gArtTries=0; gArtRetryAt=0; if(gArt){GdipDisposeImage((GpImage*)gArt);gArt=0;}
      if(j->valid==1){wcsncpy(gTrack,j->title,255);gTrack[255]=0;wcsncpy(gArtist,j->artist,255);gArtist[255]=0;}else{gTrack[0]=gArtist[0]=0;}
    }
    if(changed&&wall_current_history()&&gWallHistory[0].art){GdipDisposeImage((GpImage*)gWallHistory[0].art);gWallHistory[0].art=NULL;gWallHistoryRev++;}
    if(j->valid==1){ wcsncpy(gAlbum,j->album,255); gAlbum[255]=0; if(j->dur>0&&j->pos>=0){ double cur=gMediaPosMs+(gPlaying?(double)(now()-gMediaPosTick):0); if(changed||gMediaDurMs!=j->dur||gPlaying!=play||fabs(cur-j->pos)>900){ gMediaPosMs=j->pos; gMediaPosTick=now(); } gMediaDurMs=j->dur; } else { gMediaDurMs=0; gMediaPosMs=-1; } } else { gAlbum[0]=0; gMediaDurMs=0; gMediaPosMs=-1; }
    gPlaying=play; int artUpdated=0;
    if(j->art && j->artlen && (!nb_media_is_browser(j->source)||nb_contains_ci(j->source,L"cinhimbnkk"))){GpBitmap* b=media_art(j->art,j->artlen);if(b){if(gArt)GdipDisposeImage((GpImage*)gArt);gArt=b;gWallResolvedArtId=gArtId;update=1;artUpdated=1;}}
    if(changed)wall_history_tick(); if(artUpdated&&!changed)wall_history_cover(); else if(changed&&!gArt&&gTrack[0])request_art();
    free(j->art);free(j);if(update)kick(); return 0; }
  case WM_ARTDONE: { ArtJob* j=(ArtJob*)lp;
    if(j->id==gArtId){ if(j->bmp){ if(gArt) GdipDisposeImage((GpImage*)gArt); gArt=j->bmp; j->bmp=0; gArtTries=0; wall_history_cover(); }
      else { gArtTries++; if(gArtTries<4) SetTimer(gW,13,1200*gArtTries,0); else { gArtRetryAt=now()+30000; if(gArt){ GdipDisposeImage((GpImage*)gArt); gArt=0; } } } }
    if(j->bmp) GdipDisposeImage((GpImage*)j->bmp); free(j); kick(); return 0; }
  case WM_SUGDONE: { SrchJob* j=(SrchJob*)lp; if(j->id==gSugId&&!gNRes&&!gSearchMusic&&!gSrchLoading){ srch_clear_sug(); for(int i=0;i<j->nsug;i++){ gSug[gNSug++]=j->sug[i]; j->sug[i]=0; } }
    for(int i=0;i<j->nsug;i++) free(j->sug[i]); free(j); redraw(); return 0; }
  case WM_SRCHDONE: { SrchJob* j=(SrchJob*)lp; if(j->id==gResId){ gSrchLoading=0; if(j->kind) gMusicState=j->error?2:1; srch_clear_res(); gScrollRes=0; for(int i=0;i<j->nres;i++){ gRes[gNRes++]=j->res[i]; j->res[i].title=j->res[i].url=j->res[i].snip=0; }
      if(!gNRes&&!j->kind){ toast(UI(162),3); } }
    for(int i=0;i<j->nres;i++){ free(j->res[i].title); free(j->res[i].url); free(j->res[i].snip); } free(j); kick(); return 0; }
  case WM_GLASSDONE: glass_done((GlassJob*)lp); return 0;
  case WM_GLASSCAP: if((int)wp==gGlassCapId&&!optHideCap) SetWindowDisplayAffinity(gW,0); return 0; /* snapshot taken: visible to captures again */
  case WM_RECDONE: { Rec* r=(Rec*)lp; gRecBusy=0; gRecOn=0; apply_capture_hide(); ShutdownBlockReasonDestroy(gW);
    if(r->ok){ wcscpy(gRecLast,r->path); toast(UI(163),0); }
    else toast(UI(164),3);
    DeleteCriticalSection(&r->cs); free(r); gRec=0; kick(); return 0; }
  case 0x02B1: if((wp==8||wp==5)&&optFaceId) face_anim(); return 0; /* WM_WTSSESSION_CHANGE: unlock/logon */
  case WM_TOASTM: { WCHAR* s=(WCHAR*)lp; toast(s,(int)wp); free(s); return 0; }
  case WM_SHOWTR: { WCHAR* s=(WCHAR*)lp; ed_set(&edTr,s); free(s); set_tab(T_TR); set_open(1); force_fg(); start_translate(); return 0; }
  case WM_DISPLAYCHANGE: { MONITORINFO mi={sizeof mi}; POINT c={(LONG)(spWX.x+PW/2),(LONG)(spWY.x+PH/2)}; GetMonitorInfoW(MonitorFromPoint(c,MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; frame_hz_update(); upd_win_target(); kick(); if(gWall.enabled&&!gSt.preview){ wall_disable(); SetTimer(gW,22,1500,0); } return 0; }
  case WM_QUERYENDSESSION: notes_save(); save_settings(); if(gRecOn||gRecBusy){ rec_stop(); rec_wait_saved(20000); } return TRUE;
  case WM_ENDSESSION: if(wp){ notes_save(); save_settings(); if(gRecOn||gRecBusy){ rec_stop(); rec_wait_saved(20000); } } return 0;
  case WM_WALLDATA: wall_data((StRes*)lp); return 0;
  case WM_WSIN: { int k=(int)(wp&0xFF); int d=(int)(short)(WORD)(wp>>8); ws_in(k==1?L"down":k==2?L"up":L"wheel",(short)LOWORD(lp),(short)HIWORD(lp),d); return 0; }
  case WM_WSFAIL: st_log("web scene failed, using the GDI scene"); gWs.failed=1; if(gWall.enabled){ wall_disable(); wall_enable(); } return 0;
  case WM_WALLCLICK: wall_click(wp,lp); kick(); return 0;
  case WM_MEASUREITEM: platform_menu_measure((MEASUREITEMSTRUCT*)lp,h); return TRUE;
  case WM_DRAWITEM: platform_menu_draw((DRAWITEMSTRUCT*)lp,h); return TRUE;
  case WM_WALLERROR: if(gWall.mode==2){gAutoState=3;gAutoWhy=3;} else {gWall.mode=0;wall_save();} toast(WL("Video could not be played; using album art","Не удалось воспроизвести видео; показана обложка","无法播放视频，已切换为专辑封面"),3); kick(); return 0;
  case WM_DESTROY: ai_destroy(); wall_cleanup(); notes_save(); save_settings(); while(gNClip) clip_hist_del(0); Shell_NotifyIconW(NIM_DELETE,&gNid); RemoveClipboardFormatListener(h); PostQuitMessage(0); return 0;
  }
  return DefWindowProcW(h,m,wp,lp);
}

int WINAPI WinMain(HINSTANCE inst,HINSTANCE prev,LPSTR cmd,int show){
  gInst=inst;
  OleInitialize(0);
  gDev=wcsstr(GetCommandLineW(),L"--dev")!=0;
  HANDLE mx=CreateMutexW(0,TRUE,gDev?L"NotchBar_Dev_Mutex":L"NotchBar_SingleInstance_Mutex");
  if(GetLastError()==ERROR_ALREADY_EXISTS){ HWND o=FindWindowW(gDev?L"NotchBarDevWnd":L"NotchBarWnd",0); if(o) PostMessageW(o,WM_TOGGLE,0,0); return 0; }
  typedef BOOL (WINAPI *SPDAC)(HANDLE); SPDAC f=(SPDAC)GetProcAddress(GetModuleHandleW(L"user32.dll"),"SetProcessDpiAwarenessContext");
  if(!f||!f((HANDLE)-4)) SetProcessDPIAware();
  HDC sdc=GetDC(0); S=GetDeviceCaps(sdc,LOGPIXELSX)/96.0f; ReleaseDC(0,sdc); if(S<1)S=1;
  PW=(int)ceilf(WW*S); PH=(int)ceilf(WH*S);
  QueryPerformanceFrequency(&gQpf); gFramePer=gQpf.QuadPart/144;
  GdiplusStartupInput si={1,0,0,0}; ULONG_PTR tok; GdiplusStartup(&tok,&si,0);
  BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=PW; bi.bmiHeader.biHeight=-PH; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32; bi.bmiHeader.biCompression=BI_RGB;
  gMemDC=CreateCompatibleDC(0); gDib=CreateDIBSection(gMemDC,&bi,DIB_RGB_COLORS,&gBits,0,0); SelectObject(gMemDC,gDib);
  GdipCreateBitmapFromScan0(PW,PH,PW*4,PixelFormat32bppPARGB,(BYTE*)gBits,&gBmp);
  GdipGetImageGraphicsContext((GpImage*)gBmp,&G);
  GdipSetSmoothingMode(G,SmoothingModeAntiAlias); GdipSetTextRenderingHint(G,TextRenderingHintAntiAliasGridFit); GdipSetPixelOffsetMode(G,PixelOffsetModeHalf);
  GdipSetCompositingQuality(G,CompositingQualityHighSpeed);
  if(GdipCreateFontFamilyFromName(L"Segoe UI",0,&famUI)!=Ok) GdipGetGenericFontFamilySansSerif(&famUI);
  if(GdipCreateFontFamilyFromName(L"Segoe UI Semibold",0,&famSemi)!=Ok) famSemi=famUI;
  if(GdipCreateFontFamilyFromName(L"Segoe UI Light",0,&famLight)!=Ok) famLight=famUI;
  if(GdipCreateFontFamilyFromName(L"Segoe UI Symbol",0,&famSym)!=Ok) famSym=famUI;
  if(GdipCreateFontFamilyFromName(L"Microsoft YaHei UI",0,&famCn)!=Ok) famCn=famUI;
  if(GdipCreateFontFamilyFromName(L"Yu Gothic UI",0,&famJa)!=Ok&&GdipCreateFontFamilyFromName(L"Meiryo UI",0,&famJa)!=Ok) famJa=famCn;
  if(GdipCreateFontFamilyFromName(L"Malgun Gothic",0,&famKo)!=Ok) famKo=famUI;
  { GpStringFormat* gt; GdipStringFormatGetGenericTypographic(&gt); GdipCloneStringFormat(gt,&gFmt); GdipSetStringFormatTrimming(gFmt,StringTrimmingEllipsisCharacter); }

  load_settings(); optAuto=autostart_get(); wall_load();
  ed_set(&edTr,L""); ed_set(&edSrch,L""); notes_load(); { WCHAR cd[MAX_PATH],pat[MAX_PATH+8]; clip_dir(cd); _snwprintf(pat,MAX_PATH+8,L"%ls\\*.png",cd); WIN32_FIND_DATAW fd; HANDLE fh=FindFirstFileW(pat,&fd); if(fh!=INVALID_HANDLE_VALUE){ do{ WCHAR f[MAX_PATH*2]; _snwprintf(f,MAX_PATH*2,L"%ls\\%ls",cd,fd.cFileName); DeleteFileW(f); }while(FindNextFileW(fh,&fd)); FindClose(fh); } }
  MONITORINFO mi={sizeof mi}; POINT ap={(LONG)gAlong,0};
  if(gAlong<-90000){ GetMonitorInfoW(MonitorFromPoint((POINT){0,0},MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; gAlong=(gMon.left+gMon.right)/2.0f; gDock=0; }
  else { if(gDock){ ap.x=gDock==2?0x7FFF:0; ap.y=(LONG)gAlong; } GetMonitorInfoW(MonitorFromPoint(ap,MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; }
  int demoTab=-1, demo=0; { LPWSTR cl=GetCommandLineW(); WCHAR* t=wcsstr(cl,L"--tab "); if(t) demoTab=_wtoi(t+6); if(wcsstr(cl,L"--demo")) demo=1; if(wcsstr(cl,L"--hover")) gInside=1; if(wcsstr(cl,L"--rgb")) rgb_open(); if(wcsstr(cl,L"--langs")) gLangGrid=1; if(wcsstr(cl,L"--spa-cid ")) spa_connect(); { WCHAR* dk=wcsstr(cl,L"--dock "); if(dk){ gDock=_wtoi(dk+7)%3; gAlong=gDock?500.0f:800.0f; } } }
  gDemo=demo; if(demo){ wcscpy(gTrack,L"Blinding Lights"); wcscpy(gArtist,L"The Weeknd"); gPlaying=1; gSpot=0; }
  { LPWSTR cl=GetCommandLineW(); if(wcsstr(cl,L"--fps")) gShowFps=1; if(demo&&wcsstr(cl,L"--paused")) gPlaying=0; }
  frame_hz_update();
  float cw,ch; collapsed_dims(gDock,&cw,&ch); sp_set(&spW,cw); sp_set(&spH,ch);
  sp_set(&spTabX,0); sp_set(&spFade,1); sp_set(&spTog[0],(float)optAuto); sp_set(&spTog[1],(float)optHideFS); sp_set(&spTog[2],(float)optClipToast); sp_set(&spTog[3],(float)optRecAudio); sp_set(&spTog[4],(float)optRecCursor); sp_set(&spTog[5],(float)optHideCap); sp_set(&spTog[6],(float)optFaceId);
  float wx,wy; dock_pos(gDock,gAlong,0,&wx,&wy); sp_set(&spWX,wx); sp_set(&spWY,wy-60*S); spWY.t=wy;
  gBXp=0; gBYp=0; gBWp=PW; gBHp=PH;
  if(gGlass) glass_mask(gDock); /* built up front so the first open does not pay for it */

  WNDCLASSEXW wc={sizeof wc}; wc.style=CS_DBLCLKS; wc.lpfnWndProc=wndproc; wc.hInstance=inst; wc.lpszClassName=gDev?L"NotchBarDevWnd":L"NotchBarWnd";
  wc.hIcon=LoadIconW(inst,MAKEINTRESOURCEW(1)); wc.hCursor=LoadCursorW(0,IDC_ARROW); RegisterClassExW(&wc);
  gW=CreateWindowExW(WS_EX_LAYERED|WS_EX_TOPMOST|WS_EX_TOOLWINDOW,wc.lpszClassName,L"NotchBar",WS_POPUP,(int)wx,(int)wy,PW,PH,0,0,inst,0);
  gTaskbarMsg=RegisterWindowMessageW(L"TaskbarCreated");
  apply_capture_hide(); vol_sync();
  render(); ShowWindow(gW,SW_SHOWNOACTIVATE);
  add_tray();
  AddClipboardFormatListener(gW);
  SetWinEventHook(EVENT_SYSTEM_FOREGROUND,EVENT_SYSTEM_FOREGROUND,NULL,fg_hook,0,0,WINEVENT_OUTOFCONTEXT|WINEVENT_SKIPOWNPROCESS);
  UINT MOD=MOD_CONTROL|MOD_ALT|0x4000;
  RegisterHotKey(gW,1,MOD,'N'); RegisterHotKey(gW,2,MOD,'T'); RegisterHotKey(gW,4,MOD,'S'); RegisterHotKey(gW,5,MOD,'V'); RegisterHotKey(gW,6,MOD,'W'); RegisterHotKey(gW,7,MOD,'R'); RegisterHotKey(gW,8,MOD,'P'); RegisterHotKey(gW,9,MOD,'F');
  if(!demo) { upd_spotify(); media_start(); } else request_art();
  rec_dir();
  SetTimer(gW,2,1000,0); SetTimer(gW,23,33,0); if(gWall.restore&&!demo) SetTimer(gW,22,3000,0);
  { LPWSTR cl=GetCommandLineW(); if(wcsstr(cl,L"--stage-window")){ /* test harness: the desktop scene in an ordinary window */
      WCHAR* v=wcsstr(cl,L"--stage-video \""); if(v){ v+=15; WCHAR* e=wcschr(v,L'"'); if(e&&e-v<MAX_PATH){ memcpy(gWall.path,v,(e-v)*sizeof(WCHAR)); gWall.path[e-v]=0; gWall.mode=1; } } else gWall.mode=wcsstr(cl,L"--stage-clip")?2:0;
      gSt.carousel=wcsstr(cl,L"--stage-carousel")!=0; gEdgeMode=3; if(!wall_enable()) wall_report_error(); } }
  if(demo&&wcsstr(GetCommandLineW(),L"--stress")) SetTimer(gW,16,350,0);
  if(demo&&wcsstr(GetCommandLineW(),L"--rectest")){ int t2=wcsstr(GetCommandLineW(),L"--rectest2")!=0; SetTimer(gW,10,1000,0); SetTimer(gW,t2?15:14,t2?4000:5000,0); }
  if(demoTab>=0){ gTab=demoTab; sp_set(&spTabX,(float)demoTab); set_open(1); if(demoTab==T_TR){ ed_set(&edTr,L"Превет, как дила? Я хочу перевести этот текст."); start_translate(); } if(demoTab==T_CALC){ for(const WCHAR* p=L"128*4=";*p;p++) calc_press(*p); for(const WCHAR* p=L"1250+15%";*p;p++) calc_press(*p);} if(demoTab==T_CLIP){ clip_hist_add(L"https://example.com/notchbar"); clip_hist_add(L"Привет! Это пример текста в буфере обмена."); { GpBitmap* b=0; GdipCreateBitmapFromScan0(320,200,0,PixelFormat32bppARGB,0,&b); if(b){ GpGraphics* g; GdipGetImageGraphicsContext((GpImage*)b,&g); GpPointF a={0,0},c={320,200}; GpLineGradient* lg; GdipCreateLineBrush(&a,&c,0xFFFF375F,0xFF5E5CE6,WrapModeTile,&lg); GdipFillRectangleI(g,(GpBrush*)lg,0,0,320,200); GdipDeleteBrush((GpBrush*)lg); GdipDeleteGraphics(g); clip_hist_add_img(b); GdipDisposeImage((GpImage*)b);} } }
    if(demoTab==T_NOTE){ ed_set(&edNote,L"Список дел на завтра:\n— купить молоко\n— позвонить Ване насчёт поездки в субботу, уточнить время и место встречи\n— доделать отчёт"); edNote.anc=24; edNote.cur=58; }
    if(demoTab==T_SRCH){ ed_set(&edSrch,L"погода в москве"); srch_submit(); } }
  else if(optFaceId&&wcsstr(GetCommandLineW(),L"--autostart")) face_anim();
  else toast(UI(165),0);
  WTSRegisterSessionNotification(gW,NOTIFY_FOR_THIS_SESSION); gHasCam=detect_cam(); if(demo) gHasCam=1; /* preview must not change existing autostart target */
  gFrameTmr=CreateWaitableTimerExW(NULL,NULL,CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,TIMER_ALL_ACCESS);
  if(!gFrameTmr) gFrameTmr=CreateWaitableTimerW(NULL,FALSE,NULL);
  MSG msg;
  for(;;){
    int quit=0;
    while(PeekMessageW(&msg,0,0,0,PM_REMOVE)){ if(msg.message==WM_QUIT){ quit=1; break; } TranslateMessage(&msg); DispatchMessageW(&msg); }
    if(quit) break;
    if(gFast&&gAnimOn){
      LARGE_INTEGER q; QueryPerformanceCounter(&q);
      if(q.QuadPart>=gFrameNext){ tick(); gFrameNext=frame_next(q.QuadPart); continue; }
      LONGLONG rem=gFrameNext-q.QuadPart; LARGE_INTEGER due; due.QuadPart=-(LONGLONG)((double)rem*10000000.0/gQpf.QuadPart); if(due.QuadPart>-1) due.QuadPart=-1;
      if(gFrameTmr&&SetWaitableTimer(gFrameTmr,&due,0,NULL,NULL,FALSE)) MsgWaitForMultipleObjectsEx(1,&gFrameTmr,INFINITE,QS_ALLINPUT,MWMO_INPUTAVAILABLE);
      else MsgWaitForMultipleObjectsEx(0,NULL,(DWORD)(rem*1000/gQpf.QuadPart),QS_ALLINPUT,MWMO_INPUTAVAILABLE);
    } else MsgWaitForMultipleObjectsEx(0,NULL,INFINITE,QS_ALLINPUT,MWMO_INPUTAVAILABLE);
  }
  if(gRec){ gRecOn=0; rec_wait_saved(60000); }
  if(gEpv) IAudioEndpointVolume_Release(gEpv);
  GdiplusShutdown(tok); OleUninitialize(); if(mx) CloseHandle(mx);
  return 0;
}
