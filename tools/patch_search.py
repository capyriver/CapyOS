from pathlib import Path
def rep(f,a,b):
    p=Path(f); s=p.read_text(encoding='utf-8'); assert a in s,(f,a[:90]); s=s.replace(a,b,1); p.write_text(s,encoding='utf-8',newline='\n')
# Deezer fallback for music search (iTunes answers 403 on some networks)
rep('q3b.c','static DWORD WINAPI music_thread(void* p){',r'''/* value of "key":"..." inside [a,end) with JSON escapes decoded; malloc'ed wide string or NULL */
static WCHAR* dz_str(const char* a,const char* end,const char* key){
  size_t kl=strlen(key); for(const char* p=a;p+kl+3<end;p++){ if(*p!='"'||strncmp(p+1,key,kl)||p[kl+1]!='"') continue; const char* q=p+kl+2; while(q<end&&(*q==' '||*q==':')) q++; if(q>=end||*q!='"') continue; q++;
    WCHAR* w=malloc(((size_t)(end-q)+2)*sizeof(WCHAR)); if(!w) return NULL; size_t n=0; char tmp[8];
    while(q<end&&*q!='"'){ if(*q=='\\'&&q+1<end){ char e=q[1]; q+=2; if(e=='u'&&q+4<=end){ memcpy(tmp,q,4); tmp[4]=0; w[n++]=(WCHAR)strtol(tmp,NULL,16); q+=4; } else if(e=='n') w[n++]=' '; else w[n++]=(WCHAR)e; }
      else { /* UTF-8 sequence */ unsigned char c=(unsigned char)*q; int len=c<0x80?1:c<0xE0?2:c<0xF0?3:4; if(q+len>end) break; WCHAR out[4]; int m=MultiByteToWideChar(CP_UTF8,0,q,len,out,4); for(int k=0;k<m;k++) w[n++]=out[k]; q+=len; } }
    w[n]=0; return w; }
  return NULL;
}
static int music_deezer(SrchJob* j,const char* e){
  size_t n=strlen(e)+60; WCHAR* path=calloc(n,sizeof(WCHAR)); if(!path) return 0; _snwprintf(path,n,L"/search?q=%hs&limit=8",e);
  char* r=http(L"api.deezer.com",path,0,0); free(path); if(!r) return 0;
  const char* end=r+strlen(r); const char* p=strstr(r,"\"readable\"");
  while(p&&j->nres<8){ const char* nx=strstr(p+10,"\"readable\""); const char* oe=nx?nx:end;
    WCHAR* title=dz_str(p,oe,"title"); const char* ar=strstr(p,"\"artist\""); WCHAR* artist=(ar&&ar<oe)?dz_str(ar,oe,"name"):NULL; WCHAR* url=dz_str(p,oe,"link");
    if(title&&*title&&artist&&*artist){ j->res[j->nres].title=title; j->res[j->nres].snip=artist; j->res[j->nres].url=url?url:wd(L""); j->nres++; } else { free(title); free(artist); free(url); }
    p=nx; }
  free(r); return 1;
}
static DWORD WINAPI music_thread(void* p){''')
rep('q3b.c','''        free(r);
      }else j->error=1;
    }else j->error=1; free(e);
  }else j->error=1;''','''        free(r);
      }else j->error=1;
    }else j->error=1;
    if(!j->nres){ for(int i=0;i<j->nres;i++){} j->error=music_deezer(j,e)?0:1; }
    free(e);
  }else j->error=1;''')
# clicking a music result opens it in the app/service CapyOS follows
rep('q7.c','else if(id>=ID_SRES0&&id<ID_SRES0+8){ int i=id-ID_SRES0; if(i<gNRes&&gRes[i].url){','else if(id>=ID_SRES0&&id<ID_SRES0+8&&gSearchMusic){ int i=id-ID_SRES0; if(i<gNRes) st_open_search(gRes[i].title,gRes[i].snip); }\n  else if(id>=ID_SRES0&&id<ID_SRES0+8){ int i=id-ID_SRES0; if(i<gNRes&&gRes[i].url){')
rep('q6b.c','WL("iTunes: %ls","iTunes: %ls","iTunes: %ls")','WL("Tracks: %ls","Треки: %ls","曲目：%ls")')
s=Path('q6b.c').read_text(encoding='utf-8')
i=s.index('    if(gSearchMusic) txt(WL("Apple Music opens the selected track;'); j=s.index('\n',i)
s=s[:i]+'    if(gSearchMusic){ WCHAR hint[160]; _snwprintf(hint,160,WL("Click a track to open it in %ls · the button searches YouTube Music","Клик — открыть трек в %ls · кнопка — поиск в YouTube Music","点击曲目在 %ls 中打开 · 按钮搜索 YouTube Music"),platform_name(gPlatform)); hint[159]=0; txt(hint,24,426,672,14,10,0,C_TXT3,1,1,1); }'+s[j:]
i=s.index('      WL("Search sends your query to iTunes.'); j=s.index('\n',i)
s=s[:i]+'      WL("Find any track. Click a result to open it in your player (the service follows what is playing).","Найдите любой трек. Клик по результату откроет его в вашем плеере (сервис подстраивается под то, что играет).","查找任意曲目，点击结果即可在播放器中打开。");'+s[j:]
Path('q6b.c').write_text(s,encoding='utf-8',newline='\n')
print('search patched')
