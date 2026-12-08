/* prototype: WebView2 hosted in a child of the desktop (Progman, Windows 11 24H2 "raised" desktop).
   arg1: 0 = layered child (SLWA 255), 1 = plain child, 2 = WS_EX_NOREDIRECTIONBITMAP child.
   Captures Progman with PrintWindow(PW_RENDERFULLCONTENT) after a few seconds and reports the pixel colour. */
#define COBJMACROS
#define UNICODE
#include <windows.h>
#include <stdio.h>
#include "WebView2.h"
static HWND gH, gShell, gWorker; static ICoreWebView2Controller* gCtl; static ICoreWebView2* gWv; static FILE* gLog; static DWORD gT0;
typedef HRESULT (STDAPICALLTYPE *CreateEnvFn)(PCWSTR,PCWSTR,ICoreWebView2EnvironmentOptions*,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*);
typedef struct { void* vtbl; LONG ref; } H;
static HRESULT STDMETHODCALLTYPE h_qi(void* s,REFIID r,void** o){ *o=s; return S_OK; }
static ULONG STDMETHODCALLTYPE h_add(void* s){ return 2; }
static ULONG STDMETHODCALLTYPE h_rel(void* s){ return 1; }
static HRESULT STDMETHODCALLTYPE ctl_inv(void* s,HRESULT hr,ICoreWebView2Controller* c){
  fprintf(gLog,"controller hr=%08lx\n",hr); fflush(gLog); if(FAILED(hr)||!c) return S_OK;
  gCtl=c; ICoreWebView2Controller_AddRef(c); ICoreWebView2Controller_get_CoreWebView2(c,&gWv);
  RECT r; GetClientRect(gH,&r); ICoreWebView2Controller_put_Bounds(c,r); ICoreWebView2Controller_put_IsVisible(c,TRUE);
  ICoreWebView2_NavigateToString(gWv,L"<html><body style='margin:0;background:#ff00ff'><div style='font:bold 120px Segoe UI;color:#00ff00;padding:200px'>WEBVIEW ON DESKTOP</div></body></html>");
  return S_OK; }
static ICoreWebView2CreateCoreWebView2ControllerCompletedHandlerVtbl ctlV={(void*)h_qi,(void*)h_add,(void*)h_rel,(void*)ctl_inv}; static H ctlH={&ctlV,1};
static HRESULT STDMETHODCALLTYPE env_inv(void* s,HRESULT hr,ICoreWebView2Environment* e){ fprintf(gLog,"env hr=%08lx\n",hr); fflush(gLog); if(SUCCEEDED(hr)&&e) ICoreWebView2Environment_CreateCoreWebView2Controller(e,gH,(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler*)&ctlH); return S_OK; }
static ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandlerVtbl envV={(void*)h_qi,(void*)h_add,(void*)h_rel,(void*)env_inv}; static H envH={&envV,1};
int main(int argc,char** argv){
  int mode=argc>1?atoi(argv[1]):0; gLog=fopen("deskwv.log","w"); gT0=GetTickCount(); CoInitializeEx(NULL,COINIT_APARTMENTTHREADED);
  SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
  HWND prog=FindWindowW(L"Progman",NULL); DWORD_PTR res; SendMessageTimeoutW(prog,0x052C,0xD,1,SMTO_ABORTIFHUNG,1000,&res);
  int raised=(GetWindowLongPtrW(prog,GWL_EXSTYLE)&0x00200000L)!=0; gShell=FindWindowExW(prog,NULL,L"SHELLDLL_DefView",NULL); gWorker=FindWindowExW(prog,NULL,L"WorkerW",NULL);
  fprintf(gLog,"raised=%d shell=%p worker=%p mode=%d\n",raised,(void*)gShell,(void*)gWorker,mode);
  WNDCLASSW wc={0}; wc.lpfnWndProc=DefWindowProcW; wc.hInstance=GetModuleHandleW(0); wc.lpszClassName=L"deskwv"; wc.hbrBackground=CreateSolidBrush(RGB(0,0,255)); RegisterClassW(&wc);
  RECT pr; GetClientRect(prog,&pr); int w=pr.right,h=pr.bottom;
  DWORD ex=mode==0?(WS_EX_LAYERED|WS_EX_NOACTIVATE):(mode==2?(WS_EX_NOREDIRECTIONBITMAP|WS_EX_NOACTIVATE):WS_EX_NOACTIVATE);
  gH=CreateWindowExW(ex,L"deskwv",L"",WS_CHILD|WS_CLIPSIBLINGS|WS_CLIPCHILDREN,0,0,w,h,prog,0,wc.hInstance,0);
  if(mode==0) SetLayeredWindowAttributes(gH,0,255,LWA_ALPHA);
  SetWindowPos(gH,gShell,0,0,w,h,SWP_NOACTIVATE|SWP_SHOWWINDOW); if(gWorker) SetWindowPos(gWorker,HWND_BOTTOM,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE);
  HMODULE ld=LoadLibraryW(L"WebView2Loader.dll"); CreateEnvFn f=(CreateEnvFn)GetProcAddress(ld,"CreateCoreWebView2EnvironmentWithOptions");
  WCHAR ud[MAX_PATH]; GetTempPathW(MAX_PATH,ud); wcscat(ud,L"nbdeskwv"); f(NULL,ud,NULL,(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*)&envH);
  MSG m; while(GetTickCount()-gT0<9000){ while(PeekMessageW(&m,0,0,0,PM_REMOVE)){ TranslateMessage(&m); DispatchMessageW(&m);} MsgWaitForMultipleObjects(0,0,FALSE,20,QS_ALLINPUT); }
  /* capture the desktop window including DirectComposition content */
  HDC sdc=GetDC(0); HDC mdc=CreateCompatibleDC(sdc); HBITMAP bm=CreateCompatibleBitmap(sdc,w,h); SelectObject(mdc,bm);
  BOOL ok=PrintWindow(prog,mdc,2); COLORREF c1=GetPixel(mdc,w/2,h/2), c2=GetPixel(mdc,400,260), c3=GetPixel(mdc,20,20);
  fprintf(gLog,"printwindow=%d center=%06lx text=%06lx corner=%06lx (ff00ff page=magenta, 0000ff=host bg)\n",ok,(unsigned long)c1,(unsigned long)c2,(unsigned long)c3);
  fclose(gLog); if(gCtl) ICoreWebView2Controller_Close(gCtl); DestroyWindow(gH); return 0;
}
