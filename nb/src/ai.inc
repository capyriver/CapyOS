/* ---------- AI tab: Claude and ChatGPT inside NotchBar ----------
   WebView2 cannot draw into the layered panel, so the chats live in a small owned popup that sits exactly over the
   tab's content area (and extends below the panel so there is room to read). Each service keeps its own page, so
   switching does not lose the open chat. Sign-ins persist in %LOCALAPPDATA%\NotchBar\AI.
   Hidden pages are suspended after a minute, so the tab costs nothing while you are not looking at it. */
static void set_open(int o);
static struct { HWND wnd; ICoreWebView2Environment* env; ICoreWebView2Controller* ctl[2]; ICoreWebView2* wv[2];
  int envBusy, busy[2], failed, shown, suspended; RECT rc; float ox,oy; DWORD hiddenAt; } gAi;
static const WCHAR* const AI_HOME[2]={L"https://claude.ai/recents",L"https://chatgpt.com/"}; /* the chat lists */
static const WCHAR* const AI_NEW[2]={L"https://claude.ai/new",L"https://chatgpt.com/"};
#define AI_TOP 162.0f   /* content y (logical) where the chat starts */
#define AI_H   600.0f   /* chat height (logical): taller than the panel, clamped to the screen */

static int ai_is(HWND h){ return gAi.wnd&&h&&(h==gAi.wnd||GetAncestor(h,GA_ROOTOWNER)==gAi.wnd||GetAncestor(h,GA_ROOT)==gAi.wnd); }
static int ai_owns_fg(void){ if(!gAi.wnd||!gAi.shown) return 0; if(ai_is(GetForegroundWindow())) return 1; POINT p; GetCursorPos(&p); return PtInRect(&gAi.rc,p); }

typedef struct { void* vtbl; LONG ref; int idx; } AiH;
static HRESULT STDMETHODCALLTYPE ai_qi(void* s,REFIID r,void** o){ *o=s; return S_OK; }
static ULONG STDMETHODCALLTYPE ai_add(void* s){ return 2; }
static ULONG STDMETHODCALLTYPE ai_rel(void* s){ return 1; }
static void ai_bounds(void){ if(!gAi.wnd) return; RECT r; GetClientRect(gAi.wnd,&r); for(int i=0;i<2;i++) if(gAi.ctl[i]) ICoreWebView2Controller_put_Bounds(gAi.ctl[i],r); }
static void ai_vis(void){ for(int i=0;i<2;i++) if(gAi.ctl[i]) ICoreWebView2Controller_put_IsVisible(gAi.ctl[i],(gAi.shown&&i==gAiWhich)?TRUE:FALSE); }

/* links that leave the chat open in the normal browser; sign-in pages stay inside */
static int ai_auth_host(const WCHAR* u){ static const WCHAR* const H[]={L"accounts.google.com",L"appleid.apple.com",L"login.microsoftonline.com",L"login.live.com",L"auth.openai.com",L"auth0.openai.com",L"claude.ai",L"anthropic.com",L"chatgpt.com",L"openai.com",L"challenges.cloudflare.com"};
  for(size_t i=0;i<sizeof H/sizeof H[0];i++) if(wcsstr(u,H[i])) return 1; return 0; }
static HRESULT STDMETHODCALLTYPE ai_newwin(void* s,ICoreWebView2* wv,ICoreWebView2NewWindowRequestedEventArgs* a){
  LPWSTR u=NULL; ICoreWebView2NewWindowRequestedEventArgs_get_Uri(a,&u);
  if(u){ ICoreWebView2NewWindowRequestedEventArgs_put_Handled(a,TRUE); if(ai_auth_host(u)) ICoreWebView2_Navigate(wv,u); else ShellExecuteW(NULL,L"open",u,NULL,NULL,SW_SHOWNORMAL); CoTaskMemFree(u); }
  return S_OK; }
static ICoreWebView2NewWindowRequestedEventHandlerVtbl gAiNwV={(void*)ai_qi,(void*)ai_add,(void*)ai_rel,(void*)ai_newwin}; static AiH gAiNwH={&gAiNwV,1,0};

static HRESULT STDMETHODCALLTYPE ai_ctl_done(void* s,HRESULT hr,ICoreWebView2Controller* c){
  int i=((AiH*)s)->idx; gAi.busy[i]=0; st_log("ai[%d] controller hr=%08lx",i,(unsigned long)hr);
  if(FAILED(hr)||!c||!gAi.wnd){ gAi.failed=1; kick(); return S_OK; }
  gAi.ctl[i]=c; ICoreWebView2Controller_AddRef(c); ICoreWebView2Controller_get_CoreWebView2(c,&gAi.wv[i]); if(!gAi.wv[i]){ gAi.failed=1; return S_OK; }
  { ICoreWebView2Settings* st=NULL; if(SUCCEEDED(ICoreWebView2_get_Settings(gAi.wv[i],&st))&&st){ ICoreWebView2Settings_put_IsStatusBarEnabled(st,FALSE); ICoreWebView2Settings_put_AreDevToolsEnabled(st,gDev?TRUE:FALSE); ICoreWebView2Settings_Release(st); } }
  EventRegistrationToken tok; ICoreWebView2_add_NewWindowRequested(gAi.wv[i],(ICoreWebView2NewWindowRequestedEventHandler*)&gAiNwH,&tok);
  ai_bounds(); ai_vis(); ICoreWebView2_Navigate(gAi.wv[i],AI_HOME[i]); kick();
  return S_OK; }
static ICoreWebView2CreateCoreWebView2ControllerCompletedHandlerVtbl gAiCtlV={(void*)ai_qi,(void*)ai_add,(void*)ai_rel,(void*)ai_ctl_done};
static AiH gAiCtlH[2]={{&gAiCtlV,1,0},{&gAiCtlV,1,1}};
static void ai_make(int i){
  if(gAi.ctl[i]||gAi.busy[i]||!gAi.env||!gAi.wnd) return; gAi.busy[i]=1;
  if(FAILED(ICoreWebView2Environment_CreateCoreWebView2Controller(gAi.env,gAi.wnd,(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler*)&gAiCtlH[i]))){ gAi.busy[i]=0; gAi.failed=1; } }
static HRESULT STDMETHODCALLTYPE ai_env_done(void* s,HRESULT hr,ICoreWebView2Environment* e){
  gAi.envBusy=0; st_log("ai env hr=%08lx",(unsigned long)hr);
  if(FAILED(hr)||!e){ gAi.failed=1; kick(); return S_OK; }
  gAi.env=e; ICoreWebView2Environment_AddRef(e); ai_make(gAiWhich); return S_OK; }
static ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandlerVtbl gAiEnvV={(void*)ai_qi,(void*)ai_add,(void*)ai_rel,(void*)ai_env_done}; static AiH gAiEnvH={&gAiEnvV,1,0};

static LRESULT CALLBACK ai_proc(HWND h,UINT m,WPARAM wp,LPARAM lp){
  switch(m){
  case WM_SIZE: ai_bounds(); return 0;
  case WM_ERASEBKGND: { RECT r; GetClientRect(h,&r); HBRUSH b=CreateSolidBrush(RGB(24,23,28)); FillRect((HDC)wp,&r,b); DeleteObject(b); return 1; }
  case WM_SETFOCUS: if(gAi.ctl[gAiWhich]) ICoreWebView2Controller_MoveFocus(gAi.ctl[gAiWhich],COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); return 0;
  case WM_ACTIVATE: /* clicked somewhere else (not the panel, not the chat): the panel closes like it always does */
    if(LOWORD(wp)==WA_INACTIVE&&gOpen&&!gDemo&&(HWND)lp!=gW&&!ai_is((HWND)lp)) set_open(0);
    return 0;
  case WM_MOUSEACTIVATE: return MA_ACTIVATE;
  }
  return DefWindowProcW(h,m,wp,lp);
}
static int ai_start(void){
  if(gAi.wnd||gAi.failed) return gAi.wnd!=NULL;
  WCHAR dll[MAX_PATH]; if(!GetModuleFileNameW(NULL,dll,MAX_PATH)||!PathRemoveFileSpecW(dll)||wcslen(dll)+24>=MAX_PATH){ gAi.failed=1; return 0; } wcscat(dll,L"\\WebView2Loader.dll");
  HMODULE ld=LoadLibraryW(dll); ClipCreateEnvFn f=ld?(ClipCreateEnvFn)GetProcAddress(ld,"CreateCoreWebView2EnvironmentWithOptions"):NULL; if(!f){ gAi.failed=1; return 0; }
  WNDCLASSW wc={0}; wc.lpfnWndProc=ai_proc; wc.hInstance=GetModuleHandleW(NULL); wc.lpszClassName=L"NotchBarAI"; wc.hCursor=LoadCursor(NULL,IDC_ARROW); RegisterClassW(&wc);
  gAi.wnd=CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_TOPMOST,L"NotchBarAI",L"NotchBar AI",WS_POPUP|WS_CLIPCHILDREN,0,0,10,10,gW,NULL,wc.hInstance,NULL);
  if(!gAi.wnd){ gAi.failed=1; return 0; }
  { int v=2; DwmSetWindowAttribute(gAi.wnd,33/*DWMWA_WINDOW_CORNER_PREFERENCE: round*/,&v,sizeof v); BOOL dk=TRUE; DwmSetWindowAttribute(gAi.wnd,20/*DWMWA_USE_IMMERSIVE_DARK_MODE*/,&dk,sizeof dk); }
  /* plain browser for the chats: none of the wallpaper scene's flags (muted audio, autoplay) */
  SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",NULL);
  WCHAR ud[MAX_PATH]; if(!GetEnvironmentVariableW(L"LOCALAPPDATA",ud,MAX_PATH-40)) GetTempPathW(MAX_PATH-40,ud); wcscat(ud,gDev?L"\\NotchBarDev\\AI":L"\\NotchBar\\AI");
  gAi.envBusy=1; if(FAILED(f(NULL,ud,NULL,(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*)&gAiEnvH))){ gAi.envBusy=0; gAi.failed=1; return 0; }
  return 1;
}
typedef struct { void* vtbl; LONG ref; } AiSus;
static HRESULT STDMETHODCALLTYPE ai_sus_done(void* s,HRESULT hr,BOOL ok){ return S_OK; }
static ICoreWebView2TrySuspendCompletedHandlerVtbl gAiSusV={(void*)ai_qi,(void*)ai_add,(void*)ai_rel,(void*)ai_sus_done}; static AiSus gAiSusH={&gAiSusV,1};
static void ai_suspend(int on){
  for(int i=0;i<2;i++){ if(!gAi.wv[i]) continue; ICoreWebView2_3* w3=NULL;
    if(SUCCEEDED(ICoreWebView2_QueryInterface(gAi.wv[i],&NB_IID_ICoreWebView2_3,(void**)&w3))&&w3){ if(on) ICoreWebView2_3_TrySuspend(w3,(ICoreWebView2TrySuspendCompletedHandler*)&gAiSusH); else ICoreWebView2_3_Resume(w3); ICoreWebView2_3_Release(w3); } }
  gAi.suspended=on; }
/* panel content origin of the frame just drawn (set by render) */
static void ai_origin(float ox,float oy){ gAi.ox=ox; gAi.oy=oy; }
/* called after every panel frame and from the slow timer: show the chat exactly over the tab, or hide it */
static void ai_sync(void){
  int want=gOpen&&gAiOpen&&!gHidden&&!gDragging&&spOpen.x>=0.985f&&spW.x==EXW&&spH.x==EXH&&!gAi.failed;
  { static int lw=-1; if(want!=lw){ lw=want; st_log("ai want=%d open=%d tab=%d o=%.3f f=%.3f w=%.1f h=%.1f",want,gOpen,gTab,spOpen.x,spFade.x,spW.x,spH.x); } }
  if(want&&!gAi.wnd&&!ai_start()) want=0;
  if(want&&!gAi.wnd) st_log("ai start failed");
  if(want){
    RECT wr; GetWindowRect(gW,&wr); int x=wr.left+(int)lroundf((gAi.ox+20)*S), y=wr.top+(int)lroundf((gAi.oy+AI_TOP)*S), w=(int)lroundf(680*S), hh=(int)lroundf(AI_H*S);
    HMONITOR mo=MonitorFromWindow(gW,MONITOR_DEFAULTTONEAREST); MONITORINFO mi={sizeof mi}; if(GetMonitorInfoW(mo,&mi)&&y+hh>mi.rcWork.bottom-8) hh=mi.rcWork.bottom-8-y; if(hh<(int)(200*S)) hh=(int)(200*S);
    RECT nr={x,y,x+w,y+hh};
    if(!gAi.shown||!EqualRect(&nr,&gAi.rc)){ st_log("ai show %d,%d %dx%d",x,y,w,hh); gAi.rc=nr; SetWindowPos(gAi.wnd,HWND_TOPMOST,x,y,w,hh,SWP_NOACTIVATE|SWP_SHOWWINDOW); }
    if(!gAi.shown){ gAi.shown=1; if(gAi.suspended) ai_suspend(0); { COLORREF bc=RGB((gAcc>>16)&255,(gAcc>>8)&255,gAcc&255); DwmSetWindowAttribute(gAi.wnd,34/*DWMWA_BORDER_COLOR*/,&bc,sizeof bc); } ai_vis(); }
    ai_make(gAiWhich);
  } else if(gAi.shown){ gAi.shown=0; ai_vis(); ShowWindow(gAi.wnd,SW_HIDE); gAi.hiddenAt=now(); SetRectEmpty(&gAi.rc); }
  else if(gAi.wnd&&!gAi.suspended&&gAi.hiddenAt&&now()-gAi.hiddenAt>60000) ai_suspend(1);
}
static void ai_select(int i){ if(i<0||i>1) return; gAiWhich=i; save_settings(); ai_vis(); ai_make(i); kick(); }
static void ai_new_chat(void){ if(gAi.wv[gAiWhich]) ICoreWebView2_Navigate(gAi.wv[gAiWhich],AI_NEW[gAiWhich]); }
static void ai_reload(void){ if(gAi.wv[gAiWhich]) ICoreWebView2_Reload(gAi.wv[gAiWhich]); }
static void ai_external(void){ LPWSTR u=NULL; if(gAi.wv[gAiWhich]) ICoreWebView2_get_Source(gAi.wv[gAiWhich],&u); ShellExecuteW(NULL,L"open",u&&u[0]?u:AI_HOME[gAiWhich],NULL,NULL,SW_SHOWNORMAL); if(u) CoTaskMemFree(u); }
static void ai_destroy(void){
  for(int i=0;i<2;i++){ if(gAi.ctl[i]){ ICoreWebView2Controller_Close(gAi.ctl[i]); ICoreWebView2Controller_Release(gAi.ctl[i]); gAi.ctl[i]=NULL; } if(gAi.wv[i]){ ICoreWebView2_Release(gAi.wv[i]); gAi.wv[i]=NULL; } }
  if(gAi.env){ ICoreWebView2Environment_Release(gAi.env); gAi.env=NULL; } if(gAi.wnd){ DestroyWindow(gAi.wnd); gAi.wnd=NULL; } }

/* the real service icons (from claude.ai and chatgpt.com), embedded as resources 430/431 */
static GpBitmap* ai_icon(int i){ static GpBitmap* b[2]; static int tried[2]; if(i<0||i>1) return NULL;
  if(!b[i]&&!tried[i]){ tried[i]=1; HRSRC r=FindResourceW(gInst,MAKEINTRESOURCEW(430+i),RT_RCDATA); if(r){ DWORD n=SizeofResource(gInst,r); const BYTE* d=LockResource(LoadResource(gInst,r));
      IStream* st=d?SHCreateMemStream(d,n):NULL; if(st){ GdipCreateBitmapFromStream(st,&b[i]); IStream_Release(st); } } }
  return b[i]; }
static void ai_tile(int i,float x,float y,float s,float r){ GpBitmap* b=ai_icon(i);
  if(i==1) fill_rr(x,y,s,s,r,0xFFFFFFFF);   /* ChatGPT's mark is black on white, like its app icon */
  if(b){ GraphicsState gs; save_g(&gs); GpPath* pp=rr_path(x,y,s,s,r); GdipSetClipPath(G,pp,CombineModeIntersect); GdipDeletePath(pp);
    GdipSetInterpolationMode(G,InterpolationModeHighQualityBicubic); float m=i==1?s*0.14f:0; GdipDrawImageRectI(G,(GpImage*)b,(INT)0,(INT)0,(INT)0,(INT)0);
    GdipDrawImageRect(G,(GpImage*)b,x+m,y+m,s-2*m,s-2*m); rest_g(gs); }
  else { fill_rr(x,y,s,s,r,i?0xFFFFFFFF:0xFFD97757); } }
/* header icons next to the clock */
static void ai_header_icons(float x,float y){
  for(int i=0;i<2;i++){ float s=26,ix=x+i*(s+7); int id=ID_AI_IC0+i; reg(id,ix-2,y-2,s+4,s+4); float t=hv(id); int on=gAiOpen&&gAiWhich==i;
    float g=s+3*t; float gx=ix-(g-s)/2, gy=y-(g-s)/2;
    if(on){ stroke_rr(gx-3,gy-3,g+6,g+6,10,acc_a(0xE0),2); }
    ai_tile(i,gx,gy,g,8); if(!on) stroke_rr(gx+0.5f,gy+0.5f,g-1,g-1,8,0x22FFFFFF,1); } }
static void ai_toggle(int i){ if(gAiOpen&&gAiWhich==i){ gAiOpen=0; kick(); return; } gAiOpen=1; ai_select(i); }
/* replaces the tab content while a chat is open */
static void ai_bar(void){
  static const WCHAR* NM[2]={L"Claude",L"ChatGPT"};
  ai_tile(gAiWhich,24,126,26,8);
  txt(NM[gAiWhich],58,124,200,30,15,1,C_TXT,0,1,1);
  button(ID_AI_NEW,384,124,112,30,WL("+ New chat","+ Новый чат","+ 新对话"),0);
  { float x=502; reg(ID_AI_RELOAD,x,124,30,30); float t=hv(ID_AI_RELOAD); fill_rr(x,124,30,30,15,lerpc(C_CARD,C_CARD2,t)); ARGB c=lerpc(C_TXT2,C_TXT,t); arc(x+15,139,6.5f,40,290,c,1.6f); line(x+20,133,x+22,137,c,1.6f); line(x+22,137,x+18,138,c,1.6f); }
  button(ID_AI_EXT,538,124,112,30,WL("Browser ↗","Браузер ↗","浏览器 ↗"),0);
  { float x=656; reg(ID_AI_CLOSE,x,124,40,30); float t=hv(ID_AI_CLOSE); fill_rr(x,124,40,30,15,lerpc(C_CARD,C_CARD2,t)); ic_x(x+20,139,9,lerpc(C_TXT2,C_TXT,t)); }
  float y=AI_TOP,h=EXH-AI_TOP-12; fill_rr(20,y,680,h,18,C_CARD); stroke_rr(20.5f,y+0.5f,679,h-1,18,0x14FFFFFF,1);
  if(gAi.failed){ txt(WL("Chats need Microsoft Edge WebView2 (part of Windows 11) and WebView2Loader.dll next to NotchBar.exe","Для чатов нужен Microsoft Edge WebView2 (есть в Windows 11) и WebView2Loader.dll рядом с NotchBar.exe","聊天需要 Microsoft Edge WebView2 以及 NotchBar.exe 旁的 WebView2Loader.dll"),60,y+90,600,60,13,0,C_TXT2,1,1,0); return; }
  ai_tile(gAiWhich,340,y+h/2-40,40,12);
  txt(gAi.ctl[gAiWhich]?NM[gAiWhich]:WL("Opening…","Открываю…","正在打开…"),60,y+h/2+8,600,24,14,1,C_TXT2,1,1,1);
}
