# GPU (3D engine) and CPU of the debug CapyOS copy and its WebView2 children, sampled for 12 seconds
param([int]$RootPid)
$kids = @($RootPid); $all = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Select-Object ProcessId, ParentProcessId
for ($i = 0; $i -lt 4; $i++) { foreach ($p in $all) { if ($kids -contains $p.ParentProcessId -and -not ($kids -contains $p.ProcessId)) { $kids += $p.ProcessId } } }
$n = [Environment]::ProcessorCount; $c1 = @{}; foreach ($k in $kids) { $pp = Get-Process -Id $k -ErrorAction SilentlyContinue; if ($pp) { $c1[$k] = $pp.TotalProcessorTime.TotalMilliseconds } }
$sum = 0.0; $cnt = 0
for ($i = 0; $i -lt 6; $i++) { $s = (Get-Counter '\GPU Engine(*engtype_3D)\Utilization Percentage' -SampleInterval 2 -MaxSamples 1).CounterSamples
  $v = ($s | Where-Object { $kids -contains [int]($_.InstanceName -replace '^pid_(\d+)_.*','$1') } | Measure-Object CookedValue -Sum).Sum; $sum += $v; $cnt++ }
$cpu = 0.0; foreach ($k in $c1.Keys) { $pp = Get-Process -Id $k -ErrorAction SilentlyContinue; if ($pp) { $cpu += ($pp.TotalProcessorTime.TotalMilliseconds - $c1[$k]) } }
"processes: $($kids.Count) | GPU 3D avg: {0:N1}% | CPU avg: {1:N1}% of all cores" -f ($sum / $cnt), ($cpu / 12000 / $n * 100)
