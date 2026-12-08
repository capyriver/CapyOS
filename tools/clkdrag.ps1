param([int]$DX=300,[int]$DY=150,[string]$Grip="move")
$W=Split-Path -Parent $PSScriptRoot
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;using System.Collections.Generic;
public class CD{[StructLayout(LayoutKind.Sequential)]public struct R{public int l,t,r,b;}
public delegate bool P(IntPtr h,IntPtr l);[DllImport("user32.dll")]static extern bool EnumWindows(P p,IntPtr l);
[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")]public static extern bool GetClientRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern bool ClientToScreen(IntPtr h,ref System.Drawing.Point p);
[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();[DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);[DllImport("user32.dll")]public static extern void mouse_event(uint f,int x,int y,uint d,IntPtr e);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
public static List<IntPtr> L(uint pid){var r=new List<IntPtr>();EnumWindows((h,l)=>{uint p;GetWindowThreadProcessId(h,out p);if(p==pid&&IsWindowVisible(h)){var c=new StringBuilder(64);GetClassName(h,c,64);if(c.ToString().Contains("DesktopSkin"))r.Add(h);}return true;},IntPtr.Zero);return r;}
public static List<string> C(uint pid){var r=new List<string>();EnumWindows((h,l)=>{uint p;GetWindowThreadProcessId(h,out p);if(p==pid&&IsWindowVisible(h)){var c=new StringBuilder(64);GetClassName(h,c,64);r.Add(c.ToString());}return true;},IntPtr.Zero);return r;}}
'@ -ReferencedAssemblies System.Drawing
[CD]::SetProcessDPIAware()|Out-Null
$k='HKCU:\Software\CapyOSDev'; foreach($n in 'StageClockX','StageClockY','StageClockW','StageClockH'){ Remove-ItemProperty $k $n -EA SilentlyContinue }
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList "--dev --demo --stage-window --stage-size 1600x900 --stage-pos 62" -PassThru
Start-Sleep 12
"windows: " + ([CD]::C($p.Id) -join ',')
$h=[CD]::L($p.Id)[0]; $r=New-Object CD+R; [CD]::GetClientRect($h,[ref]$r)|Out-Null; $pt=New-Object System.Drawing.Point 0,0; [CD]::ClientToScreen($h,[ref]$pt)|Out-Null
$cw=$r.r; $ch=$r.b; $s=[Math]::Min($cw/1920,$ch/1080); $ox=$pt.X+($cw-1920*$s)/2; $oy=$pt.Y+($ch-1080*$s)/2
if($Grip -eq 'move'){ $gx=960; $gy=205 } elseif($Grip -eq 'r'){ $gx=700+520+10; $gy=205 } else { $gx=700+520+15; $gy=40+330+15 }
$sx=[int]($ox+$gx*$s); $sy=[int]($oy+$gy*$s); "client $cw x $ch scale $s grip $sx,$sy"
[CD]::SetCursorPos($sx,$sy)|Out-Null; Start-Sleep -m 800; [CD]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -m 300
for($i=1;$i -le 15;$i++){ [CD]::SetCursorPos([int]($sx+$DX*$i/15),[int]($sy+$DY*$i/15))|Out-Null; Start-Sleep -m 60 }
Start-Sleep -m 300; [CD]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep 3
$v=Get-ItemProperty $k; "saved clock: {0},{1} {2}x{3}" -f $v.StageClockX,$v.StageClockY,$v.StageClockW,$v.StageClockH
Stop-Process -Id $p.Id -Force
