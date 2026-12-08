param([int]$Secs=15,[string]$Out="rs.png",[string]$Args2="--stage-window")
Add-Type -AssemblyName System.Drawing
Add-Type 'using System;using System.Runtime.InteropServices;public class DP{[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();}'
[DP]::SetProcessDPIAware()|Out-Null
$exe=Join-Path $env:TEMP 'nbt\release\CapyOS.exe'
$p=Start-Process -FilePath $exe -ArgumentList $Args2 -PassThru
Start-Sleep -Seconds $Secs
$alive=!$p.HasExited
$b=New-Object System.Drawing.Bitmap 1600,900; $g=[System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(40,40,0,0,$b.Size); $b.Save("C:\Users\heatsin\AppData\Local\Temp\claude\aa7698c757acfbc1\4d453fec-f258-4747-9878-ca328ddc7132\scratchpad\$Out",[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $b.Dispose()
$p.Refresh(); "alive=$alive cpu={0:N1}s mem={1}MB" -f $p.TotalProcessorTime.TotalSeconds,[int]($p.WorkingSet64/1MB)
Stop-Process -Id $p.Id -Force -EA SilentlyContinue
