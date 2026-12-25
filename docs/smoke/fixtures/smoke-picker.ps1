# Drives the app's native Windows file dialogs (folder picker, file picker, Save) from a script, for the scripted
# smoke walks: lists them, sets the path, confirms or cancels. The app's message boxes are smoke-dialog.ps1's.
#
#   pwsh -File docs/smoke/fixtures/smoke-picker.ps1                                             # list open file dialogs
#   pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Open repository"                    # the same for one
#   pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Open repository" -Path "C:\some\repo" -Button Confirm
#   pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Save notes.txt" -Button Confirm     # the default name
#   pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Open repository" -Button Cancel
#
# Windows PowerShell 5.1 runs it as well: powershell -NoProfile -ExecutionPolicy Bypass -File ..., the same arguments.
#
# -Title waits up to -WaitSeconds for a file dialog with exactly that title. -Path sets the dialog's box and reads it
# back. -Button takes Confirm or Cancel, whatever the button's own label says, and looks for up to 3 s whether the
# dialog is gone. Confirm on a folder or file picker needs -Path in the same call: without one it would pick the
# folder the dialog happened to open in. Cancel first closes a box Windows has put on the dialog.
# A dialog prints as one line: title='...' kind=folder|file|save|unknown folder='...' box='...'.
#
# Exit 0: every step asked for was done and checked (a plain listing included, also when no file dialog is open).
# Exit 1: one was refused or failed, or the app is not running; the last line says why.
#
# Limits: a Save dialog is confirmed under its default name only, a -Path on it is refused. Only an English Windows
# was tried. It needs no foreground window, and it sends no keys and moves no pointer.
param([string]$Title = "", [string]$Path = "", [string]$Button = "", [int]$WaitSeconds = 10)
$ErrorActionPreference = 'Stop'
trap { "failed: $($_.Exception.Message -replace '\s*[\r\n]+\s*', ' ')"; exit 1 }

# An empty or misspelled argument must not turn a step into a plain listing that exits 0. A misspelled name and its
# value (-Buton Confirm) both land in $args.
if ($args.Count) { "unknown argument: $args; nothing sent"; exit 1 }
foreach ($n in 'Title', 'Path', 'Button') {
  if ($PSBoundParameters.ContainsKey($n) -and [string]::IsNullOrWhiteSpace($PSBoundParameters[$n])) {
    "-$n is empty; nothing sent"; exit 1
  }
}
if ($Button -and $Button -notin 'Confirm', 'Cancel') {
  "-Button takes Confirm or Cancel, not '$Button'; nothing sent"; exit 1
}
if (($Path -or $Button) -and -not $Title) { "-Path and -Button need -Title; nothing sent"; exit 1 }

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -Namespace SmokePick -Name User32 -UsingNamespace System.Collections.Generic, System.Text -MemberDefinition @'
delegate bool EnumProc(IntPtr h, IntPtr l);
[DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
[DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, EnumProc f, IntPtr l);
[DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
[DllImport("user32.dll")] static extern IntPtr GetParent(IntPtr h);
[DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr h);
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, StringBuilder l, uint flags, uint ms, out IntPtr r);
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, string l, uint flags, uint ms, out IntPtr r);
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
[DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint cmd);
[DllImport("user32.dll")] public static extern bool IsWindow(IntPtr h);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);

public static IntPtr[] Top() {
  var r = new List<IntPtr>();
  EnumWindows((h, l) => { r.Add(h); return true; }, IntPtr.Zero);
  return r.ToArray();
}
public static IntPtr[] Descendants(IntPtr top) {
  var r = new List<IntPtr>();
  EnumChildWindows(top, (h, l) => { r.Add(h); return true; }, IntPtr.Zero);
  return r.ToArray();
}
public static int ProcessOf(IntPtr h) { uint p; GetWindowThreadProcessId(h, out p); return (int)p; }
public static string ClassOf(IntPtr h) { var s = new StringBuilder(256); GetClassName(h, s, 256); return s.ToString(); }
// Where a control sits, from the dialog down: "/ComboBoxEx32:1148/ComboBox:1148/Edit:1148".
public static string PathOf(IntPtr h, IntPtr top) {
  string p = "";
  while (h != top) {
    if (h == IntPtr.Zero) return "";
    p = "/" + ClassOf(h) + ":" + GetDlgCtrlID(h) + p;
    h = GetParent(h);
  }
  return p;
}
// WM_GETTEXT, because GetWindowText does not read another process's edit box; null when there is no answer.
public static string Text(IntPtr h) {
  var s = new StringBuilder(32768);
  IntPtr r;
  return SendMessageTimeout(h, 0x000D, (IntPtr)32768, s, 2, 1000, out r) == IntPtr.Zero ? null : s.ToString();
}
// WM_SETTEXT; true when the control answered that it took the text.
public static bool SetText(IntPtr h, string t) {
  IntPtr r;
  return SendMessageTimeout(h, 0x000C, IntPtr.Zero, t, 2, 1000, out r) != IntPtr.Zero && r == (IntPtr)1;
}
'@
$W = [SmokePick.User32]

$ids = @(Get-Process t4-git-ui -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
if ($ids.Count -eq 0) { "t4-git-ui is not running"; exit 1 }

# The box that takes the path or the name tells the kind, by class, id and parents. Never by the id alone: every
# dialog's address bar has id 1001 too.
$Edits = [ordered]@{
  folder = '^/Edit:1152$'
  file   = '^/ComboBoxEx32:1148/(.+/)?Edit:1148$'
  save   = '/FloatNotifySink:[^/]+/ComboBox:[^/]+/Edit:1001$'
}

# A live window of the app: checked before anything is sent or posted to a handle.
function Own($h) { $h -and $W::IsWindow($h) -and $ids -contains $W::ProcessOf($h) }
function Find($d, [string]$where) {
  foreach ($h in $W::Descendants($d)) { if ($W::PathOf($h, $d) -cmatch $where -and (Own $h)) { return $h } }
}
function Dialogs {
  $W::Top() | Where-Object { $W::ClassOf($_) -ceq '#32770' -and $W::IsWindowVisible($_) -and (Own $_) }
}
# A message box is a #32770 window too, but its first child is a DirectUIHWND and it has no button 1 or 2 of its own.
function FileDialogs {
  Dialogs | Where-Object { $W::ClassOf($W::GetWindow($_, 5)) -ceq 'DUIViewWndClassName' -and # GW_CHILD
    (Find $_ '^/Button:1$') -and (Find $_ '^/Button:2$') }
}
# The box Windows puts on a file dialog, for a path that does not exist: a dialog window that the file dialog owns.
function BoxOn($d) { Dialogs | Where-Object { $W::GetWindow($_, 4) -eq $d } | Select-Object -First 1 } # GW_OWNER
# Its text is in none of its windows, only in UI Automation. On one line, for the last line of the output.
function BoxText($b) {
  try {
    $A = [System.Windows.Automation.AutomationElement]
    $e = $A::FromHandle($b).FindFirst([System.Windows.Automation.TreeScope]::Descendants,
      (New-Object System.Windows.Automation.PropertyCondition($A::AutomationIdProperty, 'ContentText')))
    if ($e) { return $e.Current.Name -replace '\s*[\r\n]+\s*', ' ' }
  } catch { }
  '(its text could not be read)'
}
function Shown($h) {
  if (-not $h) { return '(not found)' }
  $t = $W::Text($h)
  if ($null -eq $t) { '(no answer)' } else { "'$t'" }
}
function Look($d) {
  $kind = 'unknown'; $edit = $null
  foreach ($k in $Edits.Keys) { if ($edit = Find $d $Edits[$k]) { $kind = $k; break } }
  $folder = (Shown (Find $d '/Breadcrumb Parent:[^/]+/ToolbarWindow32:1001$')) -creplace "^'Address: ", "'"
  [pscustomobject]@{ Kind = $kind; Edit = $edit
    Line = "title=$(Shown $d) kind=$kind folder=$folder box=$(Shown $edit)" }
}
# Posted, never sent: a sent click would not come back while a box from Windows is open.
function Post($h, [uint32]$m, [int]$wParam, [string]$what) {
  if (-not (Own $h)) { throw "$what is not a live window of t4-git-ui; nothing posted to it" }
  if (-not $W::PostMessage($h, $m, [IntPtr]$wParam, [IntPtr]::Zero)) { throw "Windows refused the message to $what" }
}
function Gone($h) {
  $deadline = (Get-Date).AddSeconds(3)
  while ($W::IsWindow($h) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 100 }
  -not $W::IsWindow($h)
}

if (-not $Title) {
  $all = @(FileDialogs)
  if ($all.Count -eq 0) { "no file dialogs" } else { $all | ForEach-Object { (Look $_).Line } }
  exit 0
}

$deadline = (Get-Date).AddSeconds($WaitSeconds)
while (($found = @(FileDialogs | Where-Object { [string]::Equals($W::Text($_), $Title) })).Count -eq 0 -and
  (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
if ($found.Count -eq 0) { "no file dialog titled '$Title' after $WaitSeconds s"; exit 1 }
if ($found.Count -gt 1) { "$($found.Count) file dialogs are titled '$Title'; nothing sent"; exit 1 }
$dlg = $found[0]
# Reasoned, not measured: a dialog that is still being built may have its buttons before its box. The box gets the
# rest of the wait.
$it = Look $dlg
while ($it.Kind -eq 'unknown' -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250; $it = Look $dlg }
$it.Line

# Every refusal comes before the first message that changes anything.
$confirm = $Button -eq 'Confirm'
$box = BoxOn $dlg
if ($box -and ($Path -or $confirm)) {
  "nothing sent: a box from Windows is on the dialog: $(BoxText $box)"; exit 1
}
if ($it.Kind -eq 'unknown' -and ($Path -or $confirm)) {
  "nothing sent: the dialog is of unknown kind, it can only be cancelled"; exit 1
}
if ($it.Kind -eq 'save' -and $Path) {
  "nothing sent: a Save dialog takes no -Path, it saves under its default name only"; exit 1
}
if ($it.Kind -ne 'save' -and $confirm -and -not $Path) {
  "nothing sent: Confirm on a $($it.Kind) picker needs -Path in the same call"; exit 1
}

if ($Path) {
  if (-not (Own $it.Edit)) { "nothing sent: the dialog's box is not a live window of t4-git-ui"; exit 1 }
  $took = $W::SetText($it.Edit, $Path)
  $now = $W::Text($it.Edit)
  if (-not $took -or -not [string]::Equals($now, $Path)) {
    "the path was not set: WM_SETTEXT accepted: $took; the box reads '$now'"; exit 1
  }
  "path set and read back: '$now'"
}

if ($Button) {
  if ($box) { # only a Cancel gets here with one
    $text = BoxText $box
    Post $box 0x0111 2 'the box from Windows' # WM_COMMAND, IDCANCEL
    if (-not (Gone $box)) { "not cancelled: the box from Windows is still on the dialog: $text"; exit 1 }
    "closed the box from Windows: $text"
  }
  $id = if ($confirm) { 1 } else { 2 }
  $app = $W::ProcessOf($dlg) # the dialog's own process: another copy of the app may be running
  Post (Find $dlg "^/Button:$id$") 0x00F5 0 "the dialog's button $id" # BM_CLICK; WM_COMMAND IDOK only enters a folder
  if (Gone $dlg) {
    if (-not (Get-Process -Id $app -ErrorAction SilentlyContinue)) { "posted $Button; t4-git-ui is gone too"; exit 1 }
    "posted $Button; the dialog is gone"; exit 0
  }
  $box = BoxOn $dlg
  if ($box) { "posted $Button; the dialog is still there under a box from Windows: $(BoxText $box)" }
  else { "posted $Button; the dialog is still there after 3 s, with no box from Windows" }
  exit 1
}
exit 0
