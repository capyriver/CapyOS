Add-Type -AssemblyName System.Drawing
Add-Type 'using System;using System.Runtime.InteropServices;public class IS{[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();[DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);[DllImport("user32.dll")]public static extern int GetSystemMetrics(int i);}'
[IS]::SetProcessDPIAware()|Out-Null
$sw=[IS]::GetSystemMetrics(0); $d="C:\Users\heatsin\AppData\Local\Temp\claude\aa7698c757acfbc1\4d453fec-f258-4747-9878-ca328ddc7132\scratchpad"
function Shot($n){ $b=New-Object System.Drawing.Bitmap 760,200; $g=[System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen([int]($sw/2-380),0,0,0,$b.Size); $b.Save("$d\$n",[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $b.Dispose() }
[IS]::SetCursorPos([int]($sw/2), 600)|Out-Null
$p=Start-Process -FilePath (Join-Path $env:TEMP 'nbt\release\CapyOS.exe') -ArgumentList '--stage-window' -PassThru
Start-Sleep 8; Shot 'isl1.png'
$p.Refresh(); $c1=$p.TotalProcessorTime.TotalMilliseconds; Start-Sleep 10; $p.Refresh(); "idle cpu: {0:N2}% of a core (10 s), mem {1} MB" -f (($p.TotalProcessorTime.TotalMilliseconds-$c1)/100),[int]($p.WorkingSet64/1MB)
[IS]::SetCursorPos([int]($sw/2), 25)|Out-Null; Start-Sleep -m 1200; Shot 'isl2.png'
[IS]::SetCursorPos([int]($sw/2), 600)|Out-Null
Stop-Process -Id $p.Id -Force
