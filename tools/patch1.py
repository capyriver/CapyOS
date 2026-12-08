import sys,re
from pathlib import Path
root=Path(sys.argv[1])
# --- platform_player.inc: keep the service selector, drop the separate popup player window
p=root/'src/platform_player.inc'; s=p.read_text(encoding='utf-8')
s=s[:s.index('/* Keep desktop widgets visible')]
old=s[s.index(' RECT r;GetWindowRect(h,&r);HWND prev'):s.index(' DestroyMenu(menu);gPlatformMenu=0;')]
new=' POINT cp;GetCursorPos(&cp);HWND prev=GetForegroundWindow();gPlatformMenu=1;SetForegroundWindow(h);\n int cmd=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_LEFTALIGN|TPM_BOTTOMALIGN|TPM_RIGHTBUTTON,cp.x,cp.y-8,0,h,NULL);\n'
s=s.replace(old,new)
s=s.replace('if(cmd>=PM_BASE&&cmd<PM_BASE+3){gPlatform=cmd-PM_BASE;platform_save();InvalidateRect(h,NULL,FALSE);}','if(cmd>=PM_BASE&&cmd<PM_BASE+3){gPlatform=cmd-PM_BASE;platform_save();}')
s=s.replace('/* Desktop source selector','/* Music service selector (used by the desktop scene\'s "..." button)')
p.write_text(s,encoding='utf-8',newline='\n')
# --- media bridge: timeline + album
p=root/'src/media_bridge.inc'; s=p.read_text(encoding='utf-8')
s=s.replace('typedef struct { WCHAR title[256], artist[256], source[256]; int valid, playing; BYTE *art; DWORD artlen; } MediaMsg;','typedef struct { WCHAR title[256], artist[256], source[256], album[256]; int valid, playing, pos, dur; BYTE *art; DWORD artlen; } MediaMsg;')
a='if(source){*source++=0;media_text(source,j->source);}'
b='if(source){*source++=0;char* ps=strchr(source,\'\t\');j->pos=-1;if(ps){*ps++=0;char* du=strchr(ps,\'\t\');if(du){*du++=0;char* al=strchr(du,\'\t\');if(al){*al++=0;media_text(al,j->album);}j->pos=atoi(ps);j->dur=atoi(du);}}media_text(source,j->source);}'
assert a in s; s=s.replace(a,b); p.write_text(s,encoding='utf-8',newline='\n')
# --- helper script
p=root/'media-session.ps1'; s=p.read_text(encoding='utf-8')
a="    [Console]::WriteLine(('DATA' + \"`t\" + (Enc $p.Title) + \"`t\" + (Enc $p.Artist) + \"`t\" + $status + \"`t\" + $art + \"`t\" + (Enc $s.SourceAppUserModelId)))"
assert a in s
b="""    $pos=-1; $dur=0
    try { $tl=$s.GetTimelineProperties(); $dur=[int64]($tl.EndTime.TotalMilliseconds - $tl.StartTime.TotalMilliseconds)
     if($dur -gt 0) { $pos=[double]$tl.Position.TotalMilliseconds; if($status -eq 'Playing') { $pos += ([DateTimeOffset]::UtcNow - $tl.LastUpdatedTime).TotalMilliseconds }; if($pos -lt 0){$pos=0}; if($pos -gt $dur){$pos=$dur}; $pos=[int64]$pos } else { $dur=0 }
    } catch { $pos=-1; $dur=0 }
    [Console]::WriteLine(('DATA' + "`t" + (Enc $p.Title) + "`t" + (Enc $p.Artist) + "`t" + $status + "`t" + $art + "`t" + (Enc $s.SourceAppUserModelId) + "`t" + $pos + "`t" + $dur + "`t" + (Enc $p.AlbumTitle)))"""
s=s.replace(a,b); s=s.replace('Sends only metadata and cover','Sends only metadata, playback position and cover')
p.write_text(s,encoding='utf-8',newline='\n')
# --- q8: message handlers
p=root/'src/q8.c'; s=p.read_text(encoding='utf-8')
a="    gPlaying=play; int artUpdated=0;"
b="    if(j->valid==1){ wcsncpy(gAlbum,j->album,255); gAlbum[255]=0; if(j->dur>0&&j->pos>=0){ double cur=gMediaPosMs+(gPlaying?(double)(now()-gMediaPosTick):0); if(changed||gMediaDurMs!=j->dur||gPlaying!=play||fabs(cur-j->pos)>900){ gMediaPosMs=j->pos; gMediaPosTick=now(); } gMediaDurMs=j->dur; } else { gMediaDurMs=0; gMediaPosMs=-1; } } else { gAlbum[0]=0; gMediaDurMs=0; gMediaPosMs=-1; }\n    gPlaying=play; int artUpdated=0;"
assert a in s; s=s.replace(a,b)
a="  case WM_WALLFOUND: wall_search_done((WallSearchJob*)lp); return 0;"
b="  case WM_WALLFOUND: wall_search_done((WallSearchJob*)lp); return 0;\n  case WM_WALLDATA: wall_data((StRes*)lp); return 0;\n  case WM_WALLCLICK: wall_click(wp,lp); kick(); return 0;\n  case WM_MEASUREITEM: platform_menu_measure((MEASUREITEMSTRUCT*)lp,h); return TRUE;\n  case WM_DRAWITEM: platform_menu_draw((DRAWITEMSTRUCT*)lp,h); return TRUE;"
assert a in s; s=s.replace(a,b)
a="gMon=mi.rcMonitor; frame_hz_update(); upd_win_target(); kick(); return 0; }"
b="gMon=mi.rcMonitor; frame_hz_update(); upd_win_target(); kick(); if(gWall.enabled&&!gSt.preview){ wall_disable(); SetTimer(gW,22,1500,0); } return 0; }"
assert a in s; s=s.replace(a,b)
p.write_text(s,encoding='utf-8',newline='\n')
# --- resources
p=root/'src/res.rc'; s=p.read_text(encoding='utf-8')
if '410 RCDATA' not in s: s=s.rstrip('\n')+'\n410 RCDATA "fonts/SixCaps.ttf"\n411 RCDATA "fonts/Caprasimo-Regular.ttf"\n'
p.write_text(s,encoding='utf-8',newline='\n')
print('ok')
