param([string]$Args2="", [int]$Secs=20, [string]$Out="a", [int]$Ms=1500, [string]$Size="1600x900")
$W=Split-Path -Parent $PSScriptRoot
$d="$W\shots\$Out"; New-Item -ItemType Directory -Force $d | Out-Null; Get-ChildItem $d | Remove-Item -Force
$a="--dev --demo --stage-window --stage-size $Size --stage-dump `"$d`" --stage-dump-ms $Ms $Args2"
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList $a -PassThru
Start-Sleep -Seconds ([Math]::Max(1,$Secs-6)); $p.Refresh(); $c1=$p.TotalProcessorTime.TotalSeconds
Start-Sleep -Seconds 6; $p.Refresh(); $c2=$p.TotalProcessorTime.TotalSeconds
"cpu last 6s: {0:N0}% of one core; mem {1} MB" -f (($c2-$c1)/6*100), [int]($p.WorkingSet64/1MB)
Stop-Process -Id $p.Id -Force
"frames: " + (Get-ChildItem $d).Count

