param([string]$Close="")
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;using System.Collections.Generic;
public class YW{public delegate bool P(IntPtr h,IntPtr l);[DllImport("user32.dll")]static extern bool EnumWindows(P p,IntPtr l);[DllImport("user32.dll")]static extern int GetWindowText(IntPtr h,StringBuilder s,int n);[DllImport("user32.dll")]static extern int GetClassName(IntPtr h,StringBuilder s,int n);[DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);[DllImport("user32.dll")]static extern bool IsIconic(IntPtr h);[DllImport("user32.dll")]public static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
public static string L(){var r=new List<string>();EnumWindows((h,l)=>{var c=new StringBuilder(64);GetClassName(h,c,64);if(c.ToString()!="Chrome_WidgetWin_1"||!IsWindowVisible(h))return true;var t=new StringBuilder(200);GetWindowText(h,t,200);if(t.ToString().StartsWith("YouTube Music"))r.Add(h+(IsIconic(h)?"[min]":"")+" "+t);return true;},IntPtr.Zero);return string.Join(" | ",r);}}
'@
if($Close){ [YW]::PostMessage([IntPtr][int64]$Close,0x10,[IntPtr]::Zero,[IntPtr]::Zero)|Out-Null; Start-Sleep 5 }
[YW]::L()
