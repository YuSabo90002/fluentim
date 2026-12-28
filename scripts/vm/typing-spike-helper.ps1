# fluentim typing-route spike helper (Windows PowerShell 5.1).
#
# Started by an on-demand interactive scheduled task (schtasks /it, no stored
# password) that scripts/vm/typing-spike.sh creates over SSH, so this script
# runs in the logged-on user's desktop session. It never runs from SSH directly.
#
# Modes:
#   spike  (default) refuse if any Notepad exists; open its own Notepad on a
#          fresh empty temp file; type "fluentim 123" with SendInput using US
#          virtual-key and scan codes (never KEYEVENTF_UNICODE, clipboard or
#          WM_CHAR); read the text back through UI Automation; close its own
#          Notepad without saving; record session, lock, package/AppContainer
#          facts for Notepad and Edge, and the Windows build.
#   open   open its own Notepad on a fresh empty temp file and leave it open
#          (used by scripts/tests/typing-spike-cleanup-test.sh).
#   read   read the UI Automation text of the Notepad window of -NotepadPid.
#   close  close -NotepadPid (only if it is a Notepad process) without saving and delete
#          -TempFile (both default to what -Mode open recorded in notepad.pid / notepad.file).
#   ime    (scripts/vm/tsf-check.sh) like spike, but with the fluentim text service: open its
#          own -Target (Notepad, or Edge with a fresh profile on a data: page with one
#          textarea, or with edgepw one password input, whose value reads back empty),
#          make the fluentim profile the session's input method
#          (ITfInputProcessorProfileMgr::ActivateProfile, TF_IPPMF_FORSESSION) after the target
#          is open, or with -Via start before it starts (the target starts with fluentim), wait
#          -WaitMs for the engine, type the keys of ime-keys.txt next to this script
#          (a-z, A-Z with Shift, space, '-', ',', '.', "\n" for Enter, "\b" for Backspace, "\J" Ctrl+J, "\K" Ctrl+K,
#          "\L" "\R" "\U" "\D" the arrows, "\E" Escape, "\w" a 2-second pause, "\C" a click on the last
#          row of the candidate window, "\S" a screenshot screen-N.png next to this script, "\X" the settings
#          app from the menu of the taskbar's mode indicator (field settings_app; last key), "\Z"
#          Hankaku/Zenkaku, "\A" Alt+` of a US keyboard (scan codes only), "\Q" Kanji, "\M" Muhenkan, "\H" Henkan) with
#          SendInput, read the
#          text back through UI Automation before each Enter and at the end, record the candidate
#          window (AutomationId IME_Candidate_Window) after each Ctrl+J, Ctrl+K, arrow, Escape
#          and click (cand_N: its name, the selected candidate, and whether it belongs to the
#          target's process; or none; cand_win_N: the window by its class), close the target without
#          saving (Edge: end the processes of its own profile and delete the profile) and give
#          the session back its previous input method.
#
# Output: UTF-8 (no BOM, LF) "field: value" lines in result.txt next to this
# script, written to result.tmp first and then renamed, so the runner never
# reads a partial file. While a Notepad of its own is open, its PID and temp file are kept in
# notepad.pid and notepad.file so the runner can end it after a timeout.
#
# This file is ASCII only on purpose (PowerShell 5.1 reads BOM-less scripts in
# the ANSI code page).
param(
  [ValidateSet('spike', 'open', 'read', 'close', 'ime')]
  [string]$Mode = 'spike',
  [int]$WaitMs = 8000,
  [ValidateSet('notepad', 'edge', 'edgepw')]
  [string]$Target = 'notepad',
  [int]$NotepadPid = 0,
  [string]$TempFile = '',
  [ValidateSet('api', 'start')]
  [string]$Via = 'api'
)

$ErrorActionPreference = 'Stop'
$Expected = 'fluentim 123'
$Dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ResultPath = Join-Path $Dir 'result.txt'
$ResultTmp = Join-Path $Dir 'result.tmp'
$PidPath = Join-Path $Dir 'notepad.pid'
$FilePath = Join-Path $Dir 'notepad.file'
$Utf8 = New-Object System.Text.UTF8Encoding $false

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class SpikeNative {
  [StructLayout(LayoutKind.Sequential)]
  public struct KEYBDINPUT {
    public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo;
  }
  [StructLayout(LayoutKind.Sequential)]
  public struct MOUSEINPUT {
    public int dx; public int dy; public uint mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo;
  }
  [StructLayout(LayoutKind.Explicit)]
  public struct INPUTUNION {
    [FieldOffset(0)] public MOUSEINPUT mi;
    [FieldOffset(0)] public KEYBDINPUT ki;
  }
  [StructLayout(LayoutKind.Sequential)]
  public struct INPUT { public uint type; public INPUTUNION u; }

  public const uint INPUT_KEYBOARD = 1;
  public const uint KEYEVENTF_KEYUP = 0x0002;
  public const uint KEYEVENTF_SCANCODE = 0x0008;

  [DllImport("user32.dll", SetLastError = true)]
  public static extern uint SendInput(uint n, INPUT[] inputs, int size);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint a, uint b, bool attach);
  [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder sb, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder sb, int n);
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayout(string id, uint flags);
  [DllImport("user32.dll")] public static extern bool UnloadKeyboardLayout(IntPtr hkl);
  [DllImport("user32.dll")] public static extern int GetKeyboardLayoutList(int n, IntPtr[] list);
  [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
  [DllImport("user32.dll", SetLastError = true)] public static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);
  [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
  public static extern bool GetUserObjectInformation(IntPtr h, int index, StringBuilder buf, int len, out int needed);
  [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr h);
  [DllImport("kernel32.dll", SetLastError = true)] public static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
  [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
  public static extern int GetPackageFullName(IntPtr proc, ref uint len, StringBuilder name);
  [DllImport("advapi32.dll", SetLastError = true)] public static extern bool OpenProcessToken(IntPtr proc, uint access, out IntPtr token);
  [DllImport("advapi32.dll", SetLastError = true)]
  public static extern bool GetTokenInformation(IntPtr token, int cls, out uint info, uint len, out uint ret);
  [DllImport("wtsapi32.dll", SetLastError = true)]
  public static extern bool WTSQuerySessionInformation(IntPtr server, int session, int cls, out IntPtr buf, out uint bytes);
  [DllImport("wtsapi32.dll")] public static extern void WTSFreeMemory(IntPtr p);

  public static List<IntPtr> TopWindowsOf(HashSet<uint> pids) {
    var found = new List<IntPtr>();
    EnumWindows((h, l) => {
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (pids.Contains(pid) && IsWindowVisible(h)) found.Add(h);
      return true;
    }, IntPtr.Zero);
    return found;
  }

  public static List<IntPtr> WindowsWithClass(string cls) {
    var found = new List<IntPtr>();
    EnumWindows((h, l) => {
      var sb = new StringBuilder(256); GetClassName(h, sb, 256);
      if (sb.ToString() == cls) found.Add(h);
      return true;
    }, IntPtr.Zero);
    return found;
  }

  public static string Title(IntPtr h) { var sb = new StringBuilder(512); GetWindowText(h, sb, 512); return sb.ToString(); }

  [DllImport("user32.dll")] public static extern void SwitchToThisWindow(IntPtr h, bool altTab);

  public static string Describe(IntPtr h) {
    if (h == IntPtr.Zero) return "none";
    var sb = new StringBuilder(256); GetClassName(h, sb, 256);
    uint pid; GetWindowThreadProcessId(h, out pid);
    return "class=" + sb.ToString() + " pid=" + pid;
  }

  // Bring our own window to the foreground without sending any input to another window.
  // Returns the name of the first method that worked, or "" when none did.
  public static string Focus(IntPtr h) {
    ShowWindow(h, 9); // SW_RESTORE
    if (GetForegroundWindow() == h) return "already";
    SetForegroundWindow(h);
    System.Threading.Thread.Sleep(200);
    if (GetForegroundWindow() == h) return "SetForegroundWindow";
    uint pid;
    uint fgThread = GetWindowThreadProcessId(GetForegroundWindow(), out pid);
    uint me = GetCurrentThreadId();
    bool attached = fgThread != 0 && fgThread != me && AttachThreadInput(me, fgThread, true);
    BringWindowToTop(h);
    SetForegroundWindow(h);
    if (attached) AttachThreadInput(me, fgThread, false);
    System.Threading.Thread.Sleep(200);
    if (GetForegroundWindow() == h) return "AttachThreadInput+SetForegroundWindow";
    SwitchToThisWindow(h, true);
    System.Threading.Thread.Sleep(300);
    if (GetForegroundWindow() == h) return "SwitchToThisWindow";
    ShowWindow(h, 6); // SW_MINIMIZE
    System.Threading.Thread.Sleep(300);
    ShowWindow(h, 9); // SW_RESTORE
    SetForegroundWindow(h);
    System.Threading.Thread.Sleep(300);
    if (GetForegroundWindow() == h) return "minimize+restore";
    return "";
  }

  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; }
  public static string ClickPoint = "";
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint flags);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);

  public static bool OwnsPoint(IntPtr h, int x, int y) {
    var p = new POINT(); p.X = x; p.Y = y;
    IntPtr w = WindowFromPoint(p);
    return w != IntPtr.Zero && GetAncestor(w, 2) == h; // GA_ROOT
  }

  // Foreground lock fallback: raise our own window topmost and left-click inside it, but only
  // after WindowFromPoint proves the point belongs to our own window. No input goes elsewhere.
  // (rx, ry, rw, rh) is the document area; the first point on a 9x9 grid inside it that belongs
  // to our own window is clicked (shell flyouts such as an open Start menu may cover the centre).
  public static string ClickOwn(IntPtr h, int rx, int ry, int rw, int rh) {
    SetWindowPos(h, new IntPtr(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0040); // HWND_TOPMOST, NOSIZE|NOMOVE|SHOWWINDOW
    System.Threading.Thread.Sleep(300);
    try {
      int x = -1, y = -1;
      for (int i = 1; i <= 9 && x < 0; i++)
        for (int j = 1; j <= 9 && x < 0; j++) {
          int px = rx + rw * j / 10, py = ry + rh * i / 10;
          if (OwnsPoint(h, px, py)) { x = px; y = py; }
        }
      if (x < 0) {
        var p = new POINT(); p.X = rx + rw / 2; p.Y = ry + rh / 2;
        return "no point of the own window is uncovered (centre is " + Describe(GetAncestor(WindowFromPoint(p), 2)) + ")";
      }
      ClickPoint = x + "," + y;
      int vx = GetSystemMetrics(76), vy = GetSystemMetrics(77), vw = GetSystemMetrics(78), vh = GetSystemMetrics(79);
      var inputs = new INPUT[3];
      for (int i = 0; i < 3; i++) {
        inputs[i].type = 0; // INPUT_MOUSE
        inputs[i].u.mi.dx = (int)(((long)(x - vx) * 65535) / Math.Max(1, vw - 1));
        inputs[i].u.mi.dy = (int)(((long)(y - vy) * 65535) / Math.Max(1, vh - 1));
      }
      inputs[0].u.mi.dwFlags = 0x0001 | 0x8000 | 0x4000; // MOVE|ABSOLUTE|VIRTUALDESK
      inputs[1].u.mi.dwFlags = 0x0002 | 0x8000 | 0x4000; // LEFTDOWN
      inputs[2].u.mi.dwFlags = 0x0004 | 0x8000 | 0x4000; // LEFTUP
      SendInput(1, new INPUT[] { inputs[0] }, Marshal.SizeOf(typeof(INPUT)));
      System.Threading.Thread.Sleep(150);
      if (!OwnsPoint(h, x, y)) return "click target changed before the click";
      SendInput(2, new INPUT[] { inputs[1], inputs[2] }, Marshal.SizeOf(typeof(INPUT)));
      System.Threading.Thread.Sleep(400);
      return GetForegroundWindow() == h ? "" : "click did not activate the own window";
    } finally {
      SetWindowPos(h, new IntPtr(-2), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010); // HWND_NOTOPMOST, NOACTIVATE
    }
  }

  public static uint Key(ushort vk, ushort scan) {
    var inputs = new INPUT[2];
    inputs[0].type = INPUT_KEYBOARD; inputs[0].u.ki.wVk = vk; inputs[0].u.ki.wScan = scan; inputs[0].u.ki.dwFlags = 0;
    inputs[1].type = INPUT_KEYBOARD; inputs[1].u.ki.wVk = vk; inputs[1].u.ki.wScan = scan; inputs[1].u.ki.dwFlags = KEYEVENTF_KEYUP;
    return SendInput(2, inputs, Marshal.SizeOf(typeof(INPUT)));
  }

  // Alt+<key> by scan codes only, as a keyboard sends them (the layout picks the keys).
  public static uint AltScan(ushort scan) {
    var inputs = new INPUT[4];
    for (int i = 0; i < 4; i++) inputs[i].type = INPUT_KEYBOARD;
    inputs[0].u.ki.wScan = 0x38; inputs[0].u.ki.dwFlags = KEYEVENTF_SCANCODE;
    inputs[1].u.ki.wScan = scan; inputs[1].u.ki.dwFlags = KEYEVENTF_SCANCODE;
    inputs[2].u.ki.wScan = scan; inputs[2].u.ki.dwFlags = KEYEVENTF_SCANCODE | KEYEVENTF_KEYUP;
    inputs[3].u.ki.wScan = 0x38; inputs[3].u.ki.dwFlags = KEYEVENTF_SCANCODE | KEYEVENTF_KEYUP;
    return SendInput(4, inputs, Marshal.SizeOf(typeof(INPUT)));
  }

  // Ctrl+<vk>: Ctrl down, key down, key up, Ctrl up (US virtual-key and scan codes).
  public static uint CtrlKey(ushort vk, ushort scan) {
    var inputs = new INPUT[4];
    for (int i = 0; i < 4; i++) inputs[i].type = INPUT_KEYBOARD;
    inputs[0].u.ki.wVk = 0x11; inputs[0].u.ki.wScan = 0x1D;
    inputs[1].u.ki.wVk = vk; inputs[1].u.ki.wScan = scan;
    inputs[2].u.ki.wVk = vk; inputs[2].u.ki.wScan = scan; inputs[2].u.ki.dwFlags = KEYEVENTF_KEYUP;
    inputs[3].u.ki.wVk = 0x11; inputs[3].u.ki.wScan = 0x1D; inputs[3].u.ki.dwFlags = KEYEVENTF_KEYUP;
    return SendInput(4, inputs, Marshal.SizeOf(typeof(INPUT)));
  }

  // Shift+<vk>: Shift down, key down, key up, Shift up (an upper-case letter).
  public static uint ShiftKey(ushort vk, ushort scan) {
    var inputs = new INPUT[4];
    for (int i = 0; i < 4; i++) inputs[i].type = INPUT_KEYBOARD;
    inputs[0].u.ki.wVk = 0x10; inputs[0].u.ki.wScan = 0x2A;
    inputs[1].u.ki.wVk = vk; inputs[1].u.ki.wScan = scan;
    inputs[2].u.ki.wVk = vk; inputs[2].u.ki.wScan = scan; inputs[2].u.ki.dwFlags = KEYEVENTF_KEYUP;
    inputs[3].u.ki.wVk = 0x10; inputs[3].u.ki.wScan = 0x2A; inputs[3].u.ki.dwFlags = KEYEVENTF_KEYUP;
    return SendInput(4, inputs, Marshal.SizeOf(typeof(INPUT)));
  }

  public static string PackageOf(uint pid) {
    IntPtr p = OpenProcess(0x1000, false, pid); // PROCESS_QUERY_LIMITED_INFORMATION
    if (p == IntPtr.Zero) return "error: OpenProcess " + Marshal.GetLastWin32Error();
    try {
      uint len = 0;
      int rc = GetPackageFullName(p, ref len, null);
      if (rc == 15700) return "none"; // APPMODEL_ERROR_NO_PACKAGE
      var sb = new StringBuilder((int)len + 1);
      rc = GetPackageFullName(p, ref len, sb);
      return rc == 0 ? sb.ToString() : "error: GetPackageFullName " + rc;
    } finally { CloseHandle(p); }
  }

  public static string AppContainerOf(uint pid) {
    IntPtr p = OpenProcess(0x1000, false, pid);
    if (p == IntPtr.Zero) return "error: OpenProcess " + Marshal.GetLastWin32Error();
    try {
      IntPtr tok;
      if (!OpenProcessToken(p, 0x0008, out tok)) return "error: OpenProcessToken " + Marshal.GetLastWin32Error();
      try {
        uint v, ret;
        if (!GetTokenInformation(tok, 29, out v, 4, out ret)) return "error: GetTokenInformation " + Marshal.GetLastWin32Error(); // TokenIsAppContainer
        return v != 0 ? "yes" : "no";
      } finally { CloseHandle(tok); }
    } finally { CloseHandle(p); }
  }

  public static string InputDesktop() {
    IntPtr d = OpenInputDesktop(0, false, 0x0001); // DESKTOP_READOBJECTS
    if (d == IntPtr.Zero) return "unavailable (error " + Marshal.GetLastWin32Error() + ")";
    try {
      var sb = new StringBuilder(256); int needed;
      return GetUserObjectInformation(d, 2, sb, 512, out needed) ? sb.ToString() : "unknown"; // UOI_NAME
    } finally { CloseDesktop(d); }
  }

  public static int SessionInt(int session, int cls) {
    IntPtr buf; uint bytes;
    if (!WTSQuerySessionInformation(IntPtr.Zero, session, cls, out buf, out bytes)) return -1;
    try { return bytes >= 4 ? Marshal.ReadInt32(buf) : (bytes >= 2 ? Marshal.ReadInt16(buf) : -1); } finally { WTSFreeMemory(buf); }
  }
}
'@

[void][SpikeNative]::SetProcessDPIAware()  # UIA rectangles and SendInput both in physical pixels

$script:Fields = New-Object System.Collections.Generic.List[string]
function Add-Field([string]$name, [string]$value) {
  # One line per field: CR, LF and TAB are written as \r, \n, \t (other characters as they are).
  $v = $value -replace "`r", '\r' -replace "`n", '\n' -replace "`t", '\t'
  $script:Fields.Add("${name}: $v")
}
function Write-Result {
  [System.IO.File]::WriteAllText($ResultTmp, (($script:Fields -join "`n") + "`n"), $Utf8)
  Move-Item -LiteralPath $ResultTmp -Destination $ResultPath -Force
}

function Get-NotepadPids {
  @(Get-Process -Name notepad -ErrorAction SilentlyContinue | ForEach-Object { [uint32]$_.Id })
}
function Get-NotepadWindowCount {
  # Classic Notepad uses class "Notepad"; Windows 11 Notepad also registers "Notepad".
  ([SpikeNative]::WindowsWithClass('Notepad')).Count
}

# Make our own window the foreground window without sending input to any other window.
# Returns the method that worked, or '' (failure detail in $script:ForegroundDetail).
function Set-OwnForeground([IntPtr]$hwnd) {
  $script:ForegroundDetail = ''
  $method = [SpikeNative]::Focus($hwnd)
  if (-not $method) {
    try {
      [System.Windows.Automation.AutomationElement]::FromHandle($hwnd).SetFocus()
      Start-Sleep -Milliseconds 300
      if ([SpikeNative]::GetForegroundWindow() -eq $hwnd) { $method = 'UIA SetFocus' }
    } catch { }
  }
  if (-not $method) {
    $doc = Get-DocumentElement $hwnd
    if ($doc) {
      $r = $doc.Current.BoundingRectangle
      $err = [SpikeNative]::ClickOwn($hwnd, [int]$r.X, [int]$r.Y, [int]$r.Width, [int]$r.Height)
      if (-not $err) { $method = "mouse click inside own window at $([SpikeNative]::ClickPoint) (verified by WindowFromPoint)" }
      else { $script:ForegroundDetail = $err }
    }
  }
  return $method
}

# Start a new Notepad on a fresh empty temp file and find its top-level window
# by the unique file name in its title. Returns @{ Pid; Hwnd; File }.
function Open-OwnNotepad {
  $file = Join-Path $env:TEMP ('fluentim-typing-spike-' + [guid]::NewGuid().ToString('N') + '.txt')
  [System.IO.File]::WriteAllBytes($file, [byte[]]@())
  $stem = [System.IO.Path]::GetFileNameWithoutExtension($file)
  Start-Process -FilePath "$env:WINDIR\System32\notepad.exe" -ArgumentList ('"' + $file + '"') | Out-Null
  $deadline = (Get-Date).AddSeconds(30)
  while ((Get-Date) -lt $deadline) {
    $pids = New-Object 'System.Collections.Generic.HashSet[uint32]'
    foreach ($p in Get-NotepadPids) { [void]$pids.Add($p) }
    foreach ($h in [SpikeNative]::TopWindowsOf($pids)) {
      if ([SpikeNative]::Title($h).Contains($stem)) {
        $wpid = [uint32]0
        [void][SpikeNative]::GetWindowThreadProcessId($h, [ref]$wpid)
        [System.IO.File]::WriteAllText($PidPath, "$wpid", $Utf8)
        [System.IO.File]::WriteAllText($FilePath, $file, $Utf8)
        return @{ Pid = $wpid; Hwnd = $h; File = $file }
      }
    }
    Start-Sleep -Milliseconds 250
  }
  throw "notepad window for $stem did not appear"
}

function Find-NotepadWindow([uint32]$procId) {
  $set = New-Object 'System.Collections.Generic.HashSet[uint32]'
  [void]$set.Add($procId)
  $wins = [SpikeNative]::TopWindowsOf($set)
  if ($wins.Count -eq 0) { return [IntPtr]::Zero }
  return $wins[0]
}

function Get-DocumentElement([IntPtr]$hwnd) {
  $root = [System.Windows.Automation.AutomationElement]::FromHandle($hwnd)
  foreach ($type in @([System.Windows.Automation.ControlType]::Document, [System.Windows.Automation.ControlType]::Edit)) {
    $cond = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)
    $el = $root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
    if ($el) { return $el }
  }
  return $null
}

function Read-DocumentText([IntPtr]$hwnd) {
  $el = Get-DocumentElement $hwnd
  if (-not $el) { throw 'no Document/Edit element in the Notepad window' }
  $tp = $null
  if ($el.TryGetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern, [ref]$tp)) {
    return @{ Text = $tp.DocumentRange.GetText(-1); Via = 'TextPattern ' + $el.Current.ClassName }
  }
  $vp = $null
  if ($el.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) {
    return @{ Text = $vp.Current.Value; Via = 'ValuePattern ' + $el.Current.ClassName }
  }
  throw 'document element has neither TextPattern nor ValuePattern'
}

$NotepadState = Join-Path $env:LOCALAPPDATA 'Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState'

function Find-Elements($root, $controlType) {
  $cond = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $controlType)
  return @($root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond))
}

function Invoke-Element($el) {
  $ip = $null
  if (-not $el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { return $false }
  $ip.Invoke()
  return $true
}

# Close our own tab through Notepad's own UI: Ctrl+W into our own window (only while it is the
# foreground window), then "Don't save" (ContentDialog SecondaryButton, invoked through UI
# Automation) if Notepad asks. Closing the tab, not the window, keeps Windows 11 Notepad's
# session restore from keeping the tab.
function Close-OwnTab([IntPtr]$hwnd) {
  $method = Set-OwnForeground $hwnd
  if (-not $method) { return 'own window could not be made foreground' }
  if ([SpikeNative]::GetForegroundWindow() -ne $hwnd) { return 'own window lost the foreground' }
  [void][SpikeNative]::CtrlKey(0x57, 0x11)  # Ctrl+W
  $root = [System.Windows.Automation.AutomationElement]::FromHandle($hwnd)
  $deadline = (Get-Date).AddSeconds(5)
  while ((Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 300
    if (-not [SpikeNative]::IsWindowVisible($hwnd)) { return 'ctrl+w' }
    try {
      $dont = Find-Elements $root ([System.Windows.Automation.ControlType]::Button) | Where-Object { $_.Current.AutomationId -eq 'SecondaryButton' } | Select-Object -First 1
    } catch { return 'ctrl+w' }
    if ($dont) {
      $name = $dont.Current.Name
      if (-not (Invoke-Element $dont)) { return "ctrl+w; don't-save button not invokable" }
      return "ctrl+w + don't save ($name)"
    }
  }
  return 'ctrl+w (window still open, no prompt seen)'
}

# Close our own Notepad without saving: its own tab via UI Automation first, then end the
# process if it is still there. Reports whether the temp file got content (saved) and whether
# Notepad kept any session-restore state that names the temp file.
function Close-OwnNotepad([uint32]$procId, [string]$file) {
  $method = 'not running'
  $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
  if ($p -and $p.ProcessName -eq 'notepad') {
    $h = Find-NotepadWindow $procId
    $method = 'none'
    if ($h -ne [IntPtr]::Zero) {
      try { $method = Close-OwnTab $h } catch { $method = 'uia close failed: ' + $_.Exception.Message }
    }
    if (-not $p.WaitForExit(10000)) {
      Stop-Process -Id $procId -Force
      $p.WaitForExit(10000) | Out-Null
      $method += '; process ended'
    }
  }
  Start-Sleep -Milliseconds 500
  $saved = 'no'
  if ($file -and (Test-Path -LiteralPath $file)) {
    if ((Get-Item -LiteralPath $file).Length -ne 0) { $saved = 'yes' }
    Remove-Item -LiteralPath $file -Force
  }
  $left = @()
  if ($file -and (Test-Path -LiteralPath (Join-Path $NotepadState 'TabState'))) {
    $needle = [System.Text.Encoding]::Unicode.GetBytes([System.IO.Path]::GetFileName($file))
    foreach ($f in Get-ChildItem -LiteralPath (Join-Path $NotepadState 'TabState') -File) {
      $bytes = [System.IO.File]::ReadAllBytes($f.FullName)
      $hex = [BitConverter]::ToString($bytes)
      if ($hex.Contains([BitConverter]::ToString($needle))) { $left += $f.Name }
    }
  }
  # If Notepad still kept our tab for session restore (it had to be ended), remove exactly the
  # tab-state files that name our temp file and the window-state files that list those tabs.
  $stateLeft = 'none'
  if ($left.Count) {
    $removed = @()
    foreach ($name in $left) {
      $guid = [guid]$name.Substring(0, 36)
      $gHex = [BitConverter]::ToString($guid.ToByteArray())
      Remove-Item -LiteralPath (Join-Path $NotepadState "TabState\$name") -Force -ErrorAction SilentlyContinue
      $removed += "TabState\$name"
      if (Test-Path -LiteralPath (Join-Path $NotepadState 'WindowState')) {
        foreach ($w in Get-ChildItem -LiteralPath (Join-Path $NotepadState 'WindowState') -File) {
          if ([BitConverter]::ToString([System.IO.File]::ReadAllBytes($w.FullName)).Contains($gHex)) {
            Remove-Item -LiteralPath $w.FullName -Force -ErrorAction SilentlyContinue
            $removed += "WindowState\$($w.Name)"
          }
        }
      }
    }
    $stateLeft = 'removed ' + ($removed -join ',')
  }
  Remove-Item -LiteralPath $PidPath, $FilePath -Force -ErrorAction SilentlyContinue
  $alive = if (Get-Process -Id $procId -ErrorAction SilentlyContinue) { 'yes' } else { 'no' }
  return @{ Saved = $saved; Alive = $alive; Method = $method; StateLeft = $stateLeft }
}

function Add-ProcessFacts([string]$prefix, [uint32]$procId) {
  $pkg = [SpikeNative]::PackageOf($procId)
  $ac = [SpikeNative]::AppContainerOf($procId)
  Add-Field "${prefix}_package" $pkg
  Add-Field "${prefix}_appcontainer" $ac
  $hostKind = if ($ac -eq 'yes') { 'appcontainer' }
              elseif ($pkg -like 'error*' -or $ac -like 'error*') { 'unknown' }
              elseif ($pkg -ne 'none') { 'msix-virtualized (packaged full trust)' }
              else { 'unpackaged (no msix virtualization)' }
  Add-Field "${prefix}_host" $hostKind
}

function Add-SessionFacts {
  $sid = [System.Diagnostics.Process]::GetCurrentProcess().SessionId
  Add-Field 'helper_session_id' "$sid"
  $states = @('Active', 'Connected', 'ConnectQuery', 'Shadow', 'Disconnected', 'Idle', 'Listen', 'Reset', 'Down', 'Init')
  $st = [SpikeNative]::SessionInt($sid, 8)    # WTSConnectState
  $proto = [SpikeNative]::SessionInt($sid, 16) # WTSClientProtocolType
  Add-Field 'helper_session_state' $(if ($st -ge 0 -and $st -lt $states.Count) { $states[$st] } else { "unknown ($st)" })
  Add-Field 'helper_session_protocol' $(switch ($proto) { 0 { 'console' } 2 { 'rdp' } default { "other ($proto)" } })
  $q = (& query session 2>&1 | ForEach-Object { ($_.ToString().Trim() -replace '\s+', ' ') } | Where-Object { $_ }) -join ' | '
  Add-Field 'sessions' $q
  Add-Field 'input_desktop' ([SpikeNative]::InputDesktop())
  $logonui = @(Get-Process -Name LogonUI -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $sid })
  Add-Field 'desktop_locked' $(if ($logonui.Count -gt 0) { 'yes (LogonUI in helper session)' } else { 'no' })
}

function Add-EdgeFacts {
  $edge = @(Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'")
  if ($edge.Count -gt 0) {
    # Do not start or close anything: inspect the already-running browser process read-only.
    Add-Field 'edge_check' 'not checked: edge already running (existing browser process inspected read-only, nothing started or closed)'
    $main = $edge | Where-Object { $_.CommandLine -notmatch '--type=' } | Select-Object -First 1
    if (-not $main) { $main = $edge[0] }
    Add-Field 'edge_pid' "$($main.ProcessId)"
    Add-ProcessFacts 'edge' ([uint32]$main.ProcessId)
    $acChildren = @($edge | Where-Object { [SpikeNative]::AppContainerOf([uint32]$_.ProcessId) -eq 'yes' }).Count
    Add-Field 'edge_appcontainer_processes' "$acChildren of $($edge.Count)"
    return
  }
  $exe = @("${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe") |
    Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
  if (-not $exe) { Add-Field 'edge_check' 'not checked: msedge.exe not found'; return }
  $p = Start-Process -FilePath $exe -ArgumentList '--no-first-run', 'about:blank' -WindowStyle Minimized -PassThru
  try {
    Start-Sleep -Seconds 3
    Add-Field 'edge_check' 'started by helper (minimised)'
    Add-Field 'edge_pid' "$($p.Id)"
    Add-ProcessFacts 'edge' ([uint32]$p.Id)
  } finally {
    # Close only the instance this helper started: its browser process and its children.
    $kids = @(Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'" | Where-Object { $_.ParentProcessId -eq $p.Id })
    Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
    foreach ($k in $kids) { Stop-Process -Id $k.ProcessId -Force -ErrorAction SilentlyContinue }
  }
}

function Add-BuildFacts {
  $cv = Get-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
  Add-Field 'windows_build' "$($cv.CurrentBuild).$($cv.UBR)"
  Add-Field 'windows_display_version' "$($cv.DisplayVersion)"
}

# US virtual-key code and set-1 scan code for every character of the sequence.
$KeyMap = @{
  'f' = @(0x46, 0x21); 'l' = @(0x4C, 0x26); 'u' = @(0x55, 0x16); 'e' = @(0x45, 0x12)
  'n' = @(0x4E, 0x31); 't' = @(0x54, 0x14); 'i' = @(0x49, 0x17); 'm' = @(0x4D, 0x32)
  ' ' = @(0x20, 0x39); '1' = @(0x31, 0x02); '2' = @(0x32, 0x03); '3' = @(0x33, 0x04)
}

function Invoke-Spike {
  Add-Field 'mode' 'spike'
  Add-Field 'expected' $Expected
  Add-SessionFacts
  Add-BuildFacts

  # E8: never type into a window this helper did not open.
  $existing = Get-NotepadPids
  if ($existing.Count -gt 0 -or (Get-NotepadWindowCount) -gt 0) {
    Add-Field 'status' 'refused: notepad already running'
    Add-Field 'readback' ''
    Add-Field 'typed' 'no'
    Add-Field 'notepad_check' 'not checked: notepad already running'
    Add-EdgeFacts
    return
  }

  $np = Open-OwnNotepad
  Add-Field 'notepad_pid' "$($np.Pid)"
  Add-Field 'notepad_title' ([SpikeNative]::Title($np.Hwnd))
  Add-ProcessFacts 'notepad' $np.Pid
  $hklUs = [IntPtr]::Zero
  $unloadUs = $false
  try {
    $before = (Read-DocumentText $np.Hwnd).Text
    Add-Field 'initial_text' $before

    Add-Field 'foreground_before' ([SpikeNative]::Describe([SpikeNative]::GetForegroundWindow()))
    $method = Set-OwnForeground $np.Hwnd
    if ($script:ForegroundDetail) { Add-Field 'foreground_click' $script:ForegroundDetail }
    Add-Field 'foreground_method' $(if ($method) { $method } else { 'none worked' })
    $el = Get-DocumentElement $np.Hwnd
    if ($el -and $method) { try { $el.SetFocus() } catch { } }
    Start-Sleep -Milliseconds 300
    $focused = ([SpikeNative]::GetForegroundWindow() -eq $np.Hwnd)
    if (-not $focused) { Add-Field 'foreground_after' ([SpikeNative]::Describe([SpikeNative]::GetForegroundWindow())) }
    Add-Field 'foreground' $(if ($focused) { 'own notepad' } else { 'other window' })

    # Keep IME composition out of the way: switch the Notepad window to the en-US layout.
    $n = [SpikeNative]::GetKeyboardLayoutList(0, $null)
    $list = New-Object IntPtr[] $n
    [void][SpikeNative]::GetKeyboardLayoutList($n, $list)
    $hadUs = @($list | Where-Object { ($_.ToInt64() -band 0xFFFF) -eq 0x0409 }).Count -gt 0
    $hklUs = [SpikeNative]::LoadKeyboardLayout('00000409', 0)
    $unloadUs = -not $hadUs
    [void][SpikeNative]::PostMessage($np.Hwnd, 0x0050, [IntPtr]::Zero, $hklUs) # WM_INPUTLANGCHANGEREQUEST
    Start-Sleep -Milliseconds 500
    $tmp = [uint32]0
    $thread = [SpikeNative]::GetWindowThreadProcessId($np.Hwnd, [ref]$tmp)
    Add-Field 'keyboard_layout' ('{0:X8}' -f ([SpikeNative]::GetKeyboardLayout($thread).ToInt64() -band 0xFFFFFFFF))

    if (-not $focused) {
      Add-Field 'status' 'not typed: own notepad is not the foreground window'
      Add-Field 'typed' 'no'
      Add-Field 'readback' ''
    } else {
      $sent = 0
      $stopped = ''
      foreach ($ch in $Expected.ToCharArray()) {
        # Re-check before every key so input can never land in another window.
        if ([SpikeNative]::GetForegroundWindow() -ne $np.Hwnd) { $stopped = 'foreground changed while typing'; break }
        $k = $KeyMap[[string]$ch]
        $sent += [SpikeNative]::Key([uint16]$k[0], [uint16]$k[1])
        Start-Sleep -Milliseconds 40
      }
      Add-Field 'typed' $(if ($stopped) { "partial: $stopped" } else { 'yes' })
      Add-Field 'sendinput_events' "$sent of $($Expected.Length * 2)"
      Start-Sleep -Milliseconds 800
      $rb = Read-DocumentText $np.Hwnd
      Add-Field 'readback_via' $rb.Via
      $text = $rb.Text
      Add-Field 'readback' $text
      Add-Field 'status' $(if ($text -ceq $Expected) { 'ok' } else { 'mismatch' })
    }
  } finally {
    $c = Close-OwnNotepad $np.Pid $np.File
    Add-Field 'notepad_close_method' $c.Method
    Add-Field 'notepad_closed' $(if ($c.Alive -eq 'no') { 'yes' } else { 'no' })
    Add-Field 'notepad_saved' $c.Saved
    Add-Field 'notepad_restore_state_left' $c.StateLeft
    if ($unloadUs -and $hklUs -ne [IntPtr]::Zero) { [void][SpikeNative]::UnloadKeyboardLayout($hklUs) }
    try { Add-EdgeFacts } catch { Add-Field 'edge_check' ('error: ' + $_.Exception.Message) }
  }
}

# --- ime mode -----------------------------------------------------------------

$ImeKeysPath = Join-Path $Dir 'ime-keys.txt'

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class ImeNative {
  [StructLayout(LayoutKind.Sequential)]
  public struct TF_INPUTPROCESSORPROFILE {
    public uint dwProfileType; public ushort langid; public Guid clsid; public Guid guidProfile;
    public Guid catid; public IntPtr hklSubstitute; public uint dwCaps; public IntPtr hkl; public uint dwFlags;
  }

  // Only ActivateProfile and GetActiveProfile are called; the other slots keep the vtable order.
  [ComImport, Guid("71C6E74C-0F28-11D8-A82A-00065B84435C"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  public interface ITfInputProcessorProfileMgr {
    [PreserveSig] int ActivateProfile(uint dwProfileType, ushort langid, ref Guid clsid, ref Guid guidProfile, IntPtr hkl, uint dwFlags);
    void DeactivateProfile();
    void GetProfile();
    void EnumProfiles();
    void ReleaseInputProcessor();
    void RegisterProfile();
    void UnregisterProfile();
    [PreserveSig] int GetActiveProfile(ref Guid catid, out TF_INPUTPROCESSORPROFILE profile);
  }

  public static readonly Guid CLSID_TF_InputProcessorProfiles = new Guid("33C53A50-F456-4884-B049-85FD643ECFED");
  public static readonly Guid GUID_TFCAT_TIP_KEYBOARD = new Guid("34745C63-B2F0-4784-8B67-5E12C8701A31");
  public static readonly Guid FluentimClsid = new Guid("8E94B71F-B0A3-4403-9E50-304EA1E45BC4");
  public static readonly Guid FluentimProfile = new Guid("7F5D71C5-964B-4342-9DD1-84D25E62765A");
  public const uint TF_PROFILETYPE_INPUTPROCESSOR = 1;
  public const uint TF_PROFILETYPE_KEYBOARDLAYOUT = 2;
  public const uint TF_IPPMF_FORSESSION = 0x20000000;

  static ITfInputProcessorProfileMgr Mgr() {
    return (ITfInputProcessorProfileMgr)Activator.CreateInstance(Type.GetTypeFromCLSID(CLSID_TF_InputProcessorProfiles));
  }

  public static TF_INPUTPROCESSORPROFILE Active() {
    var cat = GUID_TFCAT_TIP_KEYBOARD;
    TF_INPUTPROCESSORPROFILE p;
    int hr = Mgr().GetActiveProfile(ref cat, out p);
    if (hr != 0) throw new Exception("GetActiveProfile 0x" + hr.ToString("X8"));
    return p;
  }

  public static string Describe(TF_INPUTPROCESSORPROFILE p) {
    return p.dwProfileType == TF_PROFILETYPE_INPUTPROCESSOR
      ? "tip " + p.langid.ToString("X4") + " " + p.clsid.ToString("B") + " " + p.guidProfile.ToString("B")
      : "layout " + p.hkl.ToInt64().ToString("X8");
  }

  public static int Activate(TF_INPUTPROCESSORPROFILE p) {
    var c = p.clsid; var g = p.guidProfile;
    return Mgr().ActivateProfile(p.dwProfileType, p.langid, ref c, ref g, p.hkl, TF_IPPMF_FORSESSION);
  }

  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  delegate bool EnumProc(IntPtr h, IntPtr l);

  // The candidate windows (class fluentim.candidate) of process pid:
  // "visible|hidden <w>x<h> <text>" each, or "no window".
  public static string CandidateWindows(uint pid) {
    var found = new System.Collections.Generic.List<string>();
    EnumWindows((h, l) => {
      uint p; GetWindowThreadProcessId(h, out p);
      if (p != pid) return true;
      var c = new System.Text.StringBuilder(64); GetClassNameW(h, c, 64);
      if (c.ToString() != "fluentim.candidate") return true;
      var t = new System.Text.StringBuilder(256); GetWindowTextW(h, t, 256);
      RECT r; GetWindowRect(h, out r);
      found.Add((IsWindowVisible(h) ? "visible " : "hidden ") + (r.R - r.L) + "x" + (r.B - r.T) + " " + t);
      return true;
    }, IntPtr.Zero);
    return found.Count == 0 ? "no window" : string.Join("; ", found);
  }

  [StructLayout(LayoutKind.Sequential)] struct MOUSEINPUT { public int dx, dy; public uint data, flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Sequential)] struct MINPUT { public uint type; public MOUSEINPUT mi; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, MINPUT[] inputs, int size);
  [DllImport("user32.dll")] static extern int GetSystemMetrics(int i);

  // Moves the mouse to (x, y) (physical pixels) and clicks a button (the left one).
  public static void Click(int x, int y, bool right = false) {
    int vx = GetSystemMetrics(76), vy = GetSystemMetrics(77), vw = GetSystemMetrics(78), vh = GetSystemMetrics(79);
    var m = new MINPUT[3];
    for (int i = 0; i < 3; i++) {
      m[i].type = 0;
      m[i].mi.dx = (int)(((long)(x - vx) * 65535) / Math.Max(1, vw - 1));
      m[i].mi.dy = (int)(((long)(y - vy) * 65535) / Math.Max(1, vh - 1));
    }
    m[0].mi.flags = 0x0001 | 0x8000 | 0x4000; // MOVE|ABSOLUTE|VIRTUALDESK
    m[1].mi.flags = (right ? 0x0008u : 0x0002u) | 0x8000 | 0x4000; // RIGHTDOWN or LEFTDOWN
    m[2].mi.flags = (right ? 0x0010u : 0x0004u) | 0x8000 | 0x4000; // RIGHTUP or LEFTUP
    SendInput(1, new MINPUT[] { m[0] }, Marshal.SizeOf(typeof(MINPUT)));
    System.Threading.Thread.Sleep(150);
    SendInput(2, new MINPUT[] { m[1], m[2] }, Marshal.SizeOf(typeof(MINPUT)));
  }

  public static int ActivateFluentim() {
    var c = FluentimClsid; var g = FluentimProfile;
    return Mgr().ActivateProfile(TF_PROFILETYPE_INPUTPROCESSOR, 0x0411, ref c, ref g, IntPtr.Zero, TF_IPPMF_FORSESSION);
  }
}
'@

# Virtual-key and scan codes (US positions; the letters are the same on a JIS keyboard).
$ImeKeyMap = @{ ' ' = @(0x20, 0x39); '-' = @(0xBD, 0x0C); ',' = @(0xBC, 0x33); '.' = @(0xBE, 0x34); "`n" = @(0x0D, 0x1C); "`b" = @(0x08, 0x0E) }
$scans = @{ a=0x1E; b=0x30; c=0x2E; d=0x20; e=0x12; f=0x21; g=0x22; h=0x23; i=0x17; j=0x24; k=0x25; l=0x26; m=0x32
            n=0x31; o=0x18; p=0x19; q=0x10; r=0x13; s=0x1F; t=0x14; u=0x16; v=0x2F; w=0x11; x=0x2D; y=0x15; z=0x2C }
foreach ($c in $scans.Keys) { $ImeKeyMap[$c] = @([int][char]$c.ToUpper(), $scans[$c]) }

# Escapes of ime-keys.txt: private-use characters while typing. A third element means Ctrl.
$ImeEscapes = [ordered]@{ J = [char]0xE001; K = [char]0xE002; L = [char]0xE003; R = [char]0xE004
                          U = [char]0xE005; D = [char]0xE006; E = [char]0xE007; w = [char]0xE008
                          C = [char]0xE009; S = [char]0xE00A; Z = [char]0xE00B; Q = [char]0xE00C
                          M = [char]0xE00D; H = [char]0xE00E; A = [char]0xE00F
                          X = [char]0xE010 }
$ImeWait = $ImeEscapes['w']
$ImeKeyMap[[string]$ImeEscapes['J']] = @(0x4A, 0x24, 'ctrl')
$ImeKeyMap[[string]$ImeEscapes['K']] = @(0x4B, 0x25, 'ctrl')
$ImeKeyMap[[string]$ImeEscapes['L']] = @(0x25, 0x4B)
$ImeKeyMap[[string]$ImeEscapes['R']] = @(0x27, 0x4D)
$ImeKeyMap[[string]$ImeEscapes['U']] = @(0x26, 0x48)
$ImeKeyMap[[string]$ImeEscapes['D']] = @(0x28, 0x50)
$ImeKeyMap[[string]$ImeEscapes['E']] = @(0x1B, 0x01)
$ImeKeyMap[[string]$ImeEscapes['Z']] = @(0xF3, 0x29)  # Hankaku/Zenkaku (VK_OEM_AUTO)
$ImeKeyMap[[string]$ImeEscapes['Q']] = @(0x19, 0x29)  # Kanji (VK_KANJI)
$ImeKeyMap[[string]$ImeEscapes['M']] = @(0x1D, 0x7B)  # Muhenkan (VK_NONCONVERT)
$ImeKeyMap[[string]$ImeEscapes['H']] = @(0x1C, 0x79)  # Henkan (VK_CONVERT)
$ImeKeyMap[[string]$ImeEscapes['A']] = @(0, 0x29, 'alt')  # Alt+` (US keyboard; scan code 0x29)
$ImeKeyMap[[string]$ImeWait] = @(0, 0)
$ImeShot = $ImeEscapes['S']
$ImeKeyMap[[string]$ImeShot] = @(0, 0)
$ImeClick = $ImeEscapes['C']
$ImeKeyMap[[string]$ImeClick] = @(0, 0)
$ImeSettings = $ImeEscapes['X']
$ImeKeyMap[[string]$ImeSettings] = @(0, 0)
# After these keys the candidate window is recorded.
$ImeWatched = @('J', 'K', 'L', 'R', 'U', 'D', 'E', 'C', 'H') | ForEach-Object { [string]$ImeEscapes[$_] }

# Saves the primary screen as a PNG (for looking at the candidate window by eye).
function Save-Screen([string]$path) {
  Add-Type -AssemblyName System.Drawing
  Add-Type -AssemblyName System.Windows.Forms
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap($b.Width, $b.Height)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  try {
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    return "$($b.Width)x$($b.Height)"
  } finally { $g.Dispose(); $bmp.Dispose() }
}

# Clicks the last row of the shown candidate window (12 pixels above its bottom edge).
function Click-LastCandidate([IntPtr]$targetHwnd) {
  $cond = New-Object System.Windows.Automation.PropertyCondition(
    [System.Windows.Automation.AutomationElement]::AutomationIdProperty, 'IME_Candidate_Window')
  $roots = @([System.Windows.Automation.AutomationElement]::RootElement)
  try { $roots += [System.Windows.Automation.AutomationElement]::FromHandle($targetHwnd) } catch { }
  foreach ($root in $roots) {
    foreach ($el in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
      $r = $el.Current.BoundingRectangle
      if ($el.Current.IsOffscreen -or $r.Width -le 0) { continue }
      $x = [int]($r.Left + $r.Width / 2); $y = [int]($r.Bottom - 12)
      [ImeNative]::Click($x, $y)
      return "clicked $x,$y"
    }
  }
  return 'no candidate window'
}

# Right-clicks the taskbar's mode indicator (its name has the tooltip of the text service),
# chooses the first entry of the menu (screen-menu.png) and waits for a window of
# fluentim-settings.exe (screen-settings.png). Closes the app: "<title> | <path> | exit <code>".
function Open-SettingsApp {
  $bar = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children,
    (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ClassNameProperty, 'Shell_TrayWnd')))
  if (-not $bar) { return 'no taskbar' }
  $names = @()
  $found = $null
  foreach ($el in $bar.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) {
    $name = $el.Current.Name
    if ($el.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button) { $names += $name }
    if ($name -like '*fluentim:*' -and -not $el.Current.IsOffscreen) { $found = $el; break }
  }
  if (-not $found) { return 'no indicator among: ' + ($names -join ' / ') }
  Add-Field 'indicator' ($found.Current.Name -replace '\s+', ' ')
  $before = @(Get-Process -Name 'fluentim-settings' -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
  $r = $found.Current.BoundingRectangle
  [ImeNative]::Click([int]($r.Left + $r.Width / 2), [int]($r.Top + $r.Height / 2), $true)
  Start-Sleep -Milliseconds 1200
  [void](Save-Screen (Join-Path $Dir 'screen-menu.png'))
  [void][SpikeNative]::Key(0x28, 0x50)
  Start-Sleep -Milliseconds 200
  [void][SpikeNative]::Key(0x0D, 0x1C)
  for ($i = 0; $i -lt 40; $i++) {
    Start-Sleep -Milliseconds 250
    $p = Get-Process -Name 'fluentim-settings' -ErrorAction SilentlyContinue | Where-Object { $before -notcontains $_.Id } | Select-Object -First 1
    if ($p -and $p.MainWindowHandle -ne [IntPtr]::Zero) {
      [void]$p.Handle
      Start-Sleep -Milliseconds 1500
      [void](Save-Screen (Join-Path $Dir 'screen-settings.png'))
      $p.Refresh()
      $seen = "$($p.MainWindowTitle) | $($p.Path)"
      [void]$p.CloseMainWindow()
      if (-not $p.WaitForExit(5000)) { Stop-Process -Id $p.Id -Force; return "$seen | did not close" }
      return "$seen | exit $($p.ExitCode)"
    }
  }
  return 'did not start'
}

# The candidate window of the text service, as UI Automation sees it: an element with the
# AutomationId IME_Candidate_Window that is on screen, among the top-level elements and the
# children of the target's window (UI Automation puts an owned window under its owner).
# "<name> | pid=<same|other> | <control type> | <width>x<height>", or "none".
function Get-CandidateWindow([uint32]$targetPid, [IntPtr]$targetHwnd) {
  $cond = New-Object System.Windows.Automation.PropertyCondition(
    [System.Windows.Automation.AutomationElement]::AutomationIdProperty, 'IME_Candidate_Window')
  $roots = @([System.Windows.Automation.AutomationElement]::RootElement)
  try { $roots += [System.Windows.Automation.AutomationElement]::FromHandle($targetHwnd) } catch { }
  foreach ($root in $roots) {
    foreach ($el in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
      try {
        $r = $el.Current.BoundingRectangle
        if ($el.Current.IsOffscreen -or $r.Width -le 0) { continue }
        $owner = if ($el.Current.ProcessId -eq $targetPid) { 'same' } else { 'other' }
        $type = $el.Current.ControlType.ProgrammaticName
        return "$($el.Current.Name) | pid=$owner | $type | $([int]$r.Width)x$([int]$r.Height)"
      } catch { }
    }
  }
  return 'none'
}

# The Edge target: a browser instance of its own (a fresh --user-data-dir) on a data: page
# with one textarea (edgepw: one password input). Returns @{ Pid; Hwnd; Profile }.
$EdgeMarker = 'fluentim-ime-check'
function Open-OwnEdge {
  $exe = @("${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe") |
    Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
  if (-not $exe) { throw 'msedge.exe not found' }
  $profile = Join-Path $env:TEMP ('fluentim-edge-' + [guid]::NewGuid().ToString('N'))
  $field = if ($Target -eq 'edgepw') { '<input%20type=password%20autofocus%20style=width:90%25>' } else { '<textarea%20autofocus%20style=width:90%25;height:60%25></textarea>' }
  $page = "data:text/html,<title>$EdgeMarker</title>$field"
  $p = Start-Process -FilePath $exe -PassThru -ArgumentList @(
    "--user-data-dir=$profile", '--no-first-run', '--no-default-browser-check', '--disable-sync',
    '--disable-background-networking', '--disable-features=msImplicitSignin', '--new-window', $page)
  [System.IO.File]::WriteAllText($PidPath, "$($p.Id)", $Utf8)
  [System.IO.File]::WriteAllText($FilePath, $profile, $Utf8)
  $deadline = (Get-Date).AddSeconds(30)
  while ((Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 500
    foreach ($h in [SpikeNative]::WindowsWithClass('Chrome_WidgetWin_1')) {
      if ([SpikeNative]::IsWindowVisible($h) -and [SpikeNative]::Title($h).Contains($EdgeMarker)) {
        return @{ Pid = $p.Id; Hwnd = $h; Profile = $profile }
      }
    }
  }
  throw 'no Edge window with the check page'
}

function Get-EdgeTextArea([IntPtr]$hwnd) {
  $root = [System.Windows.Automation.AutomationElement]::FromHandle($hwnd)
  $cond = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Edit)
  foreach ($el in $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
    # The address bar is an Edit too; the textarea is inside the document.
    $walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
    $parent = $walker.GetParent($el)
    while ($parent -and $parent.Current.ControlType -ne [System.Windows.Automation.ControlType]::Document) { $parent = $walker.GetParent($parent) }
    if ($parent) { return $el }
  }
  return $null
}

function Read-EdgeText([IntPtr]$hwnd) {
  # A password's value is not exposed.
  if ($Target -eq 'edgepw') { return @{ Text = ''; Via = 'password (not read)' } }
  $el = Get-EdgeTextArea $hwnd
  if (-not $el) { throw 'no textarea in the Edge window' }
  $vp = $null
  if ($el.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) {
    return @{ Text = $vp.Current.Value; Via = 'ValuePattern textarea' }
  }
  throw 'textarea has no ValuePattern'
}

# Ends the processes of the Edge instance on $profile (only those) and deletes the profile.
function Close-OwnEdge([string]$profile) {
  $ended = 0
  if ($profile) {
    foreach ($p in @(Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'")) {
      if ($p.CommandLine -and $p.CommandLine.Contains($profile)) {
        Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue
        $ended++
      }
    }
    Start-Sleep -Milliseconds 1500
    Remove-Item -LiteralPath $profile -Recurse -Force -ErrorAction SilentlyContinue
  }
  Remove-Item -LiteralPath $PidPath, $FilePath -Force -ErrorAction SilentlyContinue
  return @{ Ended = $ended; ProfileLeft = $(if ($profile -and (Test-Path -LiteralPath $profile)) { 'yes' } else { 'no' }) }
}

function Invoke-Ime {
  Add-Field 'mode' 'ime'
  Add-Field 'target' $Target
  Add-BuildFacts
  if (-not (Test-Path -LiteralPath $ImeKeysPath)) { throw 'no ime-keys.txt' }
  $rawKeys = ([System.IO.File]::ReadAllText($ImeKeysPath, $Utf8) -replace "`r", '').TrimEnd(' ')
  $keys = $rawKeys -creplace '\\n', "`n" -creplace '\\b', "`b"
  foreach ($e in $ImeEscapes.Keys) { $keys = $keys.Replace('\' + $e, [string]$ImeEscapes[$e]) }
  $keys = $keys.TrimEnd(' ')
  foreach ($ch in $keys.ToCharArray()) {
    if (-not $ImeKeyMap.ContainsKey([string]$ch)) { throw "no key for '$ch'" }
  }
  Add-Field 'keys' $rawKeys

  if ($Target -eq 'notepad') {
    $existing = Get-NotepadPids
    if ($existing.Count -gt 0 -or (Get-NotepadWindowCount) -gt 0) {
      Add-Field 'status' 'refused: notepad already running'
      return
    }
  }
  $previous = [ImeNative]::Active()
  Add-Field 'profile_before' ([ImeNative]::Describe($previous))
  $edgeProfile = ''
  if ($Via -eq 'start') {
    # fluentim is the session's input method before the target starts.
    Add-Field 'activate_hr' ('0x{0:X8}' -f [ImeNative]::ActivateFluentim())
    Start-Sleep -Milliseconds 1500
  }
  if ($Target -eq 'notepad') {
    $w = Open-OwnNotepad
  } else {
    $w = Open-OwnEdge
    $edgeProfile = $w.Profile
  }
  $read = { param($h) if ($Target -eq 'notepad') { Read-DocumentText $h } else { Read-EdgeText $h } }
  Add-Field 'target_pid' "$($w.Pid)"
  try {
    if ($Target -eq 'notepad') {
      $method = Set-OwnForeground $w.Hwnd
      $el = Get-DocumentElement $w.Hwnd
    } else {
      $method = [SpikeNative]::Focus($w.Hwnd)
      $el = Get-EdgeTextArea $w.Hwnd
    }
    Add-Field 'foreground_method' $(if ($method) { $method } else { 'none worked' })
    if ($el -and $method) { try { $el.SetFocus() } catch { } }
    Start-Sleep -Milliseconds 300
    if ($Via -eq 'api') {
      Add-Field 'activate_hr' ('0x{0:X8}' -f [ImeNative]::ActivateFluentim())
    }
    Start-Sleep -Milliseconds 500
    Add-Field 'profile_active' ([ImeNative]::Describe([ImeNative]::Active()))
    $tmp = [uint32]0
    $thread = [SpikeNative]::GetWindowThreadProcessId($w.Hwnd, [ref]$tmp)
    Add-Field 'keyboard_layout' ('{0:X8}' -f ([SpikeNative]::GetKeyboardLayout($thread).ToInt64() -band 0xFFFFFFFF))
    $dll = @(Get-Process -Id $tmp -Module -ErrorAction SilentlyContinue | Where-Object { $_.ModuleName -like 'fluentim-tsf-*' })
    Add-Field 'dll_loaded' $(if ($dll.Count) { $dll[0].ModuleName } else { 'no' })
    Start-Sleep -Milliseconds $WaitMs

    if ([SpikeNative]::GetForegroundWindow() -ne $w.Hwnd) {
      Add-Field 'status' 'not typed: own window is not the foreground window'
      return
    }
    $stopped = ''
    $n = 0
    $c = 0
    $shots = 0
    foreach ($ch in $keys.ToCharArray()) {
      if ([SpikeNative]::GetForegroundWindow() -ne $w.Hwnd) { $stopped = 'foreground changed while typing'; break }
      if ($ch -eq "`n") {
        Start-Sleep -Milliseconds 2000
        $n++
        Add-Field "before_enter_$n" (& $read $w.Hwnd).Text
      }
      if ($ch -eq $ImeWait) { Start-Sleep -Milliseconds 2000; continue }
      if ($ch -eq $ImeShot) {
        $shots++
        Add-Field "screenshot_$shots" (Save-Screen (Join-Path $Dir "screen-$shots.png"))
        continue
      }
      if ($ch -eq $ImeSettings) {
        Add-Field 'settings_app' (Open-SettingsApp)
        break
      }
      $k = $ImeKeyMap[[string]$ch]
      if ($ch -eq $ImeClick) {
        Add-Field 'click' (Click-LastCandidate $w.Hwnd)
        Add-Field 'foreground_after_click' $(if ([SpikeNative]::GetForegroundWindow() -eq $w.Hwnd) { 'target' } else { 'other' })
      } elseif ($k.Count -gt 2 -and $k[2] -eq 'alt') {
        [void][SpikeNative]::AltScan([uint16]$k[1])
      } elseif ($k.Count -gt 2) {
        [void][SpikeNative]::CtrlKey([uint16]$k[0], [uint16]$k[1])
      } elseif ($ch -cmatch '[A-Z]') {
        [void][SpikeNative]::ShiftKey([uint16]$k[0], [uint16]$k[1])
      } else {
        [void][SpikeNative]::Key([uint16]$k[0], [uint16]$k[1])
      }
      Start-Sleep -Milliseconds 60
      if ($ImeWatched.Contains([string]$ch)) {
        Start-Sleep -Milliseconds 400
        $c++
        Add-Field "cand_$c" (Get-CandidateWindow $tmp $w.Hwnd)
        Add-Field "cand_win_$c" ([ImeNative]::CandidateWindows($tmp))
      }
    }
    Add-Field 'typed' $(if ($stopped) { "partial: $stopped" } else { 'yes' })
    Start-Sleep -Milliseconds 2000
    $rb = & $read $w.Hwnd
    Add-Field 'readback_via' $rb.Via
    Add-Field 'readback' $rb.Text
    $dll = @(Get-Process -Id $tmp -Module -ErrorAction SilentlyContinue | Where-Object { $_.ModuleName -like 'fluentim-tsf-*' })
    Add-Field 'dll_loaded_after' $(if ($dll.Count) { $dll[0].ModuleName } else { 'no' })
    Add-Field 'status' $(if ($stopped) { 'partial' } else { 'typed' })
  } finally {
    if ($Target -eq 'notepad') {
      $c = Close-OwnNotepad $w.Pid $w.File
      Add-Field 'target_closed' $(if ($c.Alive -eq 'no') { 'yes' } else { 'no' })
      Add-Field 'notepad_saved' $c.Saved
    } else {
      $c = Close-OwnEdge $edgeProfile
      Add-Field 'target_closed' "ended $($c.Ended) processes"
      Add-Field 'edge_profile_left' $c.ProfileLeft
    }
    try {
      Add-Field 'restore_hr' ('0x{0:X8}' -f [ImeNative]::Activate($previous))
      Add-Field 'profile_after' ([ImeNative]::Describe([ImeNative]::Active()))
    } catch { Add-Field 'restore' ('error: ' + $_.Exception.Message) }
  }
}

try {
  switch ($Mode) {
    'ime' { Invoke-Ime }
    'spike' { Invoke-Spike }
    'open' {
      Add-Field 'mode' 'open'
      $np = Open-OwnNotepad
      Add-Field 'notepad_pid' "$($np.Pid)"
      Add-Field 'temp_file' $np.File
      Start-Sleep -Milliseconds 500
      Add-Field 'text' (Read-DocumentText $np.Hwnd).Text
      Add-Field 'status' 'ok'
    }
    'read' {
      Add-Field 'mode' 'read'
      $h = Find-NotepadWindow ([uint32]$NotepadPid)
      if ($h -eq [IntPtr]::Zero) { throw "no window for notepad pid $NotepadPid" }
      Add-Field 'text' (Read-DocumentText $h).Text
      Add-Field 'status' 'ok'
    }
    'close' {
      Add-Field 'mode' 'close'
      # The temp file comes from notepad.file (written by -Mode open) when not given, which keeps
      # the scheduled task's command line short.
      if (-not $TempFile -and (Test-Path -LiteralPath $FilePath)) { $TempFile = [System.IO.File]::ReadAllText($FilePath, $Utf8) }
      if ($NotepadPid -eq 0 -and (Test-Path -LiteralPath $PidPath)) { $NotepadPid = [int]([System.IO.File]::ReadAllText($PidPath, $Utf8)) }
      $c = Close-OwnNotepad ([uint32]$NotepadPid) $TempFile
      Add-Field 'notepad_close_method' $c.Method
      Add-Field 'notepad_closed' $(if ($c.Alive -eq 'no') { 'yes' } else { 'no' })
      Add-Field 'notepad_saved' $c.Saved
      Add-Field 'notepad_restore_state_left' $c.StateLeft
      Add-Field 'status' 'ok'
    }
  }
} catch {
  Add-Field 'status' ('error: ' + $_.Exception.Message)
} finally {
  Write-Result
}
