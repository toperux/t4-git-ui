# Plan: a Windows driver for the native file dialogs, kept in the repository

_Drafted 2026-12-24 against `main` `a45cb87f`. Status: **executed. Steps 1 to 6 are done: the probe and the trial on the
Windows VM (2026-12-24, every row of the trial passed), the two scripts, the walk record, the texts, the change review
loops (closed 2026-12-25) and the triage with the owner (2026-12-25). Its open rows are carried by
`docs/plans/open-items.md` §Q. Step 7, the commit, waits for the owner's word. D1 is taken; D2 to D5 were ruled by the
owner on 2026-12-24.**_

## Goal

A walk on Windows can answer the app's native folder, file and Save dialogs from a script that is kept in
`docs/smoke/fixtures/`, and the script's exit code says whether the dialog did what was asked. The walk guide and the
smoke-walk skill stop calling those dialogs hand-walked, as far as a trial on the Windows VM shows the script works. The
backlog row *The Windows picker driver lives only in the VM's scratchpad* (`docs/plans/open-items.md` §AW) then closes;
if a kind of dialog turns out not to be drivable, whether it closes is the owner's call. The owner ruled on 2026-12-23
to bring the driver in as its own task, and on 2026-12-24 to plan it first.

## Terms

- **A common file dialog:** the Windows dialog an app gets when it asks the system for a folder, a file to open, or a
  name to save under. Its window class is `#32770`, which is the class of every Windows dialog box, the app's message
  boxes included.
- **A control id:** the number a dialog gives each of its controls, such as 1 for its confirm button.
- **UI Automation:** the Windows interface that lists a window's controls by name.
  `docs/smoke/fixtures/smoke-dialog.ps1` uses it for the app's message boxes.
- **`WM_SETTEXT`, `WM_GETTEXT`, `BM_CLICK`, `WM_COMMAND` with `IDOK`:** window messages that set a control's text, read
  it, press a button, and tell a dialog its confirm button was chosen. A message is *sent* when the caller waits until
  the control has handled it, and *posted* when it is only put in the control's queue.
- **The store:** the folder of the app's own files (recent repositories, the window layout, window positions). Every
  build on a machine shares it.
- **The WebView2 profile:** the folder where the app's page keeps its browser-side settings, such as the theme.
- **A toast:** the short message the app shows in a corner of its window.
- **The page:** the app's user interface, which a walk drives through the debugging port.
- **The debugging port:** the local port through which a script drives the page; `smoke-launch.ps1` opens it.
- **`SetForegroundWindow`, `AttachThreadInput`, `GetForegroundWindow`:** Windows calls that bring a window to the front
  and read which window is in front.
- **The VM:** the Windows virtual machine the walks run on. It has Windows PowerShell 5.1 and, since 2026-12-24,
  PowerShell 7.7.1, installed by the owner for this plan (D5).

## What is known

**From the repository, read 2026-12-24.**

- The app opens a native dialog in ten places, of three kinds. Folder pickers: *Open repository*
  (`src/screens/StartScreen/StartScreen.tsx:89`, `src/screens/RepoWindow/actions.ts:345`), *Initialize repository in
  folder* (`StartScreen.tsx:94`), *Clone into folder* (`src/screens/StartScreen/CloneDialog.tsx:77`), *Add the worktree
  in* (`src/screens/RepoWindow/dialogs/WorktreeDialogs.tsx:57`). File pickers: *Locate the git executable*
  (`src/App.tsx:152`, `src/screens/SettingsDialog/SettingsDialog.tsx:114`), *Locate the signing program*
  (`SigningSection.tsx:81`), *Locate the …* for a tool (`ToolSection.tsx:91`). Save: *Save <name>*
  (`src/screens/RepoWindow/ChangedFileList/FileRowMenu.tsx:66`).
- `docs/smoke/smoke-cdp.md:4-5` lists folder pickers among the steps a scripted walk cannot reach. Its section *Native
  dialogs* covers the message boxes, through `smoke-dialog.ps1`, and the Save dialog by hand-sent messages: the name
  read with `WM_GETTEXT` on an `Edit` control with id 1001, Save pressed with `WM_COMMAND` and `IDOK` (2026-10-05), and
  setting a name "not tried yet".
- The same guide, since 2026-12-23, tells a walker to close the app by `WM_CLOSE` to its `Tauri Window` windows. The
  repository has no script that does it.
- `.claude/skills/smoke-walk/SKILL.md:22-23` names native pickers on Windows among the rows left for a hand walk; its
  line 12 names a dialog script, and its lines 55-56 name `smoke-dialog.ps1` as the tool for native dialogs.
  `docs/README.md:22` lists the fixtures.
- `smoke-dialog.ps1` takes every `#32770` window of the app's own process, so with no title it lists an open file dialog
  too. It waits for a box by title, and after a press reports whether the box went away. It presses buttons only.
- `docs/smoke/fixtures/smoke-launch.ps1 -Installed` starts the installed app on the debugging port with a WebView2
  profile of its own; the store is still shared (`smoke-cdp.md`, *A local build, isolated from the installed app*).
- Reads of the Save dialog's name that worked: `WM_GETTEXT` on `Edit` 1001 on 2026-10-05
  (`docs/archive/walks/2026-10-05-group-bo-walk.md`), and a read in the walk of 2026-11-11 (2026-11-10 by the VM's UTC
  date, the date used below) whose way is not recorded (`docs/archive/walks/2026-11-11-deps-41-42-walk.md`); that walk's
  own script found no name box (below). Both gave `crlf` for `crlf.txt`: Explorer hid the extension.

**From the VM's two answers of 2026-12-24.** It sent the full text of its eight scripts, read here: seven picker scripts
from five walks, and the closing script. Five of the picker scripts are no longer on its disk: their text is from its
session's record, and one of them (2026-11-10) was put together from a write and two later edits. The VM's readings are
its own and were not measured again.

- **There is no one driver.** Five walks wrote seven scripts, each for the dialog at hand. Only the pair of 2026-12-22
  is still on the VM's disk.
- **The folder picker's controls,** from the VM's listing of 2026-12-07: an `Edit` with id 1152 for the folder, button 1
  *Select Folder*, button 2 *Cancel*. On 2026-12-22 it had no direct child with id 1148.
- **The slip of 2026-12-22.** That day's script sent `WM_SETTEXT` to the control with id 1148 without checking that it
  exists. In the folder picker it does not, so (the VM's reasoning) the text went nowhere; the script still printed that
  the name was set, and the confirm accepted the folder the dialog had opened in. The app's toast, *not a git
  repository*, for that folder was correct. The walk record's "sent the path to the wrong control" came from the VM's
  report of that day, which the VM now corrects: it went to no control.
- **What else that script lacks:** it finds the dialog by exact title among all programs' windows, does not wait for it,
  and checks neither that the text landed nor that the dialog closed.
- **What worked in the other walks.** Every script that found its control set the path the same way: `WM_SETTEXT` on the
  path box, then `BM_CLICK` on button 1 (sent on 2026-11-10, 2026-11-30 and 2026-12-11; posted on 2026-12-07 and
  2026-12-22). They found the dialog in different ways: the visible `#32770` window of the app's own process
  (2026-11-30, 2026-12-11); the first `#32770` top-level window of the app's process, visible or not (2026-11-10);
  handles handed in (2026-12-07); the title among all programs' windows (2026-12-22). On the folder picker: on
  2026-11-10 (cancelled once, a folder picked once), 2026-12-07 (handed both handles from a listing made just before),
  2026-12-11 (control 1152 only) and the second try of 2026-12-22. On the file picker *Locate the git executable*: on
  2026-11-10 (cancelled once, a file picked once; the script asks for control 1148, then 1152) and twice on 2026-11-30
  (1152, then 1148); a control was found each time, and the path reached the app, which applied it or, once, refused it
  by name as too old a git; which id the control had was not printed. On the Save dialog: pressing button 1 saved under
  the default name (2026-11-10, 2026-12-22), and so did `WM_COMMAND` with `IDOK` posted to the dialog (2026-12-07); the
  saved file matched git's each time. A cancel of the Save dialog worked once (2026-11-10). No folder or file picker was
  confirmed by `WM_COMMAND`.
- **The Save dialog's name box is not a direct child of the dialog under id 1148 or 1152** (2026-11-10: the script found
  no box, twice). So none of these scripts could read or set a Save name; the VM's reads of 2026-12-07 and 2026-12-22
  were empty, and they never asked control 1001.
- **Two cautions.** `BM_CLICK` did not press a button of the installer's window while that window was inactive
  (2026-12-22); `WM_COMMAND` to the dialog did. And the script of 2026-11-10 read the box back with `GetWindowText` and
  got an empty text even when the path had taken effect; reasoned by the VM: that call does not read another process's
  edit box, where `WM_GETTEXT` would.
- **The closing script** on the VM selects windows of class `Tauri Window` since an edit the VM reported on 2026-12-24,
  and has not run since. Its close is the one the run R1 of 2026-12-23 used, which left no process in 5 of 5
  (`docs/archive/walks/2026-12-23-windows-leftover-process-walk.md`). The fault of 2026-12-22 that D3 names: a close
  message to every visible window of the process left it alive with no window.

**Not known.**

1. Where the Save dialog's name box is, and whether its text can be set by message. It is not a direct child under id
   1148 or 1152; a read of `Edit` 1001 worked on 2026-10-05, by a way of finding that control that is not recorded.
2. Which control of the file picker takes the path, 1148 or 1152. Four runs found one; none printed which.
3. Whether a dialog that is not in the foreground takes the text and the confirm, by `BM_CLICK` and by `WM_COMMAND`.
4. What tells a file dialog from one of the app's message boxes; both are `#32770` windows of the app's process.
5. What a dialog does with a path that does not exist. Reasoned: Windows puts a box of its own on top and the dialog
   stays.
6. Where a picker opens the second time. Reasoned: possibly in the folder picked last, which would let a confirm with no
   text pass for a success.
7. Whether the two new scripts run under both PowerShells. Every picker run so far was under Windows PowerShell 5.1; the
   guide's examples use PowerShell 7. The trial settles it (D5). `smoke-launch.ps1` is known to run on the VM under
   Windows PowerShell 5.1: by the VM's record, read on 2026-12-24, it ran there as written in three walks, with
   `-Installed` in one, started with `powershell -NoProfile -File` with and without `-ExecutionPolicy Bypass` (the walks
   are `docs/archive/walks/2026-12-01-git-floor-select-pointer-walk.md`, `2026-12-12-deps-58-61-62-walk.md` and
   `2026-12-15-v0.10.28-update-walk.md`). Under PowerShell 7 it has not run there.
8. Any Windows display language but English.

## What step 1 found

The probe ran on the Windows VM on 2026-12-24, on the installed v0.10.29, under Windows PowerShell 5.1. Its record is
`docs/archive/walks/2026-12-24-windows-picker-driver-walk.md`; what follows is what the scripts of step 2 are built on.
It settles *Not known* 1 to 6, and of 7 the launch script under PowerShell 7.

- **What a file dialog is.** A `#32770` window of the app's process whose first child window is of class
  `DUIViewWndClassName` and which has direct-child buttons with ids 1 and 2. A message box, the app's own or the one
  Windows puts on a file dialog for a path that does not exist, has a first child of class `DirectUIHWND` and no direct
  child with id 1 or 2; the box from Windows is owned by the file dialog and carries its title. The driver takes only
  the first kind, and knows the second when it sits on a dialog it drives. (Measured on the app's Discard confirm and on
  the two boxes from Windows.)
- **The three kinds, by their controls, not by a title or a button's text.** A folder picker has an `Edit` with id 1152
  as a direct child. A file picker has a `ComboBoxEx32` with id 1148 as a direct child, and the box is the `Edit` with
  id 1148 inside it, at depth 3. A Save dialog has neither; its name box is an `Edit` with id 1001 at depth 5, under a
  `FloatNotifySink`. Depth counts windows down from the dialog: a direct child is at depth 1. The driver knows a Save
  dialog by that box, not by the lack of the other two. A file dialog with none of the three boxes is listed as of
  unknown kind; `-Path` and a confirm on it exit 1 with nothing sent, and a cancel is posted as on any file dialog. A
  confirm or `-Path` asked while a box from Windows already sits on the dialog exits 1 with the box's text, nothing
  sent. The Save name box and every dialog's address bar share the id 1001: the driver matches class and parent, never
  the id alone. Taken as obvious, listed for the owner.
- **The path:** `WM_SETTEXT` to the box, then a read back with `WM_GETTEXT` that must be equal. It took in the folder
  picker and the file picker with the dialog in the foreground and with another program's window there.
- **The confirm is `BM_CLICK` posted to button 1, and the cancel `BM_CLICK` posted to button 2,** for all three kinds.
  The probe posted each and looked for up to 3 s. Each confirm picked within that, with the dialog in the foreground and
  with another program's window there (one try of each per kind, and two more on Save with the dialog in front). Each
  cancel closed the dialog within that, 5 of 5, always with the dialog in the foreground; a cancel with another
  program's window in front was not tried. The driver posts and never sends: reasoned, not measured, a sent click would
  not come back while a box from Windows is open. `WM_COMMAND` with `IDOK` is not used: on the folder picker it goes
  into the typed folder and leaves the dialog open (2 of 2). Taken as obvious, listed for the owner.
- **The Save dialog's name cannot be set with `WM_SETTEXT`.** The box takes the text and reads it back, and Save still
  writes the default name into the folder the dialog opened in (5 of 5 confirms after a write, one of them a name in a
  folder that does not exist, which brought no box from Windows; a sixth, with nothing written, saved the default name
  as meant). Ruled by the owner, 2026-12-24: the driver handles Save with its default name only. It reads the name,
  confirms and cancels; `-Path` on a Save dialog exits 1 and sends nothing.
- **A second open of a folder picker or a file picker starts in the folder of the last pick (the two share it), with an
  empty box;** the Save dialog opened in Downloads with the default name both times. So a confirm of a folder picker or
  a file picker with no `-Path` in the same call would pick whatever the dialog opened in (reasoned for the file picker;
  no empty confirm was tried), the slip of 2026-12-22 again: the driver refuses it, exit 1, nothing sent. A cancel needs
  no path. Taken as obvious, listed for the owner.
- **A path that does not exist:** on the folder picker and the file picker the dialog stays open under a box from
  Windows (2 of 2). The box's text is in none of its windows; it is read through UI Automation, from the element with
  the id `ContentText`. After a confirm the driver waits up to 3 s and reports the dialog gone (exit 0), still there
  under such a box, with the box's text (exit 1), or still there with no box (exit 1). Its cancel closes such a box
  first (`WM_COMMAND` with id 2 posted to the box; a click on a button 2 is not possible there), then the dialog. Taken
  as obvious, listed for the owner.
- **The folder a dialog shows** is read from its address bar, the `ToolbarWindow32` with id 1001 under `Breadcrumb
  Parent`, whose text is *Address:* and the folder. The Save dialog's showed a name, *Downloads*, not a path (reasoned:
  whether a name or a path shows may depend on the folder, not on the kind of dialog).
- **The foreground.** The driver needs none. For T8 the other program's window is brought forward on the VM by a real
  click on its title bar, the helper the VM wrote for the probe: `AttachThreadInput` with `SetForegroundWindow` brought
  the app's own dialog forward every time, and another program's window in neither of two tries. Taken as obvious,
  listed for the owner.
- **PowerShell.** `pwsh` 7.7.1 on the VM runs a local script without `-ExecutionPolicy Bypass`, so the launch and the
  PowerShell 7 tries need none. `smoke-launch.ps1 -Installed` ran under it as written.
- **The toast of a Save** closes by itself within about 20 s, so the trial dismisses it at once after each Save confirm,
  through its button.
- **Left open by the probe:** whether the Save name can be set another way (UI Automation, typed characters), not tried
  and not pursued after the ruling; and group AK of `docs/smoke/smoke-test-post-v1.md`, ticked on 2026-09-13 with a
  named Save path by `WM_SETTEXT`, which the probe contradicts and no record explains (ruled by the owner, 2026-12-24: a
  dated note under that row, shown first, in step 5); and the guide's sentence that the Save dialog's name box and
  **Save** button are not in UI Automation, where the probe's listing shows both (ruled by the owner, 2026-12-24: that
  paragraph is rewritten with what the probe measured, shown first, in step 5).

## Decisions

**D1, taken: the driver is a new script, `docs/smoke/fixtures/smoke-picker.ps1`, beside `smoke-dialog.ps1`.** The other
way, growing `smoke-dialog.ps1`, would put a script that was walked and checked through a rewrite and a re-check of its
message boxes. Taken as the obvious answer and listed here for the owner to overturn. One thing follows from it: both
scripts see the same windows, so the new one must tell a file dialog from a message box (*Not known* 4).

**D2. Which dialogs the driver covers.** *Asked now because* it sets what the probe of step 1 looks at. **A.** All three
kinds: folder, file and Save. **B.** Folder pickers only, which is what the backlog row names. **C.** Folder and file
pickers; Save stays as the guide has it, by hand-sent messages. *Known:* all three kinds were driven by script in
earlier walks; on Save, the confirm worked in three walks and the cancel in one (2026-11-10), and none of the scripts
could reach the name box. *Not known:* whether the Save name can be read reliably, or set at all (*Not known* 1). *Cost
and risk:* A has the longest probe and trial, and may end with a Save name that stays unreadable, which the guide would
then say; B is the shortest and leaves the next walk to write a file and a Save script again; C drops the least certain
part and keeps the guide's hand recipe for Save. With any of them the guide claims only what the trial showed.
*Recommended: A,* because the walks use all three and the Save confirm is the part already shown to work. **Ruled A by
the owner, 2026-12-24.**

**D3. The script that closes the app's windows.** *Asked now because* it adds a script to step 2 and a row to the trial.
**A.** The VM's closing script comes in with this plan as `docs/smoke/fixtures/smoke-close.ps1`. **B.** It stays out;
the guide keeps describing the method in words. *Known:* the method left no process in 5 of 5 on 2026-12-23. *Not
known:* this file has not run since its last edit. *Cost and risk:* A is one more script to keep, and four more tries on
the VM; B leaves each walk to write its own closer, which is how the fault of 2026-12-22 came about. *Recommended: A.*
**Ruled A by the owner, 2026-12-24.**

**D4. What the probe and the trial drive on the VM.** *Asked now because* step 1 already confirms dialogs, and a confirm
writes to the store. **A.** The installed, published v0.10.29, started with `smoke-launch.ps1 -Installed`: the debugging
port, a WebView2 profile of its own, and only the store backed up before and restored after. **B.** The installed app on
its usual profile, with the port set by hand, and both the store and the profile backed up, as the walk of 2026-12-23
did without the port. **C.** A local build: the same store backup, plus a build of some minutes on the VM. *Known:* the
dialogs belong to Windows, so no build is needed for them. *Not known:* whether `smoke-launch.ps1` runs under Windows
PowerShell 5.1; if it does not, A falls back to B and the record says so. *Risk with each:* files that a Save confirm
writes land outside the store; they are deleted by hand, and the record lists anything left on the VM. The backup goes
into a folder of its own: the one of 2026-12-23 is still on the VM, waiting for the owner. *Recommended: A,* the least
to back up. **Ruled A by the owner, 2026-12-24.** With PowerShell 7 on the VM (D5), the launch script is started with
`pwsh`, as its header says. The *Not known* above is answered: by the VM's record the script ran there as written under
Windows PowerShell 5.1 in three walks (*Not known* 7). If the launch under `pwsh` fails, the script is started under
Windows PowerShell 5.1, and A falls back to B only if that fails too.

**D5. PowerShell 7.** *Asked now because* it decides how the scripts are written and tried. **A.** Written to run under
both, tried under 5.1 only; the script headers and the guide say so. **B.** Also tried under PowerShell 7 on the owner's
desktop, driving the owner's installed app there, with a backup of its store. **C.** Also loaded under PowerShell 7 on
the owner's desktop in its listing mode only: that shows it parses and compiles there, and it drives nothing. *Cost and
risk:* A leaves the guide's own way of starting scripts untried for these two; B takes the owner's desktop and app for a
walk; C costs one command and shows nothing about the messages under PowerShell 7. *Recommended: C.* **Ruled C by the
owner, 2026-12-24.** The owner then offered to install PowerShell 7 on the VM, and ruled the same day to do so: the
trial runs in full under Windows PowerShell 5.1 and a short set of its rows again under PowerShell 7, both on the VM.
With that, the load on the owner's desktop that C named shows nothing more and is dropped; taken as obvious, for the
owner to overturn.

## Steps

1. **A probe on the VM, before any design.** It starts only on the owner's go. It runs on what D4 names, inside a backup
   and restore of its own, made the way step 4's is, and deletes the file after each Save confirm, before the next. With
   each kind of dialog that D2 covers open in turn, a throwaway script lists the dialog's whole window tree (every
   descendant window's class, control id and text, the text read with `WM_GETTEXT`, not `GetWindowText`, and the UI
   Automation names). It then tries, on the open dialog and nothing else: a read of the box that holds the path or the
   name; a write and a read back, also in both foreground cases; a confirm by `BM_CLICK` on button 1 and one by
   `WM_COMMAND`, each with the dialog in front and with another program's window in front (brought there the way the
   guide gives, `AttachThreadInput` then `SetForegroundWindow`, never the lone Alt tap it forbids; before each write and
   each confirm the foreground window is read with `GetForegroundWindow` and recorded, and a try whose foreground window
   is not the one meant does not count); a path that does not exist; and where the dialog opens the second time. It also
   lists one of the app's message boxes, to find what tells the two apart. The tries take the control to read and write
   as a parameter; the VM picks it from the listing and records which it picked. If the probe has to change, the VM may
   edit it; it sends back the final text with what it changed and why (ruled by the owner, 2026-12-24: the probe is
   throwaway and runs inside a backup). That holds for the probe only: the scripts of step 2 are changed here. The probe
   script is written here, in ASCII only, read by a reader who did not write it before it goes over, and checked on the
   VM by SHA-256. It runs under Windows PowerShell 5.1. It settles *Not known* 1 to 6; 7 is the trial's, and 8 stays
   unknown.
   - Before it: the owner installs PowerShell 7 on the VM, and the VM reports the version of each PowerShell it then
     has, and whether `pwsh -File` runs a local script there without `-ExecutionPolicy Bypass`. If it does not, the
     launch and the PowerShell 7 tries add `-ExecutionPolicy Bypass`, and the record and the two new scripts' headers
     say so. The fixtures are built on the VM with `smoke-fixtures.ps1`, plus one more repository of one commit made
     with `git init`, as the walk of 2026-12-07 did: T4's second try needs a repository that is neither open in the
     window nor the one its first try asked for.
   - If its readings contradict *What is known*, this plan is corrected and reviewed again before step 2.
   - If a kind of dialog cannot be driven by message, that kind is put to the owner before step 2: leave it hand-walked
     in the guide, or try another means.
   - Before the restore the app is closed as the guide says, by `WM_CLOSE` to its `Tauri Window` windows; here that is
     the VM's own closing script, on its first run since its edit, so the VM checks that no process is left.
   - Its readings go into the walk record of step 5 before step 2 starts, the listings as the VM printed them with
     handles and private paths taken out. Step 3's readers check the scripts against that record.
2. **The scripts, written here.** Both are ASCII only (reasoned from PowerShell's documented behaviour: Windows
   PowerShell 5.1 reads a script without a byte-order mark in the system code page) and run under both PowerShells:
   `powershell -NoProfile -ExecutionPolicy Bypass -File` and `pwsh -File`. `smoke-picker.ps1`, in the style of
   `smoke-dialog.ps1`: it takes only file dialogs of the app's own process; with no argument it lists them, each with
   its title, its kind, the folder it shows and the text in its box (the Save dialog's folder shows as a name only), and
   exits 0; with `-Title` it waits up to `-WaitSeconds` for one, prints the same for it, and exits 1 if none came;
   `-Path` sets the box and reads it back; `-Button` confirms or cancels and reports whether the dialog went away. It
   exits 0 only when every step asked for was checked, and 1 with the reason on its last line otherwise, so the slip of
   2026-12-22 cannot print a success. The exact controls and messages, the refusals and what a cancel does with a box
   from Windows are as *What step 1 found* has them. With D3 (A): `smoke-close.ps1`, from the VM's text, changed to exit
   1 when a process is left (the VM's prints the count and always exits 0). No private path or name goes into either.
3. **Change review loop** on the scripts, before they leave this machine, each pass read by a reader who did not write
   them.
4. **The trial on the VM,** on what D4 names, with the store backed up first, into a folder of its own, and restored
   with the app closed and compared at the end. The scripts go over as text and are checked there by SHA-256. The whole
   set runs under Windows PowerShell 5.1; T1, T5, T6 and T10 then run again under PowerShell 7, one try each, and the
   record says for each try which one ran it. Each row is tried twice, T10 three times, each try from the same start
   state: what a try changed is put back first (the tab closed, the setting put back, the saved file deleted, every
   toast dismissed through its own button). Before each try that sets a path, the folder the dialog opened in and the
   text its box holds are read and recorded, with the foreground window, and the path asked for is a different one; a
   row's second try asks for another path than its first. A script changed during the trial goes back through step 3,
   goes over again with a new SHA-256, and the rows it could touch are run again, under each PowerShell that had run
   them. A row that still fails after a fix is put to the owner at once. Rows for a kind the owner left hand-walked
   after step 1 are dropped. The two backups, the fixtures and the launch script's profile folder stay on the VM and are
   listed in the record; removing them waits for the owner.
   - **T1, a folder picker, confirmed.** *Open repository* on a start screen, the path of a fixture repository set,
     confirmed. Pass: exit 0, and the window's title names that repository.
   - **T2, cancelled.** Pass: exit 0, no dialog left, the window list unchanged.
   - **T3, the path really lands.** A folder that is no repository and lies inside none. Pass: exit 0, and the app's
     *not a git repository* toast names that folder.
   - **T4, two other folder pickers.** *Open repository* from a repository window's menu, and *Clone into folder*. Pass:
     exit 0 for both; for the first, a new tab named for the repository asked for; for the second, the clone dialog's
     field shows the folder asked for, which is not the one it held; the clone dialog is then cancelled and nothing is
     cloned.
   - **T5, a file picker.** Settings › Git › *Locate…*, the path of a `git.exe` other than the one the field holds,
     confirmed. Pass: exit 0, and the field shows the new path. Cancelled: the field is unchanged.
   - **T6, Save.** *Save as…* on a file of a commit, with no file of that name in the folder the dialog opens in
     (checked before each try; the saved file is deleted after it). The default name read, then confirmed. Pass: exit 0;
     the name read is the file's name, or that name without its extension where Explorer hides extensions; the saved
     file equals git's copy. Cancelled: no file.
   - **T7, Save under another name: dropped.** Step 1 showed the name cannot be set with `WM_SETTEXT`, and the owner
     ruled on 2026-12-24 that the driver handles Save with its default name only. In its place, two tries: `-Path`
     alone, and `-Path` with the confirm `-Button`, each asked of an open Save dialog. Pass for each: exit 1 with the
     reason, nothing sent, the dialog still open with its default name (then cancelled), and no file written.
   - **T8, not in the foreground.** T1 with another program's window in front, read with `GetForegroundWindow` just
     before the driver's call and recorded; a try whose foreground window is the dialog or an app window does not count.
     Pass: as T1; or exit 1 with the reason, the dialog still open and nothing opened in the app (the dialog is then
     cancelled). One more try: T2 with another program's window in front. Pass: as T2; or exit 1 with the reason and the
     dialog still open.
   - **T9, the refusals.** With `-Title` and no dialog open: exit 1 after the wait. With a file dialog of another
     program open under the title *Open repository* (made by a few lines of PowerShell in a second process) and no
     dialog of the app: the listing does not show it, and `-Title "Open repository"` with the cancel `-Button` exits 1
     after the wait, with that dialog still open. With one of the app's own message boxes open and no file dialog: the
     listing shows none, `-Title` with that box's title exits 1 after the wait, and the box is still open (then
     cancelled with `smoke-dialog.ps1`). With a file dialog of the app open and no argument: it is listed, exit 0. The
     second process is ended after. With a folder picker of the app open: the confirm `-Button` with no `-Path` exits 1
     with the reason, nothing is sent, the dialog is still open with its box empty (then cancelled), and nothing opened
     in the app.
   - **T10, with D3 (A): `smoke-close.ps1`.** Two windows open. Pass: exit 0, both closed, no process left, and the file
     the app writes at exit (`.window-state.json`) written after the close: its write time is later than the close.
   - **T11, a path that does not exist,** on the folder picker and on the file picker. Pass: exit 1, the last line
     carries the text of the box from Windows (*Path does not exist.*), and nothing opened or changed in the app. Then,
     with the box still there, the confirm `-Button` with another `-Path`. Pass: exit 1 with the box's text, nothing
     sent: the box from Windows is still there and the dialog's own box does not hold the second path. The driver's
     cancel is then called on the dialog under its box. Pass for it: exit 0, the box and the dialog both gone.
5. **Records and texts.** The walk record of the probe and the trial; it also says what the "wrong control" of the
   2026-12-22 record was, and that record is left as written. Then, each shown to the owner as exact text before it is
   applied: the opening paragraph and the section *Native dialogs* of `docs/smoke/smoke-cdp.md`, saying what the script
   does and what it was not shown to do; with D3 (A), the script named where that guide and `smoke-launch.ps1` say how
   to close the app; lines 12, 22-23, 55-56 and 69 of the smoke-walk skill; the fixtures list in `docs/README.md`; the
   backlog row moved to `docs/plans/open-items-done.md` §AW with what closed it; a dated note under group AK's *Save
   as…* row of `docs/smoke/smoke-test-post-v1.md`, saying what the probe found (the owner's ruling of 2026-12-24).
   `docs/smoke/smoke-test.md:5-7` is left: its mention of native pickers still holds for the Mac. No private path, user
   name, host or session name goes into the record.
6. **Change review loop** on the record and the texts, each pass read by a reader who did not write them, then
   **triage** with the owner, one item at a time, of every finding the two review loops skipped and every limit the
   trial left: English only; the rows not run under PowerShell 7; the pickers not tried; the exit-1 path of
   `smoke-close.ps1`; saving over an existing file; a dialog of an elevated program; a dialog not in the foreground, if
   T8 ended in a refusal; the Save dialog's name and folder, which the driver cannot set; the refusals not tried: any on
   a dialog of unknown kind, which the trial cannot make, and a confirm with no `-Path` on a file picker.
7. **Commit locally,** on the owner's word for it.

## Not in this plan

- Linux and macOS. Linux has `xdialog.sh`; the Mac's pickers are walked by hand.
- The message boxes: `smoke-dialog.ps1` is not changed.
- *Initialize repository in folder* (its confirm runs `git init` on the folder), *Add the worktree in*, *Locate the
  signing program* and the tool pickers. They are the same Windows dialogs under other titles; they are not tried.
- Saving over an existing file. Reasoned, not measured: Windows then asks whether to replace it.
- A Windows display language other than English, and a dialog of an elevated program.
- A helper that opens the dialog. The walk opens it through the page, as now.

## Review record

- **2026-12-24, drafted.** From the repository's records and code, and from the VM's answer of that day to a read-only
  question.
- **2026-12-24, pass 1** (an independent reader on the main session's model): 2 must-fix, 9 should-fix, 8 notes. Worked
  in: the Save row could not pass on a working script (the name shows without its extension) and wrote files no backup
  undoes; the probe confirmed dialogs outside any backup; three of the VM's scripts had come as one line each, not as
  text, and the count was seven, not six; file pickers had been driven before, and no picker was confirmed by
  `WM_COMMAND`; the Save name's conflict was a misreading (the empty reads never asked control 1001); pass lines a
  repeat could satisfy; what the probe left out; no path for a dialog that cannot be driven; the missing review loop and
  triage after the trial; D4's simplest option, `smoke-launch.ps1 -Installed`; the decisions' missing parts and options
  (D2 C, D5 C); ASCII-only scripts for 5.1; the texts step 5 missed; terms. D1 was taken as obvious on the reviewer's
  note. The three older scripts' text was asked of the VM.

- **2026-12-24, the three older scripts.** The VM sent their text, from its session's record (one put together from a
  write and two edits). Worked into *What is known*: the file picker was driven on 2026-11-10 too; on the Save dialog no
  script found the name box as a direct child; a read back with `GetWindowText` came out empty on a path that had taken
  effect.
- **2026-12-24, D2 ruled:** A, all three kinds of dialog.
- **2026-12-24, D3 ruled:** A, the closing script comes in as `smoke-close.ps1`.
- **2026-12-24, D4 ruled:** A, the installed v0.10.29 through `smoke-launch.ps1 -Installed`, the store backed up; B is
  the fallback if the launch script does not run under Windows PowerShell 5.1.
- **2026-12-24, D5 ruled:** C, the scripts are also loaded under PowerShell 7 on the owner's desktop in listing mode.
  The owner offered to install PowerShell 7 on the VM if needed; asked back whether to use that.
- **2026-12-24, PowerShell 7 on the VM.** Ruled by the owner on the owner's own offer: installed there before the probe;
  the trial in full under 5.1 and four rows again under 7. The desktop load of D5 (C) was dropped as covered. All four
  decisions are ruled; pass 2 follows.
- **2026-12-24, pass 2** (an independent reader on the main session's model): 1 must-fix, 15 should-fix, 8 notes. Worked
  in: the foreground cases of the probe and of T8 are now read back before each confirm, so a case that was never
  produced cannot be reported; a second try asks for another path and starts with the toasts dismissed; the script's
  listing prints what the trial reads; T6 and T7 no longer depend on a readable name where D2 expects there may be none;
  T9 also tries the app's own message boxes; four statements about the VM's scripts corrected (how each found its
  dialog, which were rebuilt, the one walk under two dates, the Save cancel seen once); the app closed before a restore;
  who reads each loop, the go before step 1, the wider triage list; two places that still read as if a decision were
  open. Taken as obvious and listed for the owner: the probe has a backup of its own; T11 covers the folder and the file
  picker.
- **2026-12-24, pass 3** (an independent reader on the main session's model): no must-fix, 5 should-fix, 8 notes; the
  facts changed since pass 2 held. Worked in: T9 now makes a call that could touch another program's dialog; the probe's
  tries take their control as a parameter and cover the write in both foreground cases; the probe's readings are
  recorded before the scripts are written, for step 3's readers; a third repository for T4; T8, T10 and T3 tightened;
  two more limits for the triage; what stays on the VM; the terms *sent* and *posted*. Put to the owner: who may change
  the probe script on the VM; ruled the same day: the VM may, for the probe only, and sends back its final text.
- **2026-12-24, pass 4** (an independent reader on the main session's model): no must-fix, 1 should-fix, no notes; every
  other check held. Worked in: the plan called it not known whether `smoke-launch.ps1` runs on the VM, and two walk
  records show the VM started the app with it when it had no PowerShell 7. Taken as obvious and listed for the owner: if
  the launch under PowerShell 7 fails, the script is tried under Windows PowerShell 5.1 before D4 falls back to B.
- **2026-12-24, pass 5** (narrow, on the places pass 4 changed; an independent reader on the main session's model): no
  must-fix, 1 should-fix, 2 notes. Worked in: D4 called the launch script's question settled where item 7 and step 6
  call it reasoned; a third walk record, the one that used `-Installed` on the VM; the launch named beside the tries
  where the execution policy is handled. The VM was asked the same day how it started the launch script in those walks.
- **2026-12-24, the VM's reading on the launch script.** From its session's record: `smoke-launch.ps1` ran as written
  under Windows PowerShell 5.1 in three walks, once with `-Installed`, with and without `-ExecutionPolicy Bypass`; never
  under PowerShell 7, which the VM lacks. *Not known* 7 and D4 now state it as a reading; step 1 no longer asks for it,
  and it is off step 6's list of limits.
- **2026-12-24, pass 6** (narrow, on the places changed for the VM's reading; an independent reader on the main
  session's model): no findings. The review loop is closed; the plan goes to the owner for the go.
- **2026-12-24, the go.** The owner gave it for the plan as reviewed, with the five items taken as obvious named in the
  ask (D1; the desktop load dropped; the probe's own backup; T11 on the folder and file pickers; the launch script tried
  under Windows PowerShell 5.1 before D4 falls back to B) and none overturned.
- **2026-12-24, step 1, the probe script.** Written here by a coding agent, 229 lines, ASCII only; parsed and its C#
  compiled under Windows PowerShell 5.1 and PowerShell 7, and not run in any mode. Read by an independent reader on the
  main session's model: 1 must-fix (a write could report success without writing when the box already held the text
  asked for), 2 should-fix, 7 notes; fixed. Its re-read: no must-fix, no should-fix, 4 optional notes, left as they are
  for a throwaway script and listed for the owner. Sent to the VM with its SHA-256 and the brief; the VM starts once
  PowerShell 7 is installed there.
- **2026-12-24, `smoke-close.ps1`, ahead of step 1's report.** Written here while the probe waits for PowerShell 7 on
  the VM; it does not depend on the probe. From the VM's closing script: the same windows get the same message; added
  are a wait option, a line when nothing is running, a count of the windows asked, and exit 1 when a process is left.
  Parsed and its member definition compiled under both PowerShells; not run, since a run here would close the owner's
  app. Review loop (independent reader, the main session's model): pass 1, no must-fix, 1 should-fix (the header called
  the helper windows hidden, where Windows reports them as visible), 5 notes; pass 2, narrow, no findings. Left for the
  triage of step 6: a process in another Windows session is counted but its windows are not seen, so the script exits 1
  there; the count printed can read 0 when the script is dot-sourced inside a function. Its header gains a Windows
  PowerShell 5.1 example once T10 has run under it.
- **2026-12-24, step 1 done, and the plan corrected.** The probe's report came in four parts; its readings are in the
  walk record. The owner ruled the Save dialog the same day ("yes rec A"): default name only. Added: *What step 1
  found*; T7 dropped, with a refusal try in its place; step 2 points at the new section. Taken as obvious, listed for
  the owner: a confirm of a folder or file picker without `-Path` is refused. A review pass on the corrected plan
  follows before step 2.
- **2026-12-24, review of the corrected plan, pass 1** (an independent reader, the main session's model): 2 must-fix, 9
  should-fix, 10 notes. Worked in: the section did not say that the probe posted its clicks and looked for up to 3 s,
  and the driver posts, never sends; "cancel in either foreground case" was not measured (5 cancels, all with the dialog
  in front; T8 gains a try); the box's text is only in UI Automation; the Save count is 5 of 5 after a write and a sixth
  with nothing written, and only `WM_SETTEXT` was tried; two refusals and the cancel under a box now have trial rows; a
  dialog of unknown kind; places the probe had made untrue (T6, step 2, step 6's limits). Taken as obvious and listed
  for the owner: the driver posts; a dialog of unknown kind and a dialog already under a box are refused; the cancel
  closes a box from Windows first; for T8 the other program's window is brought forward by the VM's click helper.
- **2026-12-24, review of the corrected plan, pass 2** (narrow; another independent reader, the same model): no
  must-fix, 9 should-fix. Worked in: the count of Save confirms by click (four, not five); T11 now tells a driver that
  sees the box from Windows from one that does not, and tries a confirm while the box is there; T7 tries `-Path` with
  the confirm in the call; a dialog of unknown kind and a confirm with no `-Path` on a file picker are named as refusals
  not tried; the record gives the foreground at all five cancels, marks the empty confirm as reasoned, and says what the
  probe's foreground mode accepts. Taken as obvious and listed for the owner, with those of pass 1: a cancel is posted
  on a dialog of unknown kind as on any file dialog.
- **2026-12-24, review of the corrected plan, pass 3** (narrow; another independent reader, the same model): no finding
  in the plan; one should-fix in the record, whose outcome bullet on a second open did not say that it holds for the
  folder and file pickers only. Worked in with the reader's words. The same day the owner ruled the guide's paragraph on
  the Save dialog: rewritten with what the probe measured, shown first.
- **2026-12-24, review of the corrected plan, pass 4** (three changed places; another independent reader, the same
  model): no findings; "Clean pass: yes. Ready for step 2: yes". The loop on the correction is closed. One of its notes
  was taken as obvious into the record: the list of what the probe settles now names the Save dialog's second open too.
  Step 2 starts: `smoke-picker.ps1`, written by a coding agent from *What step 1 found*; `smoke-close.ps1` is already
  written and reviewed.
- **2026-12-24, steps 2 and 3: `smoke-picker.ps1`.** Written by a coding agent from *What step 1 found*, read whole
  here, never run; parse and compile checks under both PowerShells (the agent's first version passed both with a fault
  in it, a parameter name that differed from a variable only in case, which it found by reading). Review loop, an
  independent reader on the main session's model: pass 1, 1 must-fix, 1 should-fix, 3 notes, and every trial row traced
  to its pass line. The must-fix was reasoned (a misspelled option name bound as a path) and did not hold when measured
  here with a script that only prints its arguments, under both PowerShells: such a name and its value land in `$args`,
  which the script refuses; the guard stayed. Applied: the "app is gone" check uses the dialog's own process; two
  comments. Pass 2, narrow: the changed places correct, "Fit for the trial: yes", and two findings left for the triage
  of step 6, not applied: a `-Button` value typed without its name is taken as the path (written into the box, no click,
  exit 0); a quoted path ending in a backslash (reasoned by the reader; from Git Bash it was passed whole, measured
  here). Taken as obvious and listed for the owner: with the app not running every mode exits 1; empty or unknown
  arguments exit 1; two file dialogs under one title are refused; the wait covers the box appearing; an app gone after a
  click is exit 1; an unreadable folder or box in a plain listing is printed, exit 0. The two scripts and the trial's
  brief went to the VM as text, with size and SHA-256.
- **2026-12-24, step 4: the trial on the VM.** Every row passed and none was left unjudged; T1 to T11 each twice under
  Windows PowerShell 5.1 (T10 three times), and T1, T5, T6 and T10 once under PowerShell 7.7.1. Neither script was
  changed; the VM's verdicts were read against its raw transcripts here. Its readings are in the walk record.
- **2026-12-25, step 5: the record and the texts.** The trial was written into the walk record. The texts were shown to
  the owner as exact text in three sets and applied on the owner's "yes" to each: the guide (opening paragraph, the
  closing lines, the Save bullet replaced, the focus line, a new subsection *File dialogs*); the walk skill's four
  places, the fixtures list of `docs/README.md` and the closing comment of `smoke-launch.ps1`; the backlog row moved to
  `open-items-done.md` §AW with its closing line, and the dated note under group AK's *Save as…* row. Not part of step
  5, left for the triage of step 6: a Windows PowerShell 5.1 example in the two scripts' headers. Found on the way and
  listed for the owner: the fixtures list of `docs/README.md` lacks other files of that folder.
- **2026-12-25, step 6, change review pass 1,** two independent readers. The trial section of the walk record, read
  against the VM's raw transcripts: 1 must-fix, 5 should-fix, 3 notes, all checked at the source and worked in (which
  tries began with `-Title` alone; the *Open With* foreground held for the 5.1 tries only; the cancels with another
  window in front; when T8's foreground was read; the untried refusals; the second process named; a clause the source
  does not hold removed; the sizes and hashes marked as measured here; two end-state facts and one clean-up step added).
  The texts, read against the record and the scripts' code: 1 must-fix, 7 should-fix, 6 notes. The must-fix is the
  closing line's plan path, which holds once this plan is archived (the last act of step 5, before the commit). The
  should-fixes, all checked at the source: PowerShell 7 was tried for one confirm of each kind only; the title match is
  exact, unlike `smoke-dialog.ps1`'s; "opens in the folder of the last pick" was wider than measured; "5 of 5" was tied
  to one control and one way of confirming; the title-bar click needs the window raised first; "the VM's scratch one"
  named a single driver that never was; and the record lacked what the "wrong control" of 2026-12-22 was (now added to
  it). Corrected texts go to the owner as exact text before they are applied. Notes for the triage: an older closed row
  of `open-items-done.md` still says the driver stays deferred; the guide's *Closing a window* bullet does not name the
  closing script.
- **2026-12-25, step 6, change review pass 2,** two fresh readers. Pass 1's corrections were shown to the owner as exact
  text and applied on the owner's "yes". The record: 1 must-fix, 1 should-fix, 3 notes, worked in (whose measurement the
  record holds; in which tries the foreground was read; T8 drove the folder picker only; three starts followed the four
  closes; `-Path` with no `-Button` was never run). The texts: no must-fix, 3 should-fix, 5 notes; six corrections shown
  to the owner and applied on the owner's "yes" (the checklist note's five tries by control; the guide's *Not tried*
  list completed; "reads back" for "shows", and the hidden extension as the VM's setting; the last line speaks of the
  dialog only after a `-Button`; the check before the title-bar click; "name or folder" in the skill). One doubt of the
  reader was checked against the raw transcripts and did not hold: the driver did print `folder='Downloads'` in the
  trial, and the record's T6 row now says so. For the triage: the guide's "so `recents.json` is written" beside the
  closing script, where the trial checked `.window-state.json`.
- **2026-12-25, step 6, the record's loop closed.** Pass 3: no must-fix, 1 should-fix, 4 notes, all things left out,
  each checked at the source and added. A closing pass with a narrower brief, told to the owner (a finding only if a
  statement is false or says more than the source, a failed try or departure goes unmentioned, or private data): no
  must-fix, no should-fix, 2 notes, "every checked statement holds"; the two notes, slips of the VM's own helpers that
  touched no result, were added in the reader's words. A last pass over those two bullets: no findings, clean.
- **2026-12-25, step 6, change review pass 3 of the texts,** a fresh reader who also read the VM's raw transcripts: no
  must-fix, 1 should-fix, 2 notes, each checked at the source. Four corrections to the guide were shown to the owner and
  applied on the owner's "yes": a folder or file picker opens where the last pick or the last save was made (after a
  Save the next folder picker opened in Downloads); the hidden extension is as where Explorer hides extensions, the
  setting not read; every missing path tried was a missing folder; a missing file in a folder that exists joins *Not
  tried*. The walk record, a work record, took the same three facts.
- **2026-12-25, step 6, the texts' loop closed.** A closing pass with the narrower brief (told to the owner): no
  must-fix, 1 should-fix, no note; everything else held. The one finding was the clause of the guide's *Give `-Path` in
  full* bullet that says where a dialog opens, false for *Clone into folder* (it opens in the folder of the clone
  dialog's *Parent folder* field, 2 of 2; the record now says so). The owner ruled to drop the clause's parenthesis; a
  check of the shortened bullet then objected to "a folder the walk did not choose" and gave a replacement, which the
  owner ruled to take word for word ("in a folder set by what ran before it"). With the reader's own text applied
  unchanged the loop is closed: passes 1/7/6, 0/3/5, 0/1/2, 0/1/0, 0/1/0. A narrow check of three lines added to the
  record after its loop had closed: no must-fix, no should-fix, 2 notes, taken as obvious and listed for the owner
  ("each time it was read"; "every missing path tried in T11"). Next: the triage, one item at a time.
- **2026-12-25, the triage.** Items 1 and 2 were ruled by the owner one at a time (both: accept, with a reopen trigger;
  for item 2 also a line in the guide); for items 3 to 20 the owner said to take the recommendations and show one
  summary for audit, and confirmed that summary. Rulings: no change for the header's "needs no foreground window", the
  older closed row that says the driver stays deferred, the guide's *Closing a window* bullet, the guide's "so
  `recents.json` is written", and the two lists of things taken as obvious; accepted with no reopen trigger, one closed
  row in `open-items-done.md` §AW: the closing script and another Windows session, its count when dot-sourced inside a
  function, a crash after the dialog has gone; accepted with a reopen trigger, three rows in `open-items.md` §Q: the two
  mistyped calls, what the trial did not try, the Save dialog's name and folder; text changes: the guide's line on a
  path ending in a backslash, a Windows PowerShell 5.1 line in both scripts' headers (comment only; parse errors 0 under
  5.1 and 7.7.1; the files no longer hash to the trialled values), a sentence on restoring the store, the fixtures list
  of `docs/README.md` completed. Measured for item 2 with a script that only prints its arguments: a quoted path ending
  in a backslash arrives broken from `cmd.exe`, and from Windows PowerShell 5.1 when it has a space; whole from
  PowerShell 7.7.1 and Git Bash.
- **2026-12-25, review of the triage's six texts,** an independent reader: no must-fix, 3 should-fix, 6 notes; the two
  sentences in the guide, the header lines and the README list clean. Worked in after a further measurement (from
  `cmd.exe` the path breaks without a space too): the backslash line and the first §Q row say which caller breaks which
  path; the Save row's title claims only what the driver cannot do and its count names the controls; the second row
  names `-Path` with no `-Button`; the rows cite the plan, not "the same triage"; the closed row says when the driver
  checks for the app; the guide's *Not tried* gains two exits the trial never produced. Corrected texts go to the owner
  before they are applied.
- **2026-12-25, the triage texts' loop closed.** The corrected six were shown to the owner and applied on the owner's
  "yes". A closing check by a fresh reader: no must-fix, no should-fix, 1 note, "Clean pass: yes": in the second §Q row,
  "under PowerShell 7 anything but one confirm" could be read to cover the closing script, which did run under
  PowerShell 7; the reader calls it borderline. Put to the owner, not applied. This plan was then moved to
  `docs/archive/plans/`, and the walk record's first line follows it.
