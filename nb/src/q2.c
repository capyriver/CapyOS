/* ---------- drawing helpers ---------- */
static ARGB AC(ARGB c){ float a=((c>>24)&255)*gA; if(a>255)a=255; if(a<0)a=0; return (c&0xFFFFFF)|((ARGB)(a+0.5f)<<24); }
static ARGB lerpc(ARGB a,ARGB b,float t){ ARGB r=0; for(int s=0;s<32;s+=8){ float x=((a>>s)&255)*(1-t)+((b>>s)&255)*t; r|=((ARGB)(x+0.5f)&255)<<s; } return r; }
static ARGB glass_bg(void){ static const BYTE AL[4]={255,228,192,150}; BYTE a=AL[gGlass&3]; ARGB tint=gGlassTint==1?0x0E1424:(gGlassTint==2?0x24180E:(gGlassTint==3?0x1C1C1E:0x000000)); return ((ARGB)a<<24)|tint; }
static int reg(int id,float x,float y,float w,float h){ if(gNH<400 && gA>0.4f){ Hit hh={id,x+gOX,y+gOY,w,h}; gHits[gNH++]=hh; } int hot=gHot==id;
  if(id>0&&id<800){ float t=hot?1.f:0.f, v=gHv[id]; if(fabsf(t-v)>0.004f){ gHv[id]=v+(t-v)*(1-expf(-gUiDt*(hot?20.f:11.f))); gSysAnim=1; } else gHv[id]=t; }
  return hot; }
static float hv(int id){ return id>0&&id<800?gHv[id]:0; }
static ARGB acc_a(int a){ return (gAcc&0xFFFFFF)|((ARGB)(a&255)<<24); }
static ARGB acc_ink(void){ int r=(gAcc>>16)&255,g=(gAcc>>8)&255,b=gAcc&255; return (0.299f*r+0.587f*g+0.114f*b)>168?0xFF111114:0xFFFFFFFF; }
static Hit* hit_find(int id){ for(int i=gNH-1;i>=0;i--) if(gHits[i].id==id) return &gHits[i]; return 0; }
static int hit_at(float x,float y){ for(int i=gNH-1;i>=0;i--){ Hit*h=&gHits[i]; if(x>=h->x&&x<h->x+h->w&&y>=h->y&&y<h->y+h->h) return h->id; } return 0; }
static GpPath* rr_path(float x,float y,float w,float h,float r){
  GpPath* p; GdipCreatePath(FillModeAlternate,&p);
  if(r>w/2)r=w/2; if(r>h/2)r=h/2; float d=r*2;
  if(d<0.5f){ GdipAddPathRectangle(p,x,y,w,h); return p; }
  GdipAddPathArc(p,x,y,d,d,180,90); GdipAddPathArc(p,x+w-d,y,d,d,270,90);
  GdipAddPathArc(p,x+w-d,y+h-d,d,d,0,90); GdipAddPathArc(p,x,y+h-d,d,d,90,90);
  GdipClosePathFigure(p); return p;
}
static void fill_path(GpPath* p,ARGB c){ GpSolidFill* b; GdipCreateSolidFill(AC(c),&b); GdipFillPath(G,(GpBrush*)b,p); GdipDeleteBrush((GpBrush*)b); }
static ARGB glass_map(ARGB c){ if(!gGlassActive) return c; switch(c){ case C_CARD: return 0x24FFFFFF; case C_CARD2: return 0x36FFFFFF; case C_CARD3: return 0x4AFFFFFF; case 0xFF242426: return 0x2CFFFFFF; case 0xFF39393D: return 0x40FFFFFF; default: return c; } }
static void fill_rr(float x,float y,float w,float h,float r,ARGB c){ if(w<=0||h<=0) return; GpPath* p=rr_path(x,y,w,h,r); fill_path(p,glass_map(c)); GdipDeletePath(p); }
static void stroke_rr(float x,float y,float w,float h,float r,ARGB c,float pw){ GpPath* p=rr_path(x,y,w,h,r); GpPen* pen; GdipCreatePen1(AC(c),pw,UnitPixel,&pen); GdipDrawPath(G,pen,p); GdipDeletePen(pen); GdipDeletePath(p); }
static void fill_grad_rr(float x,float y,float w,float h,float r,ARGB c1,ARGB c2){ if(w<=0||h<=0) return; GpPath* p=rr_path(x,y,w,h,r); GpPointF a={x,y},b={x+w,y+h}; GpLineGradient* lg=0;
  if(GdipCreateLineBrush(&a,&b,AC(c1),AC(c2),WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,p); GdipDeleteBrush((GpBrush*)lg); } GdipDeletePath(p); }
static void circle(float cx,float cy,float r,ARGB c){ GpSolidFill* b; GdipCreateSolidFill(AC(glass_map(c)),&b); GdipFillEllipse(G,(GpBrush*)b,cx-r,cy-r,2*r,2*r); GdipDeleteBrush((GpBrush*)b); }
static void ring(float cx,float cy,float r,ARGB c,float pw){ GpPen* p; GdipCreatePen1(AC(c),pw,UnitPixel,&p); GdipDrawEllipse(G,p,cx-r,cy-r,2*r,2*r); GdipDeletePen(p); }
static void line(float x1,float y1,float x2,float y2,ARGB c,float pw){ GpPen* p; GdipCreatePen1(AC(c),pw,UnitPixel,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipDrawLine(G,p,x1,y1,x2,y2); GdipDeletePen(p); }
static void arc(float cx,float cy,float r,float a0,float sw,ARGB c,float pw){ if(fabsf(sw)<0.1f) return; GpPen* p; GdipCreatePen1(AC(c),pw,UnitPixel,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipDrawArc(G,p,cx-r,cy-r,2*r,2*r,a0,sw); GdipDeletePen(p); }
static void poly(const GpPointF* pts,int n,ARGB c){ GpPath* p; GdipCreatePath(FillModeAlternate,&p); GdipAddPathPolygon(p,pts,n); fill_path(p,c); GdipDeletePath(p); }
static void image_rr(GpBitmap* b,float x,float y,float w,float h,float r){
  if(!b) return; GraphicsState st; GdipSaveGraphics(G,&st); GpPath* p=rr_path(x,y,w,h,r); GdipSetClipPath(G,p,CombineModeIntersect); GdipDeletePath(p);
  GpImageAttributes* ia=0; if(gA<0.99f){ ColorMatrix cm={{{1,0,0,0,0},{0,1,0,0,0},{0,0,1,0,0},{0,0,0,gA,0},{0,0,0,0,1}}}; GdipCreateImageAttributes(&ia); GdipSetImageAttributesColorMatrix(ia,ColorAdjustTypeDefault,TRUE,&cm,NULL,ColorMatrixFlagsDefault); }
  UINT iw,ih; GdipGetImageWidth((GpImage*)b,&iw); GdipGetImageHeight((GpImage*)b,&ih);
  GdipSetInterpolationMode(G,InterpolationModeHighQualityBicubic);
  GdipDrawImageRectRect(G,(GpImage*)b,x,y,w,h,0,0,(REAL)iw,(REAL)ih,UnitPixel,ia,NULL,NULL);
  if(ia) GdipDisposeImageAttributes(ia); GdipRestoreGraphics(G,st);
}

typedef struct {float sz; int st, lang; GpFont* f;} FC; static FC gFC[192]; static int gNFC;
/* st: 0 regular, 1 semibold, 2 symbol, 3 light */
static GpFont* font(float sz,int st){
  for(int i=0;i<gNFC;i++) if(gFC[i].sz==sz&&gFC[i].st==st&&gFC[i].lang==gUiLang) return gFC[i].f;
  GpFont* f=0; GpFontFamily* fam=st==1?famSemi:(st==2?famSym:(st==3?famLight:(st>=6?(st==6?famJa:famKo):(st>=4?famCn:famUI))));
  if(st<4&&st!=2){ if(gUiLang==2&&famCn) fam=famCn; else if(gUiLang==13&&famJa) fam=famJa; else if(gUiLang==14&&famKo) fam=famKo; }
  int style=((st==1||st==4||st==6||st==7)&&(fam==famUI||fam==famCn||fam==famJa||fam==famKo))?FontStyleBold:FontStyleRegular; /* 4/5: Chinese, 6: Japanese, 7: Korean */
  GdipCreateFont(fam,sz,style,UnitPixel,&f);
  if(gNFC<192){ FC fc={sz,st,gUiLang,f}; gFC[gNFC++]=fc; } return f;
}
/* fl: 1 nowrap */
static void txtf(const WCHAR* s,float x,float y,float w,float h,float sz,int st,ARGB c,int al,int val,int fl){
  if(!s||!*s||gA<0.01f) return;
  GdipSetStringFormatAlign(gFmt,al==0?StringAlignmentNear:(al==1?StringAlignmentCenter:StringAlignmentFar));
  GdipSetStringFormatLineAlign(gFmt,val==0?StringAlignmentNear:(val==1?StringAlignmentCenter:StringAlignmentFar));
  GdipSetStringFormatFlags(gFmt,((fl&1)?StringFormatFlagsNoWrap:0)|StringFormatFlagsMeasureTrailingSpaces|StringFormatFlagsLineLimit);
  GpRectF r={x,y,w,h}; GpSolidFill* b; GdipCreateSolidFill(AC(c),&b);
  GdipDrawString(G,s,-1,font(sz,st),&r,gFmt,(GpBrush*)b); GdipDeleteBrush((GpBrush*)b);
}
#define txt(s,x,y,w,h,sz,st,c,al,val,fl) txtf(s,x,y,w,h,sz,st,c,al,val,fl)
static float txt_h(const WCHAR* s,float w,float sz){
  GdipSetStringFormatFlags(gFmt,StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt,StringAlignmentNear); GdipSetStringFormatLineAlign(gFmt,StringAlignmentNear);
  GpRectF lay={0,0,w,100000},bb={0}; GdipMeasureString(G,s,-1,font(sz,0),&lay,gFmt,&bb,0,0); return bb.Height;
}
static float txt_w(const WCHAR* s,float sz,int st){
  GdipSetStringFormatFlags(gFmt,StringFormatFlagsNoWrap|StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt,StringAlignmentNear);
  GpRectF lay={0,0,100000,1000},bb={0}; GdipMeasureString(G,s,-1,font(sz,st),&lay,gFmt,&bb,0,0); return bb.Width;
}
static void save_g(GraphicsState* st){ GdipSaveGraphics(G,st); }
static void rest_g(GraphicsState st){ GdipRestoreGraphics(G,st); }
static void clip_rect(float x,float y,float w,float h){ GdipSetClipRect(G,x,y,w,h,CombineModeIntersect); }

/* ---------- vector icons ---------- */
static void ic_play(float cx,float cy,float s,ARGB c){ GpPath* p; GdipCreatePath(FillModeAlternate,&p); GpPointF pt[3]={{cx-s*0.36f,cy-s*0.5f},{cx-s*0.36f,cy+s*0.5f},{cx+s*0.5f,cy}}; GdipAddPathPolygon(p,pt,3); fill_path(p,c); GpPen* pen; GdipCreatePen1(AC(c),s*0.12f,UnitPixel,&pen); GdipSetPenLineJoin(pen,LineJoinRound); GdipDrawPath(G,pen,p); GdipDeletePen(pen); GdipDeletePath(p); }
static void ic_pause(float cx,float cy,float s,ARGB c){ fill_rr(cx-s*0.4f,cy-s*0.5f,s*0.28f,s,s*0.1f,c); fill_rr(cx+s*0.12f,cy-s*0.5f,s*0.28f,s,s*0.1f,c); }
static void ic_stop(float cx,float cy,float s,ARGB c){ fill_rr(cx-s/2,cy-s/2,s,s,s*0.2f,c); }
static void ic_skip(float cx,float cy,float s,ARGB c,int dir){
  float d=dir?1.0f:-1.0f;
  for(int k=0;k<2;k++){ float bx=cx+(k?0.0f:-0.5f)*s*d; GpPointF p[3]={{bx,cy-s*0.4f},{bx,cy+s*0.4f},{bx+d*s*0.5f,cy}}; poly(p,3,c); }
}
static void ic_speaker(float cx,float cy,float s,ARGB c){
  GpPointF p[6]={{cx-s*0.5f,cy-s*0.18f},{cx-s*0.22f,cy-s*0.18f},{cx+s*0.08f,cy-s*0.45f},{cx+s*0.08f,cy+s*0.45f},{cx-s*0.22f,cy+s*0.18f},{cx-s*0.5f,cy+s*0.18f}}; poly(p,6,c);
  arc(cx+s*0.1f,cy,s*0.3f,-45,90,c,1.6f);
}
static void ic_speaker_mute(float cx,float cy,float s,ARGB c){ GpPointF p[6]={{cx-s*0.55f,cy-s*0.18f},{cx-s*0.27f,cy-s*0.18f},{cx+s*0.03f,cy-s*0.45f},{cx+s*0.03f,cy+s*0.45f},{cx-s*0.27f,cy+s*0.18f},{cx-s*0.55f,cy+s*0.18f}}; poly(p,6,c); line(cx+s*0.2f,cy-s*0.26f,cx+s*0.58f,cy+s*0.26f,c,1.7f); line(cx+s*0.58f,cy-s*0.26f,cx+s*0.2f,cy+s*0.26f,c,1.7f); }
static void ic_search(float cx,float cy,float s,ARGB c){ ring(cx-s*0.1f,cy-s*0.1f,s*0.32f,c,1.8f); line(cx+s*0.14f,cy+s*0.14f,cx+s*0.42f,cy+s*0.42f,c,2.0f); }
static void ic_globe(float cx,float cy,float s,ARGB c){ ring(cx,cy,s*0.45f,c,1.5f); line(cx-s*0.45f,cy,cx+s*0.45f,cy,c,1.2f); GpPen* p; GdipCreatePen1(AC(c),1.2f,UnitPixel,&p); GdipDrawEllipse(G,p,cx-s*0.2f,cy-s*0.45f,s*0.4f,s*0.9f); GdipDeletePen(p); }
static void ic_lock(float cx,float cy,float s,ARGB c){ fill_rr(cx-s*0.4f,cy-s*0.05f,s*0.8f,s*0.55f,3,c); arc(cx,cy-s*0.12f,s*0.24f,180,180,c,2.2f); line(cx-s*0.24f,cy-s*0.12f,cx-s*0.24f,cy,c,2.2f); line(cx+s*0.24f,cy-s*0.12f,cx+s*0.24f,cy,c,2.2f); }
static void ic_check(float cx,float cy,float s,ARGB c){ line(cx-s*0.35f,cy,cx-s*0.1f,cy+s*0.28f,c,2.2f); line(cx-s*0.1f,cy+s*0.28f,cx+s*0.38f,cy-s*0.3f,c,2.2f); }
static void ic_x(float cx,float cy,float s,ARGB c){ line(cx-s/2,cy-s/2,cx+s/2,cy+s/2,c,1.6f); line(cx+s/2,cy-s/2,cx-s/2,cy+s/2,c,1.6f); }
static void ic_note(float cx,float cy,float s,ARGB c){ circle(cx-s*0.18f,cy+s*0.28f,s*0.2f,c); line(cx+0.0f,cy+s*0.28f,cx,cy-s*0.42f,c,1.8f); line(cx,cy-s*0.42f,cx+s*0.32f,cy-s*0.28f,c,1.8f); }
static void ic_folder(float cx,float cy,float s,ARGB c){ fill_rr(cx-s/2,cy-s*0.38f,s*0.45f,s*0.3f,2,c); fill_rr(cx-s/2,cy-s*0.25f,s,s*0.65f,2.5f,c); }
static void eq_bars(float cx,float cy,int n,float bw,float gap,float mh,ARGB c,int vert){
  double t=GetTickCount()/1000.0; float tot=n*bw+(n-1)*gap;
  for(int i=0;i<n;i++){
    float k=gPlaying?(float)(0.3+0.7*fabs(sin(t*(3.1+i*1.17)+i*1.9))):0.25f; float hh=mh*k;
    if(!vert) fill_rr(cx-tot/2+i*(bw+gap),cy-hh/2,bw,hh,bw/2,c);
    else fill_rr(cx-hh/2,cy-tot/2+i*(bw+gap),hh,bw,bw/2,c);
  }
}
static void spinner(float cx,float cy,float r,ARGB c){ float a=(float)fmod(GetTickCount()*0.45,360.0); arc(cx,cy,r,a,260,c,2.2f); }

/* ---------- widgets (mac dark) ---------- */
static int button(int id,float x,float y,float w,float h,const WCHAR* label,int primary){
  int hot=reg(id,x,y,w,h); float t=hv(id);
  if(primary){ fill_grad_rr(x,y,w,h,h/2,lerpc(gAcc,0xFFFFFFFF,0.12f*t),lerpc(gAcc2,0xFFFFFFFF,0.12f*t)); fill_rr(x+1,y+1,w-2,h*0.48f,h/2,0x16FFFFFF); }
  else { fill_rr(x,y,w,h,h/2,lerpc(C_CARD2,C_CARD3,t)); stroke_rr(x+0.5f,y+0.5f,w-1,h-1,h/2,lerpc(0x12FFFFFF,0x2AFFFFFF,t),1); }
  txt(label,x,y,w,h,13,1,primary?acc_ink():C_TXT,1,1,1);
  return hot;
}
static void chip(int id,float x,float y,float w,float h,const WCHAR* label,int sel){
  reg(id,x,y,w,h); float t=hv(id);
  if(sel){ fill_grad_rr(x,y,w,h,h/2,acc_a(0x52),(gAcc2&0xFFFFFF)|0x52000000); stroke_rr(x+0.5f,y+0.5f,w-1,h-1,h/2,acc_a(0xB4),1); }
  else if(t>0.01f) fill_rr(x,y,w,h,h/2,(C_CARD3&0xFFFFFF)|((ARGB)(t*255)<<24));
  txt(label,x,y,w,h,12,1,sel?C_TXT:lerpc(C_TXT2,C_TXT,t),1,1,1);
}
static void toggle(int id,float x,float y,float w,float h,const WCHAR* label,float t){
  reg(id,x,y,w,h); float hvv=hv(id);
  fill_rr(x,y,w,h,12,lerpc(C_CARD,C_CARD2,hvv));
  txt(label,x+14,y,w-70,h,12.5f,0,C_TXT,0,1,1);
  float sx=x+w-50,sy=y+(h-22)/2;
  fill_rr(sx,sy,38,22,11,lerpc(glass_map(0xFF39393D),gAcc,c01(t)));
  circle(sx+11+16*t,sy+12,9,0x40000000); circle(sx+11+16*t,sy+11,9,0xFFFFFFFF);
}
static void draw_slider(int id,float x,float y,float w,float v,int vert){ v=c01(v); int hot; float t;
  if(!vert){ hot=reg(id,x-6,y-12,w+12,24); t=hv(id); fill_rr(x,y-2.5f,w,5,2.5f,0x33FFFFFF); fill_grad_rr(x,y-2.5f,w*v,5,2.5f,gAcc,gAcc2); circle(x+w*v,y,(hot||gVolDrag==id)?8:6.5f+t,0xFFFFFFFF); }
  else { hot=reg(id,x-12,y-6,24,w+12); t=hv(id); fill_rr(x-2.5f,y,5,w,2.5f,0x33FFFFFF); fill_grad_rr(x-2.5f,y+w*(1-v),5,w*v,2.5f,gAcc2,gAcc); circle(x,y+w*(1-v),(hot||gVolDrag==id)?7.5f:6+t,0xFFFFFFFF); }
}
/* ===== rich text editor: wrap, caret, selection, hit-test ===== */
#define ED_MAXL 4096
static int gLayNL; static int gLayStart[ED_MAXL]; static Ed* gLayEd; static float gLayIx,gLayIy,gLayIw,gLayLineH,gLayFs,gLayScroll,gLayOX,gLayOY;
static float ed_measure(Ed* e,int a,int b,float fs){ if(b<=a) return 0; WCHAR save=e->b[b]; e->b[b]=0; float wv=txt_w(e->b+a,fs,0); e->b[b]=save; return wv; }
static int ed_wrap(Ed* e,float w,float fs,int* starts,int maxL){
  int n=e->n, nl=0; starts[nl++]=0; int lineStart=0,i=0,lastSpace=-1;
  while(i<n && nl<maxL){
    WCHAR c=e->b[i];
    if(c=='\n'){ i++; starts[nl++]=i; lineStart=i; lastSpace=-1; continue; }
    if(c==' '){ lastSpace=i; i++; continue; }
    int we=i; while(we<n && e->b[we]!=' ' && e->b[we]!='\n') we++;
    float wd=ed_measure(e,lineStart,we,fs);
    if(wd>w && lineStart<i){ int brk=(lastSpace>=lineStart)?lastSpace+1:i; starts[nl++]=brk; lineStart=brk; lastSpace=-1; i=brk; continue; }
    if(wd>w && lineStart==i){ int k=i+1; while(k<we){ if(ed_measure(e,lineStart,k,fs)>w){ int b2=(k-1>lineStart)?k-1:k; starts[nl++]=b2; lineStart=b2; break; } k++; } if(lineStart!=i){ i=lineStart; continue; } i=we; continue; }
    i=we;
  }
  return nl;
}
static int ed_line_of(int idx){ int lo=0; for(int i=0;i<gLayNL;i++){ if(gLayStart[i]<=idx) lo=i; else break; } return lo; }
static void ed_sel(Ed* e,int* a,int* b){ int c=e->all?e->n:e->cur, an=e->all?0:e->anc; int lo=c<an?c:an, hi=c<an?an:c; *a=lo; *b=hi; }
static int ed_caret(Ed* e){ return e->all?e->n:e->cur; }
static int ed_hit(float px,float py){
  Ed* e=gLayEd; if(!e) return 0; float fs=gLayFs;
  int line=(int)((py-(gLayIy-gLayScroll))/gLayLineH); if(line<0)line=0; if(line>=gLayNL)line=gLayNL-1;
  int ls=gLayStart[line], le=(line+1<gLayNL)?gLayStart[line+1]:e->n;
  if(le>ls && e->b[le-1]=='\n') le--;
  int best=ls; float bestdx=1e9f;
  for(int k=ls;k<=le;k++){ float cx=gLayIx+ed_measure(e,ls,k,fs); float dx=px-cx; if(dx<0)dx=-dx; if(dx<bestdx){bestdx=dx; best=k;} }
  return best;
}
static void ed_draw(Ed* e,int id,float x,float y,float w,float h,const WCHAR* ph,float fs){
  int hot=reg(id,x,y,w,h); int foc=gFocus==e;
  int sa,sb; ed_sel(e,&sa,&sb); int hassel=sb>sa;
  fill_rr(x,y,w,h,16,(e->all&&e->n)?0xFF26324A:C_CARD);
  if(foc) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,16,acc_a(0xA0),1.2f); else if(hot) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,16,0x1CFFFFFF,1);
  float ix=x+16,iy=y+13,iw=w-32,ih=h-26;
  if(!e->n){ txt(ph,ix,iy,iw,ih,fs,0,C_TXT3,0,0,0); if(foc&&gBlink) fill_rr(ix,iy+2,1.6f,fs+4,0.8f,0xFFFFFFFF);
    gLayEd=e; gLayNL=1; gLayStart[0]=0; gLayIx=ix; gLayIy=iy; gLayIw=iw; gLayFs=fs; gLayLineH=fs+4; gLayScroll=0; gLayOX=gOX; gLayOY=gOY; return; }
  int nl=ed_wrap(e,iw,fs,gLayStart,ED_MAXL); gLayNL=nl;
  float lineH=txt_h(L"Ag",iw,fs); if(lineH<fs+2) lineH=fs+2;
  int cl=ed_line_of(ed_caret(e));
  float caretY=cl*lineH; float total=nl*lineH;
  if(total<=ih) e->scroll=0; else { if(!e->multi){ if(caretY-e->scroll<0) e->scroll=caretY; if(caretY+lineH-e->scroll>ih) e->scroll=caretY+lineH-ih; } if(e->scroll>total-ih) e->scroll=total-ih; if(e->scroll<0) e->scroll=0; }
  if(total>ih){ float th=ih*ih/total; float ty=iy+(ih-th)*(e->scroll/(total-ih)); fill_rr(x+w-7,ty,3,th,1.5f,0x40FFFFFF); }
  gLayEd=e; gLayNL=nl; gLayIx=ix; gLayIy=iy; gLayIw=iw; gLayFs=fs; gLayLineH=lineH; gLayScroll=e->scroll; gLayOX=gOX; gLayOY=gOY;
  GraphicsState st; save_g(&st); clip_rect(ix-2,iy-1,iw+6,ih+2);
  /* selection */
  if(hassel){ for(int i=0;i<nl;i++){ int ls=gLayStart[i], le=(i+1<nl)?gLayStart[i+1]:e->n; int a=sa>ls?sa:ls, b=sb<le?sb:le; if(b<=a) continue; int lend=le; if(lend>ls && e->b[lend-1]=='\n') lend--; int bb=b>lend?lend:b; float x1=ix+ed_measure(e,ls,a,fs), x2=ix+ed_measure(e,ls,bb,fs); float ly=iy+i*lineH-e->scroll; int nlsel=(b>lend); fill_rr(x1,ly,(x2-x1)+(nlsel?6:0),lineH,3,0x553A74C6); } }
  /* text per line */
  for(int i=0;i<nl;i++){ int ls=gLayStart[i], le=(i+1<nl)?gLayStart[i+1]:e->n; float ly=iy+i*lineH-e->scroll; if(ly>iy+ih||ly+lineH<iy) continue; int lend=le; while(lend>ls && (e->b[lend-1]=='\n')) lend--; if(lend>ls){ WCHAR save=e->b[lend]; e->b[lend]=0; txt(e->b+ls,ix,ly,iw+4,lineH+4,fs,0,C_TXT,0,0,1); e->b[lend]=save; } }
  /* caret */
  if(foc&&gBlink&&!(e->all&&e->n)){ int c=ed_caret(e); int cline=ed_line_of(c); int ls=gLayStart[cline]; float cx=ix+ed_measure(e,ls,c,fs); float cy=iy+cline*lineH-e->scroll; fill_rr(cx,cy+1,1.7f,fs+3,0.8f,0xFFFFFFFF); }
  rest_g(st);
}
static void ed_set(Ed* e,const WCHAR* s){ int n=s?wl(s):0; if(n+1>e->cap||!e->b){ e->cap=n+256; e->b=realloc(e->b,e->cap*2);} e->n=0; for(int i=0;i<n;i++) if(s[i]!='\r') e->b[e->n++]=s[i]; e->b[e->n]=0; e->all=0; e->cur=e->anc=e->n; e->scroll=0; }
static void ed_del_range(Ed* e,int a,int b){ if(b<=a) return; memmove(e->b+a,e->b+b,(e->n-b)*2); e->n-=(b-a); e->b[e->n]=0; e->cur=e->anc=a; e->all=0; }
static int ed_del_sel(Ed* e){ int a,b; ed_sel(e,&a,&b); if(b>a){ ed_del_range(e,a,b); return 1; } return 0; }
static void ed_ins(Ed* e,const WCHAR* s,int n){
  ed_del_sel(e); e->all=0;
  int cnt=0; for(int i=0;i<n;i++) if(s[i]!='\r') cnt++;
  if(e->n+cnt+1>e->cap){ e->cap=e->n+cnt+512; e->b=realloc(e->b,e->cap*2); }
  int c=e->cur; if(c<0||c>e->n) c=e->n;
  memmove(e->b+c+cnt,e->b+c,(e->n-c)*2);
  int k=c; for(int i=0;i<n;i++) if(s[i]!='\r') e->b[k++]=s[i];
  e->n+=cnt; e->b[e->n]=0; e->cur=e->anc=c+cnt;
}
static void ed_copy_sel(Ed* e){ int a,b; ed_sel(e,&a,&b); if(b<=a){ if(e->n){ clip_set(e->b);} return; } WCHAR save=e->b[b]; e->b[b]=0; clip_set(e->b+a); e->b[b]=save; }
