param([string]$Args2="--stage-pos 62 --stage-clip", [int]$Warm=25, [int]$Sample=10)
$W=Split-Path -Parent $PSScriptRoot
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList "--dev --demo --stage-window --stage-size 1920x1080 $Args2" -PassThru
Start-Sleep -Seconds $Warm
$list=@(@{id=$p.Id;t='notchbar'}); Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -like '*CapyOSDev*' } | ForEach-Object { $list+=@{id=$_.ProcessId;t=([regex]::Match($_.CommandLine,'--type=([a-z-]+)')).Groups[1].Value} }
foreach($x in $list){ $x.c1=(Get-Process -Id $x.id -ErrorAction SilentlyContinue).TotalProcessorTime.TotalMilliseconds }
$gpu=$null; try { $gpu=Get-Counter -Counter '\GPU Engine(*)\Utilization Percentage' -SampleInterval $Sample -MaxSamples 1 -ErrorAction Stop } catch { Start-Sleep -Seconds $Sample }
$tot=0; foreach($x in $list){ $c=((Get-Process -Id $x.id -ErrorAction SilentlyContinue).TotalProcessorTime.TotalMilliseconds - $x.c1)/($Sample*10); $tot+=$c; if($c -gt 0.5){ "  {0,-12} {1,6:N1}% of a core" -f ($(if($x.t){$x.t}else{'browser'})),$c } }
"TOTAL CPU {0:N1}% of one core = {1:N2}% of the CPU ({2} threads)" -f $tot,($tot/[Environment]::ProcessorCount),[Environment]::ProcessorCount
if($gpu){ $sum=@{}; foreach($s in $gpu.CounterSamples){ foreach($x in $list){ if($s.InstanceName -like "pid_$($x.id)_*"){ $eng=($s.InstanceName -split 'engtype_')[1]; if(-not $sum[$eng]){$sum[$eng]=0}; $sum[$eng]+=$s.CookedValue } } }; ($sum.Keys | Where-Object { $sum[$_] -gt 0.05 } | ForEach-Object { "GPU {0}: {1:N1}%" -f $_,$sum[$_] }) -join '; ' }
Stop-Process -Id $p.Id -Force
