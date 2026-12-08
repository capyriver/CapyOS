/* prototype: YouTube watch page in an invisible WebView2, frames posted back as JPEG */
#define COBJMACROS
#define UNICODE
#include <windows.h>
#include <stdio.h>
#include <wincrypt.h>
#include "WebView2.h"

static HWND gH; static ICoreWebView2Controller* gCtl; static ICoreWebView2* gWv; static int gFrames; static FILE* gLog; static DWORD gT0;
typedef HRESULT (STDAPICALLTYPE *CreateEnvFn)(PCWSTR,PCWSTR,ICoreWebView2EnvironmentOptions*,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*);

/* ---- minimal COM handler objects ---- */
typedef struct { void* vtbl; LONG ref; } H;
static HRESULT STDMETHODCALLTYPE h_qi(void* s,REFIID r,void** o){ *o=s; ((H*)s)->ref++; return S_OK; }
static ULONG STDMETHODCALLTYPE h_add(void* s){ return ++((H*)s)->ref; }
static ULONG STDMETHODCALLTYPE h_rel(void* s){ return --((H*)s)->ref; }

static const char* SCRIPT_U8 =
"(function(){ if(window.__nb) return; window.__nb=1; if(!/youtube\\.com$/.test(location.hostname)) return;"
" var cv=document.createElement('canvas'), cx=cv.getContext('2d'); window.__nbWant=1;"
" function tick(){ var v=document.querySelector('video'), p=document.querySelector('#movie_player'); var ad=p&&p.classList.contains('ad-showing');"
"  if(ad){ var s=document.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern'); if(s) s.click(); if(v&&isFinite(v.duration)&&v.duration>0) v.currentTime=v.duration; }"
"  if(v){ v.muted=true; v.loop=true; if(v.paused&&window.__nbWant) v.play().catch(function(){}); }"
"  if(v&&!ad&&v.readyState>=2&&v.videoWidth){ var tw=960, th=Math.round(960*v.videoHeight/v.videoWidth); if(cv.width!=tw||cv.height!=th){cv.width=tw;cv.height=th;} cx.drawImage(v,0,0,tw,th); chrome.webview.postMessage('F'+cv.toDataURL('image/jpeg',0.82).substring(23)); }"
"  else chrome.webview.postMessage('S'+(v?('rs='+v.readyState+' ad='+ad+' t='+v.currentTime):'novideo')+' '+location.href+' | '+document.title+' | '+(document.body?document.body.innerText.substring(0,160).replace(/\s+/g,' '):''));"
"  setTimeout(tick,40); }"
" setTimeout(tick,500); })();";

static HRESULT STDMETHODCALLTYPE msg_inv(void* s,ICoreWebView2* wv,ICoreWebView2WebMessageReceivedEventArgs* a){
  LPWSTR m=NULL; if(SUCCEEDED(ICoreWebView2WebMessageReceivedEventArgs_TryGetWebMessageAsString(a,&m))&&m){
    if(m[0]=='F'){ gFrames++; if(gFrames==60||gFrames==200){ int n=WideCharToMultiByte(CP_UTF8,0,m+1,-1,0,0,0,0); char* b=malloc(n); WideCharToMultiByte(CP_UTF8,0,m+1,-1,b,n,0,0);
        DWORD len=0; CryptStringToBinaryA(b,0,CRYPT_STRING_BASE64,NULL,&len,NULL,NULL); BYTE* d=malloc(len); CryptStringToBinaryA(b,0,CRYPT_STRING_BASE64,d,&len,NULL,NULL);
        char fn[64]; sprintf(fn,"frame%d.jpg",gFrames); FILE* f=fopen(fn,"wb"); fwrite(d,1,len,f); fclose(f); free(d); free(b); } }
    else { static DWORD last; if(GetTickCount()-last>1500){ last=GetTickCount(); fprintf(gLog,"%lu %ls\n",GetTickCount()-gT0,m); fflush(gLog);} }
    CoTaskMemFree(m); }
  return S_OK; }
static ICoreWebView2WebMessageReceivedEventHandlerVtbl msgV={(void*)h_qi,(void*)h_add,(void*)h_rel,(void*)msg_inv};
static H msgH={&msgV,1};

static HRESULT STDMETHODCALLTYPE ctl_inv(void* s,HRESULT hr,ICoreWebView2Controller* c){
  fprintf(gLog,"controller hr=%08lx\n",hr); fflush(gLog); if(FAILED(hr)||!c) return S_OK;
  gCtl=c; ICoreWebView2Controller_AddRef(c); ICoreWebView2Controller_get_CoreWebView2(c,&gWv);
  RECT r={0,0,960,540}; ICoreWebView2Controller_put_Bounds(c,r); ICoreWebView2Controller_put_IsVisible(c,TRUE);
  EventRegistrationToken tok; ICoreWebView2_add_WebMessageReceived(gWv,(ICoreWebView2WebMessageReceivedEventHandler*)&msgH,&tok);
  int n=MultiByteToWideChar(CP_UTF8,0,SCRIPT_U8,-1,0,0); WCHAR* w=malloc(n*2); MultiByteToWideChar(CP_UTF8,0,SCRIPT_U8,-1,w,n);
  ICoreWebView2_AddScriptToExecuteOnDocumentCreated(gWv,w,NULL); free(w);
  ICoreWebView2_Navigate(gWv,L"https://www.youtube.com/watch?v=2VPN4qBePcE");
  return S_OK; }
static ICoreWebView2CreateCoreWebView2ControllerCompletedHandlerVtbl ctlV={(void*)h_qi,(void*)h_add,(void*)h_rel,(void*)ctl_inv};
static H ctlH={&ctlV,1};

static HRESULT STDMETHODCALLTYPE env_inv(void* s,HRESULT hr,ICoreWebView2Environment* e){
  fprintf(gLog,"env hr=%08lx\n",hr); fflush(gLog); if(FAILED(hr)||!e) return S_OK;
  ICoreWebView2Environment_CreateCoreWebView2Controller(e,gH,(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler*)&ctlH); return S_OK; }
static ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandlerVtbl envV={(void*)h_qi,(void*)h_add,(void*)h_rel,(void*)env_inv};
static H envH={&envV,1};

int main(void){
  gLog=fopen("wvtest.log","w"); gT0=GetTickCount(); CoInitializeEx(NULL,COINIT_APARTMENTTHREADED);
  WNDCLASSW wc={0}; wc.lpfnWndProc=DefWindowProcW; wc.hInstance=GetModuleHandleW(0); wc.lpszClassName=L"wvtest"; RegisterClassW(&wc);
  gH=CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE|WS_EX_LAYERED|WS_EX_TRANSPARENT,L"wvtest",L"",WS_POPUP,0,0,960,540,0,0,wc.hInstance,0);
  SetLayeredWindowAttributes(gH,0,0,LWA_ALPHA); ShowWindow(gH,SW_SHOWNOACTIVATE);
  SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",L"--autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --mute-audio");
  HMODULE ld=LoadLibraryW(L"WebView2Loader.dll"); CreateEnvFn f=ld?(CreateEnvFn)GetProcAddress(ld,"CreateCoreWebView2EnvironmentWithOptions"):0;
  if(!f){ fprintf(gLog,"no loader\n"); return 1; }
  WCHAR ud[MAX_PATH]; GetTempPathW(MAX_PATH,ud); wcscat(ud,L"nbwv2test");
  HRESULT hr=f(NULL,ud,NULL,(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*)&envH); fprintf(gLog,"create hr=%08lx\n",hr); fflush(gLog);
  MSG m; while(GetTickCount()-gT0<35000){ while(PeekMessageW(&m,0,0,0,PM_REMOVE)){ TranslateMessage(&m); DispatchMessageW(&m);} MsgWaitForMultipleObjects(0,0,FALSE,20,QS_ALLINPUT); }
  fprintf(gLog,"frames=%d in 35s\n",gFrames); fclose(gLog); return 0;
}
