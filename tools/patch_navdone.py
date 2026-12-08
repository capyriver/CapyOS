from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
a = s[s.index('static ICoreWebView2NavigationStartingEventHandlerVtbl g'):]; a = a[:a.index('\n') + 1]
s = s.replace(a, a + r'''static HRESULT STDMETHODCALLTYPE ws_navdone(void* x,ICoreWebView2* wv,ICoreWebView2NavigationCompletedEventArgs* a){
  BOOL ok=FALSE; COREWEBVIEW2_WEB_ERROR_STATUS e=0; ICoreWebView2NavigationCompletedEventArgs_get_IsSuccess(a,&ok); ICoreWebView2NavigationCompletedEventArgs_get_WebErrorStatus(a,&e);
  st_log("stage nav done ok=%d err=%d",(int)ok,(int)e); return S_OK; }
static ICoreWebView2NavigationCompletedEventHandlerVtbl gWsNavDV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_navdone}; static WsH gWsNavDH={&gWsNavDV,1};
''', 1)
b = s[s.index('  ICoreWebView2_add_NavigationStarting(gWs.wv'):]; b = b[:b.index('\n') + 1]
s = s.replace(b, b + '  ICoreWebView2_add_NavigationCompleted(gWs.wv,(ICoreWebView2NavigationCompletedEventHandler*)&gWsNavDH,&tok);\n', 1)
p.write_text(s, encoding='utf-8', newline='\n'); print('ok')
