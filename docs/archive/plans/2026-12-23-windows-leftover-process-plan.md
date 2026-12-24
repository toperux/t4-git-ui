# Plan: the Windows process left alive with no window

_Drafted 2026-12-23 against `main` `741f1c29`. Status: **done. Executed on the owner's go of 2026-12-23; the diagnosis
walk ran that day on the Windows VM (`docs/archive/walks/2026-12-23-windows-leftover-process-walk.md`). What strands the
process is a close message to `tao`'s hidden window, which the 2026-12-22 walk's script sent; `tao` has fixed it and not
yet released the fix. No change to the app, the owner; the row in `open-items.md` §BO stays open until the fix arrives.
Step 3 was not needed. The 11 dumps were deleted on the VM with the owner's go there (reported 2026-12-24); the backup
of the store and the profile is left on the VM for the owner. The text below is the plan as it was reviewed, with the
record of its execution.**_

**Goal:** find out why the app's process can stay alive on Windows with no window, after which a start of the app opens
nothing. What is then fixed, in the app or in the walk harness, and what becomes of the backlog row are the owner's to
decide at the end. The row is in `open-items.md` §BO (*On Windows the app's process can stay alive with no window when
its windows are told to close at once*, the row's title then), and the owner ruled on 2026-12-22 that it gets a plan of
its own.

Terms. `WM_CLOSE` is the message Windows sends a window when its × is clicked; a script can post it too. `tao` is the
library that makes the app's windows and runs its event loop, `wry` the one that puts the web view in them, and
`tauri-runtime-wry` joins them to Tauri. A *walk* is a run of checks against the real app; the *store* is the app's
folder of saved state (`layout.json`, `.window-state.json` and others). The *WebView2 profile* is the folder where the
web view keeps its own data for the app. `taskkill` is Windows' command to end a program; without `/F` it asks the
program's windows to close and does not end the process itself. The *Restart Manager* is the Windows service an
installer uses to close a running program. The app's *identifier* is the name Windows keeps its folders under. A *stack*
is the list of functions a thread is in; a *dump* is a copy of a process's memory in a file; *symbols* are what turns a
stack's addresses into function names. A *second start* is the app started while a copy already runs: the
single-instance plugin hands it over to the running copy and the second process exits.

## What was seen

All on the Windows VM, on 2026-12-22 (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The windowless process, as
the walk found it* and *3. The close gestures on Windows*).

- A script posted `WM_CLOSE` to both windows of the app at once (within milliseconds). The log shows both repositories
  closed, 12 to 19 ms apart. The process stayed alive with no window. A later start, from the Start menu shortcut or the
  exe, exited with code 0 and showed nothing. The process had to be killed.
- Seen 4 times, all by script, on builds made on the VM: the walk build (Tauri 2.13.1) twice, the control build (Tauri
  2.13.0) once, and the installed walk build once. So it did not come with the updates of that walk. No run of the
  script against the published v0.10.29 is recorded.
- Closing the two windows one at a time, 3 s apart, exited cleanly (2 of 2).
- Real gestures on the installed published v0.10.29 left no such process in 23 counted tries: the taskbar's "Close all
  windows" with two windows (10) and with three (3), Alt+F4 twice (5), the two × buttons one after the other (5). They
  gave gaps between the closes as short as the script's (with two windows from 17 ms, with three from 9 ms). The VM's
  reasoning, not proven: the script queues both messages before the app handles the first.
- Not tried: `taskkill` without `/F`, the Restart Manager, a sign-out.
- Not read in the hung state: the process's list of windows, how long the later start took to exit, whether the store
  files changed, any stack.

## What reading found

Read from the sources on 2026-12-23; nothing was run. The app's own code, and `tauri` 2.13.1, `tauri-runtime-wry`
2.14.0, `tao` 0.38.0, `wry` 0.58.2, `tauri-plugin-single-instance` 2.5.5 and `tauri-plugin-window-state` 2.5.1 from the
local cargo registry. The published v0.10.29 has Tauri 2.13.0 (its tag's lock file); whether its other versions match
these was not checked.

**Excluded by reading.**

- *A close held back by the app.* The front end has no listener for a window's close; its one `close()` is for a
  torn-off window that lost its last tab (`src/lib/appWindow.ts:19-27`). Tauri prevents a close only when such a
  listener exists (`tauri` `src/manager/window.rs:177-181`), and the app registers no handler in Rust either. The log's
  two *closed repo* lines show that neither close was held back.
- *Two windows each seeing the other still open.* The runtime's map of windows changes on the main thread only, when
  `tao` reports a window destroyed, and the one that goes second sees the map empty and raises `ExitRequested`
  (`tauri-runtime-wry` `src/lib.rs:3964-3975`).
- *A hang after Tauri's cleanup before exit,* which includes Tauri 2.13.1's wait there (the limit accepted in
  `open-items.md` §Q). That cleanup lets go of the single-instance lock (`tauri` `src/app.rs:1245-1254`), and a later
  start that opens nothing shows the lock was still held. Also, on the main thread the queued task runs in place, and
  2.13.0, which has no such wait, hung too.
- *A panic on the main thread.* `tao` catches it in the window procedure and raises it again after the dispatch (`tao`
  `src/platform_impl/windows/event_loop.rs:266-269`), which would end the process, not leave it. The app sets no panic
  hook, so a release build would have logged nothing.

**Three explanations are left, none confirmed.**

- **A. The exit is accepted and the loop never ends.** `tao` leaves its loop only when the control flow is an exit and
  its runner is idle (`event_loop.rs:271-275`). The runner becomes idle through an internal paint message. `tao` has a
  comment about one way such a message gets dropped (`:2386-2395`), in a wait mode the app does not use, where it posts
  it again; no way to lose it here was found. In this state the main thread sits in the message wait, `AppState.exiting`
  is set (`src-tauri/src/lib.rs:330-333`), and the second-start callback returns without opening or logging anything
  (`:163-165`).
- **B. The main thread blocks after the repositories close.** The log's *closed repo* lines are written before the
  window leaves the runtime's map. After them come the rest of `commands::window::window_closed`
  (`src-tauri/src/commands/window.rs:804-824`) and the drop of the WebView2 controller, both before `ExitRequested`, so
  with `exiting` unset; and then the `Exit` handlers (`src-tauri/src/lib.rs:337-359`), with it set. No lock cycle was
  found in any of them.
- **C. The script's `WM_CLOSE` reached a window of the process that is not one of the app's.** Besides the app's windows
  the process has top-level windows the user never sees, though Windows counts them as visible (0 by 0 in size, with the
  visible style): `tao`'s own target for thread events, class `Tao Thread Event Target` (`event_loop.rs:626-687`), and
  the single-instance plugin's, whose class ends in `-sic` (`tauri-plugin-single-instance`
  `src/platform_impl/windows.rs:88`, `:284-291`). Other libraries may make more; that was not checked. Both pass
  `WM_CLOSE` to the default window procedure. That the default procedure then destroys the window is Windows' documented
  behaviour, not read in these sources. Without `tao`'s target the loop can no longer be woken to exit; without the
  plugin's window a second start finds nobody to hand over to. A script that picks *the visible windows of the process*
  would hit both. If this is the cause, the fault belongs to the script, and to any tool that sends a close to every
  window of a process.

**Three facts that shape the diagnosis.**

- A later start that exits with code 0 and opens nothing shows that the first process still held the single-instance
  lock, so it had not reached Tauri's cleanup. It does not show whether the first process answered: the second process
  exits 0 also when the first one's window was not found or did not answer (`windows.rs:159-160`). How long it takes
  says more: about 1 s when the plugin's window is gone, about 10 s when the first process does not take the message
  (`:101-107`, `:138-146`).
- The window-state plugin writes `.window-state.json` at `Exit` (`tauri-plugin-window-state` `src/lib.rs:550-551`). A
  fresh write after the closes means the loop reached `Exit`.
- The app logs nothing at `ExitRequested`, at `Exit` or in the second-start callback. *closed repo* is the last line
  that helps.

## Decisions

Each was asked of the owner, one at a time, with the recommendation first; the rulings are at the end of each.

- **D1. Which build the diagnosis starts on.** The VM removed its builds of 2026-12-22 in its cleanup, so the builds the
  fault was seen on are gone. (a) The installed published v0.10.29, with the walk's own script first (run R0 of step 2);
  if R0 leaves no process there, a build of `main` is made on the VM and the walk goes on with that. (b) A build of
  `main` on the VM from the start. *Recommended: (a).* What it costs: nothing if R0 reproduces; if not, a fresh build on
  the VM (7 to 9 minutes on 2026-12-22) and `npm ci` before it. (b) costs that build at once and does not say whether
  installed copies are affected. What both risk: the published copy and a build of `main` have the same identifier, so
  both run on the real store, which D4's backup covers. What is known: the fault showed on builds with Tauri 2.13.0 and
  2.13.1; that the published build shows it too is assumed, and R0 is what tells; 5 runs with no leftover would not show
  that it cannot. **Ruled (a) by the owner, 2026-12-23.**
- **D2. A debugger on the VM.** A stack of the main thread is the one reading that places a block for certain. No
  debugger is known to be on the VM (assumed, not checked); getting one is a download, which needs the owner's word, and
  the release build has no symbols (`Cargo.toml:19`), so the app's own frames would be nameless while the system's would
  not. (a) No tool now. Before a leftover is killed, a dump of it is written with Task Manager and kept on the VM; it is
  read only if step 2 leaves A against B open, with a tool the owner then approves, and deleted at the end either way.
  That Task Manager can write one without a download is from memory and is confirmed on the VM first. (b) A debugger
  installed before the walk. (c) Neither a dump nor a tool. *Recommended: (a).* Step 2's readings need no download, and
  the dump keeps the evidence: without it the leftovers are killed, and a stack would need the fault to show again in a
  second session. What (a) risks: a dump holds what the process had in memory, the paths of the test repositories among
  it; it stays on the VM and is deleted. **Ruled (a) by the owner, 2026-12-23.**
- **D3. Which real closers are tried.** (a) `taskkill` without `/F` only. (b) A sign-out too. *Recommended: (a).* By
  reading, `tao` answers the end of a session itself, by running the `Exit` handlers and ending the process
  (`event_loop.rs:2343-2356`), and a sign-out on the VM ends the session the walk runs in. The cost of (a): a sign-out
  with the app open stays untried. Known: that `taskkill` without `/F` asks the windows of a process to close is its
  documented behaviour; which windows it picks was never measured here; an older note, from the walks of September and
  October 2026 and not tested again, says it does not close the app (`docs/smoke/smoke-cdp.md`); run R4 measures which
  windows it picks, as far as a try leaves a process to read. The Restart Manager is not tried separately under either
  option: by reading, the installer closes the running app through it, and the installer was walked on 2026-12-22 (that
  walk did not read which of its means closed the app). **Ruled (a) by the owner, 2026-12-23.**
- **D4. Where the installed copy's state is kept safe.** Runs R2 and R3 of step 2, which close windows the user never
  sees, damage a running process on purpose, and it is then killed. (a) The real store and the app's WebView2 profile
  folder, both backed up before and put back after, compared file by file. (b) A build with a test identifier of its
  own, so the real store is never touched. *Recommended: (a).* (b) costs a build and an uncommitted change to the app's
  configuration, leaves the published copy untested, and so does not go with D1 (a). The risk of (a): a file the app
  changes during the runs is lost when the backup is put back, which is the point of it. Known: earlier walks backed up
  the store and the profile and found both identical afterwards; the walk of 2026-12-22 did not back up the profile.
  **Ruled (a) by the owner, 2026-12-23.**

A fifth question comes only if step 3 is reached: how a build with added log lines gets to the VM (a patch sent to its
session and applied in a scratch clone, or a pushed branch). It is asked then.

## Steps

Step 1 is asked already and runs nothing. Steps 2 to 5 need the owner's go. The walk is on the Windows VM, whose session
asks the owner at its own screen before it runs anything. At the end the VM is left with the published build installed,
the store and the profile as they were, and no leftover process; the dumps are deleted once step 3 has read them, or
once it is clear that it will not.

1. **The script's choice of windows,** asked of the Windows VM on 2026-12-23, from its transcript: the lines of the
   walk's script that chose the windows and posted to them, and whether a window that is not the app's could have been
   among them. The answer goes into this plan when it comes, and the walk's brief asks for it again: R0 needs those
   lines in any case. Step 2 tests the same thing by experiment either way. **The answer, 2026-12-23,** from the script
   itself, which the VM still has unchanged: it posts `WM_CLOSE` to every top-level window of the app's processes that
   Windows reports as visible, with no filter on class or title. It logged no handles and no count, so which windows it
   reached in the four runs is not known. By the reading above, the two windows the user never sees carry the visible
   style, so the script would have posted to them too; R0 and the window lists of step 2 are what shows whether it did.
2. **The diagnosis walk,** on the build D1 gives, two windows open, each with a repository.
   - *Backup and restore (D4).* Before any run, with the app closed, the real store and the app's WebView2 profile
     folder are backed up. At the end of the walk, with the app closed again, both are put back and compared with the
     backup file by file.
   - *Baseline.* Every top-level window of the process: handle, class, title, size, style. And a second start against
     the healthy running copy, timed from launch to its exit, so that *at once* has a number on this machine; the window
     it opens is closed again. A dump of this healthy process is written with Task Manager and then deleted, to confirm
     that the VM can write one without a download (D2); if it cannot, the owner is asked before the runs.
   - *Before each run:* no app process and none of its `msedgewebview2` child processes is left from the run before; two
     windows are open, each with a repository; the whole window list of the baseline is there; the write times of
     `layout.json` and `.window-state.json` are noted.
   - *R0, the walk's own script, unchanged.* 5 runs. If the script is gone with the walk's scratch material, it is
     written again from step 1's answer, and the record says so. If none leaves a process on the published build, the
     walk moves to a build of `main` (D1) and starts again from the baseline. If none does there either, R1 to R4 are
     still run.
   - *R1, the two app windows only,* chosen by class (`Tauri Window`, which `tauri-runtime-wry` gives every app window,
     `src/lib.rs:813`; the baseline list confirms it), never by visibility: `WM_CLOSE` posted to both in one loop. 5
     runs. A run counts only if the log shows both repositories closed. A script cannot make sure that both are queued
     before the app handles the first, and no reading shows it; the gap between the two closes in the log is recorded.
   - *R2, every top-level window of the process:* the same, posted to all of them. 3 runs.
   - *R3, one other window alone:* `WM_CLOSE` to `tao`'s thread-event window only, the window list read again to see
     whether it is gone, then the two app windows closed by their × one at a time. The same for the plugin's window. 2
     runs each. If R2 leaves a process and neither of these does, each other window of the baseline list is tried alone.
   - *R4, `taskkill` without `/F`,* by image name, from PowerShell. 5 runs. Each run records the command's output and
     exit code, and a run where it reports an error does not count. Each run records which windows are gone. Three
     outcomes are possible: the app exits; a process is left with no app window; or one or both app windows stay open,
     and then the other windows are read, a second start is timed, and the process is killed.
   - *After each run,* at 5 s and at 15 s: is the process alive, and its window list.
   - *For a leftover:* its window list; whether its `msedgewebview2` child processes are alive; each thread's state and
     wait reason, and the main thread's processor time over 5 s; the log's last lines; the write times of
     `.window-state.json` and of `layout.json` (the app writes `layout.json` again about 4 s after a window closes,
     which shows its lock is free); then a second start, timed, with whether `layout.json`'s write time changed at it
     (the running copy's second-start handler got as far as `spawn`, the function that opens a window) and whether a new
     window is in the list; then a dump is written with Task Manager and kept on the VM (D2); then the process is
     killed.
   - *What it tells.* A leftover in R1 with every other window still there is A or B. With a second start that opens
     nothing, a fresh `.window-state.json` means B, in the exit handlers or just after them. A second start of about 10
     s means B, with the main thread not taking messages. One about 1 s slower than the baseline's points to the
     plugin's window being gone, and so to C; the window list says whether it is. One that returns at once and opens
     nothing fits A, C with only `tao`'s window gone, and a blocked thread that still takes sent messages: the window
     list separates C, and step 3 (a stack or the log lines) the other two. A leftover in R3, with the window posted to
     gone from the list, points to closing that window as what stranded the app. A leftover in R2 and none in R1 or R3
     does not show that closing another window stranded the app: R2 also closes the app's windows at once. A leftover in
     R4 shows that `taskkill` can strand the app; none in 5 runs does not show that it cannot. In a leftover of R0, the
     window list says whether a window that is not the app's is gone. Any other leftover (in a run that does not count,
     or in R1 with one of the other windows gone) is recorded and goes to the owner.
3. **Only if step 2 leaves A against B open:** the stack, from a dump kept in step 2, with a tool the owner then
   approves (D2); or a build of `main` with three log lines (at `ExitRequested`, at `Exit`, and in the second-start
   callback with the value of `exiting`), R1 repeated on it, with step 2's backup and restore (D4) around those runs.
   The log lines are a change to the app: they come to the owner as a section of this plan, reviewed, before anything is
   built.
4. **The results go to the owner.** As written, this plan ends with the diagnosis: it names no cause in advance and
   chooses no fix.
   - *A table:* for each run, how many tries counted, how many left a process, and every reading of each leftover. For
     R4 also which windows were gone on each try that left a process, and the second start's time where the app's
     windows stayed open. Where step 3 ran, also the main thread's stack, or the log lines and the R1 tries on the build
     that has them. Also the baseline's window list and second-start time, the build of each run, R1's gap between the
     closes, and whether the window posted to went in each R3 try.
   - *This session's reading of it,* each conclusion with the runs it rests on, how many tries counted, and what speaks
     against it. Nothing is concluded about the four sightings of 2026-12-22 unless R0 reproduced them. Where the runs
     do not settle it, that is what is said.
   - *What is done next* is the owner's to decide then, one question at a time: a section *The fix* added to this plan,
     with the options, reviewed like the plan and with a go of its own; a rule for the walk harness on how a script may
     close the app's windows, its place and its text shown first; a report to the upstream project; and what becomes of
     the row.
5. **Records:** the walk record under `docs/archive/walks/`; a dated note on the row in `open-items.md` §BO, which also
   says what R4 found about `taskkill` (the row and the walk record of 2026-12-22 state as fact that it posts to every
   window, which was never measured); a note on the row *A start in the instant after Quit opens nothing*, which this
   walk's reading of `exiting` bears on; a dated mark on the `taskkill` note in `docs/smoke/smoke-cdp.md`, from R4; each
   backlog and checklist text shown to the owner first.

## Not in this plan

- Linux and macOS: the finding is from Windows, and the other two have their own window and exit code in `tao`.
- A fix: the owner decides after step 4, and it is added as a section with a review and a go of its own.
- The update path and the installer: both end the running app by their own means, walked on 2026-12-22.
- A sign-out (D3). The Restart Manager apart from the installer, which uses it.

## Review record

- **Pass 1, 2026-12-23** (a read-only reviewer, the plan against the app's code, the dependency sources, the walk record
  and `CLAUDE.md`): 5 must-fix, 9 should-fix, 5 notes. Fixed: the fault was never seen on the published v0.10.29, so D1
  no longer rests on that and step 2 opens with the walk's own script (R0); the two windows the user never sees carry
  the visible style, so the app's windows are chosen by class and the harness rule says so; a second start adds no entry
  to `layout.json` (an empty layout is not written), so the reading is the file's write time and the window list; a
  second start's timing does not place a block by itself, and `.window-state.json`'s write time, the child processes and
  the threads' wait reasons are read too; step 4 has branches for no leftover and for a mixed result, and C is given as
  the cause only on two conditions. Also: `tao`'s comment on a dropped paint is stated as narrowly as the code has it;
  the later start that opened nothing shows the single-instance lock was still held, which excludes a hang after the
  cleanup; the gaps between closes as the walk has them; R1's limit said; R3 reads the window list and may go on to
  other windows; no close of the row without the owner; each decision with its cost, risk and what is known; D4 added
  (the installed copy's state) and a fifth question named for step 3; the terms explained; a panic addressed.
- **Pass 2, 2026-12-23** (the rewritten plan against the same sources): 3 must-fix, 8 should-fix, 4 notes. Fixed: the
  app's windows have the class `Tauri Window`, not `tao`'s default, so R1 as written would have posted to nothing, and a
  run now counts only if the log shows both repositories closed; earlier walks did back up the WebView2 profile, and
  only the walk of 2026-12-22 did not; C is named as the cause only if R2 or R3 also left a process, and then as likely,
  not proven. Also: the installer closes the app through the Restart Manager, so the reason for not trying it apart is
  corrected; R4 has three outcomes, an older note that `taskkill` does not close the app is cited, and step 4 names the
  third; a second start of about 1 s points to C, and *at once* fits three states; a leftover in R2 alone shows nothing
  about the other windows; a branch for any other mix; a starting condition before each run; D1's build time as
  measured, and (b) costed; D2 keeps a dump of a leftover, so the evidence is not lost when it is killed; D4 says it
  does not go with D1 (a); the terms `taskkill`, Restart Manager and WebView2 profile explained; R0 says what happens if
  the script is gone.
- **Pass 3, 2026-12-23** (on pass 2's changes, the plan read whole once more): 1 must-fix, 6 should-fix, 6 notes. Fixed:
  a leftover in R2 alone was said not to show C and yet was enough to name it; C now needs a leftover in R3. Step 4 is
  rewritten as five cases that cover every result, in place of a list that kept leaving some out. Also: the dump of D2
  (a) is in step 2 and step 3; R5 for a sign-out, if D3 is ruled (b); R4 run from PowerShell with its output and exit
  code, a failed command not counted, and a window left open as an outcome with a second start; a leftover in R4 goes to
  the owner whatever else was found; the log lines, not only a stack, can tell A from B; the older `taskkill` note as it
  is written; the sightings' signs spelled out; what happens when R0 leaves nothing on either build; D4 (a) speaks of
  the real store, whichever build runs; the terms identifier, stack, dump and symbols.
- **Pass 4, 2026-12-23** (step 4 as a decision table, and pass 3's changes): 1 must-fix, 3 should-fix, 2 notes, all but
  one in step 4: C could be named when R0's own leftover spoke against it or when nothing was reproduced, and some
  results fell under two cases that disagreed. Step 4 no longer sorts results into cases. It says what each result
  shows, names C only on four conditions, and leaves what is done to the owner at that point. Also: under D2 (b) the
  debugger reads the leftover before it is killed; R5 cannot show a leftover and says what it reads instead; step 5
  marks the older `taskkill` note.
- **Pass 5, 2026-12-23** (step 4 and what it touches): 2 must-fix, 5 should-fix, 3 notes, again in step 4's rules for
  what the results would mean. Five passes had each found a way for such rules to conclude wrongly, so they are gone:
  step 4 now hands the owner a table of the runs and a reading of it, each conclusion with what it rests on and what
  speaks against it, and concludes nothing about the four sightings unless R0 reproduced them. Step 2's *What it tells*
  stays, as the reason each reading is taken. Also: R5 reads `.window-state.json`, since the app logs nothing at exit;
  the goal and *Not in this plan* no longer promise a fix; `spawn` explained.
- **Pass 6, 2026-12-23** (the plan without step 4's rules): no must-fix, 5 should-fix, 4 notes. Fixed: step 4's table
  also reports step 3's readings, the baseline, the build of each run, R1's gap and whether R3's window went; R4 can say
  which windows `taskkill` closed only on a try that leaves a process; four sentences of *What it tells* say *points to*
  where a reading cannot show more, and that no leftover in 5 runs does not show the thing cannot happen; D1 says the
  same of the published copy; a reference only this session could follow is gone.
- **Pass 7, 2026-12-23** (pass 6's changes only): no must-fix, no should-fix, 3 notes, each a pronoun with an unclear
  referent in a changed sentence; replaced as the reviewer gave them.
- **Pass 8, 2026-12-23** (pass 7's three sentences): one minor note, a missing verb in D3's sentence on R4, fixed as
  given; nothing else. The plan's decisions D1 to D4 are not ruled yet, and each ruling means another pass.
- **2026-12-23:** D1 ruled (a) by the owner: the installed published v0.10.29 first, with the walk's own script, and a
  build of `main` if that leaves no process.
- **2026-12-23:** D2 ruled (a) by the owner: no tool now; a dump of each leftover is written with Task Manager, kept on
  the VM, read only if step 2 leaves A against B open and with a tool the owner then approves, and deleted at the end.
- **2026-12-23:** D3 ruled (a) by the owner: `taskkill` without `/F` only; R5 is not run.
- **2026-12-23:** D4 ruled (a) by the owner: the real store and the WebView2 profile, both backed up before and put back
  after, compared file by file. All four decisions are ruled.
- **Pass 9, 2026-12-23** (the plan with its four rulings): 1 must-fix, 4 should-fix. Fixed: step 2 had no step for the
  backup and the restore that D4 rules, and now opens with one; the dump of D2 is confirmed on the healthy process
  first, written before each kill, and deleted at the end; step 3 takes its stack from a dump; R5 is gone with D3 (a),
  from the runs, from step 4's table and from *Not in this plan*.
- **Pass 10, 2026-12-23** (pass 9's changes): 1 should-fix: step 3's runs on a build of `main` were not clearly under
  D4's backup; said now. Also changed by this session: step 1's answer had not come by the time the go was asked, so
  step 1 says the walk's brief asks again and the answer goes in when it comes.
- **Pass 11, 2026-12-23** (pass 10's two sentences): no findings. The go for steps 2 to 5 is asked of the owner.
- **2026-12-23, the go.** The owner's go for steps 2 to 5. The walk was asked of the Windows VM the same day, with step
  1's question again and a question on the tool the owner has installed there for manual walks. Nothing in the app or
  the repository changes under this go.
- **2026-12-23, step 1's answer.** The Windows VM quoted the script: every visible top-level window of the process, no
  class or title filter, nothing logged about what it reached. Written into step 1. It makes C more likely by reading
  and proves nothing; the walk goes on as planned.
- **2026-12-23, the walk and its first ruling.** The Windows VM ran step 2 on the installed published v0.10.29: the
  walk's own script left a process 5 of 5 times; a close to the two app windows only, 0 of 5; to every window, 3 of 3;
  to `tao`'s window alone and then the app's windows by their ×, 2 of 2; to the plugin's window alone, 0 of 2;
  `taskkill` without `/F` closed none of the app's windows, 5 of 5. No run left A against B open, so step 3 is not run.
  The owner, asked whether the app changes: no change.
- **2026-12-23, upstream, and the ruling again.** While the next question was prepared, `tao`'s own tracker was found to
  hold this fault already: issue 1467 (opened 2026-12-04), reproduced by a maintainer and closed on 2026-12-22 by pull
  request 1485, which makes the thread-event window ignore `WM_CLOSE`. It is merged and not released: the latest release
  is 0.38.0, which the app has. The issue names real tools that send that window a close (reported there, not measured
  here), one of them `CloseMainWindow()`, which the walk guide then recommended. The owner was told that the ruling of
  no change had rested on no real tool being shown, and ruled again: no change to the app; wait for the library's fix;
  the row stays open until it arrives. A report upstream is not needed.
- **2026-12-23, step 5, the records.** The walk record, written from the VM's report and reviewed (pass 1: 1 must-fix, 5
  should-fix, 5 notes; fixed). Shown to the owner and confirmed, each text: in `docs/smoke/smoke-cdp.md`, a script
  closes the app's windows by class or title and never every window or every visible window of the process, the app is
  not closed with `CloseMainWindow()` until the library's fix is in, and the `taskkill` note is marked as run; the same
  in the closing comment of `docs/smoke/fixtures/smoke-launch.ps1`; in `open-items.md`, the row in §BO rewritten to what
  was found, with the reopen trigger *a dependency update brings a `tao` release with that fix*, and a note on the row
  *A start in the instant after Quit opens nothing*. The review of the walk record found two of those texts stronger
  than the runs (`taskkill` closed none of the app's windows, not no window; only `tao`'s hidden window strands the
  app); corrected on the owner's confirm. The dumps on the VM were not read: no run left open the question a stack would
  answer.
- **2026-12-23, the records' final review** (the whole uncommitted change): no must-fix, 5 should-fix, 6 notes. In the
  records, fixed: this plan's entry on the walk said `taskkill` closed nothing, where it closed none of the app's
  windows; the walk record says why the dumps were not read; the goal's row title is marked as the title of that day;
  the status says where the dumps and the backup stand. In the backlog, the guide and the launch script, the findings
  were put to the owner as corrected texts.
- **2026-12-23, the narrow last pass** (the four texts corrected on the owner's confirm, and the records around them):
  one note, a tense in this record, fixed; nothing else.
- **2026-12-24, the dumps.** The Windows VM reported the 11 dumps deleted, with the owner's go at that machine. The
  backup of the store and the WebView2 profile stays there for the owner. The VM's copy of the closing script now
  selects windows of class `Tauri Window` only; not run since that edit.
