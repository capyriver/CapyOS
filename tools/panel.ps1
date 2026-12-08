param([int]$Tab=9, [int]$Lang=1, [int]$Island=0, [string]$Out="p", [int]$Secs=5, [string]$Extra="")
$W=Split-Path -Parent $PSScriptRoot
$k='HKCU:\Software\CapyOSDev'; New-Item -Path $k -Force | Out-Null
Set-ItemProperty $k UILanguage $Lang -Type DWord; Set-ItemProperty $k IslandMode $Island -Type DWord; Set-ItemProperty $k Glass 0 -Type DWord
$d="$W\shots\$Out"; New-Item -ItemType Directory -Force $d | Out-Null; Get-ChildItem $d | Remove-Item -Force
$a="--dev --demo $Extra --panel-dump `"$d`""; if($Tab -ge 0){ $a="--dev --demo --tab $Tab $Extra --panel-dump `"$d`"" }
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList $a -PassThru
Start-Sleep -Seconds $Secs
Stop-Process -Id $p.Id -Force
$f=Get-ChildItem $d | Sort-Object Name | Select-Object -Last 1; "frames: " + (Get-ChildItem $d).Count + " last: " + $f.FullName

