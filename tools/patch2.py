import sys
from pathlib import Path
root=Path(sys.argv[1])
def rep(f,a,b,cnt=1):
    p=root/f; s=p.read_text(encoding='utf-8'); assert s.count(a)>=1,(f,a[:60]); s=s.replace(a,b,cnt); p.write_text(s,encoding='utf-8',newline='\n')
rep('src/q1.c','static int gUiLang; /* 0 English, 1 Russian, 2 Simplified Chinese */','static int gUiLang; /* 0 English, 1 Russian, 2 Simplified Chinese */\nstatic int gDev; /* --dev: separate settings key and instance, for testing next to an installed copy */')
rep('src/q3.c','RegCreateKeyExW(HKEY_CURRENT_USER,L"Software\\CapyOS",0,0,0,KEY_ALL_ACCESS,0,&k,0)','RegCreateKeyExW(HKEY_CURRENT_USER,gDev?L"Software\\CapyOSDev":L"Software\\CapyOS",0,0,0,KEY_ALL_ACCESS,0,&k,0)')
rep('src/q8.c','  HANDLE mx=CreateMutexW(0,TRUE,L"CapyOS_SingleInstance_Mutex");\n  if(GetLastError()==ERROR_ALREADY_EXISTS){ HWND o=FindWindowW(L"CapyOSWnd",0); if(o) PostMessageW(o,WM_TOGGLE,0,0); return 0; }',
 '  gDev=wcsstr(GetCommandLineW(),L"--dev")!=0;\n  HANDLE mx=CreateMutexW(0,TRUE,gDev?L"CapyOS_Dev_Mutex":L"CapyOS_SingleInstance_Mutex");\n  if(GetLastError()==ERROR_ALREADY_EXISTS){ HWND o=FindWindowW(gDev?L"CapyOSDevWnd":L"CapyOSWnd",0); if(o) PostMessageW(o,WM_TOGGLE,0,0); return 0; }')
rep('src/q8.c','wc.lpszClassName=L"CapyOSWnd";\n','wc.lpszClassName=gDev?L"CapyOSDevWnd":L"CapyOSWnd";\n')
rep('src/q8.c','L"CapyOSWnd",L"CapyOS",WS_POPUP','wc.lpszClassName,L"CapyOS",WS_POPUP')
rep('src/q8.c','  if(demo&&wcsstr(GetCommandLineW(),L"--stress")) SetTimer(gW,16,350,0);',
 '  { LPWSTR cl=GetCommandLineW(); if(wcsstr(cl,L"--stage-window")){ WCHAR* v=wcsstr(cl,L"--stage-video \\""); if(v){ v+=15; WCHAR* e=wcschr(v,L\'"\'); if(e&&e-v<MAX_PATH){ memcpy(gWall.path,v,(e-v)*sizeof(WCHAR)); gWall.path[e-v]=0; gWall.mode=1; } } else gWall.mode=0; gSt.carousel=wcsstr(cl,L"--stage-carousel")!=0; gEdgeMode=3; if(!wall_enable()) wall_report_error(); } }\n  if(demo&&wcsstr(GetCommandLineW(),L"--stress")) SetTimer(gW,16,350,0);')
print('ok')
