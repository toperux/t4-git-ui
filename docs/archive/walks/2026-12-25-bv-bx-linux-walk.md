# Walk record: groups BV and BX on Linux

Plan: `docs/archive/plans/2026-12-24-linux-diff-viewer-walk-plan.md`. This is the first Linux walk of groups BV and BX
of `docs/smoke/smoke-test-post-v1.md`, on 2026-12-25; times are UTC. Every reading is the Linux VM's, read here from its
report and not measured again here, unless marked reasoned. The VM's own folders are left out.

## Outcome

Worst first.

- **One row of 21 is not a pass: BV 5c.**
  - Its part a (Shift+Tab twice, then Space / Enter) and pass 7 b (Shift+Tab twice, then Ctrl+Enter) did not run as
    written: from a clicked line, Shift+Tab moved no focus, whichever way it was sent. A probe the same day (*BV 5c: the
    Shift+Tab probe*) found that neither the sent key nor the WebDriver click alone explains it (seen only under Xvfb);
    its reading (reasoned) is that the focus is stuck only after a mouse press inside the line, until the focus next
    moves. Recorded as a Linux finding and deferred (`docs/plans/open-items.md` §BQ).
  - Its pass 7 a gave a failed reading twice: the recorder counted 0 scroll changes over Enter where the row expects 1.
    Everything else in runs 1 and 2 was as the row says. Run 3 passed on every reading; what it changed is that the
    recorder had taken 12 frames of the diff before the key. The owner ruled on 2026-12-25 that pass 7 a counts as
    passed on run 3, and that the two failed readings are a measuring fault of the driving.
- **Every other row passed.**
- **Recorder and hook:** through BV rows 1 to 6, every answer had 0 blank, 0 gap, 0 overlap and no `err`; through BX
  rows 1 to 7 the same, and the samplers read 0 frames under the bar. The console hook was empty wherever it was read:
  in every BV answer, in `bv`'s window at the end of BX, and in `bx`'s at row 3 and before its close.
- **App log:** BV, before the clamp reading, 20 lines, all INFO, unchanged after it and after the quit; BX, 51 lines,
  all INFO. 0 WARN, 0 ERROR; no clipboard WARN at the first quit of BV's launch or at BX's quit.
- **Crash files:** `/var/crash`, the system's crash folder, had, at the walk's end, two crash files dated 2026-12-23
  18:12 to 18:13 (`python3.14`, coreutils `timeout`). They are from before this walk and were not opened. The
  `WebKitWebProcess` one of 2026-12-22 04:48:09 is unchanged. No new crash during the walk.

**The clamp reading,** which has no pass line: with whitespace on, the diff at its end reloaded shorter and landed at
its new end, the last row flush (scrollTop 18 089 = 18 340 − 251). With whitespace off again the same top row,
context 1978, was kept, and the view stopped 184 px short of the end.

## What ran

- **Build:** the walk-tree release build of 2026-12-22 at commit `a74d120c` (built 04:49:52), not rebuilt. Its app code
  equals `main`'s of 2026-12-24 but for one Rust test helper, measured before the walk.
- **Checklist:** the VM's checkout at `efe2d0de`, groups BV and BX found by heading. None of the hunks between it and
  `main` touches BV or BX, measured before the walk.
- **Harness:** Xvfb (1600 × 1000) with openbox, a private D-Bus session, `tauri-driver` and `WebKitWebDriver`,
  `docs/smoke/wd.mjs` unchanged, and real keys and point clicks by `xdotool`, each on the window activated with
  `windowactivate --sync`. `document.hasFocus()` is in every reading.
- **Home:** a fresh scratch home with a scratch `.gitconfig` copy. The `.smoke` store lives only there; nothing real was
  touched.
- **Fixtures,** in a root of their own:
  - BV: `bv` from `bv-fixture.sh`.
  - BX: `bv` built again with the app closed, then `bx` copied from it. `layout.json` seeded with both tabs, `bv`
    active.
  - Edits were restored from a copy of the striped `a.txt` (`cmp` same). Stages were reset with
    `git reset -q a.txt`.
- **Console hook:** `console.error`, `console.warn`, `onerror` and `unhandledrejection` into `window.__ch`, which the
  recorder's answer carries as "hook". Installed after every start and in `bx`'s window before anything was driven
  there; read before each window closed and at each launch's end.
- **Recorder:** `docs/smoke/recorder.js`, unchanged, started before each reload and stopped after. Below, its figures
  are the Diff list's.

## Baseline

The same after every start (BV launch, BV relaunch, BX launch):

- Hunk header 24 px, line 20 px, in Unified and in Split.
- Inner size 1280 × 800; device pixel ratio 1.
- H, as read per row:
  - History pane: 251 with one tab, 238 with two.
  - Changes: 643, or 619 with the bar.
  - Diff window: 696.
  - Commit dialog: 696, or 672 with the bar.

The Windows numbers hold as written; the rows with H were worked out from the H read there.

## Group BV

- **1: PASS.** `ws` › `w.txt` in History, Unified, Ignore whitespace clicked through `wd.mjs`.
  - 15 000 (deleted 820, 12 px off) → on: 7 456, the same row, 12 px; recorder 163 frames, 0/0/0, jumps 1.
  - Off: 15 000, the same row; 161 frames, 0/0/0, jumps 1.
- **2: PASS.** A hidden line.
  - 14 816 (deleted 810, 12 px) → on: 7 360, header `@@ -817,7 +817,7 @@ line 816` at 0.
  - Off: 14 904, the same header. Recorder 163 and 161 frames, 0/0/0, jumps 1 each.
- **3: PASS.** Split, 13 380 (the 820 pair, 12 px) → on: 6 656, the same pair, 12 px → off: 13 380. All six reloads
  0/0/0, jumps 1.
  - In the pane: as above.
  - In the diff window (Open diff window; H 696, Split pressed): the same. The dialog's and the pane's Diff count as one
    list (about 320 frames).
  - In the pane after Close: the same.
- **4: PASS.** Changes › `a.txt`.
  - 12 000 (657/657, 16 px off). 7 lines inserted after `line 100 changed` from a shell → 12 140, 657/664, 16 px;
    190 frames, 0/0/0, jumps 1.
  - Restore → 12 000, 657/657.
- **4b: PASS.**
  - At 12 000, a `wd.mjs` click on `line 670 changed` (12 248–12 268): selected and focused; H 619.
  - Edit → 12 140, one jump (188 frames, 0/0/0). The focus stays on that line (12 388–12 408), in view.
  - ↓ (`wd.mjs` key) → the deleted `line 680` at 12 552–12 572. H 619 ≥ 432, so scrollTop stays 12 140. Restore →
    12 000.
- **4c: PASS.**
  - Escape first, to clear 4b's selection.
  - Click `line 670 changed` → selected, focused. 40 lines inserted after `line 660 changed` → 12 000 kept, 657/657,
    16 px; jumps 0, 0/0/0. The line is now at 13 048–13 068, out of view.
  - Space (`wd.mjs` key `" "`) → 12 425 = 13 068 − 643. `aria-selected` false, focused; 68 frames, jumps 2, 0/0/0.
  - Second Space → selected, H 619, and 12 449 = 13 068 − 619: the line sits just above the bar. Windows' record of
    2026-10-18 had the bar over it; BX's later fix accounts for that (reasoned).
  - Restore → 12 397, `cmp` same.
- **5: PASS.**
  - 11 960, header `@@ -657,7 +657,7 @@` at 0. A `wd.mjs` click on its Stage hunk → `git diff --cached` shows
    `@@ -657,7 +657,7 @@`. The view stays at 11 960 with `@@ -667,7 +667,7 @@` at 0; jumps 0.
  - Reset → 12 144, the same header; jumps 1. 0/0/0 throughout.
- **5b: PASS.** 11 960, click the deleted `line 660`, Enter (`wd.mjs` key) → cached `-line 660` alone. 11 960 kept,
  `@@ -657,6 +657,7 @@` at 0, jumps 0. Reset → `@@ -657,7 +657,7 @@`.
- **5c: NOT A PASS.** In full below.

### BV 5c: part a and pass 7 b (Shift+Tab from a clicked line moved nothing)

- **The first try,** with `wd.mjs` key Shift+Tab, never moved the focus, so its Space only unselected the line and its
  Enter staged `-line 660` alone. Both were reset. These are not readings of the row.
- **Ways tried:** `wd.mjs` key Shift+Tab; `xdotool key shift+Tab`; `xdotool keydown Shift_L key Tab keyup Shift_L`. The
  window was activated each time. Not tried: a change to `wd.mjs` so that it sends a key the page reads as Tab with
  Shift, which the walker named as a way to drive the row (said before the probe, which found that the same key moves
  the focus when the line was not just clicked).
- **The Shift+Tab readings,** each from a clicked (so selected) line, with a real `xdotool` key:
  - **The keydown the page got:** `key=Shift code=ShiftLeft keyCode 16 shift=true`, then
    `key=Unidentified code=Tab keyCode 9 shift=true`; `defaultPrevented` false on both (window bubble).
  - **No focus event:** no `focusout`, `focusin`, `blur` or `focus`, and the focus stayed on the line.
  - **Three lines tried:**
    - The deleted `line 660` at 11 960 (before: a `DIV role=option` "line 660", `tabIndex` 0, focused).
    - The added `line 660 changed` at 11 960: identical events, the same header and buttons, the same properties.
    - The deleted `line 670` at 11 844, its header `@@ -667,7 +667,7 @@` at 300 px in a 619 px view: identical events,
      no focus move.
  - **The line's properties:** `tabIndex` 0, not disabled, display flex, visibility visible, opacity 1,
    pointer-events auto.
  - **The buttons' properties:** the header is in the DOM (`@@ -657,7 +657,7 @@` at 0 px in view for the first two
    lines). Its two buttons (Stage hunk, Discard hunk) have `tabIndex` 0 each, are not disabled, display flex, visible,
    opacity 1, pointer-events auto. The third line's header and buttons: in the DOM, visible, opacity 1, `tabIndex` 0.
- **Plain Tab, for contrast,** from the deleted `line 660`: keydown `key=Tab code=Tab keyCode 9 shift=false`,
  `defaultPrevented` false; then `blur` and `focusout` on the line (related: the Stage hunk button), then `focus` and
  `focusin` on that Stage hunk (related: the line). After: the Stage hunk of `@@ -667`, `tabIndex` 0, focused.
- **Shift+Tab from a button:** from a focused Stage hunk, the same real Shift+Tab moved the focus back to the line
  (04:00). Focus events were not captured then.
- **The VM's explanation (reasoned):** Xvfb's keymap has keycode 23 as `Tab ISO_Left_Tab`, so Shift+Tab becomes
  `ISO_Left_Tab`, which WebKitGTK reports as Unidentified. WebKitGTK still moves the focus backward from a button, but
  not from a `role=option` div with `tabIndex` 0. Why it moves from the one and not from the other is not known. Whether
  a real desktop keyboard does the same on WebKitGTK is not known. The probe below corrects the line-versus-button
  reading: the key moves the focus from a line too, unless the line was just clicked.

### BV 5c: pass 7 a (passed on run 3; two readings lost to a measuring fault)

Real keys. H with no bar 643, so the set-up is 11 555. Expected: 11 695 after the edit, 11 745 after Enter.

- **Set-up and steps, each run:** click `line 660 changed` (12 064–12 084), Space → unselected. The edit → 11 695 =
  12 338 − 643, the focus on `line 660 changed`. Tab → Stage hunk of `@@ -667,7 +674,7 @@` (12 284–12 308). Real Enter.
- **End state, each run:** cached `@@ -667,7 +667,7 @@` (`-line 670` / `+line 670 changed`). scrollTop 11 745 =
  12 388 − 643. The focus and cursor on the deleted `line 680` at 12 368–12 388, on the bottom edge (it took line 670's
  row). The stage's own reload moved nothing.
- **Run 1** (04:02, the BV launch): **failed reading, ruled a measuring fault.** Recorder over Enter and the stage's
  reload: 220 frames, Diff jumps 0, blank 0, gap 0, overlap 0, no `err`; hook empty. Reset and restore → 11 605; `cmp`
  same; index empty.
- **Run 2** (04:03, after quit and a fresh launch, same scratch home): **failed reading, ruled a measuring fault.**
  Identical readings; recorder 220 frames, Diff jumps 0, 0/0/0, no `err`; hook empty. A scroll listener added on the
  Diff region (capture phase) logged exactly one scroll event over Enter, to 11 745.
- **Run 3** (04:04, same launch as run 2, `recorder.js` unchanged): **every reading as the row says.**
  - After the recorder's start and before the key: Diff frames 12, `lastTop` 11 695, 285 ms after start.
  - Real Enter: 239 frames, 3 863 ms; Diff blank 0, gap 0, overlap 0, jumps 1, `minRows` 32; Unstaged and Staged files
    0/0/0; no `err`; hook empty. The listener saw 1 event, to 11 745.
  - Reset and restore → `cmp` same, index empty.
- **The cause (reasoned):** `recorder.js` counts a jump only when scrollTop differs from the frame before (lines 34-35,
  read here), so a scroll that lands before its first frame is not counted. Run 3 bears this out.
  - Runs 1 and 2 have no timestamp between the recorder's start and the key. The start went through a `wd.mjs` eval and
    `xdotool` followed at once: tens of ms, about the cost of one process start (reasoned).
  - The listener's one event shows the scroll lands soon after the key: the button's cursor move, before any stage
    reload (reasoned).
  - Where the recorder did count a jump on earlier steps (totals 149 to 192 frames), the change was a reload after a
    file edit or a click, so it came hundreds of ms after the start (reasoned; frames before the jump were not logged).
- **The VM's reading:** an artefact of start-then-key timing in its driving, not of the app. The end state passed in all
  three runs. **The owner's ruling, 2026-12-25:** pass 7 a counts as passed on run 3; runs 1 and 2 stay here as a
  measuring fault of the driving, not readings of the app.

### BV 5c: pass 11

**PASS.** Same set-up → 11 695; Tab → that Stage hunk; real Ctrl+Enter → nothing staged. 11 695 kept, jumps 0 (11
frames before the key), no scroll event; the focus is still on Stage hunk.

### BV 5c: supplements (not the row's path)

With the Stage hunk of `@@ -657,7 +657,7 @@` focused by script (its actions shown, opacity 1):

- A real Space staged the whole hunk (`-line 660` and `+line 660 changed`), and so did a real Enter. 11 960 kept each
  time; reset → 12 144.
- A real Ctrl+Enter with `line 660` selected staged `-line 660` alone.

### BV 5c: the Shift+Tab probe

Run on the Linux VM on 2026-12-25, 13:56 to 14:02 UTC, after the walk and on the owner's go: the same build, scratch
home and `bv` fixture, the same harness, `wd.mjs` unchanged. Read-only: nothing was staged or discarded. Changes ›
`a.txt`, Unified, scrollTop 11 960 throughout; H 611, with two tabs open (the walk read 643 there; the difference is not
explained).

- **Inputs:** clicks by a `wd.mjs` click on the tagged element, unless marked; ↓, ↑, Tab and Shift+Tab by
  `xdotool key --clearmodifiers` on the activated window; Escape by `wd.mjs` key. Capture-phase listeners on `document`
  for the focus events, `keydown` and `mousedown`.
- **Every Shift+Tab,** moving or not, arrived as keydown Shift, then keydown key "Unidentified", code Tab, keyCode 9,
  `shiftKey` true; `defaultPrevented` false at `window`.
- **P1, the control:** a click on the deleted `line 660` (mousedown on its text span) → the focus on the row, the line
  selected, a caret in the text span. Shift+Tab → no focus event; still the row.
- **P2, leave by key and come back:** click the line; ↓ (the focus to `line 660 changed`); ↑ (back; the line still
  selected, the bar shown). Shift+Tab → Discard hunk of `@@ -657`; again → its Stage hunk.
- **P3, through a button:** click the line; Tab → Stage hunk of the next header, `@@ -667,7 +667,7 @@`. Shift+Tab → back
  to the row; again → Discard hunk of `@@ -657`; again → its Stage hunk. The line stayed selected.
- **P4, focus by script, no click on the row:** a click outside the diff (the file name; the focus to `<body>`), then
  `focus({preventScroll:true})` on `[data-cursor]` → the row focused, not selected. Shift+Tab → Discard hunk; again →
  Stage hunk.
- **P5, keyboard only:** a script focus on "Unified view", then a real Tab → the Diff region and at once the row (the
  app hands it on). Shift+Tab → Discard hunk of `@@ -657`.
- **P6, blur then focus:** after the stuck click, `blur()` then `focus({preventScroll:true})` on the row in one script:
  one blur / focusout and one focus / focusin on the row, `<body>` active in between. After: the row focused, scrollTop
  11 960, the line still selected, the bar still shown, no caret. Shift+Tab → Discard hunk; again → Stage hunk. A first
  run was void: the script threw before anything ran.
- **P7, the text selection:** after the stuck click, `getSelection().removeAllRanges()` → still stuck. In a fresh stuck
  state, `getSelection().collapse(row, 0)` → still stuck. `focus()` on the row alone, with no blur → no event, still
  stuck.
- **P8, where the click lands:** on the number span and on the sign span (neither is selectable, so no caret) → the row
  focused, the line selected, Shift+Tab stuck both times. A real `xdotool` click near the row's right end landed on the
  text span, which runs to the row's edge → stuck as well. So a real click sticks as a WebDriver click does.
- **P9, Split:** not reachable: Split view is disabled while staging.
- **End state:** console hook empty; app log 20 lines, 0 WARN, 0 ERROR; the fixture as before (` M a.txt`, index empty,
  `a.txt` byte-equal to the striped copy); the app quit through the app and the harness's processes stopped (one
  clean-up pattern also ended the walker's own wrapper shell; nothing else was touched). No crash file from the probe's
  minutes; one of another program (`gjs-console`, 11:29 UTC, before the probe) is new since the walk and was not opened,
  and the two files of 2026-12-23 (`python3.14`, `timeout`) showed the probe day's date, 12:22 UTC, also before the
  probe.
- **The reading (reasoned):** the focus is stuck exactly when it reached the row by a mouse press on a node inside the
  row, and free once it has moved by a key, by a script `focus()` from elsewhere, or by `blur()` then `focus()`. The
  text selection is not what holds it. That fits WebKit keeping the pressed node as the place Tab starts from, which a
  focus change replaces and a selection change does not; it was not verified in WebKit's source on the VM. Windows
  passed BV 5c's click and two Shift+Tab presses on 2026-10-18; macOS is not walked.
- **Not fixed here.** The owner asked for a fix only if it was quick. `blur()` then `focus()` on a click would pass
  through the region's blur handler, which drops its hold on the focus a microtask after a blur with no related target,
  if the blurred element is still in the document and enabled
  (`src/screens/RepoWindow/DiffViewer/DiffViewer.tsx:640-654`; read, not run), and its effect on a dragged text
  selection and on the cursor's ring is not measured. Deferred: `docs/plans/open-items.md` §BQ.

### BV 6 and 7

- **6: PASS.** Settings › Diff & merge › Context lines 10 + Enter → 14 460, 657/657, 16 px; 218 frames, 0/0/0, jumps 1.
  Back to 3 → 12 000, 657/657.
- **7: PASS.**
  - `base` › `a.txt` at 5 000 → `w.txt` → 0. 134 frames, 0/0/0; no blank frame.
  - `touch a.txt` in Changes at 12 000: 4.4 s, 270 frames, jumps 0, 12 000 kept.
  - Rows 1 to 6, every recorder answer: 0 blank, 0 gap, 0 overlap, no `err`. Hook empty at the end of both BV launches.
  - App log before the clamp: 20 lines, all INFO. 0 WARN, 0 ERROR; no clipboard WARN at the first quit.

The observation with no box was not walked.

## The clamp reading

Unified, `ws` › `w.txt`. It has no pass line and is for the owner to judge.

| State | scrollTop | Height | Top row | Last row's bottom, view 251 | Recorder |
|---|---|---|---|---|---|
| At the end | 36 489 = 36 740 − 251 | 36 740 | context 1988, 13 px off | 251 (`line 2000 changed`) | not given |
| Whitespace on | 18 089 = 18 340 − 251 | 18 340 | context 1978, 13 px off | 251 (flush) | 161 frames, 0/0/0, jumps 1 |
| Off again | 36 305 | 36 740 | context 1978, 13 px off | 435 (184 px short of the end) | 161 frames, 0/0/0, jumps 1 |

- With whitespace on, the client height is 251 and 18 089 is the new end; the hook was empty.
- The hook after was empty. The app log was unchanged after the clamp (20 lines, all INFO) and the same after the quit.
  The clamp brought no error.

## Group BX

One launch; "Ignore whitespace by default" was read off before row 1.

- **1: PASS.** `bv`, `ws` › `w.txt`, Unified at 15 000 (deleted 820, 12 px; H 238) → Split (`wd.mjs` click) → 13 380,
  the 820 pair, 12 px. Recorder 132 frames, 0/0/0, jumps 1.
- **2: PASS.** → Unified → 15 000, deleted 820, 12 px. Recorder 132 frames, 0/0/0, jumps 1.
- **3: PASS.**
  - `bx` made active by a `wd.mjs` click on its tab, then torn off by a real Ctrl+Shift+N (`xdotool`, `bx` window
    activated) → two windows, told apart by title. Hook and recorder put into `bx`'s window first.
  - `bv`'s window at 15 000, toggle off. In `bx`'s window, Settings › Diff & merge › "Ignore whitespace by default"
    clicked on → `bv`'s toggle `aria-pressed` true, its diff reloaded to 7 456, the same row, 12 px. `bv`'s recorder:
    346 frames while `bx` had the focus, 0/0/0, jumps 1.
  - Clicked off → 15 000, the same row; 283 frames, 0/0/0.
  - Settings closed. `bx`'s hook empty.
- **4: PASS.** `bv`, Changes › `a.txt`; H with no bar 643.
  - Click `line 670 changed` at 12 000, Space to unselect. Set 11 625 (12 268 − 643).
  - Real Space → bar shown; 11 649 = 12 268 − (643 − 24); the line in view and focused. 92 frames, 0/0/0.
  - Space to unselect, then set 11 405: the line 200 px (10 rows) below the view, still mounted, still focused.
  - Space → bar shown, 11 405 kept, the line selected; jumps 0.
- **4b: PASS.**
  - Space unselected the line. H 643, so set 11 605. ↑ → cursor on the deleted `line 670`, nothing scrolled.
  - Shift+↓ (real) → `line 670 changed` alone selected, bar shown, cursor on it.
  - Sampler: 114 frames, 0 under the bar. One change, at 535 ms, from 11 605 to 11 649, the line at 599–619 above the
    bar at 619–643.
  - End 11 649: as reasoned by the row, but with no frame under the bar first.
- **5: PASS** (run 2; run 1 was void, because its clicks at a point missed the line: see *Void attempts*; the owner
  ruled it a void attempt, not a failed run, 2026-12-25).
  - Clicks at a point by `xdotool`, using the page-to-screen offset measured by a mousemove listener (160,108).
    scrollTop read just before each click.
  - Cursor line `line 670 changed` on the edge: 11 625 → click → selected, bar shown, 11 649 = 12 268 − 619. Sampler
    118 frames, 0 under the bar.
  - Space to unselect. The deleted `line 680` (not the cursor) on the edge: 11 789 → click → selected, 11 813 =
    12 432 − 619. Sampler 0 under the bar.
- **6: PASS.**
  - At 12 000: click the deleted 680, Shift+↓ (→ 680 changed), ↓ (→ deleted 690), Space → 3 selected: 680, 680 changed,
    690.
  - Escape (real) → none selected, bar gone, H 643, the focus on the cursor line (deleted 690).
  - Escape again → no change. Recorder 0/0/0, jumps 0.
- **6b: PASS.**
  - `bx`'s hook read (empty), then its window closed by a real Ctrl+W.
  - `bx` reopened from the repository button's menu (recents) as a tab in `bv`'s window, then `bv` made active.
  - The deleted 680 clicked, Shift+↓ → 2 lines selected.
  - The one-off drag (see *The helpers*), keeping the pointer pressed between calls:
    - Press on the `bx` tab (91,18) → focus on the `bx` tab.
    - Move down 130 px in 6 steps → focus `<body>`. Still one window, title `bv`.
    - Escape → `<body>`. Release → `<body>`.
  - Events: `pointerdown`; `focusout` from the line; `focusin` on tab `bx`; `focusout` tab `bx` (about 0.5 s later,
    during the move); keydown Escape; `pointerup`.
  - End: `bv` active, `bx` not; one window; the 2 lines still selected.
- **7: PASS.**
  - Commit dialog via Repository › Commit… with `a.txt`'s diff (H 696). Deleted `line 10` clicked → selected (H 672).
  - Escape → cleared, the dialog still open, the focus on the line.
  - Escape → the dialog closed. The main view's 2 lines are still selected.
  - Recorder 0/0/0. Its jumps 113 is high because the dialog's and the pane's scrollers, both named "Diff" and at
    different scrollTops, are counted as one list.
- **8: PASS** (totals).
  - Recorder through rows 1 to 7: 0 blank, 0 gap, 0 overlap, no `err`. Samplers: 0 frames under the bar.
  - Hooks: `bv` empty at the end, `bx` empty at row 3 and before its close.
  - App log of the BX launch: 51 lines, all INFO; 0 WARN, 0 ERROR; no clipboard WARN at the quit.

## Void attempts

None is a reading, and none changed a fixture.

- **BX 5 run 1:** clicks at a point missed the line. `xdotool getwindowgeometry` gave the client at 161,130, but the
  page's own mousemove reading gives 160,108 (22 px off). Nothing was selected or staged. Run 2 was aimed from the
  measured offset.
- **Clamp attempts 1 and 2:** the tagging helper failed to select `ws`, so they ran on `base` › `w.txt`, which has no
  whitespace change. The toggle went on and off with nothing changed.
- **Before BV 1:** a zsh quoting error clicked the whitespace toggle on, then off, at scrollTop 0. It ended at 184 (top
  header hidden and found again).

## The helpers

The page scripts were run through `wd.mjs` eval. `wd.mjs` and `recorder.js` were not changed.

**Console hook** (after every start and in `bx`'s window):

```js
(()=>{if(window.__ch)return 'had';window.__ch=[];const p=(k)=>{const o=console[k];console[k]=(...a)=>{window.__ch.push(k+': '+a.map(String).join(' ').slice(0,300));o.apply(console,a)}};p('error');p('warn');addEventListener('error',e=>window.__ch.push('onerror: '+(e.message||e.target&&e.target.src)),true);addEventListener('unhandledrejection',e=>window.__ch.push('rejection: '+String(e.reason).slice(0,300)));return 'hooked'})()
```

**Sampler for BX 4b and 5** (each frame: scrollTop, clientHeight, the line's and the bar's boxes relative to the region,
under = line bottom > bar top):

```js
(window.__smp={start(sg,tx){const st=this.st={run:true,f:[],sg,tx,t0:performance.now()};const loop=()=>{if(!st.run)return;try{const R=__R();const rb=R.getBoundingClientRect();const row=[...R.firstElementChild.children].find(r=>{const s=r.querySelector('[class*="_sg_"]'),t=r.querySelector('[class*="_tx_"]');return s&&t&&s.textContent===st.sg&&t.textContent===st.tx});const lb=row&&row.getBoundingClientRect();const bar=document.querySelector('[role=toolbar][aria-label="Selected lines"]');const bb=bar&&bar.getBoundingClientRect();st.f.push({t:Math.round(performance.now()-st.t0),st:R.scrollTop,ch:R.clientHeight,line:lb?[Math.round(lb.top-rb.top),Math.round(lb.bottom-rb.top)]:null,bar:bb?[Math.round(bb.top-rb.top),Math.round(bb.bottom-rb.top)]:null,under:!!(lb&&bb&&lb.bottom>bb.top+0.5),sel:row&&row.getAttribute('aria-selected')})}catch(e){st.err=String(e)}requestAnimationFrame(loop)};requestAnimationFrame(loop);return 'sampling'},stop(){const st=this.st;st.run=false;const ch=[];let prev='';for(const f of st.f){const k=JSON.stringify([f.st,f.ch,f.line,f.bar,f.under,f.sel]);if(k!==prev){ch.push(f);prev=k}}return JSON.stringify({frames:st.f.length,underFrames:st.f.filter(f=>f.under).length,err:st.err,changes:ch})}},"ok")
```

**Reader** (`window.__d`: title, scrollTop, clientHeight, scrollHeight, the top row and its px off, the cursor row, the
bar, the selected count, `activeElement`, `hasFocus`; `dlg=1` reads the dialog's Diff). The report describes it; its
full text is in the record kept on the VM.

- The region: `[role=region][aria-label=Diff]`, picked by whether it sits in a `[role=dialog]`.
- Rows: the region's body children, positioned by `style.top`.
- The top row: the row with top ≤ scrollTop < top + `offsetHeight`.
- Text: a header is "H " + its grow span; a line is sign|number|text per side, from `[class*=_sg_]`, `[class*=_no_]`
  and `[class*=_tx_]`.
- `__set(v)` sets scrollTop and reads after two frames plus 150 ms.
- `__tag(sign,text)` marks a row with `data-w` for a `wd.mjs` click.
- `__tagB(header prefix, button label)` marks a hunk button.
- `__base()` gives the first header's and line's `offsetHeight`, `innerWidth` / `innerHeight` and `devicePixelRatio`.

**Shift+Tab readings** (part a): capture-phase `focusout` / `focusin` / `blur` / `focus` and `keydown` on `document`,
plus a
bubble-phase `keydown` on `window` for `defaultPrevented`. `__props(header)` reads the focused element's and the header
buttons' `tabIndex`, disabled, display, visibility, opacity and pointer-events.

**BX 6b drag** (`wd.mjs` raw `POST /actions`, one session; the pointer stays down between calls), with a capture-phase
log of `focusin` / `focusout`, `pointerdown` / `up` / `cancel` and `keydown` on `document` throughout:

1. `pointerMove` to the `bx` tab's centre (viewport origin), then `pointerDown` button 0. Read `activeElement`.
2. `pointerMove` six times to y + 10, 25, 45, 70, 100, 130, 40 ms each. Read `activeElement`, the window count and the
   title.
3. A key source: `keyDown` / `keyUp` `"\uE00C"` (Escape). Read.
4. `pointerUp` button 0. Read. Then `DELETE /actions`.

**Point clicks** (BX 5): the page-to-screen offset came from a mousemove listener (`screenX − clientX`,
`screenY − clientY`) after an `xdotool mousemove`: 160,108. Then `xdotool` mousemove and click 1 at the line's text box
+ 40 px in x, at its vertical centre.

## What the walk learned about the harness

- Shift+Tab arrives as key "Unidentified" (code Tab) under Xvfb, whichever way it is sent, and a real `xdotool` one
  still moves the focus backward; from a line that was just clicked it does not, with a real click as with a WebDriver
  one (the probe; under Xvfb only).
- The scroll from a key sent right after the recorder starts can land before its first frame (reasoned), so let it take
  a few frames first.
- A client origin from `xdotool getwindowgeometry` was 22 px off the page's own in y, so measure the page-to-screen
  offset in the page.
- Two Diff scrollers under one name count as one list.
- A space sent by `wd.mjs` key `" "` is a Space the app takes.

## End state on the VM

- The app was quit through the app. `tauri-driver`, `WebKitWebDriver`, openbox, Xvfb and the private bus were stopped;
  no process or display lock was left.
- The checkout is clean at `efe2d0de`.
- The fixtures `bv` and `bx` each show ` M a.txt` (the fixture's own unstaged change), index empty.
- Nothing was committed, pushed, installed or fetched, and no `sudo` was used.
- Left on the VM, for the owner to rule on removal:
  - This walk's: its fixtures (`bv`, `bx`; 352K), its scratch home (3.5M), its scripts, log and record, and the probe's
    helpers and raw outputs.
  - Kept since 2026-12-22: the two clones (about 2.2 GB each), the earlier fixtures, the old scratch homes, the unpacked
    openbox and the crash-file copy.
  - What sits in the system's temporary folder is cleared at reboot.
