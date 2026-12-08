from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('src/q1.c', [(
 '      const WCHAR* hd=body?L"Content-Type: application/x-www-form-urlencoded; charset=UTF-8\\r\\n":WINHTTP_NO_ADDITIONAL_HEADERS;',
 '      const WCHAR* hd=body?(body[0]==\'{\'?L"Content-Type: application/json\\r\\nOrigin: https://music.youtube.com\\r\\n":L"Content-Type: application/x-www-form-urlencoded; charset=UTF-8\\r\\n"):WINHTTP_NO_ADDITIONAL_HEADERS;')])
c = Path('src/clip_web.inc'); s = c.read_text(encoding='utf-8')
i = s.index('static DWORD WINAPI clip_search_thread(void* p){'); j = s.index('static void wall_cancel_search(void){')
s = s[:i] + r'''/* The track's official music video from the YouTube Music catalogue: the same video YouTube Music shows in its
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
''' + s[j:]
c.write_text(s, encoding='utf-8', newline='\n')
# status texts no longer say "YouTube"
for f in ('src/q6.c',):
    edit(f, [('WL("Looking for the music video on YouTube…","Ищу клип на YouTube…","正在 YouTube 上查找 MV…")', 'WL("Looking for the official music video…","Ищу официальный клип…","正在查找官方 MV…")'),
             ('WL("No video found · showing the cover","Клип не найден · показываю обложку","未找到 MV · 显示封面")', 'WL("No official video for this track · showing the cover","У трека нет официального клипа · показываю обложку","该曲目没有官方 MV · 显示封面")')])
print('omv patched')
