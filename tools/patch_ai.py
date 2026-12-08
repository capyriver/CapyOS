from pathlib import Path
def edit(f,pairs):
    p=Path(f); s=p.read_text(encoding='utf-8')
    for a,b in pairs:
        assert a in s,(f,a[:90]); s=s.replace(a,b,1)
    p.write_text(s,encoding='utf-8',newline='\n')
edit('src/ai.inc',[("static int gAiWhich; /* 0 Claude, 1 ChatGPT (saved) */\n","")])
edit('src/q1.c',[
 ("enum { T_TR, T_WIN, T_CLIP, T_REC, T_CALC, T_NOTE, T_SRCH, T_SYS, T_WALL, T_SET, NT };","enum { T_TR, T_WIN, T_CLIP, T_REC, T_CALC, T_NOTE, T_SRCH, T_SYS, T_WALL, T_AI, T_SET, NT };"),
 ('L"Обои",L"Настройки"};','L"Обои",L"ИИ",L"Настройки"};'),
 ('  {L"Settings",L"Настройки",L"设置"},','  {L"Settings",L"Настройки",L"设置"},\n  {L"AI",L"ИИ",L"AI"},'),
 ("ID_SET_LANG0=700 /* ..702 */, ID_SET_ISL0=705 /* ..706 */ };","ID_SET_LANG0=700 /* ..729 */, ID_SET_ISL0=735 /* ..736 */,\n  ID_AI0=740 /* ..741 */, ID_AI_NEW=742, ID_AI_RELOAD=743, ID_AI_EXT=744 };"),
 ("static int gIslandMode;","static int gAiWhich; /* AI tab: 0 Claude, 1 ChatGPT */\nstatic int gIslandMode;"),
])
edit('src/q3.c',[
 ('wr_dw(k,L"IslandMode",gIslandMode);','wr_dw(k,L"IslandMode",gIslandMode); wr_dw(k,L"AIService",gAiWhich);'),
 ('gIslandMode=rd_dw(k,L"IslandMode",0)&1;','gIslandMode=rd_dw(k,L"IslandMode",0)&1; gAiWhich=rd_dw(k,L"AIService",0)&1;'),
])
edit('src/q6.c',[
 ('#include "wall.inc"\n','#include "wall.inc"\n#include "ai.inc"\n'),
 ("    case T_SET:","    case T_AI: { GpPointF st[8]={{cx,cy-7},{cx+1.8f,cy-1.8f},{cx+7,cy},{cx+1.8f,cy+1.8f},{cx,cy+7},{cx-1.8f,cy+1.8f},{cx-7,cy},{cx-1.8f,cy-1.8f}}; poly(st,8,c); circle(cx+6,cy-6,1.6f,c); } break;\n    case T_SET:"),
])
edit('src/q7.c',[
 ("case T_WALL: tab_wall(); break; case T_SET: tab_set(); break; }","case T_WALL: tab_wall(); break; case T_AI: tab_ai(); break; case T_SET: tab_set(); break; }"),
 ("gOX=ox; gOY=oy; gA=al;\n","gOX=ox; gOY=oy; gA=al; ai_origin(ox,oy);\n"),
 ("  DWORD rt=now()-gRipT; if(gRipT&&rt<450){","  ai_sync();\n  DWORD rt=now()-gRipT; if(gRipT&&rt<450){"),
 ("  if(id>=ID_SET_ISL0&&id<ID_SET_ISL0+2){ island_set(id-ID_SET_ISL0); return; }",
  "  if(id>=ID_SET_ISL0&&id<ID_SET_ISL0+2){ island_set(id-ID_SET_ISL0); return; }\n  if(id==ID_AI0||id==ID_AI0+1){ ai_select(id-ID_AI0); return; }\n  if(id==ID_AI_NEW){ ai_new_chat(); return; } if(id==ID_AI_RELOAD){ ai_reload(); return; } if(id==ID_AI_EXT){ ai_external(); return; }"),
])
edit('src/q8.c',[
 ("  if(!gHidden&&!gDragging) SetWindowPos(gW,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER);",
  "  if(!gHidden&&!gDragging) SetWindowPos(gW,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER);\n  if(gAi.shown) SetWindowPos(gAi.wnd,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); /* the chat stays above the panel */"),
 ("    if(LOWORD(wp)==WA_INACTIVE&&gOpen&&!gDragging&&!gDemo) set_open(0);","    if(LOWORD(wp)==WA_INACTIVE&&gOpen&&!gDragging&&!gDemo&&!ai_is((HWND)lp)) set_open(0);"),
 ("      if(gOpen&&!gOleDrag&&!gDemo&&GetForegroundWindow()!=gW){","      ai_sync();\n      if(gOpen&&!gOleDrag&&!gDemo&&GetForegroundWindow()!=gW&&!ai_owns_fg()){"),
 ("  case WM_DESTROY: wall_cleanup();","  case WM_DESTROY: ai_destroy(); wall_cleanup();"),
])
print('ai patched')
