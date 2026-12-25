# Walk record: the Windows picker driver

Plan: `docs/archive/plans/2026-12-24-windows-picker-driver-plan.md`. This record holds step 1 of that plan, the probe of
2026-12-24 on the Windows VM, and step 4, the trial of the two scripts there the same day. Times are UTC. Everything
below is the VM's measurement, read here from what it sent, unless marked reasoned or said to be otherwise; none of the
VM's measurements was repeated here. Window handles, process ids and the VM's own folders are left out: `<root>` stands
for the folder the probe's fixtures were built in.

## Outcome of the probe

- **Folder pickers and file pickers can be driven by message:** the path is written into one edit box with `WM_SETTEXT`
  and read back with `WM_GETTEXT`, and the dialog is confirmed with `BM_CLICK` on its button 1. That worked with the
  dialog in the foreground and with another program's window there, in every try.
- **`WM_COMMAND` with `IDOK` is not a confirm for the folder picker.** It makes the dialog go into the typed folder and
  stay open; a second one picks it. On the file picker and on the Save dialog it confirmed at once.
- **The Save dialog's name cannot be set this way.** `WM_SETTEXT` to its name box answers 1 and the box reads back the
  new text, but Save wrote the default name into the folder the dialog had opened in, in 5 of 5 confirms that followed a
  write, also for a name in a folder that does not exist; a sixth confirm, with nothing written, saved the default name
  as meant. The name can be read, and the dialog can be confirmed and cancelled.
- **A file dialog can be told from a message box,** the app's own and the one Windows puts on a file dialog: by its
  first child window and by its buttons (below).
- **A second open of a folder picker or a file picker starts where the last pick was made,** with an empty box, so a
  confirm with no text would pick that folder again (reasoned; no empty confirm was tried). The Save dialog opened in
  Downloads with its default name both times.

## What ran

- The Windows VM, 2026-12-24 20:12 to 20:27, on the owner's go there. The installed app, version 0.10.29 (the file
  version of the exe the launch script started, read after the probe and given in the VM's answer to a question that
  followed its report; reasoned by the VM: nothing was installed in between), started with `pwsh -NoProfile -File
  docs/smoke/fixtures/smoke-launch.ps1 -Installed`, which ran as written; under PowerShell 7 its field names print with
  ANSI colour codes. The probe itself ran under Windows PowerShell 5.1 for every step, called with `powershell
  -NoProfile -ExecutionPolicy Bypass -File`, and so did the VM's helper scripts. Under PowerShell 7 ran the launch
  script, the fixtures script and a one-line test script.
- PowerShell on the VM: `powershell.exe` 5.1.26100.10248, and `pwsh` 7.7.1, installed that day as the Store package.
  `pwsh -NoProfile -File` ran a local script with no `-ExecutionPolicy Bypass` (exit 0). Execution policies: CurrentUser
  RemoteSigned, the others undefined.
- The probe script: written here, read by an independent reader before it went over, checked on the VM by SHA-256
  (`ca3ee18dc1b4ab37f391aa9ab20a16a12f5de51a51a55cf11f6fd64916035af5`, 12,396 bytes). It lists a dialog's window tree
  and its UI Automation elements, reads and writes a control's text, confirms by `BM_CLICK` ("Click" below) or by
  `WM_COMMAND` to the dialog ("Command"), and brings a window to the foreground. Both are posted, and the probe then
  looks for up to 3 s whether the dialog is still there. It reads, writes and confirms only on a window of the app's
  process; the foreground mode takes any program's window.
- Dialogs were opened through the page over CDP: the folder picker by the start screen's *Open repository…*; the file
  picker by Settings › Git › the first *Locate…*; the Save dialog by History › a commit › right-click `crlf.txt` › *Save
  as…*; the message box by Changes › right-click `hunks.txt` › *Discard…*. The other program in the foreground was
  Notepad.
- The store was copied to a new folder before the launch and compared equal. Fixtures: `smoke-fixtures.ps1` with a root
  of its own, plus one repository `one` of one empty commit.

## Departures from the brief

- **The fixtures' root.** The brief told the VM to build the fixtures with `-Force` in the default root. That would have
  deleted the other walks' repositories kept there; the brief's author had not checked what the root holds. It was
  caught on the VM before anything ran, and the owner ruled there: a new root, no `-Force`.
- **Bringing Notepad to the foreground.** The probe's way, `AttachThreadInput` then `SetForegroundWindow`, brought the
  app's own dialog forward every time and Notepad never (`SetForegroundWindow False`). The VM tried one edit to the
  probe, a `SwitchToThisWindow` fallback; it failed too and was reverted, and the probe's SHA-256 was checked again. For
  every step with Notepad in front the VM used a helper of its own: it raises the window without activating it, checks
  that the window under the point is that window, and makes one real click on its title bar. The foreground window the
  probe printed before each such write and confirm was Notepad.
- **One extra try on the Save dialog:** the name written to the name box's parent combo box instead of the box.
- **Toasts.** The app's *Saved crlf.txt* toast closes by itself within about 20 s. After the first three Save confirms
  it was gone before its *Dismiss* button could be pressed; from the fourth on it was dismissed at once through the
  button.

## The folder picker (*Open repository*)

- **The box:** an `Edit` with id 1152, a direct child of the dialog, beside the label *Folder:* (id 1090). Buttons 1
  *Select Folder* and 2 *Cancel* are direct children. The address band's own `Edit` (id 41477) is hidden.
- **First open:** in the user's Documents folder, the box empty.
- **Write and read back:** `WM_SETTEXT` answered 1 and the box read back equal, with the dialog in front and with
  Notepad in front.
- **Confirms,** each on a path written just before:
  - Click, Notepad in front: the dialog went away; the window became *T4 Git UI - one*.
  - Command, Notepad in front: the dialog stayed, its address became `<root>\work` and its box `work`; nothing opened. A
    second Command: the dialog went away; *T4 Git UI - work*.
  - Click, the dialog in front: the dialog went away; *T4 Git UI - other*.
  - Command, the dialog in front: the dialog stayed, address `<root>\one`, box `one`. A second Command: gone; *T4 Git UI
    - one*.
- **A folder that does not exist** (`<root>\nope`, Click): the dialog stayed and Windows put a box on it, a second
  `#32770` window with the same title, owned by the dialog, text *nope / Path does not exist. / Check the path and try
  again.*, one button *OK*. Click on button 2 of that box was refused by the probe (it has no direct child with id 2).
  `WM_COMMAND` with id 2 to the box closed it. The dialog's box then read `nope`. The dialog, then in the foreground,
  was cancelled by Click on its button 2; nothing opened.
- **Second open:** in the folder picked last, the box empty.
- **Cancel** (Click on button 2, the dialog in the foreground): the dialog went away; the app's title and status line,
  and the checksum of `recents.json`, were the same before and after.

```text
dialog title='Open repository' visible=True ownerTitle='T4 Git UI'
 window tree (depth class id visible enabled text):
  1 DUIViewWndClassName id=0 visible=True enabled=True text=''
    2 DirectUIHWND id=0 visible=True enabled=True text=''
      3 CtrlNotifySink id=0 visible=True enabled=True text=''
        4 NamespaceTreeControl id=0 visible=True enabled=True text='Namespace Tree Control'
          5 Static id=0 visible=False enabled=True text='Namespace Tree Control'
          5 SysTreeView32 id=100 visible=True enabled=True text='Navigation Pane'
      3 CtrlNotifySink id=0 visible=True enabled=True text=''
        4 SHELLDLL_DefView id=1121 visible=True enabled=True text='ShellView'
          5 DirectUIHWND id=0 visible=True enabled=True text=''
            6 CtrlNotifySink id=0 visible=False enabled=True text=''
              7 ScrollBar id=0 visible=False enabled=True text=''
            6 CtrlNotifySink id=0 visible=True enabled=True text=''
              7 ScrollBar id=0 visible=True enabled=True text=''
  1 Static id=1090 visible=True enabled=True text='Folder:'
  1 Edit id=1152 visible=True enabled=True text=''
  1 Button id=1 visible=True enabled=True text='Select Folder'
  1 Button id=2 visible=True enabled=True text='Cancel'
  1 ScrollBar id=-1 visible=True enabled=True text=''
  1 Static id=1092 visible=False enabled=True text=''
  1 Static id=1091 visible=False enabled=True text=''
  1 Static id=1093 visible=False enabled=True text=''
  1 ListBox id=1120 visible=False enabled=True text=''
  1 Static id=1095 visible=False enabled=True text=''
  1 Button id=1038 visible=False enabled=False text='&Help'
  1 WorkerW id=0 visible=True enabled=True text=''
    2 ReBarWindow32 id=40965 visible=True enabled=True text=''
      3 TravelBand id=0 visible=True enabled=True text=''
        4 ToolbarWindow32 id=0 visible=True enabled=True text='Navigation buttons'
      3 UpBand id=0 visible=True enabled=True text=''
        4 ToolbarWindow32 id=0 visible=True enabled=True text='Up band'
      3 Address Band Root id=41477 visible=True enabled=True text=''
        4 msctls_progress32 id=0 visible=True enabled=True text=''
          5 Breadcrumb Parent id=0 visible=True enabled=True text=''
            6 ToolbarWindow32 id=1001 visible=True enabled=True text='Address: <the user's Documents folder>'
          5 ToolbarWindow32 id=0 visible=True enabled=True text='Address band'
          5 ComboBoxEx32 id=41477 visible=False enabled=True text=''
            6 ComboBox id=41477 visible=False enabled=True text=''
              7 Edit id=41477 visible=False enabled=True text=''
      3 SeparatorBand id=0 visible=True enabled=True text=''
      3 UniversalSearchBand id=0 visible=True enabled=True text=''
        4 Search Box id=0 visible=True enabled=True text=''
          5 SearchEditBoxWrapperClass id=0 visible=True enabled=True text=''
            6 DirectUIHWND id=0 visible=True enabled=True text=''
      3 SeparatorBand id=0 visible=True enabled=True text=''
```

UI Automation, the lines for these controls (the rest, the folder's own items among it, is left out):

```text
  Pane name='Folder:' automationId='1090' class='Static'
  Pane name='' automationId='1152' class='Edit'
  Pane name='Select Folder' automationId='1' class='Button'
  Pane name='Cancel' automationId='2' class='Button'
  Pane name='Address: <the user's Documents folder>' automationId='1001' class='ToolbarWindow32'
```

## The file picker (*Locate the git executable*)

- **The box:** an `Edit` with id 1148 at depth 3: `ComboBoxEx32` 1148, a direct child of the dialog, then `ComboBox`
  1148, then the `Edit`. It sits beside the label *File name:* (id 1090). After a write to the `Edit`, the
  `ComboBoxEx32` reads the same text and the `ComboBox` between them reads empty. Buttons 1 *Open* and 2 *Cancel* are
  direct children.
- **First open:** in `<root>\one`, the folder the folder picker had picked last: the two dialogs share it. The box
  empty.
- **Write and read back:** equal, in both foreground cases.
- **Confirms:** all four (Click and Command, each with Notepad and with the dialog in front) made the dialog go away at
  once; the Settings field showed the path asked for, with git's version under it, and the store held it. The field was
  put back after each through the page; the store then held an empty `gitPath`, not no key, until the restore at the
  end.
- **A file in a folder that does not exist** (Click): the same kind of box, its text the whole path, then *Path does not
  exist.* Closed by `WM_COMMAND` 2; the dialog, then in the foreground, cancelled by Click 2; the field unchanged.
- **Second open:** in the folder of the last pick that succeeded, not the missing folder's. The box empty.
- **Cancel** (Click on button 2, the dialog in the foreground): the field and the store unchanged.

```text
dialog title='Locate the git executable' visible=True ownerTitle='T4 Git UI'
 window tree (depth class id visible enabled text):
  1 DUIViewWndClassName id=0 visible=True enabled=True text=''
    2 DirectUIHWND id=0 visible=True enabled=True text=''
      3 CtrlNotifySink id=0 visible=True enabled=True text=''
        4 NamespaceTreeControl id=0 visible=True enabled=True text='Namespace Tree Control'
          5 Static id=0 visible=False enabled=True text='Namespace Tree Control'
          5 SysTreeView32 id=100 visible=True enabled=True text='Navigation Pane'
      3 CtrlNotifySink id=0 visible=False enabled=True text=''
        4 Shell Preview Extension Host id=0 visible=False enabled=True text='Shell Preview Extension Host'
      3 CtrlNotifySink id=0 visible=True enabled=True text=''
        4 SHELLDLL_DefView id=1121 visible=True enabled=True text='ShellView'
          5 DirectUIHWND id=0 visible=True enabled=True text=''
            6 CtrlNotifySink id=0 visible=False enabled=True text=''
              7 ScrollBar id=0 visible=False enabled=True text=''
            6 CtrlNotifySink id=0 visible=False enabled=True text=''
              7 ScrollBar id=0 visible=False enabled=True text=''
  1 Static id=1090 visible=True enabled=True text='File &name:'
  1 ComboBoxEx32 id=1148 visible=True enabled=True text=''
    2 ComboBox id=1148 visible=True enabled=True text=''
      3 Edit id=1148 visible=True enabled=True text=''
  1 Static id=1089 visible=True enabled=True text='Files of &type:'
  1 ComboBox id=1136 visible=True enabled=True text='All Files'
  1 Button id=1 visible=True enabled=True text='&Open'
  1 Button id=2 visible=True enabled=True text='Cancel'
  1 ScrollBar id=-1 visible=True enabled=True text=''
  1 Static id=1092 visible=False enabled=True text=''
  1 Static id=1091 visible=False enabled=True text=''
  1 Static id=1093 visible=False enabled=True text=''
  1 ListBox id=1120 visible=False enabled=True text=''
  1 Static id=1095 visible=False enabled=True text=''
  1 Button id=1038 visible=False enabled=False text='&Help'
  1 WorkerW id=0 visible=True enabled=True text=''
    2 ReBarWindow32 id=40965 visible=True enabled=True text=''
      3 TravelBand id=0 visible=True enabled=True text=''
        4 ToolbarWindow32 id=0 visible=True enabled=True text='Navigation buttons'
      3 UpBand id=0 visible=True enabled=True text=''
        4 ToolbarWindow32 id=0 visible=True enabled=True text='Up band'
      3 Address Band Root id=41477 visible=True enabled=True text=''
        4 msctls_progress32 id=0 visible=True enabled=True text=''
          5 Breadcrumb Parent id=0 visible=True enabled=True text=''
            6 ToolbarWindow32 id=1001 visible=True enabled=True text='Address: <root>\one'
          5 ToolbarWindow32 id=0 visible=True enabled=True text='Address band'
      3 SeparatorBand id=0 visible=True enabled=True text=''
      3 UniversalSearchBand id=0 visible=True enabled=True text=''
        4 Search Box id=0 visible=True enabled=True text=''
          5 SearchEditBoxWrapperClass id=0 visible=True enabled=True text=''
            6 DirectUIHWND id=0 visible=True enabled=True text=''
      3 SeparatorBand id=0 visible=True enabled=True text=''
```

UI Automation, the lines for these controls:

```text
  Pane name='File name:' automationId='1090' class='Static'
  Pane name='' automationId='1148' class='ComboBoxEx32'
  Pane name='' automationId='1148' class='ComboBox'
  Pane name='' automationId='1148' class='Edit'
  Pane name='All Files' automationId='1136' class='ComboBox'
  Pane name='Open' automationId='1' class='Button'
  Pane name='Cancel' automationId='2' class='Button'
  Pane name='Address: <root>\one' automationId='1001' class='ToolbarWindow32'
```

## The Save dialog (*Save crlf.txt*)

- **The box:** an `Edit` with id 1001 at depth 5: `DUIViewWndClassName`, `DirectUIHWND`, `FloatNotifySink`, a `ComboBox`
  with id 0, then the `Edit`. No control with id 1148 or 1152. Buttons 1 *Save* and 2 *Cancel* are direct children.
- **Opens** in Downloads, each time it was read, with `crlf` in the box: the name without its extension, as where
  Explorer hides extensions (reasoned; the setting was not read), and the title says `crlf.txt`.
- **Read:** the `Edit` and its `ComboBox` both give `crlf`.
- **Write and read back:** `WM_SETTEXT` answered 1 and the box read back equal, in both foreground cases; the `ComboBox`
  then read the new text too.
- **Confirms.** Each closed the dialog at once, and each wrote `crlf.txt` into Downloads, 6 bytes and equal to git's
  copy, with the toast *Saved crlf.txt* naming that path. No file of the name asked for was written:
  - Click, Notepad in front, name `crlf-k5a.txt`.
  - Command, Notepad in front, name `crlf-k5b.txt`.
  - Click, the dialog in front, name `crlf-k5c.txt`.
  - Command, the dialog in front, no name written: the default name, as meant.
  - Click, the dialog in front, name `crlf-k5d.txt` written to the `ComboBox` instead (the `Edit` then read it too).
  - Click, the dialog in front, name `<root>\nope\crlf.txt`, a folder that does not exist: no box from Windows; the
    folder was not made.
- Each saved file was deleted before the next try. Reasoned by the VM: the dialog keeps the name in a model of its own,
  which a `WM_SETTEXT` from outside does not update.
- **Cancel** (Click on button 2, the dialog in the foreground): no file, no toast.
- **Not tried:** setting the name through UI Automation, or by typing into the box (`WM_CHAR`, `EM_REPLACESEL`).

```text
dialog title='Save crlf.txt' visible=True ownerTitle='T4 Git UI - work'
 window tree (depth class id visible enabled text):
  1 DUIViewWndClassName id=0 visible=True enabled=True text=''
    2 DirectUIHWND id=0 visible=True enabled=True text=''
      3 FloatNotifySink id=0 visible=True enabled=True text=''
        4 ComboBox id=0 visible=True enabled=True text='crlf'
          5 Edit id=1001 visible=True enabled=True text='crlf'
      3 CtrlNotifySink id=0 visible=True enabled=True text=''
        4 NamespaceTreeControl id=0 visible=True enabled=True text='Namespace Tree Control'
          5 Static id=0 visible=False enabled=True text='Namespace Tree Control'
          5 SysTreeView32 id=100 visible=True enabled=True text='Navigation Pane'
      3 CtrlNotifySink id=0 visible=True enabled=True text=''
        4 SHELLDLL_DefView id=1121 visible=True enabled=True text='ShellView'
          5 DirectUIHWND id=0 visible=True enabled=True text=''
            6 CtrlNotifySink id=0 visible=False enabled=True text=''
              7 ScrollBar id=0 visible=False enabled=True text=''
            6 CtrlNotifySink id=0 visible=False enabled=True text=''
              7 ScrollBar id=0 visible=False enabled=True text=''
      3 FloatNotifySink id=0 visible=False enabled=True text=''
        4 Button id=0 visible=False enabled=True text=''
      3 FloatNotifySink id=0 visible=True enabled=True text=''
        4 ComboBox id=0 visible=True enabled=True text='All Files'
  1 ToolbarWindow32 id=0 visible=True enabled=True text=''
  1 Button id=1 visible=True enabled=True text='&Save'
  1 Button id=2 visible=True enabled=True text='Cancel'
  1 ScrollBar id=-1 visible=True enabled=True text=''
  1 Static id=1092 visible=False enabled=True text=''
  1 Static id=1091 visible=False enabled=True text=''
  1 Static id=1093 visible=False enabled=True text=''
  1 ListBox id=1120 visible=False enabled=True text=''
  1 Static id=1095 visible=False enabled=True text=''
  1 Button id=1038 visible=False enabled=False text='&Help'
  1 WorkerW id=0 visible=True enabled=True text=''
    2 ReBarWindow32 id=40965 visible=True enabled=True text=''
      3 TravelBand id=0 visible=True enabled=True text=''
        4 ToolbarWindow32 id=0 visible=True enabled=True text='Navigation buttons'
      3 UpBand id=0 visible=True enabled=True text=''
        4 ToolbarWindow32 id=0 visible=True enabled=True text='Up band'
      3 Address Band Root id=41477 visible=True enabled=True text=''
        4 msctls_progress32 id=0 visible=True enabled=True text=''
          5 Breadcrumb Parent id=0 visible=True enabled=True text=''
            6 ToolbarWindow32 id=1001 visible=True enabled=True text='Address: Downloads'
          5 ToolbarWindow32 id=0 visible=True enabled=True text='Address band'
          5 ComboBoxEx32 id=41477 visible=False enabled=True text=''
            6 ComboBox id=41477 visible=False enabled=True text=''
              7 Edit id=41477 visible=False enabled=True text=''
      3 SeparatorBand id=0 visible=True enabled=True text=''
      3 UniversalSearchBand id=0 visible=True enabled=True text=''
        4 Search Box id=0 visible=True enabled=True text=''
          5 SearchEditBoxWrapperClass id=0 visible=True enabled=True text=''
            6 DirectUIHWND id=0 visible=True enabled=True text=''
      3 SeparatorBand id=0 visible=True enabled=True text=''
```

UI Automation, the lines for these controls:

```text
  Text name='File name:' automationId='SaveDialogLabel' class='CIDLabel'
  Pane name='File name:' automationId='FileNameControlHost' class='AppControlHost'
  Pane name='crlf' automationId='1001' class='Edit'
  Text name='Save as type:' automationId='SaveDialogLabel' class='CIDLabel'
  Pane name='Save as type:' automationId='FileTypeControlHost' class='AppControlHost'
  Pane name='Save' automationId='1' class='Button'
  Pane name='Cancel' automationId='2' class='Button'
  Pane name='Address: Downloads' automationId='1001' class='ToolbarWindow32'
```

## The message boxes, and what tells them from a file dialog

The box Windows put on the folder picker for a path that does not exist:

```text
dialog title='Open repository' visible=True ownerTitle='Open repository'
 window tree (depth class id visible enabled text):
  1 DirectUIHWND id=0 visible=True enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 SysLink id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 SysLink id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=True enabled=True text=''
      3 Button id=0 visible=True enabled=True text='OK'
 UI Automation:
  Image name='MainInstructionIcon' automationId='MainIcon' class='Element'
  Text name='nope\r\nPath does not exist.\r\nCheck the path and try again.' automationId='ContentText' class='Element'
  Pane name='OK' automationId='CommandButton_1' class='CCPushButton'
```

The app's own *Discard changes* box, with no file dialog open. It was answered with `WM_COMMAND` id 2 to the box;
`hunks.txt` had the same checksum before and after, and `git status` was unchanged. Reasoned by the VM, not tried: its
two buttons answer to ids 1000 and 1001, going by their UI Automation ids.

```text
dialog title='Discard changes' visible=True ownerTitle='T4 Git UI - work'
 window tree (depth class id visible enabled text):
  1 DirectUIHWND id=0 visible=True enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 ScrollBar id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 SysLink id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=False enabled=True text=''
      3 SysLink id=0 visible=False enabled=True text=''
    2 CtrlNotifySink id=0 visible=True enabled=True text=''
      3 Button id=0 visible=True enabled=True text='Discard'
    2 CtrlNotifySink id=0 visible=True enabled=True text=''
      3 Button id=0 visible=True enabled=True text='Cancel'
 UI Automation:
  Image name='MainInstructionIcon' automationId='MainIcon' class='Element'
  Text name='Discard changes in hunks.txt? This cannot be undone.' automationId='ContentText' class='Element'
  Pane name='Discard' automationId='CommandButton_1000' class='CCPushButton'
  Pane name='Cancel' automationId='CommandButton_1001' class='CCPushButton'
```

Measured on both boxes, against the three file dialogs:

- A file dialog's first child window is of class `DUIViewWndClassName`, and it has direct-child buttons with ids 1 and
  2.
- A box's first child window is of class `DirectUIHWND`; it has no direct child with id 1 or 2; its buttons have id 0 at
  depth 3, and UI Automation shows a `ContentText` element and `CommandButton_N` buttons.
- A box from Windows is owned by the file dialog and carries its title; the app's own box is owned by the app's window.

## What the probe settles, and what it leaves

Against the plan's list of things not known:

- **1, the Save dialog's name box:** found (id 1001, depth 5) and readable; not settable by `WM_SETTEXT`.
- **2, the file picker's control:** id 1148, at depth 3, not a direct child.
- **3, a dialog not in the foreground:** takes the text and the Click. Command is the exception named above, in either
  foreground case.
- **4, file dialog or message box:** told apart as above.
- **5, a path that does not exist:** the folder picker and the file picker stay open under a box from Windows; the Save
  dialog takes no such path at all.
- **6, the second open:** the folder picker and the file picker open in the folder of the last pick, with an empty box;
  the Save dialog in Downloads with its default name.

Against an earlier record:

- **The "wrong control" of the walk of 2026-12-22** (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, CD 3) was no
  control. That day's script sent `WM_SETTEXT` to the control with id 1148 without checking that it exists; a folder
  picker has none (its box is id 1152), so, by the VM's reasoning, the text went nowhere; the script still printed that
  the name was set, and the confirm took the folder the dialog had opened in. The wording came from the VM's report of
  that day, which the VM has since corrected. That record is left as written.

Left open:

- **An earlier row says the opposite of the Save result.** Group AK of `docs/smoke/smoke-test-post-v1.md`, walked
  2026-09-13, has *Save as…* ticked with "name a path → the file lands there" by `WM_SETTEXT` on the dialog's `Edit` and
  `BM_CLICK` on *Save*. No walk record says on which machine, on which control, or how the result was checked. The two
  are not reconciled.
- **The guide says** the Save dialog's name box and *Save* button are not in UI Automation (`docs/smoke/smoke-cdp.md`,
  *Native dialogs*). The probe's listing shows both, as panes with ids 1001 and 1. Whether they can be acted on that way
  was not tried.
- Not tried: the other pickers (*Initialize repository in folder*, *Clone into folder*, *Add the worktree in*, the
  signing program, a tool); saving over an existing file; any display language but English.

## End state on the VM

- The app was closed by the VM's closing script (`WM_CLOSE` to the windows of class `Tauri Window`), on its first real
  run since its edit: no `t4-git-ui` process was left. Six WebView2 processes remained; none had the probe's profile on
  its command line. Notepad was closed by `WM_CLOSE`.
- The store was restored from the backup with the app closed and compared identical. Before the restore it differed as
  expected: the probe's recents and a new `layout.json`.
- The Save confirms wrote `crlf.txt` into Downloads six times; each was deleted, and none is left.
- Left on the VM, for the owner: the store backup, the fixtures' root, and the launch script's WebView2 profile folder.
  No stop condition of the brief was hit.

## The trial of the scripts (step 4)

The Windows VM, 2026-12-24 22:14 to 22:33 UTC. Everything in this section is the VM's measurement, read here from its
report and its raw transcripts, unless it says otherwise; nothing was measured again here.

- **Outcome: every row passed, and none was left unjudged.** Neither script was changed on the VM: by its report both
  still hashed to the SHA-256 values they were sent with, checked again at the end.
- **What ran.** The installed v0.10.29, started with `pwsh -NoProfile -File docs/smoke/fixtures/smoke-launch.ps1
  -Installed`. The two scripts went over as text; their sizes and SHA-256 are those of the files as sent, measured here:
  `smoke-picker.ps1` (11,366 bytes, `b12ad233359e699c0d619305b23f9cd90a4b1a009247b238eb54763a6f77910c`) and
  `smoke-close.ps1` (2,498 bytes, `fd02cd914fbec9b3327839b850e75587088c32ccc140d9891e3461c0c5f9290c`). The whole set ran
  under Windows PowerShell 5.1 (`powershell -NoProfile -ExecutionPolicy Bypass -File`), each row twice and T10 three
  times; T1, T5, T6 and T10 ran once more under PowerShell 7.7.1 (`pwsh -NoProfile -File`).
- **Set-up.** The store copied to a new folder first and compared equal. The probe's fixtures as they were left, plus
  two empty folders, `plain` and `plain2`. Dialogs were opened through the page over CDP. In T1, T3 to T8 and T11 each
  try began with the driver's `-Title` alone, which gave the folder the dialog had opened in and the text in its box (in
  T2 the cancelling call printed them); the path asked for differed from that folder each time.

| Row | What was tried | Tries | Result |
|---|---|---|---|
| T1 | Folder picker confirmed (*Open repository* on the start screen): path set and read back, the dialog gone, exit 0; the window titled for the repository asked for | 2, and 1 under PowerShell 7 | pass |
| T2 | Folder picker cancelled: exit 0, no dialog left, the same one window before and after | 2 | pass |
| T3 | A folder that is no repository: exit 0, and the app's toast *not a git repository* names that folder | 2 | pass |
| T4 | *Open repository* from a repository window's menu: a new tab for the repository asked for. *Clone into folder*: the field shows the folder asked for; the clone dialog cancelled, nothing cloned | 2 each | pass |
| T5 | File picker (*Locate the git executable*): confirmed, the Settings field and the store show the path; cancelled, the field unchanged | 2 confirms, 2 cancels, and 1 confirm under PowerShell 7 | pass |
| T6 | Save: the driver's listing printed `kind=save folder='Downloads' box='crlf'` (the default name, for `crlf.txt`); confirmed, exit 0; the saved file equals git's copy. Cancelled: no file | 2 confirms, 2 cancels, and 1 confirm under PowerShell 7 | pass |
| T7 | `-Path` on a Save dialog, alone and with the confirm: exit 1, *nothing sent*, the dialog still open with its default name, no file written | 2 each | pass |
| T8 | Notepad in the foreground, read just before each confirm or cancel and still there after: T1 confirmed; T2 cancelled | 2 each | pass |
| T9 | The refusals: no dialog open (exit 1 after 10 s); a file dialog of a second PowerShell process under the same title (not listed, the cancel exits 1, that dialog untouched); the app's own message box (not listed, `-Title` exits 1, the box still open; it was then cancelled with `smoke-dialog.ps1`, the file's checksum unchanged); the app's dialog listed alone beside the other program's, then cancelled by the shared title with the other left open; a confirm with no `-Path` on a folder picker (exit 1, nothing sent, the box still empty) | 2 each | pass |
| T10 | `smoke-close.ps1` with two windows open: *asked 2 window(s) to close; processes left: 0*, exit 0, and `.window-state.json` written after the close began | 3, and 1 under PowerShell 7 | pass |
| T11 | A path that does not exist, on the folder picker and on the file picker: exit 1 with the text of the box from Windows on the last line; a second call with another path refused, *nothing sent*, and the dialog's own box not holding the second path; then the driver's cancel: the box closed, the dialog gone, exit 0 | 2 each | pass |

What the tries showed beyond their pass lines:

- **The foreground.** In the Windows PowerShell 5.1 tries of T1 to T7 another program's window, of class *Open With*,
  was in the foreground; the VM had not started it and sent it nothing, and it was gone by T11. So in those tries the
  app's dialog was not in the foreground either. Only T8 set the foreground on purpose, and T8 drove the folder picker
  only. In T11 and in the PowerShell 7 tries of T1, T5 and T6 the dialog itself was in front; the foreground was not
  read in T9 or T10. The driver's result was the same in all three cases.
- **A cancel with another program's window in front** worked: 2 of 2 with Notepad put there (T8), and in the cancels of
  T2, T5, T6 and T7 with the *Open With* window there. The probe had left that untried.
- **The cancel under a box from Windows** closed the box and then the dialog, 4 of 4 (T11): the click on the dialog's
  button, posted right after the box closed, landed each time.
- **After a path that does not exist,** the folder picker's own box held only the last part of the path, and the dialog
  had moved to that path's parent (also the parent of the folder it had been in); the file picker's box held the whole
  path, and its folder had not changed.
- **After a Save, the next folder picker opened in Downloads,** where the file had been saved, not in the folder of the
  last folder pick (T1's first try, which followed the probe's Save; T8's first try; T10's set-up). The probe's "opens
  where the last pick was made" therefore holds between picks only.
- ***Clone into folder* opened in the folder of the clone dialog's *Parent folder* field,** 2 of 2 (T4), not where the
  last pick had been made: the app passes that field to the dialog as its starting folder
  (`src/screens/StartScreen/CloneDialog.tsx`, read here).
- **Every missing path tried in T11 was a folder that did not exist:** on the file picker, a file inside such a folder.
  A file missing from a folder that exists was not tried.
- **The closing script** took 0.6 to 0.9 s each time; the app restored both windows at each of the three starts that
  followed (no start followed the fourth close, the PowerShell 7 try).
- **The start state drifted inside the trial,** because the app writes its store: the recents grew from none to three,
  and after the first reset of the git path the store held an empty `gitPath` where it had held no key. Each try's own
  change was put back (the tab closed, the field cleared, the file deleted, the toast dismissed through its button); the
  drift itself was undone only by the restore at the end.
- **Steps of the set-up used the driver itself** to open a repository (for T4, T6, T9 and T10). They are not counted as
  tries.
- **The VM's toast-dismiss helper printed an error** in the T6 cancels and in T7, where there was no toast to dismiss.
- **One of the VM's helpers printed nothing on its first run**; the VM fixed it before any try used it.

Not tried:

- T2, T3, T4, T7, T8, T9 and T11 under PowerShell 7; there the driver was also never run to cancel, or with no argument.
- The other pickers: *Initialize repository in folder*, *Add the worktree in*, the signing program, a tool.
- The driver's refusals for a dialog of unknown kind, for two file dialogs under one title, for a confirm with no
  `-Path` on a file picker, and for a bad or incomplete argument; either script with the app not running; the closing
  script's exit 1.
- `-Path` without `-Button` on a folder or file picker (the path set and read back, nothing pressed).
- The driver's exit 1 for a path that does not read back, and for a dialog still there after 3 s with no box from
  Windows.
- Saving over an existing file; a dialog of an elevated program; any display language but English.

End state on the VM:

- The app closed by `smoke-close.ps1` in the last try of T10; no `t4-git-ui` process left.
- The store restored with the app closed. The copy back was not enough by itself: the app had made a `layout.json` at
  its first start, which the backup did not hold; with that file removed the store compared identical to the backup.
- No `crlf*` file in Downloads, no Notepad and no `#32770` window left. The second PowerShell process that had shown
  T9's other dialog was ended with `Stop-Process`. The checkout clean at `d5058f5`; the fixtures unchanged apart from
  the two empty folders.
- Six other `msedgewebview2` processes were running, as after the probe; none used the launch script's profile, and none
  was the VM's.
- Left on the VM, for the owner: the store backups of the probe and of the trial, the fixtures' root, and the launch
  script's WebView2 profile folder.
