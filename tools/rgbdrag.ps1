$W=Split-Path -Parent $PSScriptRoot
Add-Type @'
using System;using System.Runtime.InteropServices;
public class MD{[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();[DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);[DllImport("user32.dll")]public static extern void mouse_event(uint f,int x,int y,uint d,IntPtr e);}
'@
[MD]::SetProcessDPIAware()|Out-Null
$k='HKCU:\Software\CapyOSDev'; Set-ItemProperty $k EdgeColor 0xE8324F -Type DWord
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList "--dev --demo --tab 8 --rgb" -PassThru
Start-Sleep 4
[MD]::SetCursorPos(695,343); Start-Sleep -m 200; [MD]::mouse_event(2,0,0,0,[IntPtr]::Zero)
for($i=1;$i -le 10;$i++){ [MD]::SetCursorPos(695-$i*12,343-$i*10); Start-Sleep -m 40 }
[MD]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep -m 400
"after SV drag EdgeColor=#{0:X6} EdgeMode={1}" -f (Get-ItemProperty $k).EdgeColor,(Get-ItemProperty $k).EdgeMode
Stop-Process -Id $p.Id -Force
