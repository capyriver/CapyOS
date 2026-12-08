/* ---------- screen recorder ----------
   capture: DXGI Desktop Duplication (GPU, near-zero cost) with GDI BitBlt fallback
   convert: multithreaded high-quality downscale + BGRA->NV12 (BT.709), cursor blended in NV12
   encode : Media Foundation H.264 (hardware MFT when available, High profile, VBR, 2 s GOP) + AAC, CFR timestamps */
#include <d3d11.h>
#include <dxgi1_2.h>
#include "conv.h"
static const GUID MY_CLSID_MMDevEnum={0xBCDE0395,0xE52F,0x467C,{0x8E,0x3D,0xC4,0x57,0x92,0x91,0x69,0x2E}};
static const GUID MY_IID_IMMDevEnum={0xA95664D2,0x9614,0x4F35,{0xA7,0x46,0xDE,0x8D,0xB6,0x36,0x17,0xE6}};
static const GUID MY_IID_IAudioClient={0x1CB9AD4C,0xDBFA,0x4C32,{0xB1,0x78,0xC2,0xF5,0x68,0xA7,0x03,0xB2}};
static const GUID MY_IID_IAudioCapture={0xC8ADBD64,0xE71E,0x48A0,{0xA4,0xDE,0x18,0x5C,0x39,0x5C,0xD3,0x17}};
static const GUID MY_FLOAT={0x00000003,0x0000,0x0010,{0x80,0x00,0x00,0xAA,0x00,0x38,0x9B,0x71}};
static const GUID MY_PCM={0x00000001,0x0000,0x0010,{0x80,0x00,0x00,0xAA,0x00,0x38,0x9B,0x71}};
static const GUID MY_IID_IDXGIFactory1={0x770aae78,0xf26f,0x4dba,{0xa8,0x29,0x25,0x3c,0x83,0xd1,0xb3,0x87}};
static const GUID MY_IID_IDXGIOutput1={0x00cddea8,0x939b,0x4b83,{0xa3,0x40,0xa6,0x85,0x22,0x66,0x66,0xcc}};
static const GUID MY_IID_ID3D11Texture2D={0x6f15aaf2,0xd208,0x4e89,{0x9a,0xb4,0x48,0x95,0x35,0xd3,0x4f,0x9c}};
static const GUID MY_MF_TRANSCODE_CONTAINERTYPE={0x150ff23f,0x4abc,0x478b,{0xac,0x4f,0xe1,0x91,0x6f,0xba,0x1c,0xca}};
static const GUID MY_MFTranscodeContainerType_MPEG4={0xdc6cd05d,0xb9d0,0x40ef,{0xbd,0x35,0xfa,0x62,0x2c,0x1a,0xb2,0x8a}};
static const GUID MY_MF_MT_MPEG2_PROFILE={0xad76a80b,0x2d5c,0x4e0b,{0xb3,0x75,0x64,0xe5,0x20,0x13,0x70,0x36}};
static const GUID MY_MF_MT_YUV_MATRIX={0x3e23d450,0x2c75,0x4d25,{0xa0,0x0e,0xb9,0x16,0x70,0xd1,0x23,0x27}};
static const GUID MY_MF_MT_VIDEO_NOMINAL_RANGE={0xc21b8ee5,0xb956,0x4071,{0x8d,0xaf,0x32,0x5e,0xdf,0x5c,0xab,0x11}};
static const GUID MY_MF_MT_VIDEO_PRIMARIES={0xdbfbe4d7,0x0740,0x4ee0,{0x81,0x92,0x85,0x0a,0xb0,0xe2,0x19,0x35}};
static const GUID MY_MF_MT_TRANSFER_FUNCTION={0x5fb0fce9,0xbe5c,0x4935,{0xa8,0x11,0xec,0x83,0x8f,0x8e,0xed,0x93}};
static const GUID MY_CODECAPI_RCMode={0x1c0608e9,0x370c,0x4710,{0x8a,0x58,0xcb,0x61,0x81,0xc4,0x24,0x23}};
static const GUID MY_CODECAPI_MeanBR={0xf7222374,0x2144,0x4815,{0xb5,0x50,0xa3,0x7f,0x8e,0x12,0xee,0x52}};
static const GUID MY_CODECAPI_GOP={0x95f31b26,0x95a4,0x41aa,{0x93,0x03,0x24,0x6a,0x7f,0xc6,0xee,0xf1}};

typedef struct { IMFSinkWriter* w; DWORD vs, as; int hasAudio; CRITICAL_SECTION cs; int ow,oh,fps; RECT src; WCHAR path[MAX_PATH]; int ok;
  IAudioClient* ac; IAudioCaptureClient* cc; int ach, afloat, abits; UINT32 sr; LONGLONG vframes; int dda; volatile LONG done; } Rec;
static Rec* gRec;

static LONGLONG rec_time(void){ /* 100ns, excluding pauses */
  LARGE_INTEGER q; QueryPerformanceCounter(&q);
  LONGLONG t=q.QuadPart-gRecStartQ-gRecPausedTotal; if(gRecPaused) t-=q.QuadPart-gRecPauseQ;
  return (LONGLONG)((double)t*10000000.0/gQpf.QuadPart);
}
static DWORD rec_secs(void){ return gRecOn?(DWORD)(rec_time()/10000000):0; }

static int audio_init(Rec* r){
  IMMDeviceEnumerator* en=0; IMMDevice* dev=0; WAVEFORMATEX* wf=0; int ok=0;
  if(FAILED(CoCreateInstance(&MY_CLSID_MMDevEnum,NULL,CLSCTX_ALL,&MY_IID_IMMDevEnum,(void**)&en))) return 0;
  if(SUCCEEDED(IMMDeviceEnumerator_GetDefaultAudioEndpoint(en,eRender,eConsole,&dev))&&
     SUCCEEDED(IMMDevice_Activate(dev,&MY_IID_IAudioClient,CLSCTX_ALL,NULL,(void**)&r->ac))&&
     SUCCEEDED(IAudioClient_GetMixFormat(r->ac,&wf))){
    r->ach=wf->nChannels; r->sr=wf->nSamplesPerSec; r->abits=wf->wBitsPerSample;
    if(wf->wFormatTag==WAVE_FORMAT_IEEE_FLOAT) r->afloat=1;
    else if(wf->wFormatTag==WAVE_FORMAT_EXTENSIBLE){ WAVEFORMATEXTENSIBLE* x=(WAVEFORMATEXTENSIBLE*)wf; r->afloat=IsEqualGUID(&x->SubFormat,&MY_FLOAT); if(!r->afloat&&!IsEqualGUID(&x->SubFormat,&MY_PCM)) r->abits=0; }
    if((r->sr==48000||r->sr==44100)&&((r->afloat&&r->abits==32)||(!r->afloat&&r->abits==16))&&r->ach>=1&&
       SUCCEEDED(IAudioClient_Initialize(r->ac,AUDCLNT_SHAREMODE_SHARED,AUDCLNT_STREAMFLAGS_LOOPBACK,10000000,0,wf,NULL))&&
       SUCCEEDED(IAudioClient_GetService(r->ac,&MY_IID_IAudioCapture,(void**)&r->cc))) ok=1;
  }
  if(wf) CoTaskMemFree(wf); if(dev) IMMDevice_Release(dev); if(en) IMMDeviceEnumerator_Release(en);
  if(!ok){ if(r->cc){IAudioCaptureClient_Release(r->cc); r->cc=0;} if(r->ac){IAudioClient_Release(r->ac); r->ac=0;} }
  return ok;
}
static IMFMediaType* mk_type(const GUID* major,const GUID* sub){ IMFMediaType* t=0; MFCreateMediaType(&t); IMFMediaType_SetGUID(t,&MF_MT_MAJOR_TYPE,major); IMFMediaType_SetGUID(t,&MF_MT_SUBTYPE,sub); return t; }
static void set_709(IMFMediaType* t){ IMFMediaType_SetUINT32(t,&MY_MF_MT_YUV_MATRIX,1); IMFMediaType_SetUINT32(t,&MY_MF_MT_VIDEO_NOMINAL_RANGE,2); IMFMediaType_SetUINT32(t,&MY_MF_MT_VIDEO_PRIMARIES,2); IMFMediaType_SetUINT32(t,&MY_MF_MT_TRANSFER_FUNCTION,5); }
/* lvl 0: High profile + BT.709 tags + VBR/GOP encoder params; 1: without encoder params; 2: plain; 3: plain software encoder */
static int writer_init(Rec* r,int br,int lvl){
  IMFAttributes* at=0; MFCreateAttributes(&at,2);
  IMFAttributes_SetUINT32(at,&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,lvl<3);
  IMFAttributes_SetGUID(at,&MY_MF_TRANSCODE_CONTAINERTYPE,&MY_MFTranscodeContainerType_MPEG4);
  HRESULT hr=MFCreateSinkWriterFromURL(r->path,NULL,at,&r->w); IMFAttributes_Release(at);
  if(FAILED(hr)){ r->w=0; return 0; }
  UINT64 fs=((UINT64)r->ow<<32)|(UINT32)r->oh, fr=((UINT64)r->fps<<32)|1, par=((UINT64)1<<32)|1;
  IMFMediaType* o=mk_type(&MFMediaType_Video,&MFVideoFormat_H264);
  IMFMediaType_SetUINT32(o,&MF_MT_AVG_BITRATE,br); IMFMediaType_SetUINT32(o,&MF_MT_INTERLACE_MODE,MFVideoInterlace_Progressive);
  IMFMediaType_SetUINT64(o,&MF_MT_FRAME_SIZE,fs); IMFMediaType_SetUINT64(o,&MF_MT_FRAME_RATE,fr); IMFMediaType_SetUINT64(o,&MF_MT_PIXEL_ASPECT_RATIO,par);
  if(lvl<2){ IMFMediaType_SetUINT32(o,&MY_MF_MT_MPEG2_PROFILE,100); set_709(o); }
  hr=IMFSinkWriter_AddStream(r->w,(IMFMediaType*)o,&r->vs); IMFMediaType_Release(o); if(FAILED(hr)) return 0;
  IMFMediaType* in=mk_type(&MFMediaType_Video,&MFVideoFormat_NV12);
  IMFMediaType_SetUINT32(in,&MF_MT_INTERLACE_MODE,MFVideoInterlace_Progressive);
  IMFMediaType_SetUINT64(in,&MF_MT_FRAME_SIZE,fs); IMFMediaType_SetUINT64(in,&MF_MT_FRAME_RATE,fr); IMFMediaType_SetUINT64(in,&MF_MT_PIXEL_ASPECT_RATIO,par);
  IMFMediaType_SetUINT32(in,&MF_MT_DEFAULT_STRIDE,(UINT32)r->ow); IMFMediaType_SetUINT32(in,&MF_MT_ALL_SAMPLES_INDEPENDENT,TRUE);
  if(lvl<2) set_709(in);
  IMFAttributes* ep=0;
  if(lvl==0){ MFCreateAttributes(&ep,3); IMFAttributes_SetUINT32(ep,&MY_CODECAPI_RCMode,2); /* unconstrained VBR: static screens cost few bits */ IMFAttributes_SetUINT32(ep,&MY_CODECAPI_MeanBR,(UINT32)br); IMFAttributes_SetUINT32(ep,&MY_CODECAPI_GOP,(UINT32)(r->fps*2)); }
  hr=IMFSinkWriter_SetInputMediaType(r->w,r->vs,in,ep); IMFMediaType_Release(in); if(ep) IMFAttributes_Release(ep); if(FAILED(hr)) return 0;
  if(r->cc){
    IMFMediaType* ao=mk_type(&MFMediaType_Audio,&MFAudioFormat_AAC);
    IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_BITS_PER_SAMPLE,16); IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_SAMPLES_PER_SECOND,r->sr);
    IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_NUM_CHANNELS,2); IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_AVG_BYTES_PER_SECOND,24000);
    IMFMediaType* ai=mk_type(&MFMediaType_Audio,&MFAudioFormat_PCM);
    IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_BITS_PER_SAMPLE,16); IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_SAMPLES_PER_SECOND,r->sr);
    IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_NUM_CHANNELS,2); IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_BLOCK_ALIGNMENT,4); IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_AVG_BYTES_PER_SECOND,r->sr*4);
    if(SUCCEEDED(IMFSinkWriter_AddStream(r->w,ao,&r->as))&&SUCCEEDED(IMFSinkWriter_SetInputMediaType(r->w,r->as,ai,NULL))) r->hasAudio=1;
    IMFMediaType_Release(ao); IMFMediaType_Release(ai);
  }
  return SUCCEEDED(IMFSinkWriter_BeginWriting(r->w));
}
static void write_sample(Rec* r,DWORD stream,const BYTE* data,DWORD len,LONGLONG t,LONGLONG dur){
  IMFMediaBuffer* b=0; IMFSample* s=0; BYTE* p=0;
  if(FAILED(MFCreateMemoryBuffer(len,&b))) return;
  if(SUCCEEDED(IMFMediaBuffer_Lock(b,&p,NULL,NULL))){ memcpy(p,data,len); IMFMediaBuffer_Unlock(b); }
  IMFMediaBuffer_SetCurrentLength(b,len);
  if(SUCCEEDED(MFCreateSample(&s))){ IMFSample_AddBuffer(s,b); IMFSample_SetSampleTime(s,t); IMFSample_SetSampleDuration(s,dur);
    EnterCriticalSection(&r->cs); IMFSinkWriter_WriteSample(r->w,stream,s); LeaveCriticalSection(&r->cs); IMFSample_Release(s); }
  IMFMediaBuffer_Release(b);
}
static int write_vbuf(Rec* r,IMFMediaBuffer* b,LONGLONG t,LONGLONG dur){
  IMFSample* s=0; HRESULT hr=E_FAIL;
  if(SUCCEEDED(MFCreateSample(&s))){ IMFSample_AddBuffer(s,b); IMFSample_SetSampleTime(s,t); IMFSample_SetSampleDuration(s,dur);
    EnterCriticalSection(&r->cs); hr=IMFSinkWriter_WriteSample(r->w,r->vs,s); LeaveCriticalSection(&r->cs); IMFSample_Release(s); }
  if(SUCCEEDED(hr)) r->vframes++;
  return SUCCEEDED(hr);
}

/* ---- DXGI desktop duplication ---- */
typedef struct { ID3D11Device* dev; ID3D11DeviceContext* ctx; IDXGIOutputDuplication* dup; ID3D11Texture2D* stage; int w,h, have, dirty; } Dda;
static void dda_free(Dda* d){
  if(d->stage) ID3D11Texture2D_Release(d->stage); if(d->dup) IDXGIOutputDuplication_Release(d->dup);
  if(d->ctx) ID3D11DeviceContext_Release(d->ctx); if(d->dev) ID3D11Device_Release(d->dev); memset(d,0,sizeof *d);
}
static int dda_init(Dda* d,RECT mon){
  memset(d,0,sizeof *d);
  IDXGIFactory1* f=0; if(FAILED(CreateDXGIFactory1(&MY_IID_IDXGIFactory1,(void**)&f))||!f) return 0;
  IDXGIAdapter1* ad=0; IDXGIOutput* out=0; int found=0;
  for(UINT i=0;!found&&IDXGIFactory1_EnumAdapters1(f,i,&ad)!=DXGI_ERROR_NOT_FOUND;i++){
    for(UINT k=0;IDXGIAdapter1_EnumOutputs(ad,k,&out)!=DXGI_ERROR_NOT_FOUND;k++){
      DXGI_OUTPUT_DESC od; memset(&od,0,sizeof od); IDXGIOutput_GetDesc(out,&od);
      if(od.AttachedToDesktop&&od.DesktopCoordinates.left==mon.left&&od.DesktopCoordinates.top==mon.top&&od.DesktopCoordinates.right==mon.right&&od.DesktopCoordinates.bottom==mon.bottom
         &&(od.Rotation==DXGI_MODE_ROTATION_IDENTITY||od.Rotation==DXGI_MODE_ROTATION_UNSPECIFIED)){ found=1; break; }
      IDXGIOutput_Release(out); out=0;
    }
    if(!found){ IDXGIAdapter1_Release(ad); ad=0; }
  }
  IDXGIFactory1_Release(f);
  if(!found) return 0;
  D3D_FEATURE_LEVEL fl[4]={D3D_FEATURE_LEVEL_11_0,D3D_FEATURE_LEVEL_10_1,D3D_FEATURE_LEVEL_10_0,D3D_FEATURE_LEVEL_9_3}, got;
  HRESULT hr=D3D11CreateDevice((IDXGIAdapter*)ad,D3D_DRIVER_TYPE_UNKNOWN,NULL,D3D11_CREATE_DEVICE_BGRA_SUPPORT,fl,4,D3D11_SDK_VERSION,&d->dev,&got,&d->ctx);
  IDXGIAdapter1_Release(ad);
  if(FAILED(hr)||!d->dev){ IDXGIOutput_Release(out); dda_free(d); return 0; }
  IDXGIOutput1* o1=0; hr=IDXGIOutput_QueryInterface(out,&MY_IID_IDXGIOutput1,(void**)&o1); IDXGIOutput_Release(out);
  if(FAILED(hr)||!o1){ dda_free(d); return 0; }
  hr=IDXGIOutput1_DuplicateOutput(o1,(IUnknown*)d->dev,&d->dup); IDXGIOutput1_Release(o1);
  if(FAILED(hr)||!d->dup){ d->dup=0; dda_free(d); return 0; }
  DXGI_OUTDUPL_DESC dd; memset(&dd,0,sizeof dd); IDXGIOutputDuplication_GetDesc(d->dup,&dd);
  d->w=(int)dd.ModeDesc.Width; d->h=(int)dd.ModeDesc.Height;
  if(d->w!=mon.right-mon.left||d->h!=mon.bottom-mon.top){ dda_free(d); return 0; }
  D3D11_TEXTURE2D_DESC td; memset(&td,0,sizeof td); td.Width=d->w; td.Height=d->h; td.MipLevels=1; td.ArraySize=1; td.Format=DXGI_FORMAT_B8G8R8A8_UNORM;
  td.SampleDesc.Count=1; td.Usage=D3D11_USAGE_STAGING; td.CPUAccessFlags=D3D11_CPU_ACCESS_READ;
  if(FAILED(ID3D11Device_CreateTexture2D(d->dev,&td,NULL,&d->stage))||!d->stage){ d->stage=0; dda_free(d); return 0; }
  return 1;
}
/* 1: new desktop image copied into stage, 0: nothing new, -1: duplication lost */
static int dda_grab(Dda* d,UINT timeout){
  DXGI_OUTDUPL_FRAME_INFO fi; IDXGIResource* res=0; memset(&fi,0,sizeof fi);
  HRESULT hr=IDXGIOutputDuplication_AcquireNextFrame(d->dup,timeout,&fi,&res);
  if(hr==DXGI_ERROR_WAIT_TIMEOUT) return 0;
  if(FAILED(hr)) return -1;
  int got=0;
  if(res&&(fi.LastPresentTime.QuadPart!=0||fi.AccumulatedFrames>0||!d->have)){
    ID3D11Texture2D* tex=0;
    if(SUCCEEDED(IDXGIResource_QueryInterface(res,&MY_IID_ID3D11Texture2D,(void**)&tex))&&tex){ ID3D11DeviceContext_CopyResource(d->ctx,(ID3D11Resource*)d->stage,(ID3D11Resource*)tex); ID3D11Texture2D_Release(tex); got=1; d->have=1; d->dirty=1; }
  }
  if(res) IDXGIResource_Release(res);
  IDXGIOutputDuplication_ReleaseFrame(d->dup);
  return got;
}

/* ---- conversion worker pool ---- */
typedef struct { HANDLE go, done, th; Conv* c; int stage, idx, n; volatile LONG quit; } CWk;
static DWORD WINAPI conv_worker(void* p){ CWk* w=p; for(;;){ WaitForSingleObject(w->go,INFINITE); if(w->quit) break; conv_part(w->c,w->stage,w->idx,w->n); SetEvent(w->done); } return 0; }
static void conv_run(Conv* c,CWk* wk,int nw,int stage){
  int n=nw+1;
  for(int i=0;i<nw;i++){ wk[i].c=c; wk[i].stage=stage; wk[i].idx=i+1; wk[i].n=n; SetEvent(wk[i].go); }
  conv_part(c,stage,0,n);
  for(int i=0;i<nw;i++) WaitForSingleObject(wk[i].done,INFINITE);
}
static void conv_frame(Conv* c,CWk* wk,int nw,const BYTE* src,int pitch,BYTE* dst){
  c->src=src; c->sp=pitch; c->dst=dst;
  if(c->f>1) conv_run(c,wk,nw,0);
  conv_run(c,wk,nw,1);
}

/* ---- cursor: rendered once per shape on black & white to recover alpha (+ invert mask for XOR cursors) ---- */
typedef struct { HCURSOR hc; CurImg im; } CurCache;
static void cur_free(CurCache* cc){ free(cc->im.px); free(cc->im.inv); memset(cc,0,sizeof *cc); }
static void cur_make(CurCache* cc,HCURSOR hc,float k){
  cur_free(cc); cc->hc=hc;
  ICONINFO ii; if(!GetIconInfo(hc,&ii)) return;
  BITMAP bm; int bw=32,bh=32;
  if(ii.hbmColor&&GetObject(ii.hbmColor,sizeof bm,&bm)){ bw=bm.bmWidth; bh=bm.bmHeight; }
  else if(ii.hbmMask&&GetObject(ii.hbmMask,sizeof bm,&bm)){ bw=bm.bmWidth; bh=bm.bmHeight/2; }
  int hx=(int)ii.xHotspot, hy=(int)ii.yHotspot;
  if(ii.hbmColor) DeleteObject(ii.hbmColor); if(ii.hbmMask) DeleteObject(ii.hbmMask);
  int w=(int)(bw*k+0.5f), h=(int)(bh*k+0.5f); if(w<4) w=4; if(h<4) h=4; if(w>256) w=256; if(h>256) h=256;
  HDC sdc=GetDC(0); HDC m=CreateCompatibleDC(sdc); ReleaseDC(0,sdc);
  BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  void* pb=0; void* pw=0; HBITMAP b1=CreateDIBSection(m,&bi,DIB_RGB_COLORS,&pb,0,0), b2=CreateDIBSection(m,&bi,DIB_RGB_COLORS,&pw,0,0);
  if(b1&&b2&&pb&&pw){
    memset(pb,0,(size_t)w*h*4); memset(pw,255,(size_t)w*h*4);
    HGDIOBJ o=SelectObject(m,b1); DrawIconEx(m,0,0,hc,w,h,0,NULL,DI_NORMAL); GdiFlush();
    SelectObject(m,b2); DrawIconEx(m,0,0,hc,w,h,0,NULL,DI_NORMAL); GdiFlush(); SelectObject(m,o);
    cc->im.px=malloc((size_t)w*h*4); cc->im.inv=calloc((size_t)w*h,1);
    const BYTE* B=pb; const BYTE* W=pw; int any=0;
    for(int i=0;i<w*h;i++){
      int db=(W[i*4+0]-B[i*4+0]), dg=(W[i*4+1]-B[i*4+1]), dr=(W[i*4+2]-B[i*4+2]);
      int a=255-(db+dg+dr)/3; BYTE* q=cc->im.px+i*4;
      if(B[i*4+1]>200&&W[i*4+1]<55){ cc->im.inv[i]=1; q[0]=q[1]=q[2]=q[3]=0; any=1; continue; }
      if(a<=0){ q[0]=q[1]=q[2]=q[3]=0; continue; }
      if(a>255) a=255; any=1;
      q[0]=B[i*4+0]; q[1]=B[i*4+1]; q[2]=B[i*4+2]; q[3]=(BYTE)a;
      if(q[0]>a) q[0]=(BYTE)a; if(q[1]>a) q[1]=(BYTE)a; if(q[2]>a) q[2]=(BYTE)a;
    }
    if(!any){ free(cc->im.px); free(cc->im.inv); cc->im.px=0; cc->im.inv=0; }
    cc->im.w=w; cc->im.h=h; cc->im.hx=(int)(hx*k+0.5f); cc->im.hy=(int)(hy*k+0.5f);
  }
  if(b1) DeleteObject(b1); if(b2) DeleteObject(b2); DeleteDC(m);
}

static DWORD WINAPI video_thread(void* p){
  Rec* r=p; int sw=r->src.right-r->src.left, sh=r->src.bottom-r->src.top;
  SetThreadPriority(GetCurrentThread(),THREAD_PRIORITY_ABOVE_NORMAL);
  Dda dd; int useDda=dda_init(&dd,r->src); r->dda=useDda;
  HDC sdc=0, mdc=0; HBITMAP dib=0; HGDIOBJ old=0; void* gbits=0;
  Conv cv; if(!conv_init(&cv,sw,sh,r->ow,r->oh)){ conv_free(&cv); if(useDda) dda_free(&dd); gRecOn=0; return 0; }
  SYSTEM_INFO si; GetSystemInfo(&si); int nth=(int)si.dwNumberOfProcessors-1; if(nth>4) nth=4; if(nth<1) nth=1; int nw=nth-1;
  CWk wk[4]; memset(wk,0,sizeof wk);
  for(int i=0;i<nw;i++){ wk[i].go=CreateEventW(0,FALSE,FALSE,0); wk[i].done=CreateEventW(0,FALSE,FALSE,0); wk[i].th=CreateThread(0,0,conv_worker,&wk[i],0,0); if(wk[i].th) SetThreadPriority(wk[i].th,THREAD_PRIORITY_ABOVE_NORMAL); else { nw=i; break; } }
  LONGLONG fd=10000000/r->fps; DWORD len=(DWORD)r->ow*r->oh*3/2;
  BYTE* clean=malloc(len); int cleanOk=0;
  IMFMediaBuffer* last=0; int lastCur=0, lastX=0, lastY=0; HCURSOR lastHc=0; int changed=1;
  CurCache cc; memset(&cc,0,sizeof cc); float k=(float)r->ow/sw;
  LONGLONG frame=0; DWORD ddaRetry=GetTickCount();
  timeBeginPeriod(1);
  while(gRecOn&&clean){
    if(gRecPaused){ if(useDda) dda_grab(&dd,10); else Sleep(10); continue; }
    LONGLONG t=rec_time(), want=frame*fd;
    if(t<want){
      LONGLONG ms=(want-t)/10000;
      if(useDda&&ms>=2){ int g=dda_grab(&dd,(UINT)(ms-1)); if(g<0){ dda_free(&dd); useDda=dda_init(&dd,r->src); } }
      else if(ms>=2) Sleep((DWORD)(ms-1)); else Sleep(0);
      continue;
    }
    if(t>want+fd*4){ frame=t/fd; want=frame*fd; } /* far behind (system stall): skip ahead */
    /* 1. desktop image -> clean NV12 (only when it changed) */
    if(!useDda&&r->dda&&GetTickCount()-ddaRetry>2000){ ddaRetry=GetTickCount(); useDda=dda_init(&dd,r->src); }
    if(useDda){
      int g=dda_grab(&dd,0); if(g<0){ dda_free(&dd); useDda=dda_init(&dd,r->src); if(useDda) dda_grab(&dd,50); }
      if(useDda&&dd.have&&dd.dirty){
        D3D11_MAPPED_SUBRESOURCE mp; memset(&mp,0,sizeof mp);
        if(SUCCEEDED(ID3D11DeviceContext_Map(dd.ctx,(ID3D11Resource*)dd.stage,0,D3D11_MAP_READ,0,&mp))&&mp.pData){ conv_frame(&cv,wk,nw,(const BYTE*)mp.pData,(int)mp.RowPitch,clean); ID3D11DeviceContext_Unmap(dd.ctx,(ID3D11Resource*)dd.stage,0); cleanOk=1; changed=1; dd.dirty=0; }
      }
    }
    if(!useDda||!dd.have){
      if(!mdc){ sdc=GetDC(NULL); mdc=CreateCompatibleDC(sdc);
        BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=sw; bi.bmiHeader.biHeight=-sh; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
        dib=CreateDIBSection(mdc,&bi,DIB_RGB_COLORS,&gbits,0,0); old=SelectObject(mdc,dib); }
      if(gbits){ BitBlt(mdc,0,0,sw,sh,sdc,r->src.left,r->src.top,SRCCOPY); GdiFlush(); conv_frame(&cv,wk,nw,(const BYTE*)gbits,sw*4,clean); cleanOk=1; changed=1; }
    }
    if(!cleanOk){ frame++; continue; }
    /* 2. cursor */
    int curOn=0, cx=0, cy=0; HCURSOR hc=0;
    if(optRecCursor){ CURSORINFO ci={sizeof ci}; if(GetCursorInfo(&ci)&&(ci.flags&CURSOR_SHOWING)&&ci.hCursor){ hc=ci.hCursor; if(hc!=cc.hc) cur_make(&cc,hc,k);
        if(cc.im.px){ curOn=1; cx=(int)((ci.ptScreenPos.x-r->src.left)*k+0.5f)-cc.im.hx; cy=(int)((ci.ptScreenPos.y-r->src.top)*k+0.5f)-cc.im.hy; } } }
    /* 3. sample: reuse the previous buffer when nothing changed (static screen costs ~nothing) */
    IMFMediaBuffer* b=0;
    if(!changed&&last&&curOn==lastCur&&(!curOn||(cx==lastX&&cy==lastY&&hc==lastHc))){ b=last; IMFMediaBuffer_AddRef(b); }
    else if(SUCCEEDED(MFCreateMemoryBuffer(len,&b))){ BYTE* q=0; if(SUCCEEDED(IMFMediaBuffer_Lock(b,&q,NULL,NULL))){ memcpy(q,clean,len); if(curOn) nv12_blend(q,r->ow,r->oh,&cc.im,cx,cy); IMFMediaBuffer_Unlock(b); } IMFMediaBuffer_SetCurrentLength(b,len);
      if(last) IMFMediaBuffer_Release(last); last=b; IMFMediaBuffer_AddRef(last); }
    else b=0;
    changed=0; lastCur=curOn; lastX=cx; lastY=cy; lastHc=hc;
    if(b){ write_vbuf(r,b,want,fd); IMFMediaBuffer_Release(b); }
    frame++;
  }
  timeEndPeriod(1);
  for(int i=0;i<nw;i++){ wk[i].quit=1; SetEvent(wk[i].go); }
  for(int i=0;i<nw;i++){ if(wk[i].th){ WaitForSingleObject(wk[i].th,2000); CloseHandle(wk[i].th); } CloseHandle(wk[i].go); CloseHandle(wk[i].done); }
  if(last) IMFMediaBuffer_Release(last);
  cur_free(&cc); free(clean); conv_free(&cv);
  if(mdc){ SelectObject(mdc,old); DeleteObject(dib); DeleteDC(mdc); ReleaseDC(NULL,sdc); }
  if(useDda) dda_free(&dd);
  return 0;
}
static DWORD WINAPI rec_thread(void* p){
  Rec* r=p; CoInitializeEx(NULL,COINIT_MULTITHREADED); MFStartup(MF_VERSION,MFSTARTUP_FULL);
  if(optRecAudio) audio_init(r);
  int ok=0;
  for(int lvl=0;lvl<4&&!ok;lvl++){
    ok=writer_init(r,RQ[gRecQ].br,lvl);
    if(!ok){ if(r->w){ IMFSinkWriter_Release(r->w); r->w=0; } DeleteFileW(r->path); r->hasAudio=0; }
  }
  if(!ok&&r->cc){ /* retry without audio */ IAudioCaptureClient_Release(r->cc); r->cc=0; for(int lvl=0;lvl<4&&!ok;lvl++){ ok=writer_init(r,RQ[gRecQ].br,lvl); if(!ok){ if(r->w){ IMFSinkWriter_Release(r->w); r->w=0; } DeleteFileW(r->path); } } }
  if(!ok){ if(r->w){ IMFSinkWriter_Release(r->w); r->w=0; } DeleteFileW(r->path); gRecOn=0; r->ok=0; if(r->cc){IAudioCaptureClient_Release(r->cc); r->cc=0;} if(r->ac){IAudioClient_Release(r->ac); r->ac=0;} MFShutdown(); CoUninitialize(); InterlockedExchange(&r->done,1); PostMessageW(gW,WM_RECDONE,0,(LPARAM)r); return 0; }
  LARGE_INTEGER q; QueryPerformanceCounter(&q); gRecStartQ=q.QuadPart; gRecPausedTotal=0;
  HANDLE vt=CreateThread(0,0,video_thread,r,0,0);
  if(r->hasAudio) IAudioClient_Start(r->ac);
  UINT64 written=0; short* buf=malloc(r->sr*4*2+16);
  while(gRecOn){
    Sleep(10);
    if(!r->hasAudio) continue;
    UINT32 pk=0; int n=0; int maxn=r->sr;
    while(SUCCEEDED(IAudioCaptureClient_GetNextPacketSize(r->cc,&pk))&&pk>0){
      BYTE* d; UINT32 nf; DWORD fl;
      if(FAILED(IAudioCaptureClient_GetBuffer(r->cc,&d,&nf,&fl,NULL,NULL))) break;
      if(!gRecPaused){ for(UINT32 i=0;i<nf&&n<maxn;i++,n++){ for(int c=0;c<2;c++){ int ch=c<r->ach?c:0; float v;
            if(fl&AUDCLNT_BUFFERFLAGS_SILENT) v=0; else if(r->afloat) v=((float*)d)[i*r->ach+ch]; else v=((short*)d)[i*r->ach+ch]/32768.0f;
            if(v>1)v=1; if(v<-1)v=-1; buf[n*2+c]=(short)(v*32767); } } }
      IAudioCaptureClient_ReleaseBuffer(r->cc,nf);
    }
    if(gRecPaused) continue;
    UINT64 expect=(UINT64)(rec_time()*(double)r->sr/10000000.0);
    if(expect>written+n+r->sr/20){ int g=(int)(expect-written-n-r->sr/50); if(g>maxn) g=maxn; short* z=calloc(g,4); LONGLONG zt=(LONGLONG)(written*10000000.0/r->sr), zd=(LONGLONG)(g*10000000.0/r->sr); write_sample(r,r->as,(BYTE*)z,g*4,zt,zd); free(z); written+=g; }
    if(n>0){ LONGLONG t=(LONGLONG)(written*10000000.0/r->sr), dur=(LONGLONG)(n*10000000.0/r->sr); write_sample(r,r->as,(BYTE*)buf,n*4,t,dur); written+=n; }
  }
  if(vt){ WaitForSingleObject(vt,INFINITE); CloseHandle(vt); }
  if(r->hasAudio) IAudioClient_Stop(r->ac);
  free(buf);
  EnterCriticalSection(&r->cs); r->ok=r->vframes>0&&SUCCEEDED(IMFSinkWriter_Finalize(r->w)); LeaveCriticalSection(&r->cs);
  IMFSinkWriter_Release(r->w); r->w=0;
  if(!r->vframes) DeleteFileW(r->path);
  if(r->cc) IAudioCaptureClient_Release(r->cc); if(r->ac) IAudioClient_Release(r->ac);
  MFShutdown(); CoUninitialize();
  InterlockedExchange(&r->done,1);
  PostMessageW(gW,WM_RECDONE,0,(LPARAM)r); return 0;
}
static void rec_start(void){
  if(gRecOn||gRecBusy) return;
  rec_dir();
  Rec* r=calloc(1,sizeof *r); InitializeCriticalSection(&r->cs);
  MONITORINFO mi={sizeof mi}; POINT c={(LONG)(gMon.left+gMon.right)/2,(LONG)(gMon.top+gMon.bottom)/2}; GetMonitorInfoW(MonitorFromPoint(c,MONITOR_DEFAULTTOPRIMARY),&mi);
  r->src=mi.rcMonitor; int sw=r->src.right-r->src.left, sh=r->src.bottom-r->src.top;
  int th=RQ[gRecQ].h; if(!th||th>sh) th=sh;
  r->oh=th&~1; r->ow=((int)((double)sw*th/sh+0.5))&~3; if(r->ow>sw) r->ow=sw&~3; r->fps=RQ[gRecQ].fps;
  SYSTEMTIME st; GetLocalTime(&st);
  _snwprintf(r->path,MAX_PATH,L"%ls\\NotchVideo_%04d-%02d-%02d_%02d-%02d-%02d.mp4",gRecDir,st.wYear,st.wMonth,st.wDay,st.wHour,st.wMinute,st.wSecond);
  gRec=r; gRecOn=1; gRecPaused=0; gRecBusy=1;
  SetWindowDisplayAffinity(gW,optHideCap?0x11:0);
  ShutdownBlockReasonCreate(gW,UI(24));
  HANDLE h=CreateThread(0,0,rec_thread,r,0,0); if(h) CloseHandle(h);
  toast(UI(25),4);
}
static void rec_pause(void){
  if(!gRecOn) return; LARGE_INTEGER q; QueryPerformanceCounter(&q);
  if(gRecPaused){ gRecPausedTotal+=q.QuadPart-gRecPauseQ; gRecPaused=0; toast(UI(26),4); }
  else { gRecPauseQ=q.QuadPart; gRecPaused=1; toast(UI(27),4); }
}
static void rec_stop(void){ if(!gRecOn) return; if(gRecPaused){ LARGE_INTEGER q; QueryPerformanceCounter(&q); gRecPausedTotal+=q.QuadPart-gRecPauseQ; gRecPaused=0; } gRecOn=0; toast(UI(28),4); }
/* block until the current recording is finalized (exit / shutdown) so the MP4 is always playable */
static void rec_wait_saved(DWORD maxMs){
  DWORD t0=GetTickCount();
  while(gRecBusy&&!(gRec&&gRec->done)&&GetTickCount()-t0<maxMs){ MSG m2; while(PeekMessageW(&m2,0,WM_RECDONE,WM_RECDONE,PM_REMOVE)) DispatchMessageW(&m2); if(gRecBusy) Sleep(20); }
}
