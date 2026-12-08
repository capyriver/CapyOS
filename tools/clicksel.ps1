param([string[]]$Sel,[string]$Out="menu.png",[string]$Eval="")
$W=Split-Path -Parent $PSScriptRoot
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public class CS{[StructLayout(LayoutKind.Sequential)]public struct PT{public int x,y;}
public delegate bool P(IntPtr h,IntPtr l);[DllImport("user32.dll")]static extern bool EnumWindows(P p,IntPtr l);
[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")]public static extern bool ClientToScreen(IntPtr h,ref PT p);[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);[DllImport("user32.dll")]public static extern void mouse_event(uint f,int x,int y,uint d,IntPtr e);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
public static IntPtr Skin(uint pid){IntPtr r=IntPtr.Zero;EnumWindows((h,l)=>{uint p;GetWindowThreadProcessId(h,out p);var c=new StringBuilder(64);GetClassName(h,c,64);if(p==pid&&IsWindowVisible(h)&&c.ToString().Contains("DesktopSkin")){r=h;return false;}return true;},IntPtr.Zero);return r;}}
'@
[CS]::SetProcessDPIAware()|Out-Null
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList "--dev --demo --stage-window --stage-size 1600x900 --stage-pos 62 --stage-debug" -PassThru
Start-Sleep 12; $h=[CS]::Skin($p.Id)
foreach($s in $Sel){ $xy=(& node "$env:TEMP\rect.mjs" $s | ConvertFrom-Json); $pt=New-Object CS+PT; $pt.x=$xy[0]; $pt.y=$xy[1]; [CS]::ClientToScreen($h,[ref]$pt)|Out-Null; "click $s at $($pt.x),$($pt.y)"
  [CS]::SetCursorPos($pt.x,$pt.y)|Out-Null; Start-Sleep -m 400; [CS]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -m 60; [CS]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep 2 }
$o=New-Object CS+PT; [CS]::ClientToScreen($h,[ref]$o)|Out-Null
$bmp=New-Object System.Drawing.Bitmap 1600,900; $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($o.x,$o.y,0,0,$bmp.Size); $bmp.Save("C:\Users\heatsin\AppData\Local\Temp\claude\aa7698c757acfbc1\4d453fec-f258-4747-9878-ca328ddc7132\scratchpad\$Out",[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()
if($Eval){ & node (Join-Path $env:TEMP 'ev.mjs') $Eval }
Stop-Process -Id $p.Id -Force
