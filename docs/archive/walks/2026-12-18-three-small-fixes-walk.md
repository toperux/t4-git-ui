# Walk of three small fixes — 2026-12-18

The walk that `docs/archive/plans/2026-12-16-three-small-fixes-plan.md` asks for: the start screen in a small window, a
tab dragged sideways out of its window, and Cancel's fallback on Windows. On the Windows VM and the Linux VM, each on a
release build of `d5058f57` (v0.10.28) with the three fixes as a patch; the four changed files matched the main
session's by their git hashes on both. Both VMs were driven over Remote Control and reported back as text. Times are
UTC. Every reading was measured there unless it says otherwise, and none was run again to check it. The Mac was not
walked.

**The outcome: every row passes where it ran.** The start screen and the drags out and back ran on both VMs, the drag
across to another window and Cancel on Windows only, the second start on Linux only. Smoke group CF holds the steps.

## The builds

- **Windows:** `tauri build --no-bundle`, exit 0 in 355 s. Node 24.21.0, rustc 1.99.0. The VM read its tauri-cli as
  2.12.6, where the lock file has 2.13.0 and the same VM read 2.13.0 on 2026-12-15; not looked into.
- **Linux:** the same with the `.smoke` identifier, exit 0 in 231 s; `crates/git-core` compiled with no warning. An
  unpatched v0.10.28 was built beside it for comparison.
- No signing key was asked for on either.

## 1. The start screen

Nine recents, one in a folder whose name is about 60 characters long. The window's inner size was set to four sizes in
turn, and the page read by script. Both VMs read the same widths:

| Window | Recent column | Start column | Horizontal overflow | Before the fix |
| --- | --- | --- | --- | --- |
| 1280 x 800 | 560 | 360 | none | the same |
| 968 x 700 | 560 | 320 | none | the same |
| 800 x 600 | 392 | 320 | none | Recent 560, Start 152 |
| 700 x 500 | 282 | 320 | none | Recent 560, Start 42 |

- **The cards:** at every size each card's title and hint are 16 px high, one line each, and each shortcut chip lies
  inside its card.
- **Before the fix,** on the unpatched v0.10.28: at 800 and 700 the hints wrap over three or four lines, some titles
  over two, and no chip lies inside its card. At 700 the page is 799 px wide in a box of 690 on Windows and 803 in 690
  on Linux; on Linux it already overflows at 800, by 3 px.
- **The 320 px of the plan** was worked out, not measured. It holds: the cards are 320 px wide with every text on one
  line, on both engines.
- **The long name** is cut with an ellipsis at every size; at 700 it has 95 px on Windows and 93 px on Linux. The date
  and the pin stay inside the row. Before the fix it had no ellipsis: read as `text-overflow: clip` at the two larger
  sizes on Windows, and on Linux taken from the style sheet, the readings there showing only that the name ran over.
- **At 700 x 500 the page scrolls a little vertically:** 13 px on Windows and 22 px on Linux. On Linux the hint under
  the list also wraps onto a second line there; that this is why was not shown, and the hint was not looked at on
  Windows. The *Recent* label and the first row can be reached. The unpatched build scrolled there too on Linux (444 in
  426).
- **Linux, row 2:** a second start with the only window minimized opened a start-screen window of 800 x 600 in the
  running copy, which read as the 800 x 600 row above.

## 2. A tab dragged sideways

- **Across to a window beside it (Windows)** — pass. Two windows at the same height, their edges touching. A tab dragged
  level from the left one and released 151 px inside the right one: the caret showed in the right strip and followed the
  pointer, and on release the tab was there and gone from the left. No new window. The ghost first showed 39 px past the
  left window's edge, in a drag that moved in steps of 12.5 px.
- **Out onto the desktop** — pass on both. On Windows, in steps of 4 px: no ghost 24 px past the window's edge, a ghost
  at 28 px. On Linux, read 10 px apart near the edge: none at 20 px, a ghost at 30 px. Released about 150 px out, the
  tab opened in a window of its own. On Windows its visible corner was 149 px left of the pointer and 24 px above it,
  which puts the pointer on the new window's tab: `drop_tab` asks for 140 px and 24 px
  (`src-tauri/src/commands/window.rs`), and the 9 px between are not explained (the window's unseen border, reasoned).
  On Linux openbox placed it.
- **With Escape before the release** — pass on both: the ghost goes, the tab is back in its slot, no new window.
- **A small overshoot** — pass on both. A tab dragged level to the last slot and 11 px (Windows) or 10 px (Linux) past
  the window's edge: a reorder, no ghost at any stop, no new window. On Linux an observer over the whole drag saw no
  ghost, and 14 in a drag that went out.

## 3. Cancel on Windows

- A fetch from the slow remote, cancelled from the output dock: no git or shell process was left 2 s later, the status
  read *Cancelled*, and the log has no "failed to end the job".
- The fallback itself is not reached by a walk. It ran in the unit test, in the main session's gates, where the job
  cannot be ended: the test failed before the fix and passes with it.

## Logs

- Windows: 58 lines, all INFO. Linux: 64 lines, all INFO. No crash file on Linux.

## Slips and things seen on the way

- **Windows ran on the real store folder,** though the request said a scratch one: by the VM's account the app cannot be
  pointed at another. It was backed up first and restored, and compared identical afterwards.
- **Linux:** the nine test repositories were at first not made as repositories, by a slip in the VM's script. The
  start-screen rows read the layout only, so their numbers stand; the tab rows ran after the repositories were made
  properly.
- **Linux:** a screenshot of a minimized window hung and was stopped after 120 s; one line from the driver about a
  broken connection is the likely trace of it.
- **Windows:** the start screen drew dark while `recents.json` held the light theme. Read in `src/theme/theme.ts` from
  the main session: the choice lives in the web view's own storage, and that key in the store is only a copy for the
  window's first colour. The VM used a new web view profile, so the page followed the system (reasoned, not run).
- **Windows:** the first try of Escape was released over the window that the run before it had made; it was redone over
  free desktop, with the same result.

## Not covered

- macOS. A real desktop session on Linux.
- A drag past the left edge by a real pointer: the unit test covers it, the walks went right.
- A window with exactly two tabs on Windows in the desktop rows: it had three.
- A cancel on an unpatched build for comparison.

## Cleanup

- Both VMs stopped what they started and deleted their scratch clones, builds and fixtures. On Windows the store is
  restored.
- The Linux VM, while clearing its scratch, also deleted the logs and screenshots it had kept of the update walk of
  2026-12-15; that walk's record stands.
- Nothing was committed, pushed, ticked or tagged on either.
