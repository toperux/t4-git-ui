# Closes T4 Git UI the way its windows' x does, for the scripted smoke walks: WM_CLOSE to each of the app's own
# windows (class "Tauri Window"), then waits for the process to end.
#
# Never to every window of the process, nor to every visible one. The process also has helper windows the user
# never sees, which Windows reports as visible, and a WM_CLOSE to the one of class "Tao Thread Event Target" leaves
# the app unable to exit: alive with no window (docs/smoke/smoke-cdp.md, "Several windows").
#
#   pwsh -File docs/smoke/fixtures/smoke-close.ps1
#   pwsh -File docs/smoke/fixtures/smoke-close.ps1 -WaitSeconds 20
#
# Windows PowerShell 5.1 runs it as well: powershell -NoProfile -ExecutionPolicy Bypass -File ..., the same arguments.
#
# Prints how many windows it asked to close and how many t4-git-ui processes are left. Exit 0: none is left, or
# none was running. Exit 1: one is still there after -WaitSeconds; look at why before ending it with Stop-Process
# (a killed process loses the tail of its log).
param([int]$WaitSeconds = 10)
$ErrorActionPreference = 'Stop'
Add-Type -Namespace SmokeClose -Name User32 -MemberDefinition @'
public delegate bool EnumProc(System.IntPtr h, System.IntPtr l);
[DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, System.IntPtr l);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr h, out uint pid);
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern int GetClassName(System.IntPtr h, System.Text.StringBuilder s, int n);
[DllImport("user32.dll")]
public static extern bool PostMessage(System.IntPtr h, uint m, System.IntPtr w, System.IntPtr l);
'@
$U = [SmokeClose.User32]

$ids = @(Get-Process t4-git-ui -ErrorAction SilentlyContinue | ForEach-Object { [uint32]$_.Id })
if ($ids.Count -eq 0) { 't4-git-ui is not running; nothing to close'; exit 0 }

$asked = 0
[void]$U::EnumWindows({ param($h, $l)
    [uint32]$p = 0; [void]$U::GetWindowThreadProcessId($h, [ref]$p)
    $c = New-Object System.Text.StringBuilder 256; [void]$U::GetClassName($h, $c, 256)
    if ($ids -contains $p -and $c.ToString() -eq 'Tauri Window') {
      if ($U::PostMessage($h, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)) { $script:asked++ } # WM_CLOSE
    }
    $true }, [IntPtr]::Zero)

$deadline = (Get-Date).AddSeconds($WaitSeconds)
do { $left = @(Get-Process t4-git-ui -ErrorAction SilentlyContinue).Count
  if ($left -eq 0 -or (Get-Date) -ge $deadline) { break }
  Start-Sleep -Milliseconds 200 } while ($true)
"asked $asked window(s) to close; processes left: $left"
if ($left -gt 0) { exit 1 }
exit 0
