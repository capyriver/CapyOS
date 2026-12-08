/* Music video behind the desktop scene.
   The clip for the current track is found on YouTube and played muted in an invisible WebView2 (Edge) view,
   exactly like a browser tab would; frames are taken from the page's <video> element and drawn by the scene.
   Needs the WebView2 runtime (part of Windows 11) and WebView2Loader.dll next to NotchBar.exe.
   Sends: the search query (artist + title) and the video page request to youtube.com. Nothing is downloaded to disk. */
#include "webview2/WebView2.h"
typedef HRESULT (STDAPICALLTYPE *ClipCreateEnvFn)(PCWSTR,PCWSTR,ICoreWebView2EnvironmentOptions*,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*);
static struct { HWND host; ICoreWebView2Controller* ctl; ICoreWebView2* wv; int state; /* 0 idle, 1 creating, 2 ready, -1 unavailable */
  WCHAR pending[320]; WCHAR vid[16]; WCHAR vurl[700]; WCHAR key[520]; LONG gen; int accept; DWORD lastSync, firstFrame;
  CRITICAL_SECTION cs; int csOk; HANDLE ev, th; volatile LONG quit; char* slot; } gMv;

/* ---- page script: runs in every YouTube page the view opens ---- */
static const char* CLIP_SCRIPT=
"(function(){ if(window.__nb) return; window.__nb=1; if(!/(^|\\.)youtube\\.com$/.test(location.hostname)) return;"
" var cv=document.createElement('canvas'), cx=cv.getContext('2d'); window.__nbWant=1; window.__nbPlay=1; window.__nbT=-1;"
" window.__nbSync=function(t,pl,want){ window.__nbWant=want; window.__nbPlay=pl; var v=document.querySelector('video'); if(!v||!isFinite(v.duration)||v.duration<=0) { window.__nbT=t; return; }"
"   var tt=t%v.duration; if(Math.abs(v.currentTime-tt)>1.5) v.currentTime=tt; if(pl&&want){ if(v.paused) v.play().catch(function(){}); } else if(!v.paused) v.pause(); };"
" function tick(){ var v=document.querySelector('video'), p=document.querySelector('#movie_player'); var ad=!!(p&&p.classList.contains('ad-showing'));"
"  if(ad){ var s=document.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern'); if(s) s.click(); if(v&&isFinite(v.duration)&&v.duration>0&&v.duration<120) v.currentTime=v.duration; }"
"  if(v){ v.muted=true; v.loop=true; if(window.__nbT>=0&&isFinite(v.duration)&&v.duration>0){ v.currentTime=window.__nbT%v.duration; window.__nbT=-1; }"
"   if(v.paused&&window.__nbWant&&window.__nbPlay&&!ad) v.play().catch(function(){}); }"
"  var delay=200;"
"  if(v&&!ad&&window.__nbWant&&v.readyState>=2&&v.videoWidth){ var tw=960, th=Math.round(960*v.videoHeight/v.videoWidth); if(th>960){ th=960; tw=Math.round(960*v.videoWidth/v.videoHeight); }"
"   if(cv.width!=tw||cv.height!=th){ cv.width=tw; cv.height=th; } cx.drawImage(v,0,0,tw,th); chrome.webview.postMessage('F'+cv.toDataURL('image/jpeg',0.8).substring(23)); delay=v.paused?400:38; }"
"  setTimeout(tick,delay); }"
" setTimeout(tick,300); })();";

/* ---- frame worker: JPEG -> scaled background, off the UI thread ---- */
static DWORD WINAPI clip_worker(void* p){
  BYTE* back=NULL;
  while(!gMv.quit){ WaitForSingleObject(gMv.ev,INFINITE); if(gMv.quit) break;
    EnterCriticalSection(&gMv.cs); char* b=gMv.slot; gMv.slot=NULL; LeaveCriticalSection(&gMv.cs); if(!b) continue;
    DWORD len=0; BYTE* jpg=NULL; if(CryptStringToBinaryA(b,0,CRYPT_STRING_BASE64,NULL,&len,NULL,NULL)&&len&&(jpg=malloc(len))) CryptStringToBinaryA(b,0,CRYPT_STRING_BASE64,jpg,&len,NULL,NULL);
    free(b); if(!jpg) continue;
    IStream* st=SHCreateMemStream(jpg,len); GpBitmap* bm=NULL;
    if(st&&GdipCreateBitmapFromStream(st,&bm)==Ok&&bm&&gWall.vig&&gWall.outW>0&&!gSt.covered){ UINT w=0,h=0; GdipGetImageWidth((GpImage*)bm,&w); GdipGetImageHeight((GpImage*)bm,&h);
      GpRect r={0,0,(INT)w,(INT)h}; BitmapData bd; int W=gWall.outW,H=gWall.outH;
      if(w&&h&&GdipBitmapLockBits(bm,&r,ImageLockModeRead,PixelFormat32bppRGB,&bd)==Ok){
        if(!back) back=malloc((size_t)W*H*4);
        if(back){ wall_scale_cover((const BYTE*)bd.Scan0,(int)w,(int)h,bd.Stride,0,back,W,H,gWall.vig,256);
          EnterCriticalSection(&gWall.cs); BYTE* t=gWall.frame; gWall.frame=back; back=t; LeaveCriticalSection(&gWall.cs); }
        GdipBitmapUnlockBits(bm,&bd); } }
    if(bm) GdipDisposeImage((GpImage*)bm); if(st) IStream_Release(st); free(jpg);
  }
  free(back); return 0;
}

/* ---- minimal COM callback objects for WebView2 ---- */
typedef struct { void* vtbl; LONG ref; } ClipH;
static HRESULT STDMETHODCALLTYPE clip_qi(void* s,REFIID r,void** o){ *o=s; ((ClipH*)s)->ref++; return S_OK; }
static ULONG STDMETHODCALLTYPE clip_add(void* s){ return ++((ClipH*)s)->ref; }
static ULONG STDMETHODCALLTYPE clip_rel(void* s){ return --((ClipH*)s)->ref; }
static HRESULT STDMETHODCALLTYPE clip_msg(void* s,ICoreWebView2* wv,ICoreWebView2WebMessageReceivedEventArgs* a){
  LPWSTR m=NULL; if(FAILED(ICoreWebView2WebMessageReceivedEventArgs_TryGetWebMessageAsString(a,&m))||!m) return S_OK;
  { static int cnt; static DWORD lt; cnt++; if(now()-lt>3000){ lt=now(); st_log("clip msgs=%d accept=%d first=%c len=%d",cnt,gMv.accept,(char)m[0],(int)wcslen(m)); } }
  if(m[0]=='F'&&gMv.accept&&gWall.enabled&&gWall.mode==2){
    int n=WideCharToMultiByte(CP_ACP,0,m+1,-1,NULL,0,NULL,NULL); char* b=n>0?malloc((size_t)n):NULL;
    if(b){ WideCharToMultiByte(CP_ACP,0,m+1,-1,b,n,NULL,NULL); EnterCriticalSection(&gMv.cs); free(gMv.slot); gMv.slot=b; LeaveCriticalSection(&gMv.cs); SetEvent(gMv.ev); }
    if(!gMv.firstFrame){ gMv.firstFrame=now(); gAutoState=2; kick(); } }
  CoTaskMemFree(m); return S_OK; }
static ICoreWebView2WebMessageReceivedEventHandlerVtbl gClipMsgV={(void*)clip_qi,(void*)clip_add,(void*)clip_rel,(void*)clip_msg};
static ClipH gClipMsgH={&gClipMsgV,1};
static void clip_nav(const WCHAR* url){ if(gMv.state==2&&gMv.wv) ICoreWebView2_Navigate(gMv.wv,url); else { wcsncpy(gMv.pending,url,319); gMv.pending[319]=0; } }
static HRESULT STDMETHODCALLTYPE clip_ctl_done(void* s,HRESULT hr,ICoreWebView2Controller* c){
  st_log("clip controller hr=%08lx",(unsigned long)hr);
  if(FAILED(hr)||!c){ gMv.state=-1; gAutoState=4; kick(); return S_OK; }
  gMv.ctl=c; ICoreWebView2Controller_AddRef(c); ICoreWebView2Controller_get_CoreWebView2(c,&gMv.wv);
  RECT r={0,0,960,540}; ICoreWebView2Controller_put_Bounds(c,r); ICoreWebView2Controller_put_IsVisible(c,TRUE);
  if(gMv.wv){ EventRegistrationToken tok; ICoreWebView2_add_WebMessageReceived(gMv.wv,(ICoreWebView2WebMessageReceivedEventHandler*)&gClipMsgH,&tok);
    WCHAR* w=from_u8(CLIP_SCRIPT); ICoreWebView2_AddScriptToExecuteOnDocumentCreated(gMv.wv,w,NULL); free(w); }
  gMv.state=2; if(gMv.pending[0]){ ICoreWebView2_Navigate(gMv.wv,gMv.pending); gMv.pending[0]=0; }
  return S_OK; }
static ICoreWebView2CreateCoreWebView2ControllerCompletedHandlerVtbl gClipCtlV={(void*)clip_qi,(void*)clip_add,(void*)clip_rel,(void*)clip_ctl_done};
static ClipH gClipCtlH={&gClipCtlV,1};
static HRESULT STDMETHODCALLTYPE clip_env_done(void* s,HRESULT hr,ICoreWebView2Environment* e){
  st_log("clip env hr=%08lx",(unsigned long)hr);
  if(FAILED(hr)||!e||!gMv.host){ gMv.state=-1; gAutoState=4; kick(); return S_OK; }
  if(FAILED(ICoreWebView2Environment_CreateCoreWebView2Controller(e,gMv.host,(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler*)&gClipCtlH))){ gMv.state=-1; gAutoState=4; kick(); }
  return S_OK; }
static ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandlerVtbl gClipEnvV={(void*)clip_qi,(void*)clip_add,(void*)clip_rel,(void*)clip_env_done};
static ClipH gClipEnvH={&gClipEnvV,1};

static void clip_create(void){
  if(gMv.state) return; gMv.state=1;
  if(!gMv.csOk){ InitializeCriticalSection(&gMv.cs); gMv.csOk=1; gMv.ev=CreateEventW(NULL,FALSE,FALSE,NULL); gMv.quit=0; gMv.th=CreateThread(NULL,0,clip_worker,NULL,0,NULL); }
  WCHAR dll[MAX_PATH]; if(!GetModuleFileNameW(NULL,dll,MAX_PATH)||!PathRemoveFileSpecW(dll)||wcslen(dll)+24>=MAX_PATH){ gMv.state=-1; gAutoState=4; return; } wcscat(dll,L"\\WebView2Loader.dll");
  HMODULE ld=LoadLibraryW(dll); ClipCreateEnvFn f=ld?(ClipCreateEnvFn)GetProcAddress(ld,"CreateCoreWebView2EnvironmentWithOptions"):NULL;
  st_log("clip loader %ls -> %p",dll,(void*)f); if(!f){ gMv.state=-1; gAutoState=4; return; }
  WNDCLASSW wc={0}; wc.lpfnWndProc=DefWindowProcW; wc.hInstance=gInst; wc.lpszClassName=L"NotchBarClipHost"; RegisterClassW(&wc);
  /* invisible and click-through: alpha 0, but still "shown" so the page keeps playing */
  gMv.host=CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE|WS_EX_LAYERED|WS_EX_TRANSPARENT,wc.lpszClassName,L"",WS_POPUP,0,0,960,540,NULL,NULL,gInst,NULL);
  if(!gMv.host){ gMv.state=-1; gAutoState=4; return; }
  SetLayeredWindowAttributes(gMv.host,0,0,LWA_ALPHA); ShowWindow(gMv.host,SW_SHOWNOACTIVATE);
  SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",L"--mute-audio --autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion,HardwareMediaKeyHandling,MediaSessionService --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling");
  WCHAR ud[MAX_PATH]; if(!GetEnvironmentVariableW(L"LOCALAPPDATA",ud,MAX_PATH-40)) GetTempPathW(MAX_PATH-40,ud); wcscat(ud,gDev?L"\\NotchBarDev\\WebView2":L"\\NotchBar\\WebView2");
  if(FAILED(f(NULL,ud,NULL,(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*)&gClipEnvH))){ gMv.state=-1; gAutoState=4; }
}
/* stop showing the clip (keeps the view for the next track) */
static void clip_stop(void){
  gMv.accept=0; gMv.vid[0]=0; gMv.vurl[0]=0; gMv.firstFrame=0; InterlockedIncrement(&gMv.gen); gMv.key[0]=0;
  if(gMv.state==2) clip_nav(L"about:blank"); else gMv.pending[0]=0;
  if(gWall.initialized){ EnterCriticalSection(&gWall.cs); free(gWall.frame); gWall.frame=NULL; LeaveCriticalSection(&gWall.cs); }
  if(ws_is_on()) ws_video();
}
static void clip_destroy(void){
  clip_stop();
  if(gMv.ctl){ ICoreWebView2Controller_Close(gMv.ctl); ICoreWebView2Controller_Release(gMv.ctl); gMv.ctl=NULL; }
  if(gMv.wv){ ICoreWebView2_Release(gMv.wv); gMv.wv=NULL; }
  if(gMv.host){ DestroyWindow(gMv.host); gMv.host=NULL; }
  if(gMv.th){ gMv.quit=1; SetEvent(gMv.ev); WaitForSingleObject(gMv.th,2000); CloseHandle(gMv.th); gMv.th=NULL; }
  if(gMv.state!=-1) gMv.state=0;
}
/* ---- find the video: YouTube search page, first video result ---- */
typedef struct { LONG gen; WCHAR q[600]; } ClipJob;
/* The track's official music video from the YouTube Music catalogue: the same video YouTube Music shows in its
   video mode (type OMV). Songs without an official video return nothing, so no fan uploads or lyric videos. */
static int ytm_omv(const WCHAR* q,WCHAR* vid){
  char* u=to_u8(q); if(!u) return 0; size_t n=strlen(u); char* esc=malloc(n*2+1); size_t k=0; for(size_t i=0;i<n;i++){ char ch=u[i]; if(ch=='"'||ch=='\\') esc[k++]='\\'; esc[k++]=(ch=='\n'||ch=='\r'||ch=='\t')?' ':ch; } esc[k]=0; free(u);
  char* body=malloc(k+200); sprintf(body,"{\"context\":{\"client\":{\"clientName\":\"WEB_REMIX\",\"clientVersion\":\"1.20241106.01.00\",\"hl\":\"en\"}},\"query\":\"%s\"}",esc); free(esc);
  char* r=http(L"music.youtube.com",L"/youtubei/v1/search?prettyPrint=false",body,NULL); free(body); vid[0]=0;
  if(r){ const char* t=strstr(r,"\"musicVideoType\":\"MUSIC_VIDEO_TYPE_OMV\"");
    if(t){ const char* best=NULL; for(const char* p=r;(p=strstr(p,"\"videoId\":\""))&&p<t;p+=11) best=p;
      if(best){ best+=11; int m=0; while(m<11&&best[m]&&best[m]!='"'){ char ch=best[m]; if(!((ch>='a'&&ch<='z')||(ch>='A'&&ch<='Z')||(ch>='0'&&ch<='9')||ch=='-'||ch=='_')) break; vid[m]=(WCHAR)ch; m++; } vid[m==11?11:0]=0; } }
    free(r); }
  st_log("clip ytm omv %ls -> %ls",q,vid[0]?vid:L"none"); return vid[0]!=0;
}
static DWORD WINAPI clip_search_thread(void* p){
  ClipJob* j=p; WCHAR q2[600]; wcsncpy(q2,j->q,599); q2[599]=0; WCHAR* ov=wcsstr(q2,L" official video"); if(ov) *ov=0;
  WCHAR vid[16]=L""; ytm_omv(q2,vid);
  WCHAR* apple=NULL;
  if(!vid[0]){ /* second source: the Apple Music music video */
    char* u2=to_u8(q2); char* e2=url_encode(u2); free(u2); WCHAR* p2=malloc((strlen(e2)+80)*sizeof(WCHAR)); _snwprintf(p2,strlen(e2)+80,L"/search?term=%hs&entity=musicVideo&limit=1",e2); free(e2);
    char* r2=http(L"itunes.apple.com",p2,0,0); free(p2);
    if(r2){ const char* k=strstr(r2,"\"previewUrl\":\""); if(k){ k+=14; const char* e=strchr(k,'"'); if(e&&e-k<690){ char t[700]; memcpy(t,k,(size_t)(e-k)); t[e-k]=0; apple=from_u8(t); } } free(r2); }
    st_log("clip apple music fallback: %ls",apple?apple:L"none"); }
  StRes* res=calloc(1,sizeof *res); if(res){ res->gen=j->gen; res->kind=6; res->lyrics=wd(vid); res->n=0; if(apple){ res->list=(StCard*)apple; res->n=1; apple=NULL; } st_post(res); }
  free(apple);
  free(j); return 0;
}
static void wall_cancel_search(void){ clip_stop(); gAutoState=0; gAutoWhy=0; }
static void wall_search_tick(void){
  if(!gWall.enabled||gWall.mode!=2||!gTrack[0]) return;
  WCHAR title[256]; nb_lookup_title(gTrack,gArtist,title,256); WCHAR key[520]; _snwprintf(key,519,L"%ls\x1F%ls",gArtist,title[0]?title:gTrack); key[519]=0;
  if(!wcscmp(key,gMv.key)) return;
  clip_stop(); wcscpy(gMv.key,key);
  if(!ws_is_on()){ clip_create(); if(gMv.host) ShowWindow(gMv.host,SW_SHOWNOACTIVATE); if(gMv.state==-1){ gAutoState=4; return; } }
  ClipJob* j=calloc(1,sizeof *j); if(!j) return; j->gen=gMv.gen;
  WCHAR ca[256]; { int k=0; for(const WCHAR* q=gArtist;*q&&k<255;q++){ if(*q==','||(q[0]==' '&&q[1]=='&')) break; ca[k++]=*q; } while(k&&ca[k-1]==' ')k--; ca[k]=0; }
  _snwprintf(j->q,599,L"%ls %ls official video",ca,title[0]?title:gTrack); j->q[599]=0;
  gAutoState=1; HANDLE h=CreateThread(NULL,0,clip_search_thread,j,0,NULL); if(h) CloseHandle(h); else { free(j); gAutoState=3; }
}
static void clip_found_url(LONG gen,const WCHAR* url){ if(gen!=gMv.gen||!gWall.enabled||gWall.mode!=2||!ws_is_on()) return; gMv.vid[0]=0; wcsncpy(gMv.vurl,url,699); gMv.vurl[699]=0; gAutoState=2; ws_video(); }
static void clip_found(LONG gen,const WCHAR* vid){
  st_log("clip found '%ls' gen=%ld/%ld state=%d mode=%d",vid?vid:L"",(long)gen,(long)gMv.gen,gMv.state,gWall.mode);
  if(gen!=gMv.gen||!gWall.enabled||gWall.mode!=2) return;
  if(!vid||wcslen(vid)!=11){ gAutoState=3; kick(); return; }
  if(ws_is_on()){ wcscpy(gMv.vid,vid); gAutoState=1; ws_video(); return; }
  wcscpy(gMv.vid,vid); WCHAR url[160]; int t=st_ms()/1000; _snwprintf(url,160,L"https://www.youtube.com/watch?v=%ls&t=%ds",vid,t>0?t:0);
  gMv.accept=1; gMv.firstFrame=0; gAutoState=1; clip_nav(url); gMv.lastSync=0;
}
/* keep the clip in step with the track; pause it while the desktop is hidden */
static void clip_sync(void){
  if(gMv.state!=2||!gMv.wv||!gMv.vid[0]) return; DWORD t=now(); if(t-gMv.lastSync<900) return; gMv.lastSync=t;
  WCHAR js[160]; _snwprintf(js,160,L"window.__nbSync&&window.__nbSync(%.2f,%d,%d)",st_ms()/1000.0,gPlaying?1:0,(!gSt.covered&&gWall.enabled)?1:0); ICoreWebView2_ExecuteScript(gMv.wv,js,NULL);
}
