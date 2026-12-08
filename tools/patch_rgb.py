from pathlib import Path
def edit(f,pairs,count=1):
    p=Path(f); s=p.read_text(encoding='utf-8')
    for a,b in pairs:
        assert a in s,(f,a[:90]); s=s.replace(a,b) if count==0 else s.replace(a,b,1)
    p.write_text(s,encoding='utf-8',newline='\n')
edit('src/rgb.inc',[("Wheel, square and sliders all move the same colour.","The square, hue strip and sliders all move the same colour.")])
edit('src/q1.c',[
 ("ID_AI_EXT=744 };","ID_AI_EXT=744,\n  ID_RGB_SV=750, ID_RGB_HUE=751, ID_RGB_R=752, ID_RGB_G=753, ID_RGB_B=754, ID_RGB_DONE=755, ID_RGB_PRE0=760 /* ..775 */ };"),
 ("static float gHv[720];","static float gHv[800];"),
])
edit('src/q2.c',[("id>0&&id<720","id>0&&id<800")],count=0)
edit('src/q6.c',[
 ('#include "ai.inc"\n','#include "ai.inc"\n#include "rgb.inc"\n'),
 ("static void tab_wall(void){\n","static void tab_wall(void){\n  if(gRgbOpen){ tab_rgb(); return; }\n"),
])
edit('src/q7.c',[
 ("  if(id==ID_RGB_PICK){ wall_pick_color(); wall_save(); kick(); return; }",
  "  if(id==ID_RGB_PICK){ rgb_open(); return; }\n  if(id==ID_RGB_DONE){ gRgbOpen=0; wall_save(); kick(); return; }\n  if(id>=ID_RGB_PRE0&&id<ID_RGB_PRE0+16){ DWORD c=RGB_PRESETS[id-ID_RGB_PRE0]; rgb_hsv(c); rgb_apply(c); wall_save(); return; }"),
 ("static void set_tab(int t){ if(t<0||t>=NT) return;","static void set_tab(int t){ if(t<0||t>=NT) return; if(t!=gTab) gRgbOpen=0;"),
])
edit('src/q8.c',[
 ("    if(gVolDrag){ vol_from_mouse(gVolDrag,x,y); kick(); return 0; }","    if(gVolDrag){ vol_from_mouse(gVolDrag,x,y); kick(); return 0; }\n    if(gRgbDrag){ rgb_from_mouse(gRgbDrag,x,y); return 0; }"),
 ("    if(gPressId==ID_VOL_SYS||gPressId==ID_VOL_ISL){","    if(gPressId>=ID_RGB_SV&&gPressId<=ID_RGB_B){ gRgbDrag=gPressId; rgb_from_mouse(gPressId,x,y); return 0; }\n    if(gPressId==ID_VOL_SYS||gPressId==ID_VOL_ISL){"),
 ("    if(gVolDrag){ gVolDrag=0; kick(); }","    if(gVolDrag){ gVolDrag=0; kick(); }\n    if(gRgbDrag){ gRgbDrag=0; wall_save(); kick(); }"),
])
print('rgb patched')
