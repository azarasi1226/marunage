# tools/shots.py から呼ぶ。モックを開き、窓の中身だけを画像にして閉じる
# part は切り取る場所。「左 上 幅 高さ」を、拡大率をかける前の大きさで書く。空なら全部
param($exe, $out, $mock, $part)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class Win {
    public struct Rect { public int Left, Top, Right, Bottom; }
    public struct Dot { public int X, Y; }
    public delegate bool Each(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out Rect r);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out Rect r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref Dot p);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr d, uint f);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f);
    public static IntPtr Find(uint pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, l) => {
            uint p; Rect r;
            GetWindowThreadProcessId(h, out p);
            if (p == pid && IsWindowVisible(h) && GetWindowRect(h, out r) && r.Right - r.Left > 500) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
'@
[Win]::SetProcessDPIAware() | Out-Null
# WSLの中のexeをそのまま開くと、Windowsが実行してよいかを毎回聞く。自分で組み立てたものなので、Windows側に写して開く
$local = Join-Path $env:TEMP "marunage-shots-$PID.exe"
Copy-Item $exe $local -Force
$app = Start-Process $local -ArgumentList $mock -PassThru
try {
    for ($i = 0; $i -lt 200; $i++) {
        $window = [Win]::Find($app.Id)
        if ($window -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 50
    }
    if ($window -eq [IntPtr]::Zero) { throw "no window" }
    # 作業のじゃまをしないように、ほかの窓の後ろに置く
    [Win]::SetWindowPos($window, [IntPtr]1, 0, 0, 0, 0, 0x13) | Out-Null
    # 組み立てた直後は開くのが遅い。窓の中身ができるまで待つ
    $inner = New-Object Win+Rect
    for ($i = 0; $i -lt 200 -and $inner.Right -eq 0; $i++) {
        Start-Sleep -Milliseconds 50
        [Win]::GetClientRect($window, [ref]$inner) | Out-Null
    }
    Start-Sleep -Milliseconds 2200
    $outer = New-Object Win+Rect
    $at = New-Object Win+Dot
    [Win]::GetWindowRect($window, [ref]$outer) | Out-Null
    [Win]::GetClientRect($window, [ref]$inner) | Out-Null
    [Win]::ClientToScreen($window, [ref]$at) | Out-Null
    $all = New-Object Drawing.Bitmap ($outer.Right - $outer.Left), ($outer.Bottom - $outer.Top)
    $pen = [Drawing.Graphics]::FromImage($all)
    $dc = $pen.GetHdc()
    [Win]::PrintWindow($window, $dc, 2) | Out-Null
    $pen.ReleaseHdc($dc)
    $x, $y, $wide, $tall = 0, 0, $inner.Right, $inner.Bottom
    if ($part) {
        $scale = [Drawing.Graphics]::FromHwnd([IntPtr]::Zero).DpiX / 96
        $x, $y, $wide, $tall = $part.Split(" ") | ForEach-Object { [int]([double]$_ * $scale) }
    }
    $cut = New-Object Drawing.Rectangle ($at.X - $outer.Left + $x), ($at.Y - $outer.Top + $y), $wide, $tall
    $all.Clone($cut, [Drawing.Imaging.PixelFormat]::Format24bppRgb).Save($out)
} finally {
    Stop-Process -Id $app.Id
    $app.WaitForExit()
    Remove-Item $local
}
