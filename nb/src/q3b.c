/* ===================== q3b.c : v2.2 subsystems ===================== */
/* ---- system volume (IAudioEndpointVolume) ---- */
static const GUID BV_CLSID_MMDE={0xBCDE0395,0xE52F,0x467C,{0x8E,0x3D,0xC4,0x57,0x92,0x91,0x69,0x2E}};
static const GUID BV_IID_IMMDE={0xA95664D2,0x9614,0x4F35,{0xA7,0x46,0xDE,0x8D,0xB6,0x36,0x17,0xE6}};
static const GUID BV_IID_EPV={0x5CDF2C82,0x841E,0x4546,{0x97,0x22,0x0C,0xF7,0x40,0x78,0x22,0x9A}};
static IAudioEndpointVolume* gEpv;
static int vol_open(void){
  if(gEpv) return 1;
  IMMDeviceEnumerator* en=0; IMMDevice* dev=0; int ok=0;
  if(SUCCEEDED(CoCreateInstance(&BV_CLSID_MMDE,0,CLSCTX_ALL,&BV_IID_IMMDE,(void**)&en))){
    if(SUCCEEDED(IMMDeviceEnumerator_GetDefaultAudioEndpoint(en,eRender,eConsole,&dev))){
      if(SUCCEEDED(IMMDevice_Activate(dev,&BV_IID_EPV,CLSCTX_ALL,0,(void**)&gEpv))) ok=1;
      IMMDevice_Release(dev);
    }
    IMMDeviceEnumerator_Release(en);
  }
  return ok;
}
static void vol_sync(void){
  if(!vol_open()) return; float v=0; BOOL m=0;
  if(SUCCEEDED(IAudioEndpointVolume_GetMasterVolumeLevelScalar(gEpv,&v))) gVol=v;
  if(SUCCEEDED(IAudioEndpointVolume_GetMute(gEpv,&m))) gMute=m?1:0;
}
static void vol_set(float v){ if(!vol_open()) return; v=c01(v); IAudioEndpointVolume_SetMasterVolumeLevelScalar(gEpv,v,0); gVol=v; if(gMute&&v>0){ IAudioEndpointVolume_SetMute(gEpv,0,0); gMute=0; } gVolShowUntil=now()+1500; }
static void vol_mute_toggle(void){ if(!vol_open()) return; IAudioEndpointVolume_SetMute(gEpv,gMute?0:1,0); gMute=!gMute; gVolShowUntil=now()+1500; }
static void vol_nudge(float d){ if(gVol<0) vol_sync(); vol_set((gVol<0?0.5f:gVol)+d); }

/* ---- PNG encoder + image clipboard history (disk-backed) ---- */
static int png_clsid(CLSID* out){
  UINT num=0,sz=0; GdipGetImageEncodersSize(&num,&sz); if(!sz) return 0;
  ImageCodecInfo* ci=malloc(sz); GdipGetImageEncoders(num,sz,ci);
  int ok=0; for(UINT i=0;i<num;i++){ if(!wcscmp(ci[i].MimeType,L"image/png")){ *out=ci[i].Clsid; ok=1; break; } }
  free(ci); return ok;
}
static void clip_dir(WCHAR* p){ GetEnvironmentVariableW(L"APPDATA",p,MAX_PATH); wcscat(p,L"\\NotchBar"); CreateDirectoryW(p,0); wcscat(p,L"\\clip"); CreateDirectoryW(p,0); }
static GpBitmap* dib_to_bitmap(HGLOBAL h){
  if(!h) return 0; BITMAPINFO* bi=(BITMAPINFO*)GlobalLock(h); if(!bi){ return 0; }
  GpBitmap* out=0; BITMAPINFOHEADER* bh=&bi->bmiHeader;
  int w=bh->biWidth, hh=bh->biHeight<0?-bh->biHeight:bh->biHeight; int topdown=bh->biHeight<0;
  if(w>0&&hh>0&&w<=8000&&hh<=8000&&(bh->biBitCount==32||bh->biBitCount==24)){
    int clr=bh->biClrUsed?bh->biClrUsed:0; if(bh->biBitCount<=8&&!clr) clr=1<<bh->biBitCount;
    BYTE* bits=(BYTE*)bi+bh->biSize+clr*4;
    int srcstride=((w*bh->biBitCount+31)/32)*4;
    GdipCreateBitmapFromScan0(w,hh,0,PixelFormat32bppARGB,0,&out);
    if(out){ GpRect rc={0,0,w,hh}; BitmapData bd;
      if(GdipBitmapLockBits(out,&rc,ImageLockModeWrite,PixelFormat32bppARGB,&bd)==Ok){
        for(int y=0;y<hh;y++){ BYTE* d=(BYTE*)bd.Scan0+y*bd.Stride; BYTE* s=bits+(topdown?y:(hh-1-y))*srcstride;
          for(int x=0;x<w;x++){ int bpp=bh->biBitCount/8; d[x*4+0]=s[x*bpp+0]; d[x*4+1]=s[x*bpp+1]; d[x*4+2]=s[x*bpp+2]; d[x*4+3]=bpp==4?s[x*bpp+3]:255; int any=bpp==4; if(any){} }
          if(bh->biBitCount==32){ int hasA=0; for(int x=0;x<w;x++) if(d[x*4+3]){hasA=1;break;} if(!hasA) for(int x=0;x<w;x++) d[x*4+3]=255; }
        }
        GdipBitmapUnlockBits(out,&bd);
      } else { GdipDisposeImage((GpImage*)out); out=0; }
    }
  }
  GlobalUnlock(h); return out;
}
static GpBitmap* make_thumb(GpBitmap* src,int maxw,int maxh,int* ow,int* oh){
  UINT iw=0,ih=0; GdipGetImageWidth((GpImage*)src,&iw); GdipGetImageHeight((GpImage*)src,&ih);
  if(ow)*ow=iw; if(oh)*oh=ih; if(!iw||!ih) return 0;
  float k=1; if((int)iw>maxw) k=(float)maxw/iw; if(ih*k>maxh) k=(float)maxh/ih; int tw=(int)(iw*k+0.5f),th=(int)(ih*k+0.5f); if(tw<1)tw=1; if(th<1)th=1;
  GpBitmap* d=0; GdipCreateBitmapFromScan0(tw,th,0,PixelFormat32bppPARGB,0,&d); if(!d) return 0;
  GpGraphics* g; GdipGetImageGraphicsContext((GpImage*)d,&g); GdipSetInterpolationMode(g,InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf);
  GdipDrawImageRectI(g,(GpImage*)src,0,0,tw,th); GdipDeleteGraphics(g); return d;
}
static void clip_free_item(ClipItem* it){ free(it->t); if(it->thumb) GdipDisposeImage((GpImage*)it->thumb); if(it->big) GdipDisposeImage((GpImage*)it->big); if(it->file){ DeleteFileW(it->file); free(it->file); } it->t=0; it->thumb=0; it->big=0; it->file=0; it->sel=0; }
static void clip_hist_add_img(GpBitmap* full){
  if(!full) return; int iw=0,ih=0; GpBitmap* th=make_thumb(full,120,90,&iw,&ih); if(!iw||!ih) return; GpBitmap* big=make_thumb(full,196,124,0,0); /* for the multi-drag preview */
  WCHAR dir[MAX_PATH]; clip_dir(dir); WCHAR path[MAX_PATH+40]; _snwprintf(path,MAX_PATH+40,L"%ls\\clip_%08X_%u.png",dir,(unsigned)now(),(unsigned)(GetTickCount()&0xFFFF)); path[MAX_PATH+39]=0;
  CLSID pc; if(png_clsid(&pc)) GdipSaveImageToFile((GpImage*)full,path,&pc,0);
  if(gNClip==30){ clip_free_item(&gClip[29]); gNClip--; clip_sel_fix(); }
  memmove(&gClip[1],&gClip[0],gNClip*sizeof(ClipItem)); memset(&gClip[0],0,sizeof(ClipItem));
  gClip[0].img=1; gClip[0].iw=iw; gClip[0].ih=ih; gClip[0].thumb=th; gClip[0].big=big; gClip[0].file=wd(path); gClip[0].tick=now();
  WCHAR lbl[48]; _snwprintf(lbl,48,UI(22),iw,ih); gClip[0].t=wd(lbl); gNClip++;
}
static int clipboard_has_image(void){ return IsClipboardFormatAvailable(CF_DIB)||IsClipboardFormatAvailable(CF_BITMAP); }
static DWORD gLastImgHash; static DWORD gLastImgTick;
static void capture_clip_image(void){
  for(int i=0;i<10;i++){ if(OpenClipboard(gW)){ HANDLE h=GetClipboardData(CF_DIB); DWORD hs=0; if(h){ SIZE_T n=GlobalSize(h); BYTE* p=GlobalLock(h); if(p){ hs=(DWORD)n; for(SIZE_T k=0;k<n;k+=61) hs=hs*31+p[k]; GlobalUnlock(h); } }
      if(h&&hs==gLastImgHash&&now()-gLastImgTick<4000){ CloseClipboard(); return; }
      GpBitmap* b=h?dib_to_bitmap(h):0; CloseClipboard(); if(b){ gLastImgHash=hs; gLastImgTick=now(); clip_hist_add_img(b); GdipDisposeImage((GpImage*)b);} return; } Sleep(15); }
}
static void set_clip_image(ClipItem* it){
  if(!it->file) return; GpBitmap* b=0; if(GdipCreateBitmapFromFile(it->file,&b)!=Ok||!b) return;
  HBITMAP hb=0; GdipCreateHBITMAPFromBitmap(b,&hb,0);
  /* build CF_DIB */ UINT iw=0,ih=0; GdipGetImageWidth((GpImage*)b,&iw); GdipGetImageHeight((GpImage*)b,&ih);
  int stride=iw*4; DWORD sz=sizeof(BITMAPINFOHEADER)+stride*ih; HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,sz);
  if(g){ BYTE* p=GlobalLock(g); BITMAPINFOHEADER* bh=(BITMAPINFOHEADER*)p; memset(bh,0,sizeof *bh);
    bh->biSize=sizeof *bh; bh->biWidth=iw; bh->biHeight=ih; bh->biPlanes=1; bh->biBitCount=32; bh->biCompression=BI_RGB; bh->biSizeImage=stride*ih;
    GpRect rc={0,0,iw,ih}; BitmapData bd; if(GdipBitmapLockBits(b,&rc,ImageLockModeRead,PixelFormat32bppARGB,&bd)==Ok){
      for(UINT y=0;y<ih;y++) memcpy(p+sizeof(BITMAPINFOHEADER)+y*stride,(BYTE*)bd.Scan0+(ih-1-y)*bd.Stride,stride);
      GdipBitmapUnlockBits(b,&bd); }
    GlobalUnlock(g);
    for(int i=0;i<10;i++){ if(OpenClipboard(gW)){ EmptyClipboard(); SetClipboardData(CF_DIB,g); if(hb) SetClipboardData(CF_BITMAP,hb); CloseClipboard(); break; } Sleep(15); }
  }
  GdipDisposeImage((GpImage*)b);
}

/* ---- OLE drag source (text or image/file) with preview ---- */
static const GUID BV_IID_IDropSource={0x00000121,0,0,{0xC0,0,0,0,0,0,0,0x46}};
static const GUID BV_IID_IDataObject={0x0000010E,0,0,{0xC0,0,0,0,0,0,0,0x46}};
static const GUID BV_IID_IUnknown={0,0,0,{0xC0,0,0,0,0,0,0,0x46}};
static const GUID BV_CLSID_DragHelper={0x4657278A,0x411B,0x11D2,{0x83,0x9A,0x00,0xC0,0x4F,0xD9,0x18,0xD0}};
static const GUID BV_IID_IDragSourceHelper={0xDE5BF786,0x477A,0x11D2,{0x83,0x9D,0x00,0xC0,0x4F,0xD9,0x18,0xD0}};
typedef struct { IDropSourceVtbl* lpVtbl; LONG ref; } DropSrc;
static HRESULT STDMETHODCALLTYPE ds_qi(IDropSource* o,REFIID r,void** pp){ if(IsEqualGUID(r,&BV_IID_IDropSource)||IsEqualGUID(r,&BV_IID_IUnknown)){ *pp=o; ((DropSrc*)o)->ref++; return S_OK; } *pp=0; return E_NOINTERFACE; }
static ULONG STDMETHODCALLTYPE ds_add(IDropSource* o){ return ++((DropSrc*)o)->ref; }
static ULONG STDMETHODCALLTYPE ds_rel(IDropSource* o){ return --((DropSrc*)o)->ref; }
static HRESULT STDMETHODCALLTYPE ds_qcd(IDropSource* o,BOOL esc,DWORD keys){ (void)o; if(esc) return DRAGDROP_S_CANCEL; if(!(keys&(MK_LBUTTON|MK_RBUTTON))) return DRAGDROP_S_DROP; return S_OK; }
static HRESULT STDMETHODCALLTYPE ds_gf(IDropSource* o,DWORD eff){ (void)o;(void)eff; return DRAGDROP_S_USEDEFAULTCURSORS; }
static IDropSourceVtbl g_dsv={ds_qi,ds_add,ds_rel,ds_qcd,ds_gf};
static HBITMAP drag_hbitmap_from_text(const WCHAR* s,int* ow,int* oh){
  int w=260,h=58; GpBitmap* bm=0; if(GdipCreateBitmapFromScan0(w,h,0,PixelFormat32bppPARGB,0,&bm)!=Ok||!bm) return 0;
  GpGraphics* g=0; GdipGetImageGraphicsContext((GpImage*)bm,&g); GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipSetTextRenderingHint(g,TextRenderingHintAntiAliasGridFit); GdipGraphicsClear(g,0);
  GpGraphics* sv=G; float sa=gA; int sg=gGlassActive; G=g; gA=1; gGlassActive=0;
  fill_rr(1,1,w-2,h-2,14,0xF22C2C2E); stroke_rr(1.5f,1.5f,w-3,h-3,14,0x40FFFFFF,1);
  fill_rr(12,14,30,30,8,C_BLUE); txt(L"T",12,14,30,30,15,1,C_TXT,1,1,1);
  WCHAR pv[120]; int k=0; for(const WCHAR* p=s;*p&&k<110;p++){ WCHAR c=*p; if(c=='\r')continue; if(c=='\n'||c=='\t')c=' '; pv[k++]=c; } pv[k]=0;
  txt(pv,52,6,w-62,h-12,12.5f,0,C_TXT,0,1,0);
  G=sv; gA=sa; gGlassActive=sg; GdipDeleteGraphics(g);
  void* bits=0; BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  HBITMAP hb=CreateDIBSection(0,&bi,DIB_RGB_COLORS,&bits,0,0);
  if(hb&&bits){ GpRect rc={0,0,w,h}; BitmapData bd; if(GdipBitmapLockBits(bm,&rc,ImageLockModeRead,PixelFormat32bppPARGB,&bd)==Ok){ for(int y=0;y<h;y++) memcpy((BYTE*)bits+y*w*4,(BYTE*)bd.Scan0+y*bd.Stride,w*4); GdipBitmapUnlockBits(bm,&bd); } }
  GdipDisposeImage((GpImage*)bm); if(ow)*ow=w; if(oh)*oh=h; return hb;
}
static HBITMAP drag_hbitmap_img(GpBitmap* src,int* ow,int* oh){
  GpBitmap* th=make_thumb(src,200,150,0,0); if(!th) return 0; UINT tw=0,tht=0; GdipGetImageWidth((GpImage*)th,&tw); GdipGetImageHeight((GpImage*)th,&tht);
  int w=tw+12,h=tht+12; GpBitmap* bm=0; GdipCreateBitmapFromScan0(w,h,0,PixelFormat32bppPARGB,0,&bm); if(!bm){ GdipDisposeImage((GpImage*)th); return 0; }
  GpGraphics* g=0; GdipGetImageGraphicsContext((GpImage*)bm,&g); GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipGraphicsClear(g,0);
  GpGraphics* sv=G; float sa=gA; int sg=gGlassActive; G=g; gA=1; gGlassActive=0;
  fill_rr(0,0,w,h,12,0xE62C2C2E); image_rr(th,6,6,tw,tht,8); stroke_rr(0.5f,0.5f,w-1,h-1,12,0x40FFFFFF,1);
  G=sv; gA=sa; gGlassActive=sg; GdipDeleteGraphics(g); GdipDisposeImage((GpImage*)th);
  void* bits=0; BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  HBITMAP hb=CreateDIBSection(0,&bi,DIB_RGB_COLORS,&bits,0,0);
  if(hb&&bits){ GpRect rc={0,0,w,h}; BitmapData bd; if(GdipBitmapLockBits(bm,&rc,ImageLockModeRead,PixelFormat32bppPARGB,&bd)==Ok){ for(int y=0;y<h;y++) memcpy((BYTE*)bits+y*w*4,(BYTE*)bd.Scan0+y*bd.Stride,w*4); GdipBitmapUnlockBits(bm,&bd); } }
  GdipDisposeImage((GpImage*)bm); if(ow)*ow=w; if(oh)*oh=h; return hb;
}
/* ---- several entries at once: photos travel as files (chats build an album in pick order), texts are joined.
   Photos + text: the drop carries the photos and the text is pasted into the chat right after it
   (Telegram / WhatsApp put it into the caption, Discord / VK into the message box). ---- */
static HWND gDropPasteWnd; static int gDropPasteTry;
static HBITMAP pargb_hbitmap(GpBitmap* bm,int w,int h){
  void* bits=0; BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  HBITMAP hb=CreateDIBSection(0,&bi,DIB_RGB_COLORS,&bits,0,0);
  if(hb&&bits){ GpRect rc={0,0,w,h}; BitmapData bd; if(GdipBitmapLockBits(bm,&rc,ImageLockModeRead,PixelFormat32bppPARGB,&bd)==Ok){ for(int y=0;y<h;y++) memcpy((BYTE*)bits+(size_t)y*w*4,(BYTE*)bd.Scan0+(size_t)y*bd.Stride,(size_t)w*4); GdipBitmapUnlockBits(bm,&bd); } }
  return hb;
}
static HBITMAP drag_hbitmap_multi(const int* idx,int n,int ni,int nt,int* ow,int* oh){
  int w=240, h=ni?(nt?204:172):68; GpBitmap* bm=0; if(GdipCreateBitmapFromScan0(w,h,0,PixelFormat32bppPARGB,0,&bm)!=Ok||!bm) return 0;
  GpGraphics* g=0; GdipGetImageGraphicsContext((GpImage*)bm,&g); GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipSetTextRenderingHint(g,TextRenderingHintAntiAliasGridFit); GdipGraphicsClear(g,0);
  GpGraphics* sv=G; float sa=gA; int sg=gGlassActive; G=g; gA=1; gGlassActive=0;
  if(ni){ /* up to three photos fanned out like a stack, first pick on top */
    int sh[3], ns=0; for(int k=0;k<n&&ns<3;k++){ ClipItem* it=&gClip[idx[k]]; if(it->img&&(it->big||it->thumb)) sh[ns++]=idx[k]; }
    for(int s=ns-1;s>=0;s--){ ClipItem* it=&gClip[sh[s]]; GpBitmap* th=it->big?it->big:it->thumb; UINT tw=0,tht=0; GdipGetImageWidth((GpImage*)th,&tw); GdipGetImageHeight((GpImage*)th,&tht); if(!tw||!tht) continue;
      float k=fminf(196.0f/tw,124.0f/tht), iw=tw*k, ih=tht*k, fw=iw+8, fh=ih+8;
      float ang=s==0?0.0f:(s==1?-7.0f:7.0f), dx=s==0?0.0f:(s==1?-12.0f:12.0f), dy=s==0?0.0f:4.0f;
      GraphicsState st; GdipSaveGraphics(g,&st); GdipTranslateWorldTransform(g,w/2.0f+dx,80+dy,MatrixOrderPrepend); GdipRotateWorldTransform(g,ang,MatrixOrderPrepend);
      fill_rr(-fw/2,-fh/2+3,fw,fh,12,0x46000000); fill_rr(-fw/2,-fh/2,fw,fh,12,0xFA2C2C2E); image_rr(th,-iw/2,-ih/2,iw,ih,8); stroke_rr(-fw/2+0.5f,-fh/2+0.5f,fw-1,fh-1,12,0x40FFFFFF,1);
      GdipRestoreGraphics(g,st); } }
  if(nt){ int first=-1; for(int k=0;k<n;k++) if(!gClip[idx[k]].img&&gClip[idx[k]].t){ first=idx[k]; break; }
    float ty=ni?(float)h-52:14.0f, tw2=w-24.0f;
    fill_rr(12,ty+2,tw2,44,13,0x46000000); fill_rr(12,ty,tw2,44,13,0xFA2C2C2E); stroke_rr(12.5f,ty+0.5f,tw2-1,43,13,0x40FFFFFF,1);
    fill_rr(20,ty+9,26,26,8,C_BLUE); txt(L"T",20,ty+9,26,26,13,1,C_TXT,1,1,1);
    WCHAR pv[120]; int k=0; if(first>=0) for(const WCHAR* p=gClip[first].t;*p&&k<110;p++){ WCHAR c=*p; if(c=='\r') continue; if(c=='\n'||c=='\t') c=' '; pv[k++]=c; } pv[k]=0;
    txt(pv,54,ty,tw2-48-(nt>1?34:10),44,12,0,C_TXT,0,1,1);
    if(nt>1){ WCHAR c2[16]; _snwprintf(c2,16,L"+%d",nt-1); txt(c2,12+tw2-42,ty,34,44,12,1,C_TXT2,2,1,1); } }
  { WCHAR c[8]; _snwprintf(c,8,L"%d",n); float bx=w-20.0f, by=ni?16.0f:14.0f; circle(bx,by,12,C_BLUE); ring(bx,by,12,0xFFFFFFFF,2); txt(c,bx-12,by-12,24,24,12,1,C_TXT,1,1,1); }
  G=sv; gA=sa; gGlassActive=sg; GdipDeleteGraphics(g);
  HBITMAP hb=pargb_hbitmap(bm,w,h); GdipDisposeImage((GpImage*)bm); if(ow)*ow=w; if(oh)*oh=h; return hb;
}
static void drag_clip_multi(const int* idx,int n){
  int ni=0,nt=0; size_t flen=0,tlen=0;
  for(int k=0;k<n;k++){ ClipItem* it=&gClip[idx[k]]; if(it->img){ if(it->file){ ni++; flen+=wl(it->file)+1; } } else if(it->t){ nt++; tlen+=wl(it->t)+2; } }
  if(!ni&&!nt) return;
  IDataObject* dobj=0; if(FAILED(SHCreateDataObject(0,0,0,0,&BV_IID_IDataObject,(void**)&dobj))||!dobj) return;
  WCHAR* text=0;
  if(nt){ text=malloc((tlen+1)*2); if(text){ WCHAR* q=text; int first=1; for(int k=0;k<n;k++){ ClipItem* it=&gClip[idx[k]]; if(it->img||!it->t) continue; if(!first){ *q++='\r'; *q++='\n'; } first=0; int L=wl(it->t); memcpy(q,it->t,(size_t)L*2); q+=L; } *q=0; } }
  if(ni){ /* CF_HDROP with every photo, in pick order */
    HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE|GMEM_ZEROINIT,sizeof(DROPFILES)+(flen+1)*2);
    if(g){ BYTE* p=GlobalLock(g); DROPFILES df={sizeof(DROPFILES),{0,0},0,1}; memcpy(p,&df,sizeof df); WCHAR* q=(WCHAR*)(p+sizeof(DROPFILES));
      for(int k=0;k<n;k++){ ClipItem* it=&gClip[idx[k]]; if(!it->img||!it->file) continue; int L=wl(it->file); memcpy(q,it->file,(size_t)L*2); q+=L; *q++=0; } *q=0; GlobalUnlock(g);
      FORMATETC fe={CF_HDROP,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; if(FAILED(IDataObject_SetData(dobj,&fe,&sm,TRUE))) GlobalFree(g); } }
  else if(text){ int L=wl(text); HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,((size_t)L+1)*2);
    if(g){ WCHAR* p=GlobalLock(g); memcpy(p,text,((size_t)L+1)*2); GlobalUnlock(g); FORMATETC fe={CF_UNICODETEXT,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; if(FAILED(IDataObject_SetData(dobj,&fe,&sm,TRUE))) GlobalFree(g); } }
  int bw=0,bh=0; HBITMAP hb=drag_hbitmap_multi(idx,n,ni,nt,&bw,&bh);
  DropSrc src={&g_dsv,1}; IDragSourceHelper* hlp=0;
  if(hb&&SUCCEEDED(CoCreateInstance(&BV_CLSID_DragHelper,0,CLSCTX_INPROC_SERVER,&BV_IID_IDragSourceHelper,(void**)&hlp))&&hlp){
    SHDRAGIMAGE di; di.sizeDragImage.cx=bw; di.sizeDragImage.cy=bh; di.ptOffset.x=bw/2; di.ptOffset.y=bh-8; di.hbmpDragImage=hb; di.crColorKey=0xFFFFFFFF;
    if(FAILED(IDragSourceHelper_InitializeFromBitmap(hlp,&di,dobj))) DeleteObject(hb);
  } else if(hb) DeleteObject(hb);
  DWORD eff=0; HRESULT hr=DoDragDrop(dobj,(IDropSource*)&src,DROPEFFECT_COPY|DROPEFFECT_LINK,&eff);
  if(hlp) IDragSourceHelper_Release(hlp);
  IDataObject_Release(dobj);
  if(hr==DRAGDROP_S_DROP&&eff!=DROPEFFECT_NONE){
    if(ni&&text&&*text){ POINT p; GetCursorPos(&p); HWND t=WindowFromPoint(p); t=t?GetAncestor(t,GA_ROOT):0; WCHAR cn[64]=L""; if(t) GetClassNameW(t,cn,64);
      int shell=!wcscmp(cn,L"CabinetWClass")||!wcscmp(cn,L"ExploreWClass")||!wcscmp(cn,L"Progman")||!wcscmp(cn,L"WorkerW")||!wcscmp(cn,L"Shell_TrayWnd"); /* files dropped into a folder: no text to paste */
      if(t&&t!=gW&&!shell){ gIgnoreUntil=now()+1500; clip_set(text); gDropPasteWnd=t; gDropPasteTry=0; SetForegroundWindow(t); SetTimer(gW,21,450,0); } }
    clip_sel_none();
  }
  free(text);
}
/* timer 21: the chat has taken the photos and opened its caption / message box -> paste the text there */
static void drop_paste_tick(void){
  HWND fg=GetForegroundWindow(), r=fg?GetAncestor(fg,GA_ROOT):0; DWORD p1=0,p2=0;
  if(r) GetWindowThreadProcessId(r,&p1); if(gDropPasteWnd) GetWindowThreadProcessId(gDropPasteWnd,&p2);
  int busy=((GetAsyncKeyState(VK_CONTROL)|GetAsyncKeyState(VK_SHIFT)|GetAsyncKeyState(VK_MENU)|GetAsyncKeyState(VK_LWIN)|GetAsyncKeyState(VK_LBUTTON))&0x8000)!=0;
  if(!gDropPasteWnd) return;
  if(r&&r!=gW&&(r==gDropPasteWnd||(p1&&p1==p2))&&!busy){ gDropPasteWnd=0; combo(VK_CONTROL,0,'V'); return; }
  if(++gDropPasteTry<8){ SetTimer(gW,21,200,0); return; }
  gDropPasteWnd=0; toast(UI(23),0);
}
static void drag_clip_item(int i,int mx,int my){
  if(i<0||i>=gNClip) return; ClipItem* it=&gClip[i];
  if(it->sel&&clip_nsel()>1){ int idx[30]; int n=clip_sel_list(idx); drag_clip_multi(idx,n); return; } /* grabbed a picked entry: drag the whole pick */
  IDataObject* dobj=0; if(FAILED(SHCreateDataObject(0,0,0,0,&BV_IID_IDataObject,(void**)&dobj))||!dobj) return;
  HBITMAP hb=0; int bw=0,bh=0;
  if(it->img&&it->file){
    /* CF_HDROP of the PNG so it drops as a real file into chats */
    int nlen=wl(it->file); DROPFILES df={sizeof(DROPFILES),{0,0},0,1}; DWORD sz=sizeof(DROPFILES)+(nlen+2)*2; HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,sz);
    BYTE* p=GlobalLock(g); memcpy(p,&df,sizeof df); memcpy(p+sizeof(DROPFILES),it->file,nlen*2); *((WCHAR*)(p+sizeof(DROPFILES)+nlen*2))=0; *((WCHAR*)(p+sizeof(DROPFILES)+(nlen+1)*2))=0; GlobalUnlock(g);
    FORMATETC fe={CF_HDROP,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; IDataObject_SetData(dobj,&fe,&sm,TRUE);
    GpBitmap* b=0; if(GdipCreateBitmapFromFile(it->file,&b)==Ok&&b){ hb=drag_hbitmap_img(b,&bw,&bh); GdipDisposeImage((GpImage*)b); }
  } else if(it->t){
    int n=wl(it->t); HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,(n+1)*2); WCHAR* p=GlobalLock(g); memcpy(p,it->t,n*2); p[n]=0; GlobalUnlock(g);
    FORMATETC fe={CF_UNICODETEXT,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; IDataObject_SetData(dobj,&fe,&sm,TRUE);
    hb=drag_hbitmap_from_text(it->t,&bw,&bh);
  }
  DropSrc src={&g_dsv,1};
  IDragSourceHelper* hlp=0;
  if(hb&&SUCCEEDED(CoCreateInstance(&BV_CLSID_DragHelper,0,CLSCTX_INPROC_SERVER,&BV_IID_IDragSourceHelper,(void**)&hlp))&&hlp){
    SHDRAGIMAGE di; di.sizeDragImage.cx=bw; di.sizeDragImage.cy=bh; di.ptOffset.x=bw/2; di.ptOffset.y=bh-8; di.hbmpDragImage=hb; di.crColorKey=0xFFFFFFFF;
    if(FAILED(IDragSourceHelper_InitializeFromBitmap(hlp,&di,dobj))){ if(hb) DeleteObject(hb); }
  } else if(hb) DeleteObject(hb);
  DWORD eff=0; DoDragDrop(dobj,(IDropSource*)&src,DROPEFFECT_COPY|DROPEFFECT_LINK,&eff);
  if(hlp) IDragSourceHelper_Release(hlp);
  IDataObject_Release(dobj);
}

/* ---- search backend (Google suggest + DuckDuckGo lite results) ---- */
#include "music_json.h"
typedef struct { WCHAR* title; WCHAR* url; WCHAR* snip; } SRes;
static int gSearchMusic, gMusicState; /* 0 initial, 1 success (possibly empty), 2 error */
static WCHAR* gSug[8]; static int gNSug; static SRes gRes[8]; static int gNRes; static int gSrchLoading, gSugId, gResId; static WCHAR gResQuery[256];
typedef struct { int id; WCHAR q[256]; WCHAR* sug[8]; int nsug; SRes res[8]; int nres; int kind; int error; } SrchJob;
static void json_unescape(WCHAR* s){ WCHAR* d=s; for(WCHAR* p=s;*p;){ if(*p=='\\'&&p[1]){ p++; if(*p=='n')*d++='\n'; else if(*p=='t')*d++=' '; else if(*p=='u'){ int v=0; for(int i=0;i<4&&p[1];i++){ p++; WCHAR c=*p; v=v*16+((c>='0'&&c<='9')?c-'0':(c|32)-'a'+10);} *d++=(WCHAR)v; } else *d++=*p; p++; } else *d++=*p++; } *d=0; }
static void html_unescape(WCHAR* s){ struct{const WCHAR* e; WCHAR c;} T[]={{L"&amp;",'&'},{L"&lt;",'<'},{L"&gt;",'>'},{L"&quot;",'"'},{L"&#39;",'\''},{L"&#x27;",'\''},{L"&nbsp;",' '}};
  WCHAR* d=s; for(WCHAR* p=s;*p;){ int m=0; for(unsigned i=0;i<sizeof(T)/sizeof(T[0]);i++){ int l=wl(T[i].e); if(!wcsncmp(p,T[i].e,l)){ *d++=T[i].c; p+=l; m=1; break; } } if(!m)*d++=*p++; } *d=0; }
static WCHAR* strip_tags(const char* a,const char* b){ int n=(int)(b-a); char* t=malloc(n+1); memcpy(t,a,n); t[n]=0; WCHAR* w=from_u8(t); free(t); WCHAR* d=w; int depth=0; for(WCHAR* p=w;*p;p++){ if(*p=='<')depth++; else if(*p=='>'){ if(depth)depth--; } else if(!depth)*d++=*p; } *d=0; html_unescape(w); return w; }
static DWORD WINAPI suggest_thread(void* p){
  SrchJob* j=p; char* u=to_u8(j->q); char* e=url_encode(u); free(u);
  char* path=malloc(strlen(e)+80); sprintf(path,"/complete/search?client=firefox&hl=ru&q=%s",e); free(e);
  WCHAR wp[400]; _snwprintf(wp,400,L"%hs",path); free(path);
  char* r=http(L"suggestqueries.google.com",wp,0,0);
  if(r){ WCHAR* w=from_u8(r); free(r); WCHAR* br=wcschr(w,L'['); if(br) br=wcschr(br+1,L'['); /* second array = suggestions */
    if(br){ WCHAR* q=br+1; while(*q&&j->nsug<8){ if(*q=='\"'){ WCHAR* s=q+1; WCHAR* end=s; while(*end){ if(*end=='\\'&&end[1]) end+=2; else if(*end=='\"') break; else end++; } int n=(int)(end-s); WCHAR* it=wdn(s,n); json_unescape(it); j->sug[j->nsug++]=it; q=end+1; } else if(*q==']') break; else q++; } }
    free(w); }
  PostMessageW(gW,WM_SUGDONE,0,(LPARAM)j); return 0;
}
static WCHAR* ddg_url(const char* href,const char* he){
  int n=(int)(he-href); char* t=malloc(n+1); memcpy(t,href,n); t[n]=0; WCHAR* w=from_u8(t); free(t); html_unescape(w);
  WCHAR* uq=wcsstr(w,L"uddg=");
  if(uq){ uq+=5; WCHAR* amp=wcschr(uq,L'&'); if(amp)*amp=0; char* du=to_u8(uq); char* dec=malloc(strlen(du)+1); char* o=dec;
    for(char* s=du;*s;s++){ if(*s=='%'&&s[1]&&s[2]){ int hv=0; for(int k=0;k<2;k++){ s++; char c=*s; hv=hv*16+((c>='0'&&c<='9')?c-'0':(c|32)-'a'+10);} *o++=(char)hv; } else if(*s=='+')*o++=' '; else *o++=*s; }
    *o=0; free(du); WCHAR* dw=from_u8(dec); free(dec); free(w); return dw; }
  return w;
}
static void parse_ddg(SrchJob* j,char* r,const char* linkcls,const char* snipcls,const char* snipend){
  char* p2=r;
  while(j->nres<8){ char* a=strstr(p2,linkcls); if(!a) break; char* href=strstr(a,"href=\""); if(!href) break; href+=6; char* he=strchr(href,'\"'); if(!he) break;
    char* gt=strchr(he,'>'); if(!gt) break; char* close=strstr(gt,"</a>"); if(!close) break;
    if(strstr(href,"y.js?")||strstr(href,"ad_domain")){ p2=close+4; continue; }
    j->res[j->nres].url=ddg_url(href,he);
    j->res[j->nres].title=strip_tags(gt+1,close);
    WCHAR* snw=0; char* nx=strstr(close,linkcls); char* sn=strstr(close,snipcls);
    if(sn&&(!nx||sn<nx)){ char* s2=strchr(sn,'>'); char* se=s2?strstr(s2,snipend):0; if(s2&&se) snw=strip_tags(s2+1,se); }
    j->res[j->nres].snip=snw?snw:wd(L""); j->nres++; p2=close+4;
  }
}
static WCHAR* music_span(MJSpan s){
  if(!s.p||s.n>8192) return 0;
  char* z=malloc(s.n+1); if(!z) return 0; memcpy(z,s.p,s.n); z[s.n]=0;
  WCHAR* w=from_u8(z); free(z); if(w) json_unescape(w); return w;
}
static int music_safe_url(const WCHAR* u){
  return u&&(!wcsncmp(u,L"https://music.apple.com/",24)||!wcsncmp(u,L"https://itunes.apple.com/",25));
}
/* value of "key":"..." inside [a,end) with JSON escapes decoded; malloc'ed wide string or NULL */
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
static DWORD WINAPI music_thread(void* p){
  SrchJob* j=p; char* u=to_u8(j->q); char* e=u?url_encode(u):0; free(u);
  if(e){ size_t n=strlen(e)+100; WCHAR* path=calloc(n,sizeof(WCHAR));
    if(path){ _snwprintf(path,n,L"/search?term=%hs&media=music&entity=song&limit=8",e);
      char* r=http(L"itunes.apple.com",path,0,0); free(path);
      if(r){ MJTrack tracks[8]; int count=music_json_parse(r,strlen(r),tracks,8);
        if(count<0) j->error=1;
        else for(int i=0;i<count;i++){
          WCHAR* title=music_span(tracks[i].title),*artist=music_span(tracks[i].artist),*url=music_span(tracks[i].url);
          if(title&&*title&&artist&&*artist&&music_safe_url(url)){
            j->res[j->nres].title=title; j->res[j->nres].snip=artist; j->res[j->nres].url=url; j->nres++;
          }else {free(title);free(artist);free(url);}
        }
        free(r);
      }else j->error=1;
    }else j->error=1;
    if(!j->nres){ for(int i=0;i<j->nres;i++){} j->error=music_deezer(j,e)?0:1; }
    free(e);
  }else j->error=1;
  if(!PostMessageW(gW,WM_SRCHDONE,0,(LPARAM)j)){ for(int i=0;i<j->nres;i++){free(j->res[i].title);free(j->res[i].snip);free(j->res[i].url);}free(j); }
  return 0;
}
/* Bing results page (used when DuckDuckGo answers with its anti-bot page) */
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
static DWORD WINAPI results_thread(void* p){
  SrchJob* j=p; char* u=to_u8(j->q); char* e=url_encode(u); free(u);
  { WCHAR path[1200]; _snwprintf(path,1200,L"/html/?q=%hs&kl=%hs",e,gUiLang==1?"ru-ru":(gUiLang==2?"cn-zh":"us-en")); path[1199]=0; char* r=http(L"html.duckduckgo.com",path,0,0);
    if(r){ parse_ddg(j,r,"class=\"result__a\"","class=\"result__snippet\"","</a>"); free(r); } }
  if(!j->nres){ char* body=malloc(strlen(e)+16); sprintf(body,"q=%s",e); char* r=http(L"lite.duckduckgo.com",L"/lite/",body,0); free(body);
    if(r){ parse_ddg(j,r,"class=\"result-link\"","result-snippet","</td>"); free(r); } }
  if(!j->nres){ WCHAR path[1200]; _snwprintf(path,1200,L"/search?q=%hs&setlang=%hs",e,gUiLang==1?"ru":(gUiLang==2?"zh-hans":"en")); path[1199]=0; char* r=http(L"www.bing.com",path,0,0);
    if(r){ parse_bing(j,r); free(r); } }
  free(e);
  PostMessageW(gW,WM_SRCHDONE,0,(LPARAM)j); return 0;
}
static void srch_clear_sug(void){ for(int i=0;i<gNSug;i++) free(gSug[i]); gNSug=0; }
static void srch_clear_res(void){ for(int i=0;i<gNRes;i++){ free(gRes[i].title); free(gRes[i].url); free(gRes[i].snip); } gNRes=0; }
static void start_suggest(void){ if(gSearchMusic) return; srch_clear_sug(); if(!edSrch.n){ redraw(); return; } SrchJob* j=calloc(1,sizeof *j); j->id=++gSugId; memcpy(j->q,edSrch.b,(edSrch.n<255?edSrch.n:255)*2); HANDLE h=CreateThread(0,0,suggest_thread,j,0,0); if(h) CloseHandle(h); else free(j); }
static void start_results(const WCHAR* q){ srch_clear_res(); gSrchLoading=1; gMusicState=0; wcsncpy(gResQuery,q,255); gResQuery[255]=0;
  SrchJob* j=calloc(1,sizeof *j); if(!j){gSrchLoading=0;gMusicState=2;kick();return;}
  j->id=++gResId; j->kind=gSearchMusic; wcsncpy(j->q,q,255); j->q[255]=0;
  HANDLE h=CreateThread(0,0,gSearchMusic?music_thread:results_thread,j,0,0); if(h) CloseHandle(h); else { free(j); gSrchLoading=0; gMusicState=2; } kick(); }
static void music_open_youtube(const WCHAR* title,const WCHAR* artist){
  size_t n=wcslen(title)+wcslen(artist)+2; WCHAR* q=calloc(n,sizeof(WCHAR)); if(!q)return;
  _snwprintf(q,n,L"%ls %ls",artist,title); char* u=to_u8(q); free(q); if(!u)return; char* e=url_encode(u); free(u); if(!e)return;
  size_t m=strlen(e)+64; WCHAR* url=calloc(m,sizeof(WCHAR)); if(url){_snwprintf(url,m,L"https://music.youtube.com/search?q=%hs",e);
    if((INT_PTR)ShellExecuteW(0,L"open",url,0,0,SW_SHOW)<=32) toast(gUiLang==1?L"Не удалось открыть браузер":gUiLang==2?L"无法打开浏览器":L"Could not open browser",3);free(url);} free(e);
}
static void srch_open_browser(const WCHAR* q){ char* u=to_u8(q); char* e=url_encode(u); free(u); WCHAR url[600]; _snwprintf(url,600,L"https://www.google.com/search?q=%hs",e); url[599]=0; free(e); ShellExecuteW(0,L"open",url,0,0,SW_SHOW); }
