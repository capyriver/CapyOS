$ErrorActionPreference = 'Continue'
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$S = "$env:TEMP\claude\aa7698c757acfbc1\4d453fec-f258-4747-9878-ca328ddc7132\scratchpad"
$R = "C:\Users\heatsin\AppData\Local\Claude-Data\claude_pzs8sxrjxfjjc\scratch-workspaces\53867b77-a913-45af-9982-86736a0c9e80\804e3eb2-0f06-4a8d-8586-090707838809\scratch-2026-11-16-5982b3"
Set-Location "$R\nb-port"; cargo build --release --target-dir "$env:TEMP\nb-tier" 2>&1 | Select-Object -Last 1
Get-Process CapyOS -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$env:TEMP\nb-tier\*" } | Stop-Process -Force
New-ItemProperty -Path HKCU:\Software\CapyOSDev -Name UILanguage -Value 0 -PropertyType DWord -Force | Out-Null
$p = Start-Process -FilePath "$env:TEMP\nb-tier\release\CapyOS.exe" -ArgumentList '--dev','--offscreen','--demo','--stage-window','--stage-debug','--stage-size','3840x2160','--quit-after','40' -PassThru; Start-Sleep 9
node "$S\cdpstill.mjs" "$S\still" "$S\rec_art.jpg"; $p.WaitForExit(45000) | Out-Null
$env:CAPYOS_TOUR_TRACK = 'Amazing Grace|Traditional'; $env:CAPYOS_TOUR_ART = "$S\rec_art.jpg"
python "$R\tools\make_hero.py" "$env:TEMP\nb-tier\release\CapyOS.exe" "$S\still\desk.png" "$S\hero"
