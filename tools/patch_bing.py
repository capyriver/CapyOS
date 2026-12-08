from pathlib import Path
def rep(f,a,b):
    p=Path(f); s=p.read_text(encoding='utf-8'); assert a in s,(f,a[:90]); s=s.replace(a,b,1); p.write_text(s,encoding='utf-8',newline='\n')
rep('q3b.c','static DWORD WINAPI results_thread(void* p){',r'''/* Bing results page (used when DuckDuckGo answers with its anti-bot page) */
static WCHAR* bing_url(const char* href,const char* he){
  int n=(int)(he-href); char* t=malloc((size_t)n+1); if(!t) return wd(L""); memcpy(t,href,(size_t)n); t[n]=0; WCHAR* w=from_u8(t); free(t); html_unescape(w);
  WCHAR* u=wcsstr(w,L"&u=a1"); if(!u) u=wcsstr(w,L"?u=a1");
  if(u){ u+=5; WCHAR* amp=wcschr(u,L'&'); if(amp) *amp=0; char* b=to_u8(u); size_t l=strlen(b); for(size_t i=0;i<l;i++){ if(b[i]=='-') b[i]='+'; else if(b[i]=='_') b[i]='/'; }
    char* pad=malloc(l+4); if(pad){ memcpy(pad,b,l); size_t m=l; while(m%4) pad[m++]='='; pad[m]=0; DWORD dl=0;
      if(CryptStringToBinaryA(pad,0,CRYPT_STRING_BASE64,NULL,&dl,NULL,NULL)&&dl){ char* d=malloc(dl+1); if(d&&CryptStringToBinaryA(pad,0,CRYPT_STRING_BASE64,(BYTE*)d,&dl,NULL,NULL)){ d[dl]=0; if(!strncmp(d,"http",4)){ WCHAR* r=from_u8(d); free(d); free(pad); free(b); free(w); return r; } } free(d); } free(pad); }
    free(b); }
  return w;
}
static void parse_bing(SrchJob* j,char* r){
  char* p2=r;
  while(j->nres<8){ char* li=strstr(p2,"class=\"b_algo\""); if(!li) break; char* nx=strstr(li+14,"class=\"b_algo\"");
    char* h2=strstr(li,"<h2"); if(!h2||(nx&&h2>nx)){ p2=li+14; continue; } char* href=strstr(h2,"href=\""); if(!href||(nx&&href>nx)){ p2=li+14; continue; } href+=6; char* he=strchr(href,'"'); if(!he) break;
    char* gt=strchr(he,'>'); char* close=gt?strstr(gt,"</a>"):0; if(!close) break;
    j->res[j->nres].url=bing_url(href,he); j->res[j->nres].title=strip_tags(gt+1,close);
    WCHAR* snw=0; char* pp=strstr(close,"<p"); if(pp&&(!nx||pp<nx)){ char* s2=strchr(pp,'>'); char* se=s2?strstr(s2,"</p>"):0; if(s2&&se) snw=strip_tags(s2+1,se); }
    j->res[j->nres].snip=snw?snw:wd(L""); j->nres++; p2=close+4; }
}
static DWORD WINAPI results_thread(void* p){''')
rep('q3b.c','''    if(r){ parse_ddg(j,r,"class=\\"result-link\\"","result-snippet","</td>"); free(r); } }
  free(e);''','''    if(r){ parse_ddg(j,r,"class=\\"result-link\\"","result-snippet","</td>"); free(r); } }
  if(!j->nres){ WCHAR path[1200]; _snwprintf(path,1200,L"/search?q=%hs&setlang=%hs",e,gUiLang==1?"ru":(gUiLang==2?"zh-hans":"en")); path[1199]=0; char* r=http(L"www.bing.com",path,0,0);
    if(r){ parse_bing(j,r); free(r); } }
  free(e);''')
print('bing patched')
