# Plan: a Linux walk of the diff viewer's scroll anchor and its four deferred behaviours

_Drafted 2026-12-24 against `main` `fcdcf7ee`. Status: **executed. The walk ran on 2026-12-25 and its record is
`docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`; the change review loop is closed and the triage is ruled (the
review record, below). Step 9, the commit, was made on the owner's word on 2026-12-25 (`cb50f82b`). D1, D2 and D3 were
ruled A, A, A.**_

## Goal

Five behaviours of the diff viewer were walked on Windows only, and two rows in the section *Accepted limits* (§Q) of
`docs/plans/open-items.md` say so: *Linux is not walked for the scroll anchor* and *Linux and macOS are not walked for
the diff viewer's deferred rows*. On 2026-12-23 the owner ruled to walk them on the Linux VM, on the builds and fixtures
it kept from the walk of 2026-12-22. This plan walks the checklist groups BV and BX of
`docs/smoke/smoke-test-post-v1.md` on Linux, records what it finds, and brings the two backlog rows up to date as far as
the walk allows. macOS is not part of it: the Mac has no scripted way into the app's page.

## Terms

- **WebKitGTK:** the browser engine the app's page runs in on Linux. WebDriver is the scripted way into that page.
- **Unified, Split:** the diff's two layouts: old and new lines in one column, or side by side in two.
- **The scroll anchor:** when a diff reloads for the same file, the line at the top of the view stays at the top. The
  viewer remembers the row under its top edge and how many pixels of it are scrolled off, and finds that row again in
  the reloaded diff (`src/screens/RepoWindow/DiffViewer/scrollAnchor.ts`).
- **scrollTop, H:** how far the diff is scrolled from its top, in pixels; H is the height of the diff's visible part.
- **The top row, pixels off:** the row under the scroller's top edge, named by its two line numbers or its header text,
  and how much of it is above the edge.
- **A hunk:** one block of a diff, a header line and its lines.
- **The four deferred behaviours:** switching between Unified and Split keeps the top line; when the *N lines selected*
  bar appears, a cursor line it would cover scrolls above it; Escape clears a line selection; the *Ignore whitespace by
  default* setting, changed in one window, reloads the diff in another.
- **The recorder:** `docs/smoke/recorder.js`, a script run in the page that reads every virtualized list's rows once per
  frame, each list under its name, and counts frames with no row in view, gaps and overlaps between rows, and frames in
  which scrollTop changed (`jumps`). Two scrollers with one name are counted as one, which bears on BV 3 and BX 7, where
  a dialog's diff sits over the pane's. The Windows walks of BV and BX used an older one that sampled every 10 ms, so
  sample counts do not compare; where a row says the recorder sees one scroll or none, the reading here is `jumps`.
- **The harness, the guide:** how a walk is driven on Linux, and the file that says how (`docs/smoke/smoke-linux.md`,
  below *the guide*): the app under Xvfb, a display with no screen, with the window manager openbox; `tauri-driver` and
  `WebKitWebDriver`, the two programs that serve WebDriver for the app; `docs/smoke/wd.mjs` to click, send keys and read
  values from the page; `xdotool` for real keys and the mouse.
- **The store, `layout.json`:** the folder with the app's settings and saved windows; `layout.json` in it lists the
  windows and their tabs. The `.smoke` identifier gives a test build a store of its own.
- **The walk-tree build:** the build the Linux VM made on 2026-12-22 of `main` with the three Dependabot changes of that
  day merged in (commit `a74d120c`).

## What is known

**From the repository, read 2026-12-24.**

- **The rows.** Group BV (*A reloaded diff keeps the same line at the top*) has rows 1, 2, 3, 4, 4b, 4c, 5, 5b, 5c, 6
  and 7. Group BX (*The view switch keeps the top line, whitespace follows another window, the bar, Escape*) has rows 1,
  2, 3, 4, 4b, 5, 6, 6b, 7 and 8. All 21 are ticked from Windows walks of 2026-10-18 to 2026-10-20, and both groups'
  set-up says "Linux and macOS: not walked". BV also has an observation with no box, a view switch landing at 0; BX 1
  and 2 replaced that behaviour, and it is not walked.
- **How Windows walked them** (`docs/archive/walks/2026-10-18-bv-walk.md`, `2026-10-18-bv-rewalk.md`,
  `2026-10-19-bx-walk.md`, `2026-10-20-bx-rewalk.md`): scrollTop set from a script, clicks and keys, edits to the
  fixture's files from a shell, staging through the page; readings of scrollTop, the top row, the pixels off, H, the
  recorder's counts, a hook for console errors, warnings, uncaught errors and unhandled promise rejections (BV's two
  records name them), and the app log. BX 4b to 7 were read with frame samplers of the cursor line's and the bar's
  boxes, and BX 6b with a one-off script for the cancelled drag; no such sampler is kept in `docs/smoke/`. Values were
  compared as whole numbers.
- **The numbers in the rows are Windows' numbers.** A hunk of the fixture is 184 px in Unified (a 24 px header and 8
  rows of 20 px: 6 context lines, the deleted line and the added one) and 164 px in Split (the header and 7 rows), in a
  window of 1280 by 800. Each file's last hunk, line 2000's, has no lines after it and is 124 px, so a file's whole diff
  is 36 740 px in Unified (199 hunks of 184 and that one), and 18 340 with half the hunks. The checklist's "7 lines of
  20 px" beside 184 is Split's sum. The header's 24 px and a line's 20 px are fixed in the code
  (`src/screens/RepoWindow/DiffViewer/diffRows.ts:5-6`), and the anchor works from those constants. Both groups say a
  walk that reads another height recomputes the numbers.
- **H is not one number.** On Windows it was 251 in History, 643 in Changes, 619 with the bar, and less once two tabs
  showed a tab strip. BV 4b, 4c and 5c and BX 4, 4b and 5 are sums over H, read at the row. On the Linux VM one run of
  2026-12-22 came up with the pane 80 px lower and was run again.
- **The fixture** is `docs/smoke/fixtures/bv-fixture.sh`: a repository `bv` with two files of 2000 short lines, a commit
  that changes every tenth line of one, and unstaged changes to every tenth line of the other. BX uses a copy of it
  named `bx`.
- **The harness** needs openbox for every row driven over WebDriver, and for a second window. Real keys sent with
  `xdotool` need the window activated first (a held key read 39 lines unactivated and 61 activated on 2026-12-22);
  whether keys sent through `wd.mjs` need it is not measured. `wd.mjs` has no named Space key, no wheel and no
  window-size command; a key name it does not know is sent as it is, and it can send any WebDriver request through its
  `raw` command. A fresh scratch home opened the window at 1280 by 800 under openbox in the walks of 2026-12-05 and
  2026-12-22.
- **The recorder can answer without having watched.** `docs/smoke/smoke-cdp.md` (*The frame recorder*): its answer
  carries `err` when it threw, and it is `not started` after its file is evaluated again; a recorder that threw on every
  frame reports no faults. On the Linux VM the recorder's data was lost once on 2026-12-22.
- **What the VM kept** (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *Not walked, and what was kept*): the two
  clones with their release builds, the fixtures, the scratch home folders, the unpacked openbox. Its fixture named `bx`
  then was another one, a diff with a horizontal scrollbar, not BX's copy of `bv`.
- **The kept walk-tree build has the app code of today's `main`.** Measured here: `git diff --stat a74d120c main` over
  the app's code and lock files names one file, `crates/git-core/src/watch.rs`, the test helper changed on 2026-12-22.
- **No row of BV reaches the clamp** (where the view lands when the reloaded diff is shorter than the scroll position)
  that the anchor's backlog row names ("scroll timing and clamp on a reload"): worked through, none lands at or past the
  reloaded diff's end. The Windows VM read that case on 2026-12-22 as an added row, a diff at its end reloaded shorter;
  Linux has no such reading.
- **Scrollbars.** The app styles its scrollbars 10 px wide (`src/theme/base.css:32-35`). Three readings exist for Linux:
  the sidebar's scrollbar, 11 px (`docs/plans/open-items.md`, the row on the sidebar's scrollbar), and twice a diff's
  horizontal scrollbar, 10 px with the last row ending at the client height above it (rows i of the walks of 2026-12-05
  and 2026-12-22, each the VM's own account). `bv`'s lines are short, so BV and BX show no horizontal scrollbar and none
  of their sums has one in it (reasoned: the scrollbar fixture of 2026-12-05 needed a 400-character line).
- **A live desktop.** `docs/smoke/smoke-linux.md` (*Not reachable here*): WebDriver has driven the page on a live
  Wayland desktop (Wayland: the display system of a current Linux desktop session; 2026-09-27); `xdotool` does not reach
  there.

**Not known.**

1. Whether the VM still has what it kept. Not asked: the VM is in use.
2. H on the VM in each state, so the numbers of the rows that are sums over it. The row heights are fixed in the code;
   the VM's reading only confirms them.
3. Whether the bar's sums hold with a horizontal scrollbar on WebKitGTK. No row of BV or BX has one; the two readings
   above say it takes room.
4. Whether a space sent by `wd.mjs key " "` is a Space the app takes.
5. Whether a reload shows differently when WebKitGTK draws to a real screen. Xvfb draws in software with no display
   sync, a limit the walk of 2026-12-22 names.
6. Whether WebKitGTK gives frames to a window that does not have the focus; BX 3 records in one window while the other
   has it.

## Decisions, as ruled

**D1. How much of the two groups is walked.** *Asked now because* it sets the length of the walk and what can close
afterwards. **A.** Every row of BV and BX, 21 rows. BX 8 is "BV rows 1 to 6 again in short" with the totals; here both
groups run on one build in one session, so under A, BX 8 is walked as its totals only (the recorder, the hook, the log).
**B.** Ten rows: one for each thing that reloads a diff (BV 1 whitespace, 4 an edit on disk, 5 staging, 6 context lines,
7 another file) and one for each deferred behaviour (BX 1 and 2 the view switch, 3 the other window, 4 the bar, 6
Escape). *What B leaves out:* the variants with the keyboard focus in the diff (BV 4b, 4c); a hidden line, and a reload
in Split and in the diff window (BV 2, 3); staging by keys and the hunk buttons' keys (BV 5b, 5c); the bar by Shift and
by click (BX 4b, 5); a cancelled tab drag and the commit dialog (BX 6b, 7); and BX 8. *What B costs later:* the eleven
rows left out stay unwalked on Linux, so both backlog rows stay open for them unless the owner accepts that as a limit
at triage. *Known:* the logic behind every row is the same code on both systems and has unit tests. *Not known:* how
WebKitGTK handles the keys and the focus those variants use; keys and focus are where browser engines differ. *Cost:*
not measured. The one estimate in the records is the anchor plan's
(`docs/archive/plans/2026-10-17-diff-scroll-anchor-plan.md`, D5) "about 30 min more" for BV on Linux, made when BV had
fewer rows. *Recommended: A,* because the left-out rows are the ones that lean on keys and focus, and only A can close
the backlog rows for Linux. **Ruled A by the owner, 2026-12-24:** all 21 rows, BX 8 as its totals.

**D2. Where the app draws.** *Asked now because* it decides what the walk can say about a reload's look. **A.** Under
Xvfb with openbox only, as every scripted Linux walk so far. **B.** As A, and again on the VM's real desktop session: BV
1 on and off, and BV 7's change of file and `touch`, with the recorder, the hook and the log; nothing of BX. A failure
there counts as that row's failure, and a reload not read or a step not reachable there leaves that row not passed.
*Known:* the harness works under Xvfb. WebDriver has driven the page on a live Wayland desktop; `xdotool` does not reach
there, and B's steps need no real key. The recorder reads the rows' boxes in the page once per frame; it does not see
what is painted, under Xvfb or on a screen. *Not known:* whether frames on the real session come at another pace and so
catch a state Xvfb's do not; whether the build draws there as it is (the guide notes a setting that a VMware guest's
desktop needed; whether it applies to this VM is not checked). The owner said on 2026-12-23 that the VM has a
computer-use tool for manual walks. *Cost and risk:* B takes the VM's screen, adds little if the frames come the same,
and can by itself keep the anchor's row open: if the build does not draw there or the baseline stops the start, BV 1 and
7 are not walked there; A leaves open whether a real screen shows a reload differently, as a limit to accept.
*Recommended: A,* because the recorder reads the same row boxes on either display and sees what is painted on neither,
so B adds something only if the real session's frames come at another pace. If A shows a blank, a gap, an overlap, or a
scroll count other than the row's, B is put to the owner again then; a ruling of A does not start it. **Ruled A by the
owner, 2026-12-24:** Xvfb with openbox only.

**D3. The clamp.** The anchor's backlog row says two things are unmeasured on WebKitGTK: the scroll timing and the clamp
on a reload, which is where the view lands when the reloaded diff is shorter than the scroll position. No row of BV
reaches that case. *Asked now because* it decides whether the anchor's row can close after this walk (under D1 (B) it
stays open for the rows left out whatever D3 is; A then settles only the clamp half). **A.** One added reading at the
end of BV, in Unified: `ws` › `w.txt` scrolled to its end, Ignore whitespace on, so the diff goes from 36 740 px to 18
340 (200 hunks to 100) and the kept position lies past the new end; recorded with no pass line: scrollTop, the
scroller's scroll height and client height, the top row, the last row's bottom edge against the view's bottom, the
recorder's counts; then off again. The Windows VM read a diff at its end reloaded shorter on 2026-12-22 (36 740 to 18
400 px, the last line flush, scrollTop 10 px under the height less the client height, recorder 0/0/0); its record does
not name the file or the steps, so the two readings may differ in how the diff was shortened. **B.** No added reading;
the anchor's row then stays open even if every row of BV passes, then for the clamp alone. *Known:* Windows showed the
last line flush and no blank frame. *Not known:* what WebKitGTK does. *Cost:* A is one more step on the same fixture.
*Risk:* A has no pass line, so its reading is shown to the owner, who says whether it closes the clamp half of the row;
B has none beyond the row staying open. *Recommended: A,* because without it the anchor's row cannot close, whatever BV
shows. **Ruled A by the owner, 2026-12-24:** the added reading.

## Steps

1. **The gate.** Nothing starts before the owner's go on this plan and the owner's word that the Linux VM is free.
2. **A read-only question to the VM:** what of the kept things is still there (the walk-tree clone and its build, the
   scratch homes, openbox, the fixtures), which Node, rustc and WebKitGTK it has now, and which commit its checkout is
   at (the VM's own working copy of the repository, apart from the two kept clones). The walk reads the checklist and
   the guide and runs `wd.mjs`, `recorder.js`, `bv-fixture.sh` and any other script of `docs/smoke/` it uses
   (`direct.sh` to seed `layout.json`, for one) from that checkout; where one of them differs there from `main`
   `fcdcf7ee`, how the current file reaches the VM (its text into a scratch copy there, or a fetch, which for a commit
   not yet pushed needs a push first and so the owner's word at that moment) is put to the owner first. This plan is not
   in the VM's checkout: its Terms, its steps 3 to 7, the rules for both groups and D3's reading go to the VM as text
   when the walk is started. If the walk-tree build is gone but its clone is there, the VM builds the same commit again
   in place (release, no bundle, the `.smoke` identifier; 7 minutes on 2026-12-22). If the clone is gone, a build needs
   a fetch: the owner is asked first, and the commit built is named in the record and compared with `a74d120c` as above.
   If the unpacked openbox is gone, unpacking it again downloads four packages: also asked first.
3. **Set-up on the VM,** as `docs/smoke/smoke-linux.md` has it: Xvfb with openbox, a private D-Bus session (the message
   bus Linux desktop programs talk over, one of the walk's own), `tauri-driver`, a fresh scratch home so that no real
   store is touched. Fixtures in a new root of their own, so that nothing kept is overwritten: `bv` from
   `bv-fixture.sh`, and `bx` as a copy of it. The owner's ruling names the kept fixtures; the kept `bx` is another
   fixture, so fresh ones are built, taken as obvious and listed for the owner. The console hook (a one-off written for
   the walk and kept in the record: `console.error`, `console.warn`, `onerror` and `unhandledrejection` into
   `window.__ch`, which the recorder's answer carries) and the recorder are put in after every start of the app and in
   every new window, before anything is driven there, and a window's hook is read before that window closes (BX 3's
   second window closes in 6b).
4. **Baseline readings, after every start of the app and before any row:** the heights of a hunk header and of a line in
   Unified and in Split, expected 24 and 20 px; the window's inner size; the device pixel ratio (how many screen pixels
   one page pixel takes). Another height, or a ratio other than 1, stops the walk and goes to the owner. The numbers
   that depend only on these (BV 1 to 4, 5, 5b and 6; BX 1 to 3) are written down before driving. H is read at each row
   that uses it (BV 4b, 4c and 5c; BX 4, 4b and 5), with and without the bar as the row says, and that row's numbers are
   worked out from it before its first key. H changes with the view, the bar, a dialog and the tab strip, so no reading
   of it is carried from one row or one launch to the next.
5. **BV, all eleven rows.** The observation with no box under BV is not walked. Driven as on Windows: scrollTop set from
   a script, clicks and keys through `wd.mjs`, edits to the fixture's files and `git reset` from a shell, staging
   through the page and checked with `git diff --cached`. For each step: scrollTop, the top row, the pixels off; through
   each reload, the recorder's answer. Before each row that sends keys the window is activated (`xdotool windowactivate
   --sync`), and `document.hasFocus()` goes with every focus reading. BV 5c's Ctrl+Enter steps are sent as a real key
   with `xdotool`, and the record says which of the row's two outcomes came. Then the added reading for the clamp (D3),
   last: the hook and the app log are read before it, for BV 7's totals, and again after it, so that an error it brings
   is its own and not BV 7's. It is shown to the owner before step 8's text for the anchor's row is written.
6. **BX, all ten rows, BX 8 as its totals.** A start of its own, with `bv` built again from `bv-fixture.sh` first (the
   app closed) and `bx` removed and copied from it again, both tabs seeded through `layout.json` in the scratch home and
   *Ignore whitespace by default* off first. Row 3's second window is torn off with the app's own shortcut, sent as a
   real key with `xdotool` to the activated window, and the windows are told apart by title. If `bv`'s window gets no
   frames while `bx`'s has the focus (*Not known* 6), row 3 is tried once more with `bv`'s window activated and the
   setting clicked through WebDriver in `bx`'s page; whether that click works without the focus is not known either. BX
   4b and 5 are read with a one-off sampler written for the walk and kept in the record: each frame, the cursor line's
   and the bar's boxes and scrollTop. 4b's rule is the row's own: the end state decides, and a frame under the bar is
   triaged, not failed. The plan applies the same rule to BX 5, whose row gives none (Windows read no frame under the
   bar there). BX 5's click is made at a point, not through the driver's element click, which may scroll the line into
   view first (reasoned, not measured), and scrollTop is read just before it.

**For both groups (steps 5 and 6).**

- **A row passes** when the top row is the one expected and the pixels off equal the expected number exactly; the
  recorder's answer for each reload has no `err`, at least one frame of the diff's list, and no blank row, gap or
  overlap; the hook caught nothing, a console warning, an uncaught error or an unhandled promise rejection included.
  Where a row names another outcome (a staged hunk, a cleared selection, a closed dialog), that outcome as the row words
  it. A recorder answer that is `not started`, carries `err` or has no frame of the diff's list is not a reading: the
  step is driven again, and a reload still unread is recorded as not read, not as a pass. A blank frame at BV 7's change
  of file is not a reload (Windows saw one sample there on 2026-10-18): it is recorded and triaged, not failed. The app
  log is read at the end of each launch and must have no WARN or ERROR; the clipboard WARN at exit under Xvfb, accepted
  on 2026-12-22, is recorded and not counted. In BV's launch the hook and the log are also read before the clamp's
  reading (step 5): what either shows only after that belongs to the clamp's reading, which has no pass line, and fails
  no row of BV.
- **A key or an input the harness cannot send** (Space through `wd.mjs`, a drag) is first tried another way the guide
  gives (`xdotool`, `wd.mjs raw`). If `wd.mjs` itself has to change, the change is made here and reviewed; how it
  reaches the VM (its text into a scratch copy there, or a pushed branch, which needs the owner's word at that moment)
  is put to the owner then. A row that still cannot be driven is recorded as not reachable, with why; it is not a
  failure.
- **A row that fails** is run once more from a fresh start of the app. Both runs go into the record with their readings,
  and the failure goes to the owner at once, while the walk goes on with the next row. A row that failed once counts as
  failed for step 8, whatever the second run shows, until the owner rules. A row with a step not read or not reachable
  is not a pass.

7. **At the end on the VM:** the app, the drivers, openbox, Xvfb and the bus stopped, no process left; the checkout
   clean. What stays is listed in the record: this walk's fixtures and scratch home, and the things kept since
   2026-12-22, whose removal is then put to the owner.
8. **Records and texts.** The walk record, `docs/archive/walks/YYYY-MM-DD-bv-bx-linux-walk.md`, with the baseline, the
   worked-out numbers, the sampler and every row; no private path, user, host or session name goes into it. Then, each
   shown to the owner as exact text before it is applied: a dated Linux note on each walked row of BV and BX and on the
   two groups' set-up lines; the checklist's "7 lines of 20 px", which is Split's sum; the two rows of
   `docs/plans/open-items.md` §Q (the anchor's row moves to `docs/plans/open-items-done.md` only if every row of BV was
   walked and passed, the clamp was read, and the owner took its reading as closing it; if every row of BV passed and
   only the clamp is left, the row stays, with a dated note of the reading, or that it was not read, and the owner's
   word on it; the deferred rows' row loses Linux from its title only if every row of BX was walked and passed, and
   keeps macOS either way; if a row counts as failed (the rule above), or had a reload not read or a step not reachable,
   its group's backlog row stays as it is, with a dated note naming the rows that passed, failed, were not read and were
   not reachable, and on the anchor's row what the clamp's reading was); what the walk learned about the harness, in
   `docs/smoke/smoke-linux.md`; a pointer from the deferred rows' backlog row to the two Linux readings of a diff's
   horizontal scrollbar.
9. **Commit locally,** on the owner's word for it. The review loop's fixes are further commits.
10. **Change review loop** on the record, the texts and any change to `wd.mjs`, each pass read by a reader who did not
    write them; then **triage** with the owner, one item at a time, of every finding and every limit the walk left,
    among them: the walk drew under Xvfb only, so whether a real screen shows a reload differently is still not known
    (D2, *Not known* 5), which matters most if the anchor's row closes; and BV's set-up line says macOS is not walked,
    and once the anchor's row is closed no backlog row stands behind that.

## Not in this plan

- macOS. The deferred rows' backlog row keeps it.
- Any change to the diff viewer. A failure is recorded and put to the owner; a fix would be its own plan.
- The other diff-viewer groups not walked on Linux (the polish group BU, an accepted limit of its own).
- A real desktop session (D2). If the walk shows a blank, a gap, an overlap, or a scroll count other than the row's, it
  is put to the owner again.
- A diff with a horizontal scrollbar under the bar (*Not known* 3): no row of BV or BX has one.

## Review record

- **2026-12-24, drafted.** From the two backlog rows, the checklist groups BV and BX, the four Windows walk records, the
  guide for Linux walks and the walk record of 2026-12-22, gathered by a reader and checked here at the lines the plan
  rests on; and from one measurement, the diff between the kept build's commit and `main`.
- **2026-12-24, pass 1** (an independent reader on the main session's model): 1 must-fix, 11 should-fix, 9 notes. Worked
  in: the pass line took a recorder that threw or saw no frame for a clean reload; the backlog rows' fate was written
  for the all-pass case only; no row of BV reaches the clamp the anchor's row names (now D3); H was read once, where six
  rows are sums over it and it differs by view, bar, dialog, tab strip and launch; the hunk sum was Split's, copied from
  the checklist, and the row heights are fixed in the code, not unknown; three Linux scrollbar readings exist and the
  planned one could not answer the backlog's question; D1's count (ten rows, not nine), its cost and what B leaves open;
  D2 called unknown what the guide records (WebDriver on a live desktop); the hook and the recorder after every start
  and in every window; the frame samplers BX 4b to 7 used; the pass, input and failure rules for both groups; the
  fallbacks when the clone or openbox is gone; the commit before the review loop, as the workflow has it; terms. Taken
  as obvious and listed for the owner: fresh fixtures, since the kept `bx` is another fixture.
- **2026-12-24, pass 2** (another independent reader, the same model): 1 must-fix, 4 should-fix, 6 notes; D1 no finding.
  Worked in: D3's heights were wrong for that file (its last hunk is 124 px: 36 740 and 18 340, not 36 800 and 18 400)
  and the Windows reading it leaned on names no file or steps; D3 lacked what is known, the risk and a reason, and step
  8 could close the anchor's row on a clamp reading nobody had judged; no rule for a row not read, failed then passed,
  or partly not reachable; D2's option B did not say what is driven on the real desktop; BV 7's change of file can show
  a blank frame that is not a reload; smaller wordings (keys and activation, what the recorder counts, BX 5, the
  scrollbar statement marked reasoned, a second try for BX 3, terms).
- **2026-12-24, pass 3** (narrow, another independent reader, the same model): no must-fix, 3 should-fix, 3 notes; D1
  and D3's arithmetic no finding. Worked in: no step carried out D2 (B); D2's recommendation read as a third option and
  gave no reason; step 8's clauses on the clamp gave a wrong note in one case and none in another, and D3 (B) said "the
  clamp alone" whatever BV shows; "failed in either run" against "until the owner rules"; a step not reachable in step
  8's note; the rule for BX 5 is this plan's, not the row's.
- **2026-12-24, pass 4** (narrow, another independent reader, the same model): no must-fix, 2 should-fix, 6 notes, all
  on the options' branches. Worked in: D2 (B) named only a failure on the real desktop, not a reload not read or a build
  that does not draw there, which can keep the anchor's row open; step 8's note for the anchor's row left out the clamp
  when a row had failed or was left out; D3 depends on D1; the two conditional exclusions; when the clamp reading is
  shown; whether the VM's session is a Wayland one; terms. The next pass waits for the owner's rulings on D1 to D3, so
  that it reads the plan as ruled and not every branch.
- **2026-12-24, D1 ruled A** by the owner ("go rec A"): all 21 rows.
- **2026-12-24, D2 ruled A** by the owner ("ok w rec A"): Xvfb with openbox only.
- **2026-12-24, D3 ruled A** by the owner ("ok w rec A"): the added reading. The steps, step 8 and *Not in this plan*
  were then cut to the three rulings: the paragraph for D2 (B) and the conditions on D1 (B) and D3 (B) are gone; the
  decisions keep their full text, with the ruling at the end of each.
- **2026-12-24, pass 5** (the plan as ruled; another independent reader, the same model): no must-fix, 4 should-fix, 3
  notes; no leftover of a branch not ruled. Worked in: the limit D2 (A) leaves now goes to triage by name; the clamp
  reading is kept apart from BV 7's totals; step 2 asks which commit the VM's checkout is at, and says how the plan's
  steps reach the VM; the hook's pass line now covers warnings and uncaught errors, as the checklist's does; `bv` is
  built again before BX; terms. Taken as obvious and listed for the owner: after a failed row the walk goes on with the
  next one.
- **2026-12-24, pass 6** (narrow; another independent reader, the same model): no must-fix, 4 should-fix, 3 notes, most
  of them on the text pass 5 brought. Worked in, in the reader's own words: the hook also catches unhandled promise
  rejections, as BV's two Windows records name them; the log's rule says what belongs to the clamp's reading; a fetch of
  a commit not yet pushed needs a push and so the owner's word; the Terms go to the VM with the steps; `bx` is removed
  before it is copied again; the scripts run from the VM's checkout; "its checkout". Taken as obvious and listed for the
  owner: the hook is wider than the checklist's words.
- **2026-12-24, pass 7** (narrow; another independent reader, the same model): no findings; "Clean pass: yes. Ready for
  the owner's go: yes". It read the phrases changed after pass 6 against their sources, and its brief counted as a
  finding only what would make the walk fail, mislead the walker or the owner, or break a project rule. The review loop
  is closed; the plan waits for the owner's go.
- **2026-12-24, the owner's go** ("linux vm is free now", then "go"). Step 2's read-only question went to the VM, with
  the git blob ids of the six files of `docs/smoke/` the walk uses, so that its copies can be compared with `main`'s.
- **2026-12-24, step 2 answered, and the brief sent.** The VM's own readings: everything kept is there (the walk-tree
  clone at `a74d120c`, clean, with its release build; the fixtures; the scratch homes; openbox), nothing from an earlier
  walk is running, and five of the six files of `docs/smoke/` match `main`'s. Its checklist is an older one. Measured
  here: of the 15 hunks between its copy and `main`'s, none touches group BV or BX, so the rows it reads are the same
  and no file has to reach the VM; taken as obvious, listed for the owner. The brief went over as text: the Terms, steps
  3 to 7 with the rules for both groups, and D3's reading. The walk needs the owner's go at the VM.
- **2026-12-25, the walk** (steps 3 to 7, on the owner's go at the VM). All 21 rows were walked and the clamp was read.
  BV 1, 2, 3, 4, 4b, 4c, 5, 5b, 6 and 7 and BX 1 to 8 passed; BV 5c is not a pass. Record:
  `docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`, written from the VM's report by a writer who did not walk.
- **2026-12-25, three rulings by the owner on the walk's result.** BV 5c's pass 7 a counts as passed on its third run,
  and the first two runs stay in the record as a measuring fault (the key was sent before the recorder's first frame;
  reasoned). Shift+Tab from a clicked line: a fix only if it is quick, and otherwise a Linux finding with a backlog row.
  The clamp reading settles the clamp question.
- **2026-12-25, the Shift+Tab probe.** Read-only, on the walk's build and fixture, on the owner's go at the VM; nine
  probes, one of them not reachable, in the record. The focus is stuck only after a mouse press inside the line, until
  it next moves (reasoned from the cases run, under Xvfb only). Judged not quick: the repair that worked by script, blur
  then focus, would leave the region not holding the focus (`DiffViewer.tsx`, read, not run), and two side effects are
  unmeasured. Deferred: `docs/plans/open-items.md` §BQ.
- **2026-12-25, step 8, the texts,** each set shown to the owner as exact text and confirmed before it was applied: the
  Linux notes and set-up lines of BV and BX and the sum in the checklist; the recorder's `jumps` bullet in
  `smoke-cdp.md`; four bullets in `smoke-linux.md`; in `open-items.md` section BQ and the notes on the two rows of §Q.
- **2026-12-25, the change review, run before the commit of step 9,** each pass by a reader who wrote none of it. Pass
  1, the record and the first three sets against the VM's report: no must-fix, 1 should-fix, 5 notes. Pass 2: the
  record's new parts, no must-fix, 3 should-fix, 7 notes; the texts, no must-fix, 2 should-fix, 9 notes, among them that
  the probe's reading was stated as measured and that a Linux desktop with a real keyboard is not tried. The owner ruled
  BX 5's first run, whose clicks missed the line, a void attempt, and confirmed five corrected texts. Pass 3: the texts,
  no findings, "Clean pass: yes", on a brief that named what counts as a finding (false, wider than the sources, a
  contradiction, a misleading instruction, a broken reference, private data); the record, no must-fix, 2 should-fix, 4
  notes, then a narrow check of the seven corrected sentences, no findings, "Clean pass: yes". The loop is closed.
- **2026-12-25, taken as obvious and listed for the owner:** the record's corrections from the three passes (5, 9 and 7,
  the last set in the reader's own words), the first set checked against the VM's report first.
- **2026-12-25, triage,** 13 items, at the recommendation on the owner's word (one, the files left on the VM, had none
  and was taken as leave them, flagged in the summary), and confirmed from a summary with the exact texts. The scroll
  anchor's row of §Q is retitled to what remains (Xvfb only; not macOS). The deferred rows' row has its body and trigger
  brought up to date. The row on the diff viewer polish gets a pointer to §BQ, its trigger not taken as fired. Two older
  slips in the guides' cross-references are deferred as §BQ's second row. Accepted with no reopen trigger, one row in
  `open-items-done.md` §BQ: the probe's pane height of 611 against the walk's 643; the crash files not opened; the
  Windows note's sum left as written; four wordings a reader weighed and did not count (the closed row names three; the
  fourth is "the walk read none" in the deferred rows' note of §Q); seven unclear points of the VM's report; the
  observation with no box not walked; the files left on the VM. No action: a clean-up slip on the VM.
- **2026-12-25, the triage texts' check,** by a reader who wrote none of them: no must-fix, 1 should-fix, no notes. The
  four texts in `open-items.md` were sound; in the closed row of `open-items-done.md` a bare "§BQ" read as that file's
  own section. The reader's replacement went in word for word, on the owner's confirm, which closes the check.
- **2026-12-31, a last reading before the push,** by a reader who had written none of it, of this plan's status line and
  its entries of 2026-12-25: no must-fix, 2 should-fix, 3 notes here. Put right in the reader's words: the commit was
  made; four wordings were weighed, not three; one triage item had no recommendation; one probe was not reachable; only
  the first set of record corrections is logged as checked against the VM's report.
