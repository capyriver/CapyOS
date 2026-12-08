from pathlib import Path
p=Path('q6.c'); s=p.read_text(encoding='utf-8')
a=s[s.index('static void draw_tabs(void){'):s.index('static void shimmer(')]
new=r'''/* line icons for the tab bar, drawn live so they stay crisp at any DPI */
static void tab_glyph(int i,float cx,float cy,ARGB c){
  switch(i){
    case T_TR: ring(cx,cy,6.5f,c,1.5f); line(cx-6.5f,cy,cx+6.5f,cy,c,1.2f); { GpPen* p=0; GdipCreatePen1(AC(c),1.2f,UnitPixel,&p); if(p){ GdipDrawEllipse(G,p,cx-3,cy-6.5f,6,13); GdipDeletePen(p); } } break;
    case T_WIN: stroke_rr(cx-7,cy-6,6,5.5f,1.5f,c,1.4f); stroke_rr(cx+1,cy-6,6,5.5f,1.5f,c,1.4f); stroke_rr(cx-7,cy+0.5f,6,5.5f,1.5f,c,1.4f); stroke_rr(cx+1,cy+0.5f,6,5.5f,1.5f,c,1.4f); break;
    case T_CLIP: stroke_rr(cx-5.5f,cy-5.5f,11,13,2.5f,c,1.5f); fill_rr(cx-3,cy-7.5f,6,3.5f,1.5f,c); line(cx-2.5f,cy+0.5f,cx+2.5f,cy+0.5f,c,1.3f); line(cx-2.5f,cy+3.5f,cx+1.5f,cy+3.5f,c,1.3f); break;
    case T_REC: ring(cx,cy,6.5f,c,1.5f); circle(cx,cy,3.2f,0xFFFF453A); break;
    case T_CALC: stroke_rr(cx-5.5f,cy-7,11,14,2.5f,c,1.5f); fill_rr(cx-3.5f,cy-5,7,3,1,c); for(int k=0;k<2;k++) for(int m=0;m<2;m++) circle(cx-2+m*4,cy+1.2f+k*3.2f,0.9f,c); break;
    case T_NOTE: stroke_rr(cx-5.5f,cy-7,11,14,2.5f,c,1.5f); line(cx-2.5f,cy-3,cx+2.5f,cy-3,c,1.3f); line(cx-2.5f,cy,cx+2.5f,cy,c,1.3f); line(cx-2.5f,cy+3,cx+1,cy+3,c,1.3f); break;
    case T_SRCH: ic_search(cx,cy,15,c); break;
    case T_SYS: ring(cx,cy,2.6f,c,1.4f); for(int k=0;k<8;k++){ float an=k*0.785398f; line(cx+cosf(an)*4.8f,cy+sinf(an)*4.8f,cx+cosf(an)*7,cy+sinf(an)*7,c,2); } ring(cx,cy,5.2f,c,1.4f); break;
    case T_WALL: stroke_rr(cx-7,cy-5.5f,14,11,2.5f,c,1.5f); { GpPointF m[3]={{cx-5,cy+4},{cx-1,cy-1},{cx+3,cy+4}}; poly(m,3,c); } circle(cx+3.5f,cy-2,1.4f,c); break;
    case T_SET: line(cx-6.5f,cy-3.5f,cx+6.5f,cy-3.5f,c,1.4f); line(cx-6.5f,cy+3.5f,cx+6.5f,cy+3.5f,c,1.4f); circle(cx+2.5f,cy-3.5f,2.3f,c); circle(cx-2.5f,cy+3.5f,2.3f,c); break;
  }
}
static void draw_tabs(void){
  fill_rr(20,76,680,44,22,C_CARD); stroke_rr(20.5f,76.5f,679,43,22,0x10FFFFFF,1);
  float tw=672.0f/NT, tw2=tw-4;
  float ix=24+spTabX.x*tw; fill_grad_rr(ix,80,tw2,36,18,acc_a(0x5C),(gAcc2&0xFFFFFF)|0x5C000000); stroke_rr(ix+0.5f,80.5f,tw2-1,35,18,acc_a(0x9C),1);
  for(int i=0;i<NT;i++){ float x=24+i*tw; reg(ID_TAB0+i,x,80,tw2,36); float t=hv(ID_TAB0+i);
    float sel=c01(1-fabsf(spTabX.x-i)); const WCHAR* lb=ui_lookup(TABS[i]); float fs=9.5f; while(fs>8.0f&&txt_w(lb,fs,1)>tw2-4) fs-=0.5f;
    if(t>0.01f&&sel<0.5f) fill_rr(x,80,tw2,36,18,(C_CARD2&0xFFFFFF)|((ARGB)(t*200)<<24));
    ARGB col=lerpc(lerpc(C_TXT3,C_TXT2,t),C_TXT,sel);
    tab_glyph(i,x+tw2/2,92-1.5f*t,col);
    txt(lb,x,101,tw2,14,fs,1,col,1,1,1); }
}
'''
s=s.replace(a,new)
# header ambient cover: bilinear, cheap
a="  if(gArt){ GraphicsState as; save_g(&as); GpPath* pp=rr_path(mx,my,mw,mh,18); GdipSetClipPath(G,pp,CombineModeIntersect); GdipDeletePath(pp); float sa=gA; gA*=0.30f; image_rr(gArt,mx+mw*0.35f,my-mw*0.3f,mw*0.65f,mw*0.65f,0); gA=sa; rest_g(as);"
assert a in s
s=s.replace(a,"""  if(gArt){ GraphicsState as; save_g(&as); GpPath* pp=rr_path(mx,my,mw,mh,18); GdipSetClipPath(G,pp,CombineModeIntersect); GdipDeletePath(pp);
    { GpImageAttributes* ia=0; ColorMatrix cm={{{1,0,0,0,0},{0,1,0,0,0},{0,0,1,0,0},{0,0,0,0.30f*gA,0},{0,0,0,0,1}}}; GdipCreateImageAttributes(&ia); if(ia) GdipSetImageAttributesColorMatrix(ia,ColorAdjustTypeDefault,TRUE,&cm,NULL,ColorMatrixFlagsDefault);
      GdipSetInterpolationMode(G,InterpolationModeBilinear); GdipDrawImageRectRect(G,(GpImage*)gArt,mx+mw*0.35f,my-mw*0.3f,mw*0.65f,mw*0.65f,0,0,300,300,UnitPixel,ia,NULL,NULL); if(ia) GdipDisposeImageAttributes(ia); }
    rest_g(as);""")
p.write_text(s,encoding='utf-8',newline='\n'); print('panel patched')
