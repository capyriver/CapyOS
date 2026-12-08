/* ---------- RGB studio: the edge-light colour picked right inside the panel (replaces the old Windows colour dialog) ----------
   Saturation/brightness square + hue strip + R/G/B sliders + neon presets. Every move applies live to the desktop glow. */
static int gRgbOpen, gRgbDrag; static float gRgbH=350,gRgbS=0.78f,gRgbV=0.91f;
static DWORD hsv_rgb(float h,float s,float v){
  h=fmodf(h,360); if(h<0) h+=360; float c=v*s, x=c*(1-fabsf(fmodf(h/60,2)-1)), m=v-c, r=0,g=0,b=0; int k=(int)(h/60);
  switch(k){ case 0: r=c;g=x; break; case 1: r=x;g=c; break; case 2: g=c;b=x; break; case 3: g=x;b=c; break; case 4: r=x;b=c; break; default: r=c;b=x; }
  return ((DWORD)lroundf((r+m)*255)<<16)|((DWORD)lroundf((g+m)*255)<<8)|(DWORD)lroundf((b+m)*255); }
static void rgb_hsv(DWORD c){ float r=((c>>16)&255)/255.f,g=((c>>8)&255)/255.f,b=(c&255)/255.f, mx=fmaxf(r,fmaxf(g,b)), mn=fminf(r,fminf(g,b)), d=mx-mn;
  gRgbV=mx; gRgbS=mx>0?d/mx:0; if(d>0.0001f){ float h=mx==r?fmodf((g-b)/d,6):mx==g?(b-r)/d+2:(r-g)/d+4; h*=60; if(h<0) h+=360; gRgbH=h; } }
static void rgb_apply(DWORD c){ gEdgeColor=c&0xFFFFFF; gEdgeMode=2; kick(); }
static void rgb_open(void){ gRgbOpen=1; rgb_hsv(gEdgeColor); if(gEdgeMode!=2){ gEdgeMode=2; wall_save(); } kick(); }
static void rgb_from_mouse(int id,float mx,float my){ Hit* h=hit_find(id); if(!h) return;
  if(id==ID_RGB_SV){ gRgbS=c01((mx-h->x)/h->w); gRgbV=1-c01((my-h->y)/h->h); rgb_apply(hsv_rgb(gRgbH,gRgbS,gRgbV)); }
  else if(id==ID_RGB_HUE){ gRgbH=c01((my-h->y)/h->h)*359.9f; rgb_apply(hsv_rgb(gRgbH,gRgbS,gRgbV)); }
  else { int sh=id==ID_RGB_R?16:id==ID_RGB_G?8:0; DWORD v=(DWORD)lroundf(c01((mx-h->x)/h->w)*255); DWORD c=(gEdgeColor&~(0xFFu<<sh))|(v<<sh); float oh=gRgbH; rgb_hsv(c); if(gRgbS<0.001f) gRgbH=oh; rgb_apply(c); } }
static const DWORD RGB_PRESETS[16]={0xFF2D55,0xFF375F,0xFF6B00,0xFFC300,0xF5FF3B,0x7CFF4F,0x00FF9C,0x00F0FF,
                                    0x00A2FF,0x3D5AFE,0x7C4DFF,0xB64DFF,0xFF4DF5,0xFF85B8,0xFFFFFF,0xE8324F};
static void grad_rect(float x,float y,float w,float h,float r,ARGB c1,ARGB c2,int vertical){
  GpPath* p=rr_path(x,y,w,h,r); GpPointF a={x,y},b={vertical?x:x+w,vertical?y+h:y}; GpLineGradient* lg;
  if(GdipCreateLineBrush(&a,&b,AC(c1),AC(c2),WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,p); GdipDeleteBrush((GpBrush*)lg); } GdipDeletePath(p); }
static void rgb_bar(int id,float x,float y,float w,const WCHAR* lb,int sh){
  DWORD c=gEdgeColor&0xFFFFFF, c0=c&~(0xFFu<<sh), c1=c|(0xFFu<<sh); reg(id,x-8,y-9,w+16,18); float t=hv(id), v=((c>>sh)&255)/255.f;
  txt(lb,x-24,y-9,18,18,11.5f,1,C_TXT2,0,1,1);
  grad_rect(x,y-5,w,10,5,0xFF000000|c0,0xFF000000|c1,0); stroke_rr(x+0.5f,y-4.5f,w-1,9,4.5f,0x22FFFFFF,1);
  float hx=x+v*w; circle(hx,y,7.5f+1.5f*t,0xFFFFFFFF); circle(hx,y,5+1.5f*t,0xFF000000|c);
  WCHAR b[8]; _snwprintf(b,8,L"%d",(int)((c>>sh)&255)); txt(b,x+w+8,y-9,34,18,11.5f,1,C_TXT,2,1,1); }
static void tab_rgb(void){
  DWORD c=gEdgeColor&0xFFFFFF; ARGB ac=0xFF000000|c;
  fill_rr(24,124,672,302,20,C_CARD); stroke_rr(24.5f,124.5f,671,301,20,0x0EFFFFFF,1);
  txt(WL("RGB studio","RGB-студия","RGB 工作室"),42,132,300,30,17,1,C_TXT,0,1,1);
  txt(WL("Applies to the desktop glow as you drag","Меняется на рабочем столе прямо во время выбора","拖动时实时应用到桌面光效"),200,132,300,30,11.5f,0,C_TXT3,0,1,1);
  button(ID_RGB_DONE,588,132,92,30,WL("Done","Готово","完成"),1);
  /* saturation / brightness square */
  { float x=42,y=172,s=206; reg(ID_RGB_SV,x,y,s,s); DWORD pure=hsv_rgb(gRgbH,1,1);
    grad_rect(x,y,s,s,14,0xFFFFFFFF,0xFF000000|pure,0); grad_rect(x,y,s,s,14,0x00000000,0xFF000000,1); stroke_rr(x+0.5f,y+0.5f,s-1,s-1,14,0x26FFFFFF,1);
    float cx=x+gRgbS*s, cy=y+(1-gRgbV)*s; ring(cx,cy,9,0xFFFFFFFF,2.5f); ring(cx,cy,11,0x66000000,1); circle(cx,cy,6.5f,ac); }
  /* hue strip */
  { float x=262,y=172,w=22,h=206; reg(ID_RGB_HUE,x-4,y,w+8,h); GpPath* p=rr_path(x,y,w,h,11); GpPointF a={x,y},b={x,y+h}; GpLineGradient* lg;
    if(GdipCreateLineBrush(&a,&b,0xFFFF0000,0xFFFF0000,WrapModeTileFlipXY,&lg)==Ok){ ARGB cols[7]={0xFFFF0000,0xFFFFFF00,0xFF00FF00,0xFF00FFFF,0xFF0000FF,0xFFFF00FF,0xFFFF0000}; REAL pos[7]={0,1/6.f,2/6.f,3/6.f,4/6.f,5/6.f,1}; GdipSetLinePresetBlend(lg,cols,pos,7); GdipFillPath(G,(GpBrush*)lg,p); GdipDeleteBrush((GpBrush*)lg); }
    GdipDeletePath(p); float hy=y+gRgbH/360*h; fill_rr(x-3,hy-5,w+6,10,5,0xFFFFFFFF); fill_rr(x,hy-3,w,6,3,0xFF000000|hsv_rgb(gRgbH,1,1)); }
  /* preview: a neon frame lit in the chosen colour */
  { float x=304,y=172,w=376,h=70; fill_rr(x,y,w,h,18,0xFF0B0B10);
    for(int k=5;k>=1;k--) stroke_rr(x+3-k*0.5f,y+3-k*0.5f,w-6+k,h-6+k,16,((ARGB)(18+k*6)<<24)|c,(float)k*3.2f);
    stroke_rr(x+3,y+3,w-6,h-6,16,ac,2); circle(x+40,y+h/2,17,ac); ring(x+40,y+h/2,17,0x55FFFFFF,1.5f);
    WCHAR hx[16]; _snwprintf(hx,16,L"#%06X",(unsigned)c); txt(hx,x+68,y+10,200,30,20,1,C_TXT,0,1,1);
    WCHAR d[48]; _snwprintf(d,48,L"H %d°  S %d%%  B %d%%",(int)gRgbH,(int)(gRgbS*100+0.5f),(int)(gRgbV*100+0.5f)); txt(d,x+68,y+38,300,20,11.5f,0,C_TXT2,0,1,1); }
  rgb_bar(ID_RGB_R,330,262,300,L"R",16); rgb_bar(ID_RGB_G,330,290,300,L"G",8); rgb_bar(ID_RGB_B,330,318,300,L"B",0);
  /* presets */
  for(int i=0;i<16;i++){ float cx=316+(i%8)*47.5f, cy=350+(i/8)*30; int id=ID_RGB_PRE0+i; reg(id,cx-13,cy-13,26,26); float t=hv(id); DWORD pc=RGB_PRESETS[i];
    if((pc&0xFFFFFF)==c) ring(cx,cy,13,0xFFFFFFFF,2); circle(cx,cy,9.5f+1.5f*t,0xFF000000|pc); }
  txt(WL("Tip: “Music” mode takes the colour from the album cover.","Совет: режим «Музыка» берёт цвет из обложки.","提示：“音乐”模式取专辑封面颜色。"),42,392,240,32,10.5f,0,C_TXT3,0,0,0);
}
