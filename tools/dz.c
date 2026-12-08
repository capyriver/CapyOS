  /* 2. albums and top songs of the artist (Deezer public API, no key) */
  StCard* cards=calloc(ST_MAXCARD,sizeof(StCard)); int nc=0; WCHAR (*arts)[420]=calloc(ST_MAXCARD,sizeof *arts); int years[ST_MAXCARD];
  StCard* songs=calloc(ST_MAXSONG,sizeof(StCard)); int ns=0; WCHAR (*sarts)[420]=calloc(ST_MAXSONG,sizeof *sarts);
  long long aid=0;
  if(ca[0]&&!st_stale(j)){ const char* raw=0; st_get_wide(L"api.deezer.com",L"/search/artist?q=%hs&limit=3%hs",ca,L"",&raw);
    if(raw){ const char *end=raw+strlen(raw),*oa,*oe,*p=strstr(raw,"\"data\""); if(p) p=strchr(p,'[');
      while(p&&st_obj(&p,end,&oa,&oe)){ WCHAR* nm=st_js(oa,oe,"name"); const char* idp=strstr(oa,"\"id\":"); int ok=nm&&idp&&idp<oe&&!_wcsicmp(nm,ca); if(ok||!aid){ if(idp&&idp<oe) aid=_atoi64(idp+5); } free(nm); if(ok) break; }
      free((void*)raw); } }
  if(aid&&cards&&arts&&!st_stale(j)){ WCHAR path[96]; _snwprintf(path,96,L"/artist/%lld/albums?limit=60",aid); char* raw=http(L"api.deezer.com",path,0,0); st_log("deezer albums %d bytes",raw?(int)strlen(raw):-1);
    if(raw){ const char* end=raw+strlen(raw);
      for(int pass=0;pass<2&&nc<4;pass++){ const char *oa,*oe,*p=strstr(raw,"\"data\""); if(p) p=strchr(p,'['); if(pass) nc=0;
        while(p&&nc<ST_MAXCARD&&st_obj(&p,end,&oa,&oe)){
          WCHAR *nm=st_js(oa,oe,"title"),*dt=st_js(oa,oe,"release_date"),*au=st_js(oa,oe,"cover_big"),*rt=st_js(oa,oe,"record_type");
          int ok=nm&&au&&(pass||!rt||!wcscmp(rt,L"album"));
          if(ok){ for(int i=0;i<nc;i++) if(!_wcsicmp(cards[i].title,nm)) ok=0; }
          if(ok){ int y=dt?_wtoi(dt):0; int at=nc; while(at>0&&years[at-1]>y){ cards[at]=cards[at-1]; years[at]=years[at-1]; memcpy(arts[at],arts[at-1],sizeof arts[0]); at--; }
            memset(&cards[at],0,sizeof(StCard)); st_wcpy(cards[at].title,160,nm);
            const WCHAR* kind=rt&&!wcscmp(rt,L"single")?WL("Single","Сингл","单曲"):rt&&!wcscmp(rt,L"ep")?L"EP":WL("Album","Альбом","专辑");
            if(y) _snwprintf(cards[at].sub,96,L"%d · %ls",y,kind); else st_wcpy(cards[at].sub,96,kind); st_wcpy(arts[at],420,au); years[at]=y; nc++; }
          free(nm);free(dt);free(au);free(rt); } }
      free(raw); } }
  st_log("albums n=%d stale=%d",nc,st_stale(j));
  if(cards&&!st_stale(j)){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=2; r->list=cards; r->n=nc; cards=0; st_post(r); } }
  free(cards);
  if(aid&&songs&&sarts&&!st_stale(j)){ WCHAR path[96]; _snwprintf(path,96,L"/artist/%lld/top?limit=25",aid); char* raw=http(L"api.deezer.com",path,0,0);
    if(raw){ const char *end=raw+strlen(raw),*oa,*oe,*p=strstr(raw,"\"data\""); if(p) p=strchr(p,'[');
      while(p&&ns<ST_MAXSONG&&st_obj(&p,end,&oa,&oe)){ WCHAR *nm=st_js(oa,oe,"title"),*au=st_js(oa,oe,"cover_medium"); const char* ar=strstr(oa,"\"artist\""); WCHAR* an=ar&&ar<oe?st_js(ar,oe,"name"):0;
        int ok=nm&&au&&_wcsicmp(nm,j->track)&&_wcsicmp(nm,ct); for(int i=0;i<ns&&ok;i++) if(!_wcsicmp(songs[i].title,nm)) ok=0;
        if(ok){ st_wcpy(songs[ns].title,160,nm); st_wcpy(songs[ns].sub,96,an?an:ca); st_wcpy(sarts[ns],420,au); ns++; }
        free(nm);free(au);free(an); }
      free(raw); } }
  st_log("songs n=%d stale=%d",ns,st_stale(j));
  if(songs&&!st_stale(j)){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=4; r->list=songs; r->n=ns; songs=0; st_post(r); } }
  free(songs);
  /* 3. artwork, nearest to the centre first */
  if(sarts) for(int i=0;i<ns&&i<7&&!st_stale(j);i++){ GpBitmap* b=art_from_url_w(sarts[i]); if(b){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=5; r->idx=i; r->art=b; st_post(r); } else GdipDisposeImage((GpImage*)b); } }
  if(arts){ int mid=nc/2; for(int s=0;s<nc&&!st_stale(j);s++){ int i=mid+((s&1)?(s+1)/2:-(s/2)); if(i<0||i>=nc) continue; GpBitmap* b=art_from_url_w(arts[i]); if(b){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=3; r->idx=i; r->art=b; st_post(r); } else GdipDisposeImage((GpImage*)b); } } }
  free(arts); free(sarts); free(j); return 0;
