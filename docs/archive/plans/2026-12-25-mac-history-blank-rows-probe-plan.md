# Plan: a measured probe of blank History rows during fast trackpad coasts on macOS

_Drafted 2026-12-25 against `main` `cb50f82b`. Status: **not executed. Closed by the owner's ruling of 2026-12-30, after
the look by eye of D1: the limit is accepted and the probe dropped (the review record, below). The review loop stopped
after pass 1, and D2 to D6 were never ruled; the steps were not run past the first.**_

## Goal

On the owner's Mac, the rows of the History grid are blank for a moment during a very fast trackpad coast, and fill in
when the scroll slows or stops. The owner has twice called it acceptable. The backlog row for it
(`docs/plans/open-items.md` §BF, *macOS: History rows are blank for a moment during very fast trackpad coasts*) carries
a to-do the owner ruled on 2026-12-05 and kept on 2026-12-22: a measured probe on the Mac, on two builds, one with each
`virtual-core`. Nothing has been measured there yet: every reading on the Mac is by eye.

This plan finds out, on the Mac, what is blank during a coast and for how long, tells apart the causes it can, and
compares versions of the library. It changes no behaviour of the app and fixes nothing. Its result is a record and a
dated note on the row, for the owner to judge.

## Terms

- **A coast:** what a trackpad sends after the fingers lift, a run of wheel events that dies away. The page cannot tell
  fingers on the pad from the coast after them, so a probe's log has **wheel runs:** wheel events less than 200 ms apart
  (the rule of `docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`). One wheel run can hold several swipes.
- **A page:** the grid asks the Rust side for commits 500 at a time (`src/store/repoStore.ts:12`).
- **A skeleton row:** a row whose page has not arrived. It is on screen with a faint dash for its subject and an empty
  graph, author, date and hash (`src/screens/RepoWindow/RevisionGrid/GridRow.tsx:72-97`).
- **Overscan:** the grid keeps 20 rows mounted above and below the view (`RevisionGrid.tsx:26`, `:71`). A row is 26 px.
- **The scroll hold:** from `virtual-core` 3.19.16 on, in WebKit only, scroll corrections wait until 150 ms after the
  last wheel event (`docs/archive/plans/2026-12-04-deps-54-55-plan.md:111-113`).
- **The probe:** code in a scratch build only. No build of the app that is shipped or walked for a release carries it.
  The Mac has no way to read the page from outside (no WebDriver for its webview).

## What is known

Read on 2026-12-25 in the files named, unless said.

- **"Blank" can be four different things,** and the readings so far do not tell them apart.
- **(a) Rows with no data yet:** skeleton rows. The grid asks for a page when the rows it has mounted reach into it: 20
    rows ahead going up and 40 going down, about 520 and 1,040 px, with no regard to speed (`RevisionGrid.tsx:73-82`); a
    page is 13,000 px. A scroll that covers that lead before the page comes back shows skeleton rows. The request starts
    from the library's list of mounted rows, so the library's timing can move it a little; the rest is the app's own
    paging.
- **(b) No row where the view is:** the list of mounted rows has not caught up with the scroll position. This is the
    library's part (reasoned). The rows have a fixed height and nothing measures them (`RevisionGrid.tsx:67-72`), so
    what usually triggers the scroll hold is probably absent (the 2026-12-04 plan's own reasoning), and no difference
    between versions is the likely result.
- **(c) The engine ahead of the page:** WebKit scrolls what is already painted without waiting for the page, so the view
    can show an area the page has not drawn yet. The page's own frame callback cannot see this. Reasoned from how WebKit
    scrolls; not read in its source.
- **(d) A row with its text but no graph yet:** each row's graph is drawn on a canvas of its own after the row mounts
    (`GraphCell.tsx:72-84`). On one straight line of commits this is at its smallest.
- **Skeleton rows show only on the first visit.** Once a page has arrived its rows keep their data until the repository
  is closed or opened again (`repoStore.ts:392`, `:429`; a walk restart clears the list of loaded pages but not the
  rows, `:169-172`, `:509`). So a coast back over rows already seen cannot show (a). Blank rows on the way back are (b),
  (c) or (d).
- **What has been measured cannot see (a), (c) or (d).** `docs/smoke/recorder.js` calls a frame blank when no row
  intersects the view, and a gap when part of it is uncovered (`recorder.js:29-48`); a skeleton row is a row to it. The
  Linux measurement of 2026-12-22 used a recorder limited to the grid (the record does not name the file) that counted
  blank, gap, overlap and short frames, on about 1,500 commits, three pages, and found none
  (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *After the walks*, check 1).
- **The owner's words:** "the drawing of the commits were delayed while scrolling really really fast but they appear
  when slowed down or coming to a stop", on 100,000 commits; the row adds that it was the same on a build from before
  the library changed. On 2026-12-22, of a build with 3.19.17 against one with 3.21.1: "not sure if placebo but this one
  seems to render faster". Whether the blank rows showed a dash or bare background, and whether they came on the way
  back too, is not recorded.
- **The library's versions.** `main` has `@tanstack/react-virtual` 3.15.1, which depends on exactly `virtual-core`
  3.21.1 (`package-lock.json:522-528`); `package.json` asks for `^3.15.1`. The earlier pairs in this repository's
  history: 3.14.26 with 3.19.11 (before #55, `de0d81e4`), 3.14.31 with 3.19.16 (#55, the scroll hold), 3.14.32 with
  3.19.17 (#56). An older build therefore changes the React adapter along with `virtual-core`.
- **The base.** `origin/main` is `366bcc86`; `main` is six commits ahead, unpushed. The two differ in `docs/`,
  `.claude/` and `CLAUDE.md` only: `src/`, `src-tauri/`, `crates/` and the two package files are the same
  (`git diff --stat`, 2026-12-25). So a clone of `origin/main` has today's app.
- **How the Mac was probed before.** On 2026-12-02 a scratch clone carried `src/probe.ts` and a `probe_log` command
  writing to stderr, in a build with the identifier ending in `.smoke`
  (`docs/archive/walks/2026-12-02-group-cc-macos-walk.md`, *Setup*). Its raw log is what let two wrong counts be
  corrected afterwards (`2026-12-02-select-trackpad-coast-walk.md:115-116`, `:201-203`). The patch was kept on the Mac
  and has not been checked against `main` since.
- **Wheel events by hand.** On 2026-12-02, after a key pressed in mid-coast, 48 to 426 more wheel events came, about 8
  ms apart, and the coast ended 0.6 to 2.2 s after the key; a new swipe once began 382 ms after the last event of the
  one before (`2026-12-02-select-trackpad-coast-walk.md:119-125`). The Mac's session can post wheel steps itself (it
  used 2 steps of 20 px); whether it can post a run that WebKit treats as a coast is not known.
- **Earlier builds on the Mac.** 2026-12-05: debug builds, an isolated home, the window at 1280 × 800, where the blank
  rows were first seen (`docs/archive/walks/2026-12-05-deps-54-55-walk.md:86-97`). 2026-12-22: release app bundles with
  the `.smoke` identifier, after a check that the real home held nothing under that identifier; about three minutes a
  build.
- **The Mac is the owner's own machine.** A walk takes its screen; its session asks the owner before each walk; the
  screen must be unlocked; a guard there refuses git worktrees in scratch folders, so each build is a plain clone.

## Not known

1. Which of (a), (b), (c) and (d) the owner sees, and in what share.
2. Whether a newer `virtual-core` shows more of it than an older one: the row's question, and the owner's impression of
   2026-12-22.
3. Whether today's app code builds and passes its tests against the older pairs of the library. If not, an older build
   has to be an older commit of the app, which changes more than the library.
4. How much the probe itself slows a frame.
5. Whether the Mac can make a repeatable coast by script.

## Decisions, open

**D1. A look by eye before anything is built.**

- **A. Yes.** The owner opens a large repository in the app already on the Mac, coasts fast downward into rows not seen
  yet, then fast back up over the same rows, and says two things: whether a blank row shows a faint dash or nothing at
  all, and whether rows are blank on the way back too. A minute of the owner's time. Dashes on the way down and none on
  the way back means (a), the app's own paging: then the library comparison answers little, and the plan is cut to match
  before any build. Blank on the way back means the probe is needed as planned.
- **B. No:** build the probe and measure, as the to-do says.
- **Recommendation: A.** It costs a minute and can save two builds, a review and a sitting at the Mac. It is by eye, so
  it decides only what to build, and settles nothing in the row.
- **Ruled A by the owner, 2026-12-25.** The look waits until the owner is free.

**D2. What the probe reads.**

- **A. The page's own readings, per frame:** the rows in view, the skeleton rows among them, the part of the view no row
  covers, the frame's length, the frames in which the view had moved outside what was mounted the frame before (a lower
  bound for (c)), and when each page was asked for and arrived. Tells (a) from (b) exactly; cannot see (c) or (d)
  directly.
- **B. A, and a screen recording of the coasts, kept unread.** It is read only if the probe sees nothing where the eye
  sees blank rows. No tool is needed now, and it saves a second sitting.
- **C. A, and the recording read frame by frame.** Sees what the eye sees. Costs a tool to read the frames, which does
  not exist, and its own check that it counts right.
- **Recommendation: B.**

**D3. Which builds.**

- **A. Two builds of today's app, differing only in the library:** as it is (3.15.1 with `virtual-core` 3.21.1), and
  pinned to 3.14.26 with 3.19.11, from before the scroll hold. The row's question. It does not test the impression of
  2026-12-22, which was between 3.19.17 and 3.21.1, both with the hold.
- **B. Three builds:** A's two and 3.14.32 with 3.19.17. Tests both. Half as much again of the owner's time at the
  trackpad.
- **C. Today's app and the commit before #55.** Always builds; differs in everything merged since 2026-12-06, so a
  difference could not be put on the library.
- **D. Today's app alone first,** and more builds only if the probe finds (b), or (a) in a share that could depend on
  the library. The least of the owner's time if the cause is the paging; a second sitting if it is not.
- **Recommendation: A,** if the older pair passes the gates (step 2), and D if it does not. The owner's ruling asked for
  both builds.

**D4. Who makes the coasts.**

- **A. The owner's hand,** the builds in turn and unnamed, so that the owner does not know which is which. Real coasts;
  they differ from run to run, so the probe reports each wheel run's own speed with its readings.
- **B. A scripted wheel run only.** Repeatable; whether WebKit treats it as a coast is not known, and it is not what the
  owner saw.
- **C. A, and a scripted run as well** if the Mac's session can make one.
- **Recommendation: A.** Each launch starts at the top: five fast coasts down into rows not seen yet, then five back up.
  Two launches of each build, in the order first, second, second, first.

**D5. Release or debug builds.**

- **A. Release,** what users run and what 2026-12-22 walked.
- **B. Debug,** where the blank rows were first seen. Its Rust side answers a page more slowly, which makes (a) larger
  than users see (reasoned).
- **C. Both.** Twice the builds and the coasts.
- **Recommendation: A.**

**D6. Where the probe is kept.**

- **A. In the repository, as a patch under `docs/smoke/fixtures/`,** committed on the owner's word and reviewed before
  it is used. The next probe on the Mac starts from it. No build of the app reads that folder.
- **B. In scratch only,** kept on the Mac afterwards, as in December. No review of it here before its readings are
  relied on.
- **Recommendation: A.**

**Taken in the steps, for the owner to overturn:** the window is zoomed to the screen, as on 2026-12-22, and its size is
read back; the builds are app bundles with the `.smoke` identifier, after a check that the real home holds nothing under
it; the probe has a dry run on the Linux VM before the Mac is asked for anything.

## Steps

Written for D1 (A) answered "blank on the way back too", and D2 to D6 as recommended. Each ruling cuts them.

1. **The look by eye** (D1), and the plan cut to its answer, with another review pass.
2. **The probe, written here** as a patch on `origin/main` `366bcc86`, after a check that the app's code there equals
   `main`'s. A module the scratch build loads, one command that appends lines to a file beside the app's own log, and
   one added line where a page is asked for (`repoStore.ts:277`), since nothing outside that file can see a request go
   out. That one line is in the code being measured, and the record says so.
- **Per frame, while a wheel run lasts and until no skeleton row is in view and no page is on its way:** the time,
     `scrollTop`, the first and last mounted row (`aria-rowindex`), the skeleton rows in view (rows the store has no
     data for), the pixels of the view no row covers (from `scrollTop`, the view's height and the mounted rows; no
     layout is read per row).
- **Per wheel event:** the time and its delta, on a passive listener, so that the probe does not move WebKit's wheel
     handling onto the page's thread (reasoned).
- **Per page:** when it was asked for and when its rows arrived. **Per run of the probe:** a start line with the walk's
     state (complete or not, the total), any restart of the walk, the frame callback's rate.
- **Everything is kept raw in memory and written when the probe is stopped,** by a key the app does not use. The
     summaries of step 9 are worked out from the raw file afterwards, so a wrong count can be put right from it.
3. **Gates here, on each pair of the library** (D3): `tsc`, the unit tests and a release build, with the patch applied
   in a scratch copy. An older pair is a second patch, of `package.json` and the lock, so that the Mac runs `npm ci` and
   nothing else. This answers *Not known* 3.
4. **The patch committed locally,** on the owner's word, and **reviewed** by a reader who did not write it, until a pass
   finds nothing: before it is used anywhere.
5. **A dry run on the Linux VM,** on the owner's go there: the patched build, 100,000 commits from
   `docs/smoke/fixtures/perf-repo.mjs`, a scripted wheel run. It checks that the file comes out and adds up, and reads
   the probe's cost: the same run with the per-frame part on and off, the frame lengths compared (*Not known* 4). It is
   no reading of the Mac.
6. **The brief to the Mac's session,** as text: the Terms, the patches with their hashes to check after applying, steps
   7 to 10. The session asks the owner at the Mac before it starts.
7. **Builds and fixture on the Mac.** One plain clone per build, at `366bcc86` with the patch; release app bundles with
   the `.smoke` identifier and the updater files off, after a check that the real home holds nothing under that
   identifier; 100,000 commits from `perf-repo.mjs`; the window zoomed, its size read back. The record states the power
   source, the display's rate and the frame callback's rate.
8. **The coasts** (D4). Each launch: open the repository, wait until the probe's file shows the walk complete, start the
   probe, the coasts down, the coasts up, stop the probe, quit. A screen recording runs through each launch (D2). After
   each launch, before any number is shown, the owner's own words: what was blank, dash or bare, on the way down, on the
   way back.
9. **What is reported,** per wheel run, per direction and per build: the wheel events, how long the run lasted and its
   top speed; whether it entered pages not yet loaded; frames in all; frames with a skeleton row in view, the most in
   one frame, and the longest time one stayed in view; frames with an uncovered part of the view, and the most pixels;
   frames in which the view had left what was mounted the frame before; frame lengths (median, 95th percentile,
   longest); pages asked for and how long each took. Then the app log's WARN and ERROR count.
10. **Cleanup on the Mac,** on the owner's word there: the clones, the builds, the fixture, the probe's files, the
    recordings and the `.smoke` identifier's folders.
11. **Record and texts.** A walk record, `docs/archive/walks/YYYY-MM-DD-mac-history-blank-rows-probe.md`, with every
    reading and no private path, user, host or session name. A dated note on the row of §BF, shown to the owner as exact
    text first. Committed on the owner's word; then the change review loop on the record and the note, each pass by a
    reader who did not write them; then triage with the owner.

## What the result can and cannot say

- There is no pass line: this is a measurement. Skeleton rows in view during a coast show that (a) happens, and an
  uncovered view that (b) does. Neither rules out (c) or (d), and the probe cannot give their share: only the recording
  can.
- Two builds differ in every change of the library between their versions, and in the React adapter. A difference is the
  library's, not the scroll hold's alone.
- Coasts by hand differ, so builds are compared wheel run by wheel run at like speeds, and a small difference is not a
  finding. What counts as small is said in the record, from the spread between runs of the same build.
- The fixture is one straight line of commits, so its graph is as cheap to draw as a graph gets: (d) is at its smallest.
- One Mac, one trackpad, one repository.

## Not in this plan

- Any fix: more overscan, asking for pages further ahead of a fast scroll, a different skeleton row. If a cause shows, a
  fix is its own plan.
- The file lists and the diff, which the row does not name; Linux and Windows trackpads.
- A tool to read a screen recording frame by frame, unless D2 is ruled C.

## Review record

- **2026-12-25:** drafted on the owner's word to start planning. Found while reading the code for it: the grid's
  skeleton rows, which make the app's own paging a candidate cause beside the library.
- **2026-12-25, pass 1** (an independent reader, the same model): 1 must-fix, 13 should-fix, 6 notes. It confirmed the
  skeleton row, the paging, the versions and what the recorder counts. Worked in: the clones cannot be made at a commit
  that is not pushed, so the base is `origin/main`, whose app code equals `main`'s (measured); skeleton rows show only
  on a first visit, which makes the way back a test of its own; the paging's lead of 20 and 40 rows, and that the
  request starts from the library's list; the scroll hold waits on wheel events, and its usual trigger is probably
  absent here; the Linux record does not name its recorder; the wheel counts of 2026-12-02 were after a key, and in the
  other record; a fourth kind of blank, the graph's canvas; the probe's sources named, a passive wheel listener, the raw
  readings kept and written at the stop; an older build changes the React adapter too; the 2026-12-22 impression was
  between two versions that both have the hold; the probe is reviewed before it is used, not after; release or debug,
  where the probe is kept, the window, the launch form and the dry run are decisions or listed choices; finding (a) or
  (b) does not rule out (c). Added by the writer on the same reading: D1, a look by eye first.
- **2026-12-25, D1 ruled A** by the owner: a look by eye first, when the owner is free. Nothing is built before it, and
  D2 to D6 wait for its answer.
- **2026-12-30, the look by eye** (D1 (A)), on the owner's Mac, set up by its session on the owner's go there: a plain
  clone of `origin/main` `366bcc86`, a release app bundle with the `.smoke` identifier (`virtual-core` 3.21.1, built in
  188 s), 100,000 commits from `perf-repo.mjs`, the window zoomed to 1512 × 948. The session did not scroll the grid.
  The backend's walk was complete 1.3 s after the repository opened (the app log); whether every page had reached the
  page was not readable. The owner coasted down into rows not seen and back up, and said: "there seems to be no blank
  lines. I think the blank space (at the top and bottom) I'm seeing is from the scrolling pane \"intertia pull\"?"; no
  blank lines and no faint dash "both ways"; the blank space "not at the very top or bottom" of the list; and confirmed
  the session's wording: while coasting in the middle of the list, a band of empty background shows at the top or bottom
  edge of the pane, on the side the rows move in from, and then fills in. Nothing else was reported. So, by eye: no
  skeleton rows, which leaves (a) out; what is seen is at the pane's leading edge and fits (b) or (c), which the eye
  does not tell apart. A screen recording, capped at five minutes from just after the launch, was made on the owner's
  yes, and was kept on the Mac unread, in a folder a restart may clear, until the ruling below. The clone, the build,
  the fixture and the `.smoke` folders were deleted on the owner's word; app log 0 WARN, 0 ERROR.
- **2026-12-30, the owner's ruling:** stop here. What was seen does not bother the owner, as said before; the measured
  probe is dropped and the limit accepted. The row of §BF is replaced by a row among the accepted limits
  (`docs/plans/open-items.md` §Q, *macOS: a band of bare background at the pane's edge during very fast trackpad coasts
  in History*), its text shown to the owner first. The recording was deleted on the Mac, and nothing of the look is left
  there (its session's report).
- **2026-12-30, the row's check,** by a reader who did not write it: no must-fix, 2 should-fix, 2 notes. The row had the
  band seen on three dates, where only the look of 2026-12-30 told its form; §BF kept no pointer to the row that left
  it; "by eye" and the Linux measurement's limit were missing. The reader's four replacements went in word for word, on
  the owner's confirm, which closes the check.
- **2026-12-31, a last reading before the push** of this plan's status line and its entries of 2026-12-30: one note, on
  the recording's length, put right above.
