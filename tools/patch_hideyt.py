from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('src/webstage.inc', [
 ("int visSent; WCHAR fileUrl[400]; } gWs;", "int visSent; WCHAR fileUrl[400]; DWORD showAt; } gWs;"),
 # while the video page loads the view is hidden: nothing of the site is ever on screen, only our scene
 ("static HRESULT STDMETHODCALLTYPE ws_nav(void* s,ICoreWebView2* wv,ICoreWebView2NavigationStartingEventArgs* a){ gWs.ready=0;",
  "static HRESULT STDMETHODCALLTYPE ws_nav(void* s,ICoreWebView2* wv,ICoreWebView2NavigationStartingEventArgs* a){ gWs.ready=0; gWs.showAt=0; if(gWs.ctl) ICoreWebView2Controller_put_IsVisible(gWs.ctl,FALSE);"),
 ('  if(!wcscmp(m,L"READY")){ gWs.ready=1;', '  if(!wcscmp(m,L"READY")){ gWs.showAt=now()+300; /* our scene now covers the page: show it a moment later */ gWs.ready=1;'),
 ("  gWs.ctl=c; ICoreWebView2Controller_AddRef(c); ICoreWebView2Controller_get_CoreWebView2(c,&gWs.wv);",
  "  gWs.ctl=c; ICoreWebView2Controller_AddRef(c); ICoreWebView2Controller_get_CoreWebView2(c,&gWs.wv);\n"
  "  { ICoreWebView2Controller2* c2=NULL; if(SUCCEEDED(ICoreWebView2Controller_QueryInterface(c,&IID_ICoreWebView2Controller2,(void**)&c2))&&c2){ COREWEBVIEW2_COLOR k={255,0,0,0}; ICoreWebView2Controller2_put_DefaultBackgroundColor(c2,k); ICoreWebView2Controller2_Release(c2); } } /* black, never a white page */"),
 ("static void ws_tick(void){\n", "static void ws_tick(void){\n  if(gWs.showAt&&now()>=gWs.showAt&&gWs.ctl){ gWs.showAt=0; ICoreWebView2Controller_put_IsVisible(gWs.ctl,TRUE); }\n"),
])
edit('src/wall.inc', [("    case WM_ERASEBKGND: return 1;\n    case WM_TIMER: if(gWs.on) ws_tick();",
  "    case WM_ERASEBKGND: if(gWs.on){ RECT r; GetClientRect(h,&r); FillRect((HDC)wp,&r,(HBRUSH)GetStockObject(BLACK_BRUSH)); } return 1;\n    case WM_TIMER: if(gWs.on) ws_tick();")])
print('hide yt ok')
