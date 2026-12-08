from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
lines = s.split('\n')
for i, l in enumerate(lines):
    if l.startswith('  SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",L"--mute-audio'):
        lines.insert(i + 1, '  if(gDev&&wcsstr(GetCommandLineW(),L"--stage-debug")){ WCHAR a[1200]; GetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",a,1100); wcscat(a,L" --remote-debugging-port=9333"); SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",a); } /* dev: inspect the scene page */')
        break
else:
    raise SystemExit('anchor not found')
p.write_text('\n'.join(lines), encoding='utf-8', newline='\n'); print('ok')
