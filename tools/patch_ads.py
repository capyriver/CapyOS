from pathlib import Path
# ---------------- page: remove ads from the player data before YouTube's scripts see it (uBlock-style json-prune)
p=Path('src/stage/stage.js'); s=p.read_text(encoding='utf-8')
a="(function () {\n  if (window.top !== window || window.__nbStage) return; window.__nbStage = 1;"
assert a in s
s=s.replace(a,r"""(function () {
  /* ad removal on youtube.com: runs at document creation, before any page script */
  if (/(^|\.)youtube\.com$/.test(location.hostname) && !window.__nbNoAds) {
    window.__nbNoAds = 1;
    const AD_KEYS = ['adPlacements', 'playerAds', 'adSlots', 'adBreakHeartbeatParams', 'adParams', 'ad3Module', 'adSignalsInfo'];
    const prune = o => { try { if (o && typeof o === 'object') { for (const k of AD_KEYS) if (k in o) delete o[k];
      if (o.playerResponse) prune(o.playerResponse); if (o.response) prune(o.response); if (Array.isArray(o)) o.forEach(prune);
      if (o.playerConfig && o.playerConfig.daiConfig) delete o.playerConfig.daiConfig; } } catch (e) {} return o; };
    const jp = JSON.parse; JSON.parse = function () { return prune(jp.apply(this, arguments)); };
    const rj = Response.prototype.json; Response.prototype.json = function () { return rj.apply(this, arguments).then(prune); };
    for (const name of ['ytInitialPlayerResponse', 'playerResponse']) {
      let v; try { Object.defineProperty(window, name, { configurable: true, get() { return v; }, set(x) { v = prune(x); } }); } catch (e) {} }
    const xo = XMLHttpRequest.prototype.open; XMLHttpRequest.prototype.open = function (m, u) { this.__nbAd = /\/pagead\/|doubleclick|\/api\/stats\/ads|get_midroll/.test(String(u)); return xo.apply(this, arguments); };
    const xs = XMLHttpRequest.prototype.send; XMLHttpRequest.prototype.send = function () { if (this.__nbAd) { try { this.abort(); } catch (e) {} return; } return xs.apply(this, arguments); };
  }
  if (window.top !== window || window.__nbStage) return; window.__nbStage = 1;""")
# count ad moments (dev log) — the cover is shown during any ad that still slips through
a="      if (ad) { const s = document.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern'); if (s) s.click();"
assert a in s
s=s.replace(a,"      if (ad) { send('L|ad-showing'); const s = document.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern'); if (s) s.click(); const v0 = document.querySelector('#movie_player video'); if (v0) { v0.muted = true; v0.playbackRate = 16; }")
p.write_text(s,encoding='utf-8',newline='\n')

# ---------------- host: block ad and tracking requests at the network level
q=Path('src/webstage.inc'); t=q.read_text(encoding='utf-8')
a="static struct { int on, failed, ready, nrect; ICoreWebView2Controller* ctl; ICoreWebView2* wv;"
assert a in t; t=t.replace(a,"static struct { int on, failed, ready, nrect; ICoreWebView2Controller* ctl; ICoreWebView2* wv; ICoreWebView2Environment* env; LONG blocked;")
a="static WCHAR* ws_script(void){"
assert a in t
t=t.replace(a,r'''/* ad servers and ad/tracking endpoints: answered with 403 inside the scene's browser */
static const WCHAR* const WS_ADBLOCK[]={ L"*doubleclick.net*",L"*googlesyndication.com*",L"*googleadservices.com*",L"*googletagservices.com*",L"*imasdk.googleapis.com*",
  L"*://*.youtube.com/pagead/*",L"*://www.youtube.com/api/stats/ads*",L"*://www.youtube.com/get_midroll_info*",L"*://www.youtube.com/ptracking*",L"*://www.youtube.com/pcs/activeview*",
  L"*://*.youtube.com/youtubei/v1/log_event*",L"*://www.youtube.com/generate_204*",L"*google-analytics.com*",L"*://*.googlevideo.com/*&ctier=L&*",L"*://*.googlevideo.com/*oad=*" };
static HRESULT STDMETHODCALLTYPE ws_req(void* s,ICoreWebView2* wv,ICoreWebView2WebResourceRequestedEventArgs* a){
  if(!gWs.env) return S_OK; ICoreWebView2WebResourceResponse* r=NULL;
  if(SUCCEEDED(ICoreWebView2Environment_CreateWebResourceResponse(gWs.env,NULL,403,L"Blocked",L"",&r))&&r){ ICoreWebView2WebResourceRequestedEventArgs_put_Response(a,r); ICoreWebView2WebResourceResponse_Release(r); InterlockedIncrement(&gWs.blocked); }
  return S_OK; }
static ICoreWebView2WebResourceRequestedEventHandlerVtbl gWsReqV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_req}; static WsH gWsReqH={&gWsReqV,1};
static WCHAR* ws_script(void){''')
a="  ICoreWebView2_add_NavigationStarting(gWs.wv,(ICoreWebView2NavigationStartingEventHandler*)&gWsNavH,&tok);"
assert a in t
t=t.replace(a,a+"\n  for(size_t i=0;i<sizeof(WS_ADBLOCK)/sizeof(WS_ADBLOCK[0]);i++) ICoreWebView2_AddWebResourceRequestedFilter(gWs.wv,WS_ADBLOCK[i],COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);\n  ICoreWebView2_add_WebResourceRequested(gWs.wv,(ICoreWebView2WebResourceRequestedEventHandler*)&gWsReqH,&tok);")
a="  if(FAILED(hr)||!e||!gWall.window||FAILED("
assert a in t
t=t.replace(a,"  if(SUCCEEDED(hr)&&e&&!gWs.env){ gWs.env=e; ICoreWebView2Environment_AddRef(e); }\n"+a)
a="  if(gWs.wv){ ICoreWebView2_Release(gWs.wv); gWs.wv=NULL; }\n  gWs.on=0;"
assert a in t
t=t.replace(a,"  if(gWs.wv){ ICoreWebView2_Release(gWs.wv); gWs.wv=NULL; }\n  if(gWs.env){ ICoreWebView2Environment_Release(gWs.env); gWs.env=NULL; }\n  gWs.on=0;")
a="  if(gDev) ws_dump();"
assert a in t
t=t.replace(a,"  if(gDev){ ws_dump(); static DWORD lb; if(t-lb>5000){ lb=t; st_log(\"adblock: %ld requests blocked\",(long)gWs.blocked); } }")
q.write_text(t,encoding='utf-8',newline='\n')
print('ads patched')
