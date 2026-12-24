# The Windows process left alive with no window — the diagnosis walk, 2026-12-23

The walk diagnosed a finding of 2026-12-22: the app's process could stay alive on Windows with no window, and a later
start then opened nothing. It followed `docs/archive/plans/2026-12-23-windows-leftover-process-plan.md` (*the plan*). It
ran on a Windows VM, on the installed published v0.10.29 (file version 0.10.29), started from its default folder. A
build of `main` was not needed. It ran 18:11–18:30 UTC. Times are UTC. Each figure is the VM's own reading unless it is
marked reasoned.

**The outcome: a close message to a hidden window of the windowing library strands the process. The 2026-12-22 walk's
script sent one to every window reported visible. Closing only the app's two windows together left none (0 of 5).**

What the walk left open or found, worst first:

- **The script was this project's own harness.** The walk guide also recommended a closing call, `CloseMainWindow()`,
  that can do the same (by the upstream report, *After the walk*; not measured here).
- **Real tools can do it,** by the upstream report. This was not measured here.
- **The fix is upstream and not released.** The owner ruled: no change to the app.
- **Task Manager could not write the dumps.** They were written with Windows' `dbghelp` `MiniDumpWriteDump` instead.
- **Three stray clicks fell on the app** while the VM tried Task Manager. The VM saw no change from them.
- **Task Manager was left open on the VM.** It runs elevated there, so the VM's session could not close it.
- **The limits:** each run had few tries (2 to 5), and `taskkill` was the only real closing tool tried.

Terms used below. `WM_CLOSE` is the message Windows sends a window when its × is clicked; a script can post it too.
`tao` is the library that makes the app's windows and runs its event loop. The *store* is the app's folder of saved
state (`layout.json`, `.window-state.json` and others). The *WebView2 profile* is the folder where the web view keeps
its own data for the app. A *second start* is the app started while a copy already runs: the single-instance plugin
hands it over to the running copy and the second process exits. A *leftover* is an app process still alive with no app
window. A *dump* is a copy of a process's memory in a file. `taskkill` is Windows' command to end a program; without
`/F` it does not force the process to end. A *try* is one start of the app and one attempt to close it. A *run* (R0 to
R4) is a set of tries of one kind.

## Before the runs

**The two opening questions.**

- **The 2026-12-22 walk's script** was still on the VM, unchanged since its runs. By its code, it posted `WM_CLOSE` to
  every top-level window of every app process that Windows reported as visible, with no filter on class or title. It
  then read every 200 ms, for up to 10 s, whether a process was left.
  - So, by the code, any top-level window of the process with the visible style got the message, a 0 by 0 one too, if
    one exists.
  - What it hit on 2026-12-22 is not known: it logged no handles and no count.
  - In runs 2 to 4 of that day, a title-filtered list of visible windows showed 2 windows before the script. That list
    could not see untitled windows.
  - In the hung run 1, two lists of visible windows, one with no title filter, were empty about 1 min after the close.
- **The tool the owner installed for manual walks** is a computer-use tool, connected to the VM's session. This answer
  was reasoned from the tool's own descriptions; the tool had not been used there yet.
  - It lists apps and windows, takes screenshots with numbered controls, and clicks, types, scrolls and drags.
  - It says its input is delivered in the background to the chosen app. Reasoned: its clicks are not real mouse input.
  - Its keys are a fixed set, with no Alt+F4 or other chords.

**The backup.** The store and the app's WebView2 profile were backed up, to be put back at the end.

**The baseline** (18:12).

- The process had 6 top-level windows, all owned by one thread, the main thread:

| Class | Size | Visible |
|---|---|---|
| `Tauri Window` (an app window) | 800x600 | yes |
| `Tauri Window` (the other app window) | 1296x839 | yes |
| a class ending in `-sic` (the single-instance plugin's) | 16x16 | yes |
| `Tao Thread Event Target` (`tao`'s target for thread events) | 16x16 | yes |
| `MSCTFIME UI` | 0x0 | no |
| `IME` | 0x0 | no |

  - The three classes named beforehand (`Tauri Window`, `-sic`, `tao`'s) matched. The `-sic` window and `tao`'s, which
    the user never sees, were 16x16, not 0 by 0 as reading had it.
  - The same 4 windows, plus the 2 IME windows, were in every try's start list.
- A second start took 103, 91 and 90 ms from launch to that process's exit, with code 0. Each opened a third window,
  which was closed with `WM_CLOSE` to that window alone.
- The dump test: a dump of the healthy process was 133.7 MB, written in 4.7 s, then deleted.

## The runs

Each try started the app from its shortcut, with the saved layout seeded to two windows, each with a repository.

| Run | What was closed | Tries | Counted | Left a process | Gaps between the two closes |
|---|---|---|---|---|---|
| R0 | the 2026-12-22 script, unchanged | 5 | 5 | 5 | 21.9, 15.8, 19.8, 19.3, 17.6 ms |
| R1 | the 2 `Tauri Window` windows, in one loop | 5 | 5 | 0 | 16.5, 20.2, 18.9, 16.9, 18.3 ms |
| R2 | all 6 top-level windows | 3 | 3 | 3 | 21.1, 19.7, 19.1 ms |
| R3a | `tao`'s window alone, then × clicks 3 s apart | 2 | 2 | 2 | 3.195 s, 3.188 s |
| R3b | the `-sic` window alone, then × clicks 3 s apart | 2 | 2 | 0 | 3.188 s, 3.190 s |
| R4 | `taskkill /IM t4-git-ui.exe`, without `/F` | 5 | 5 | 0 | none: no app window closed |

- The gaps are between the log's two *closed repo* lines.
- R3c (each other window alone) was not run, by the condition in the brief (the instructions sent to the VM): R3a left a
  process.

**The clean exits** (R1 5 of 5, R3b 2 of 2).

- No app process at 5 s or at 15 s, and no app WebView2 process.
- `.window-state.json` was written about 20 ms after the second close. R1 try 1: close 18:19:03.055, file
  18:19:03.074. R3b's two writes: 18:24:24.295 and 18:24:52.944.

**The leftovers of R0 (5) and R2 (3).** The readings were the same in all 8, apart from the figures listed.

- Windows: 0 top-level windows. All 6 were gone: both app windows, the `-sic` window, `tao`'s and the 2 IME windows.
  The same at 5 s and at 15 s.
- App WebView2 processes: 0 by 5 s.
- Threads: 23. Wait/UserRequest 4, Wait/EventPairLow 11, Wait/Unknown 8.
  - The main thread was in Wait/UserRequest, with 0 ms of processor time over 5 s. The whole process: 0 ms over 1 s.
  - "Main thread" is the VM's pick, the earliest-started thread. Its id matched the windows' owner thread in the 7
    leftovers of 8 where the two were compared.
- The log ended with the two *closed repo* lines. No WARN, no ERROR, nothing after them.
- `layout.json` was written again about 4 s after the close (for example close 18:15:54.5, file 18:15:59.051).
- `.window-state.json` was not written. It kept its time from before the try: 09:14:26.961 for R0, and 18:20:27.516,
  from R1's last clean exit, for R2.
- A second start took 1129, 1116, 1118, 1122 and 1118 ms (R0), and 1123, 1116 and 1135 ms (R2), with code 0. No new
  window appeared, and `layout.json`'s write time did not change.
- Dumps: 118.9, 119.6, 121.2, 119.1 and 120.0 MB (R0 tries 1 to 5), and 119.9, 119.9 and 118.9 MB (R2 tries 1 to 3).
- Then each process was killed. 0 processes and 0 WebView2 processes were left.

**The leftovers of R3a (2).**

- `tao`'s window was gone within 2 s of the `WM_CLOSE` posted to it alone. The 2 app windows, the `-sic` window and the
  2 IME windows stayed, and the app worked on.
- After the two × clicks (each window gone at once), the process was alive at 5 s and at 15 s.
- Windows: 1 left, the `-sic` window, 16x16 and visible. Gone: both app windows, `tao`'s and both IME windows.
- App WebView2 processes: 0.
- Threads: 23, in the same split. Main thread in Wait/UserRequest, 0 ms over 5 s; the process 0 ms over 1 s.
- The log ended with the two *closed repo* lines.
- `layout.json` was written again about 4 s after the last close (18:23:01.484 and 18:23:48.245).
  `.window-state.json` was not written: 18:20:27.516 stayed.
- A second start took 89 ms and 75 ms, with code 0. No new window; `layout.json` unchanged.
- Dumps: 119.4 and 120.0 MB. Then each process was killed.

**R3b in detail.**

- The `-sic` window was gone within 2 s of the `WM_CLOSE` posted to it alone. `tao`'s window, both app windows and the
  IME windows stayed.
- The × clicks then closed the app. It had exited by 5 s, and `.window-state.json` was written.

**R4 in detail** (all 5 tries the same way: the app windows stayed open).

- `taskkill` printed `SUCCESS: Sent termination signal to the process "t4-git-ui.exe" with PID …`, with exit code 0.
- At 5 s and at 15 s both app windows, the `-sic` window, `tao`'s and both IME windows were still there. There was no
  *closed repo* line, and there were 7 WebView2 processes.
- The only window gone was a tooltip (`MicrosoftWindowsTooltip`, 35x19). It was there before `taskkill` and gone at
  5 s. The mouse had rested on an app window's × since R3. Whether `taskkill` closed the tooltip or it timed out on its
  own is not known.
- The window list was the baseline's 6. A second start took 94, 88, 85, 88 and 84 ms, with code 0. Each opened a third
  window, and `layout.json` was written. Then the process was killed.

## What the readings show

- **The 2026-12-22 script strands the published v0.10.29** (R0, 5 of 5). Its leftovers had also lost the windows that
  are not the app's. Limit: the script logs nothing about what it reaches, and on 2026-12-22 this state was read only
  through lists of visible windows (*Before the runs*).
- **Closing only the two app windows together left no process** (R1, 0 of 5), with gaps in the same range as R0's.
  Limits: 5 tries do not show that it cannot happen. A script cannot make sure that both messages are queued before the
  app handles the first, and no reading shows whether they were.
- **Posting to all 6 windows left a process** (R2, 3 of 3). On its own this does not show that closing another window
  stranded the app, since R2 also closes the app's windows at once.
- **Closing `tao`'s window alone, then the app windows one at a time, left a process** (R3a, 2 of 2). That points to the
  close of that window as what strands the app. Limit: 2 tries. In their window lists these leftovers differ from R0's
  and R2's in one way: the `-sic` window was still there. Their second start was also quick (89 and 75 ms).
- **Closing the `-sic` window alone did not strand the app** (R3b, 0 of 2). Limit: 2 tries.
- **In the leftovers of R0 and R2 a second start took about 1.1 s,** against about 0.1 s in the baseline and in R3a.
  Reasoned: the extra second goes with the single-instance window being gone.
- **`.window-state.json` was not written in any leftover** (R0, R2, R3a). Reasoned: the app's exit handlers did not
  run, since by the plugin's source the file is written there.
- **The main thread was waiting, not spinning** (R0, R2, R3a). `layout.json` was still written after the close.
- **What happens inside is reasoned, not measured:** the exit is asked for, and without `tao`'s own window the event
  loop can no longer be woken to end. No stack was read. This is about the leftovers of R0, R2 and R3a.
- **`taskkill` without `/F` closed no app window** (R4, 5 of 5). No leftover came of it, so it is not known which
  windows it asks to close. The walk record of 2026-12-22 says it posts `WM_CLOSE` to every window; that was not
  measured.

## Different from the brief, and slips

- The dumps were written with `MiniDumpWriteDump` (full memory, handles and thread information), from PowerShell, as
  the same user, with no elevation and no download. The owner chose this.
  - Task Manager runs elevated on the VM: the VM's shell was refused read access to it, and it ignored real clicks and
    keys.
- The computer-use tool launched Task Manager and took its screenshots. Its click and type actions refused to run
  ("pixels changed": Task Manager redraws all the time).
  - Reasoned: even if they had run, input from that session would not reach an elevated Task Manager.
- Every click in the runs was a real mouse click from the VM's own script.
- The app was started from its shortcut without the remote-debugging variables, so it used its default WebView2 profile
  (backed up). On 2026-12-22, runs 2 to 4 had used the remote-debugging set-up and a separate profile.
- Three real clicks meant for Task Manager fell on the app, at 18:13:01, 18:13:21 and 18:13:23.
  - One landed in an app window's sidebar. One landed on its diff toolbar, which showed "Whitespace option is
    unavailable while staging". One was off the app windows.
  - No change from them was seen. The WebView2 profile they could have touched was put back.
- In R2, the script printed each window's class after posting to it. Windows already gone printed an empty class, so
  tries 2 and 3 show 4 empty classes. They were the same 6 windows as the list taken just before.
- R4 try 1 was taken down the leftover path by mistake. It also read 27 threads (Wait/UserRequest 8, EventPairLow 9,
  Unknown 10; main thread 0 ms over 5 s) and wrote a dump of 132.0 MB that was not asked for.
- Not done: R3c and the build of `origin/main` (both by the brief's conditions), and closing Task Manager (elevated).
  `origin/main` was not fetched either: `366bcc86`, the commit the brief named, was not in the VM's clone, whose
  `origin/main` was `9474d91`.

## At the end

- No app process and no app WebView2 process was left.
- The published v0.10.29 started from its Start menu shortcut: one window, file version 0.10.29, from its default
  folder. It exited after a `WM_CLOSE` to that one window.
- The store (2 files) and the WebView2 profile (288 files) were put back from the backup after that last start.
  `diff -r` against the backup: identical, both.
- 11 dumps, about 1.33 GB, are kept in a scratch folder on the VM: R0 tries 1 to 5, R2 tries 1 to 3, R3a tries 1 and 2,
  and R4 try 1. Nothing was sent anywhere.
- The backup is also still on the VM. Removing the dumps and the backup waits for the owner.
  - Since then: the VM reported the 11 dumps deleted, with the owner's go at that machine (2026-12-24). The backup stays
    for the owner.
- Task Manager was left open.

## After the walk

All of this is from 2026-12-23, after the VM's report.

**The upstream project already had the fault.** This is read from its tracker, not measured here.

- It is `tao` issue 1467, opened 2026-12-04. A maintainer reproduced it.
- It was closed on 2026-12-22 by pull request 1485, "fix(windows): ignore WM_CLOSE sent to the thread event target
  window". The fix is merged to the `dev` branch and is in no release. The latest release is `tao` 0.38.0, which the app
  has.
- The issue names real tools that send that window a close, among them the call `CloseMainWindow()` and a hardware
  button box that closes apps.

**The owner's rulings.**

- Asked after the runs whether the app changes, the owner first ruled: no change.
- The owner was then told of the upstream issue, and that the first ruling had rested on no real tool being shown.
- The owner ruled again: no change to the app; wait for the library's fix; the backlog row for this fault
  (`docs/plans/open-items.md` §BO) stays open until it arrives. No report upstream is needed.

**The walk guide and the launch script** say this now.

- `docs/smoke/smoke-cdp.md`: close the app's windows by the window's class, `Tauri Window`, or its title. Never post to
  every window of the process, nor to every visible one.
- The same file says not to close the app with `CloseMainWindow()`: that call can pick one of the hidden windows
  (reported in `tao` issue 1467, not measured here). That holds until the app has a `tao` release with the fix.
- Its note on `taskkill` without `/F` is marked as run on 2026-12-23.
- The comment at the end of `docs/smoke/fixtures/smoke-launch.ps1` says the same about how to close the app.

## Not covered

- A sign-out.
- Other tools that close every window of a process.
- How often `CloseMainWindow()` picks a hidden window on this app.
- Linux and macOS.
- The stack of a leftover. The dumps were not read: the plan called for a stack only to tell a loop that never ends
  from a blocked main thread, and no run left that open.
