/* ---------- Spotify Web API: switch tracks inside Spotify without touching its window ----------
   Spotify no longer plays a track opened through a spotify: link (it only shows the page), so double-click uses the
   official player API: PUT /v1/me/player/play. One-time setup: the user creates an app on developer.spotify.com
   (redirect URI http://127.0.0.1:8721/callback), copies its Client ID and presses "Connect Spotify" in the scene menu.
   Authorization Code + PKCE (no client secret). The refresh token is stored encrypted with Windows DPAPI. */
#include <winsock2.h>
static struct { char clientId[64]; char refresh[512]; char access[512]; DWORD expires; int busy; } gSpa;
#define SPA_PORT 8721
#define SPA_REDIRECT "http://127.0.0.1:8721/callback"

/* HTTP with any method and extra headers; returns the body (possibly empty) and the status code */
static char* http_ex(const WCHAR* method,const WCHAR* host,const WCHAR* path,const WCHAR* headers,const char* body,DWORD* codeOut){
  HINTERNET s=WinHttpOpen(L"NotchBar",WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,WINHTTP_NO_PROXY_NAME,WINHTTP_NO_PROXY_BYPASS,0);
  if(!s) s=WinHttpOpen(L"NotchBar",WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,WINHTTP_NO_PROXY_NAME,WINHTTP_NO_PROXY_BYPASS,0);
  if(codeOut) *codeOut=0; if(!s) return NULL; WinHttpSetTimeouts(s,6000,6000,9000,9000); char* out=NULL; size_t on=0;
  HINTERNET c=WinHttpConnect(s,host,INTERNET_DEFAULT_HTTPS_PORT,0);
  if(c){ HINTERNET r=WinHttpOpenRequest(c,method,path,NULL,WINHTTP_NO_REFERER,WINHTTP_DEFAULT_ACCEPT_TYPES,WINHTTP_FLAG_SECURE);
    if(r){ DWORD bl=body?(DWORD)strlen(body):0;
      if(WinHttpSendRequest(r,headers?headers:WINHTTP_NO_ADDITIONAL_HEADERS,headers?(DWORD)-1L:0,(LPVOID)body,bl,bl,0)&&WinHttpReceiveResponse(r,NULL)){
        DWORD code=0,sz=sizeof code; WinHttpQueryHeaders(r,WINHTTP_QUERY_STATUS_CODE|WINHTTP_QUERY_FLAG_NUMBER,WINHTTP_HEADER_NAME_BY_INDEX,&code,&sz,WINHTTP_NO_HEADER_INDEX); if(codeOut) *codeOut=code;
        out=malloc(1); on=0; for(;;){ DWORD av=0; if(!WinHttpQueryDataAvailable(r,&av)||!av) break; out=realloc(out,on+av+1); DWORD rd=0; if(!WinHttpReadData(r,out+on,av,&rd)) break; on+=rd; } out[on]=0; }
      WinHttpCloseHandle(r); }
    WinHttpCloseHandle(c); }
  WinHttpCloseHandle(s); return out; }

static void spa_b64url(const BYTE* d,DWORD n,char* out,DWORD cap){ DWORD l=cap; if(!CryptBinaryToStringA(d,n,CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,out,&l)){ out[0]=0; return; }
  for(char* p=out;*p;p++){ if(*p=='+') *p='-'; else if(*p=='/') *p='_'; } for(size_t k=strlen(out);k&&out[k-1]=='=';k--) out[k-1]=0; }
static void spa_save(void){ HKEY k=open_key(); if(!k) return; WCHAR cid[64]; MultiByteToWideChar(CP_UTF8,0,gSpa.clientId,-1,cid,64);
  RegSetValueExW(k,L"SpotifyClientId",0,REG_SZ,(BYTE*)cid,(DWORD)((wcslen(cid)+1)*2));
  DATA_BLOB in={(DWORD)strlen(gSpa.refresh),(BYTE*)gSpa.refresh},outb={0};
  if(gSpa.refresh[0]&&CryptProtectData(&in,L"NotchBar Spotify",NULL,NULL,NULL,CRYPTPROTECT_UI_FORBIDDEN,&outb)){ RegSetValueExW(k,L"SpotifyToken",0,REG_BINARY,outb.pbData,outb.cbData); LocalFree(outb.pbData); }
  else RegDeleteValueW(k,L"SpotifyToken"); RegCloseKey(k); }
static void spa_load(void){ static int done; if(done) return; done=1; HKEY k=open_key(); if(!k) return; WCHAR cid[64]=L""; DWORD n=sizeof cid, t=0;
  if(RegQueryValueExW(k,L"SpotifyClientId",NULL,&t,(BYTE*)cid,&n)==ERROR_SUCCESS) WideCharToMultiByte(CP_UTF8,0,cid,-1,gSpa.clientId,64,NULL,NULL);
  BYTE buf[2048]; n=sizeof buf; if(RegQueryValueExW(k,L"SpotifyToken",NULL,&t,buf,&n)==ERROR_SUCCESS){ DATA_BLOB in={n,buf},outb={0};
    if(CryptUnprotectData(&in,NULL,NULL,NULL,NULL,CRYPTPROTECT_UI_FORBIDDEN,&outb)){ DWORD l=outb.cbData<511?outb.cbData:511; memcpy(gSpa.refresh,outb.pbData,l); gSpa.refresh[l]=0; LocalFree(outb.pbData); } }
  RegCloseKey(k); }
static int spa_connected(void){ spa_load(); return gSpa.refresh[0]!=0; }
/* token endpoint: code exchange or refresh */
static int spa_token(const char* form){
  DWORD code=0; char* r=http_ex(L"POST",L"accounts.spotify.com",L"/api/token",L"Content-Type: application/x-www-form-urlencoded\r\n",form,&code);
  if(!r) return 0; char tok[512]="",ref[512]="",exp[16]=""; js_str(r,"access_token",tok,512); js_str(r,"refresh_token",ref,512);
  { const char* e=strstr(r,"\"expires_in\":"); if(e) _snprintf(exp,16,"%d",atoi(e+13)); }
  st_log("spotify api: token http %lu %s",code,tok[0]?"ok":"failed"); free(r); if(!tok[0]) return 0;
  strcpy(gSpa.access,tok); gSpa.expires=GetTickCount()+(DWORD)(atoi(exp[0]?exp:"3600")-60)*1000; if(ref[0]){ strcpy(gSpa.refresh,ref); spa_save(); } return 1; }
static int spa_access(void){ spa_load(); if(!gSpa.refresh[0]||!gSpa.clientId[0]) return 0; if(gSpa.access[0]&&(LONG)(gSpa.expires-GetTickCount())>0) return 1;
  char form[900]; _snprintf(form,900,"grant_type=refresh_token&refresh_token=%s&client_id=%s",gSpa.refresh,gSpa.clientId); form[899]=0; return spa_token(form); }
static char* spa_call(const WCHAR* method,const WCHAR* path,const char* body,DWORD* code){
  if(!spa_access()) return NULL; WCHAR hd[700]; _snwprintf(hd,700,L"Authorization: Bearer %hs\r\nContent-Type: application/json\r\n",gSpa.access); hd[699]=0;
  return http_ex(method,L"api.spotify.com",path,hd,body,code); }

/* one-time login: local callback on 127.0.0.1:8721, browser to Spotify's consent page */
static DWORD WINAPI spa_login_thread(void* p){
  char verifier[80]; { BYTE rnd[48]; HCRYPTPROV hp; if(CryptAcquireContextW(&hp,NULL,NULL,PROV_RSA_AES,CRYPT_VERIFYCONTEXT)){ CryptGenRandom(hp,sizeof rnd,rnd); CryptReleaseContext(hp,0); } spa_b64url(rnd,sizeof rnd,verifier,80); }
  char challenge[80]=""; { HCRYPTPROV hp; HCRYPTHASH hh; BYTE h[32]; DWORD hl=32; if(CryptAcquireContextW(&hp,NULL,NULL,PROV_RSA_AES,CRYPT_VERIFYCONTEXT)){ if(CryptCreateHash(hp,CALG_SHA_256,0,0,&hh)){ CryptHashData(hh,(BYTE*)verifier,(DWORD)strlen(verifier),0); CryptGetHashParam(hh,HP_HASHVAL,h,&hl,0); CryptDestroyHash(hh); spa_b64url(h,32,challenge,80); } CryptReleaseContext(hp,0); } }
  WSADATA wd; WSAStartup(MAKEWORD(2,2),&wd); SOCKET ls=socket(AF_INET,SOCK_STREAM,IPPROTO_TCP); struct sockaddr_in a={0}; a.sin_family=AF_INET; a.sin_port=htons(SPA_PORT); a.sin_addr.s_addr=htonl(INADDR_LOOPBACK);
  if(ls==INVALID_SOCKET||bind(ls,(struct sockaddr*)&a,sizeof a)||listen(ls,1)){ st_log("spotify api: port %d busy",SPA_PORT); if(ls!=INVALID_SOCKET) closesocket(ls); gSpa.busy=0; return 0; }
  WCHAR url[1200]; _snwprintf(url,1200,L"https://accounts.spotify.com/authorize?client_id=%hs&response_type=code&redirect_uri=http%%3A%%2F%%2F127.0.0.1%%3A%d%%2Fcallback&code_challenge_method=S256&code_challenge=%hs&scope=user-modify-playback-state%%20user-read-playback-state",gSpa.clientId,SPA_PORT,challenge); url[1199]=0;
  if(gDev&&wcsstr(GetCommandLineW(),L"--spa-cid ")) st_log("spotify api: would open %ls",url); else ShellExecuteW(NULL,L"open",url,NULL,NULL,SW_SHOWNORMAL);
  char codeStr[600]=""; DWORD t0=GetTickCount();
  while(!codeStr[0]&&GetTickCount()-t0<300000){ fd_set fs; FD_ZERO(&fs); FD_SET(ls,&fs); struct timeval tv={1,0}; if(select(0,&fs,NULL,NULL,&tv)<=0) continue;
    SOCKET cs=accept(ls,NULL,NULL); if(cs==INVALID_SOCKET) continue; char req[2048]; int n=recv(cs,req,sizeof req-1,0); req[n>0?n:0]=0;
    const char* k=strstr(req,"GET /callback?"); const char* cp=k?strstr(k,"code="):NULL; int ok=0;
    if(cp){ cp+=5; int i=0; while(cp[i]&&cp[i]!='&'&&cp[i]!=' '&&i<599){ codeStr[i]=cp[i]; i++; } codeStr[i]=0; ok=1; }
    const char* page=ok?"<!doctype html><meta charset=utf-8><title>NotchBar</title><body style='font:20px Segoe UI;background:#111;color:#eee;display:grid;place-items:center;height:90vh'>NotchBar &#10003; Spotify connected. You can close this tab.</body>"
                       :"<!doctype html><meta charset=utf-8><body style='font:20px Segoe UI;background:#111;color:#eee'>Spotify did not grant access. Try again from NotchBar.</body>";
    char hdr[256]; _snprintf(hdr,256,"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: %d\r\nConnection: close\r\n\r\n",(int)strlen(page));
    send(cs,hdr,(int)strlen(hdr),0); send(cs,page,(int)strlen(page),0); closesocket(cs); if(strstr(req,"error=")) break; }
  closesocket(ls);
  if(codeStr[0]){ char form[1600]; _snprintf(form,1600,"grant_type=authorization_code&code=%s&redirect_uri=http%%3A%%2F%%2F127.0.0.1%%3A%d%%2Fcallback&client_id=%s&code_verifier=%s",codeStr,SPA_PORT,gSpa.clientId,verifier); form[1599]=0;
    if(spa_token(form)) st_log("spotify api: connected"); }
  gSpa.busy=0; return 0; }
/* "Connect Spotify": the Client ID comes from the clipboard (32 hex characters) */
static int spa_connect(void){
  spa_load(); if(gSpa.busy) return 1;
  WCHAR* c=clip_get(); char id[64]=""; if(c){ int k=0; for(WCHAR* p=c;*p&&k<40;p++){ if(iswxdigit(*p)) id[k++]=(char)towlower(*p); else if(k&&k<32) k=0; else if(k>=32) break; } id[k==32?32:0]=0; free(c); }
  if(id[0]) strcpy(gSpa.clientId,id);
  if(gDev){ WCHAR* f=wcsstr(GetCommandLineW(),L"--spa-cid "); if(f){ char t[40]=""; for(int i=0;i<32&&f[10+i];i++) t[i]=(char)f[10+i]; t[32]=0; strcpy(gSpa.clientId,t); } } /* test harness */
  if(!gSpa.clientId[0]){ ShellExecuteW(NULL,L"open",L"https://developer.spotify.com/dashboard",NULL,NULL,SW_SHOWNORMAL); return 0; }
  gSpa.busy=1; spa_save(); HANDLE h=CreateThread(NULL,0,spa_login_thread,NULL,0,NULL); if(h) CloseHandle(h); else gSpa.busy=0; return 1; }
static void spa_disconnect(void){ gSpa.refresh[0]=gSpa.access[0]=0; spa_save(); }

/* find and play: tracks by title (+ artist), albums as a context; 0 = could not (no login, no device...) */
static int spa_play(const WCHAR* title,const WCHAR* artist,int album){
  if(!spa_access()) return 0;
  char* t8=to_u8(title?title:L""); char* a8=to_u8(artist?artist:L""); char q[700]; _snprintf(q,700,album?"album:%s artist:%s":"track:%s artist:%s",t8,a8); q[699]=0;
  char want[300]; norm_title(t8,want,300); free(t8); free(a8);
  char* qe=url_encode(q); WCHAR path[1400]; _snwprintf(path,1400,L"/v1/search?q=%hs&type=%ls&limit=5",qe,album?L"album":L"track"); path[1399]=0; free(qe);
  DWORD code=0; char* r=spa_call(L"GET",path,NULL,&code); if(!r||code!=200){ st_log("spotify api: search http %lu",code); free(r); return 0; }
  /* first result whose name matches; otherwise the first result */
  char uri[128]=""; const char* kind=album?"spotify:album:":"spotify:track:";
  for(const char* p=r;(p=strstr(p,kind));p+=14){ char u[128]; int i=0; while(p[i]&&p[i]!='"'&&i<127){ u[i]=p[i]; i++; } u[i]=0;
    const char* nm=NULL; for(const char* q2=r;(q2=strstr(q2,"\"name\":\""))&&q2<p;q2+=8) nm=q2; char nmv[300]="",nn[300]; if(nm) js_str(nm,"name",nmv,300); norm_title(nmv,nn,300);
    if(!uri[0]) strcpy(uri,u); if(nn[0]&&want[0]&&(strstr(nn,want)||strstr(want,nn))){ strcpy(uri,u); break; } }
  free(r); if(!uri[0]){ st_log("spotify api: nothing found"); return 0; }
  char body[300]; if(album) _snprintf(body,300,"{\"context_uri\":\"%s\"}",uri); else _snprintf(body,300,"{\"uris\":[\"%s\"]}",uri);
  char* pr=spa_call(L"PUT",L"/v1/me/player/play",body,&code); free(pr);
  st_log("spotify api: play %s -> http %lu",uri,code); return code==204||code==202||code==200; }
static int spa_state(void){ return spa_connected()?2:gSpa.busy?1:0; }
