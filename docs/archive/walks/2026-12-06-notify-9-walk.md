# `notify` 9.0.0 with `notify-debouncer-full` 0.8.0 — walks, 2026-12-06

The walks of `docs/archive/plans/2026-12-06-notify-9-plan.md`, its step 5, with step 4's CI before them. The plan lifts
the hold on the `notify` crate, which was kept at 8.2.0 because 8.2.1 and 8.2.2 on Linux walk every watched path once
for each deleted watched directory. With the lift the app's file watcher (`crates/git-core/src/watch.rs`) moves from
`notify` 8.2.0 with `notify-debouncer-full` 0.7.0 to 9.0.0 with 0.8.0. The measurement that came first is
`docs/archive/walks/2026-12-06-notify-9-measurement.md`. Everything here ran on one walk tree, the branch `notify-9` at
`1ee49651a774ba175db88180a41f2a85c0a7f640`: one commit, the port (the manifest, three places in `watch.rs`, `Cargo.lock`
and `dependabot.yml`). The baseline is its parent, `a400542afa3c719daa9392e4c83b74164044e955`, which is where `main`
stood locally; the two trees differ by the port alone. It was walked on a Linux VM, on a Windows VM and on the owner's
Mac, all of them release builds, all on 2026-12-06. Times are UTC. Each figure is the account of the machine that read
it, passed on as text; no figure was run again to check it, apart from the Linux follow-up below.

What the walks found, worst first:

- **The Mac: the limit of 21 watched repositories was not reached.** With 25 repositories open, 25 watchers started and
  none was refused, on both trees. Measured on this Mac (macOS 26.7.1), with the app started from a shell whose soft
  limit of open files was set to 256, the value `launchctl limit maxfiles` gives there (no start from the Finder was
  made): the system raises that limit to 2560 when the first FSEvents stream is set up. `notify` 9.0.0 reads the limit
  again at every watch (read from its code, not measured), so by that reading the limit is 213 watched roots, not 21:
  one root for an ordinary repository and three for a linked worktree, its folder, its own git directory and the shared
  one (read from `watch.rs`, not counted in a run). No run reached it. The premise of the plan's decision D2 does not
  hold as written: D2 was ruled for a limit of 21 as this row would confirm it, and the plan sends any other result of
  the row to the owner in step 6.
- **Windows and the Mac: a repository whose folder goes away gets no refresh for it,** on the walk tree as on the
  baseline, so this is not new with the port. The window keeps showing the repository as it was, "Clean", with no log
  line. The refresh the plan read from 9.0.0's code (D4, the fourth change) was not seen. Why is not established. One
  count differs between the trees: on the Mac the rename back gave 2 `git status` runs on the walk tree and 1 on the
  baseline, with nothing changed on screen.
- **Windows: the burst of 50 000 files brought no rescan.** No refresh and no log line, on either tree. The full
  refreshes the plan read from 9.0.0's code (D4, the second change) were not seen. The burst took longer to write on the
  walk tree, 20.8 s against 15.5 s, one run on each; why was not looked into.
- **Linux: some bursts of changes give two refreshes about 60 ms apart where the baseline gives one.** Seen three times,
  on the walk tree only: a `git worktree add` and two fetches. Two of the three had a baseline run beside them, which
  gave one refresh; the third had none. Four later fetches and three commits gave one refresh on both trees. The plan
  left open whether a change in a linked worktree would arrive more than once, for row d to count; it did not predict
  this for a fetch.
- **Linux and the Mac: a worktree locked and unlocked at once gives one refresh where the baseline gives none** (D4, the
  first change; inside the row's pass line). On Windows it gives one on both trees.
- **The Mac: the walk tree holds more open files by `lsof`'s count,** 124 lines against 67 with the same five tabs open
  (`lsof` lists more than descriptors; the difference is not explained). Both stayed flat over 30 rounds of open and
  close.
- **Linux: one timing that could not be accounted for,** History showing a fetched commit before the stamp taken ahead
  of the fetch. It did not happen again in 16 runs.
- **The case the hold was about, a mass delete, is no worse anywhere inside the app:** after a delete of 10 000
  directories the next edit shows as fast as on the baseline on Linux and on Windows, and on the Mac the first
  `git status` run came 0.40 s after the edit on both trees. The app's CPU time was read on Linux alone, one run on each
  tree: 0.13 s where the baseline used 0.57 s.
- **One more refresh on the walk tree in three other places,** each of them bounded. Linux, opening a repository with a
  directory the app cannot read: two refreshes against one, where the baseline has no watcher at all (the gain the plan
  predicted). The Mac, opening five repositories: one more `refs read` line, six against five, in one run. Windows with
  `core.fsmonitor` on, opening three repositories: five refreshes against four, in one run.
- Every row met its own pass line but two: row j, which did not reach the limit it tests, and row i on the Mac, which
  cannot be settled (the thread count ended 4 higher on both trees and no later reading was taken). Row h passed with no
  rescan seen and row m with no refresh seen.

The triage of these is below. Nothing was ruled "fix it".

Terms used below. The row letters (a to m) are the plan's, from its step 5; each row here starts with what it checks.
"Walk tree" is the port and "baseline" its parent. A pair of counts "2/1" is the number of `git status` runs the app
made and the number of `refs read` lines in its log; "2/1 | 1/1" gives the walk tree and then the baseline. The
`git status` runs are counted as `built-in: git status` lines in a `GIT_TRACE` file; `refs read`, `watch error`,
`watcher started` and `watcher unavailable` are lines in the app's log. A rescan is the watcher's word that events were
lost and everything must be read again; the app answers one with a full refresh, the status and the refs. A `refs read`
line is the app loading the branches, the tags and `HEAD` again. A watched root is one folder handed to the watcher. The
debouncer is the part of the watcher that holds events back for 250 ms and hands them on in batches. FSEvents is macOS's
service for file changes. `core.fsmonitor` is git's setting for its own file-watching daemon, which `git status` then
asks for changes. CDP is the Chrome DevTools Protocol, through which the Windows walk drives the app's WebView. D1 to D4
are the plan's decisions.

## CI on the branch

- The branch was pushed on the owner's word and CI dispatched by the owner: run 47648939271 on `1ee49651`, success.
- `check / ubuntu-22.04`: Format, Clippy, Test, Frontend tests and Frontend build, each success.
- `check / macos-latest` and `check / windows-latest`: Clippy, Test, Frontend tests and Frontend build, each success.
  Format runs on the Linux runner only.
- The local gates on Windows before the push: `cargo fmt --all --check` exit 0,
  `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0, `cargo test --workspace --locked` 430 passed
  and 0 failed.

## The Linux VM

Rows a to g, i and l. All nine pass.

- **Build:** `rustc 1.99.0`, node 24.21.0. `CARGO_BUILD_JOBS=2 npx tauri build --no-bundle --config
  '{"identifier":"dev.topher.t4gitui.smoke"}'`, the release profile, for both trees in one checkout: the baseline first
  (7 min 51 s), then the walk tree (3 min 25 s), each binary copied out. `npm ci` was not run: the lock file is the same
  as at the last install and the port touches no frontend file.
- **Harness:** Xvfb with openbox, the app driven through `tauri-driver` and WebKitWebDriver (`docs/smoke/wd.mjs`). Each
  build had its own scratch home folder, trace file and app log. The builds ran one at a time.
- **Times** come from a 25 ms poll in the page that stamps when the condition first holds, less the shell's stamp of the
  change. The two clocks agreed within about 10 ms (measured by the VM).
- **Fixtures,** one set for each build under `/tmp`: a repository with tracked files, an ignored directory, a branch
  that adds one directory and removes another, and a bare origin; a second clone that pushes; a repository for row l.
  The linked worktrees were under `/tmp/claude`, a place that session's own hook allows for `git worktree add`.

The rows:

- **a. An outside edit shows within about a second.** Walk tree only. The Commit badge and the file in the Unstaged list
  after 399 ms. 1/0.
- **b. A commit, a new branch and a fetch from a terminal refresh without a key.** Walk tree only. The commit in History
  after 382 ms, 1/1. The branch in the sidebar after 295 ms, 1/1. The fetch: History showed the commit, 2/2, the two
  `refs read` lines 63 ms apart. In this run History showed the commit about 125 ms before the shell's stamp taken just
  before the fetch, and both refreshes are before that stamp too. File times on the VM lag its clock by 0.5 to 0.8 s
  (measured there), so the times of the fetch's own files settle nothing. The follow-up below repeats the fetch.
- **c. Renames and a branch switch.** The same on both trees in all three cases. A plain rename: two changes, the old
  name deleted and the new one untracked. `git mv` of a directory: its two files as staged renames. A switch to the
  branch that adds one directory and removes another, 1/1 on both, then an edit inside the new directory: shown after
  390 ms (baseline 397 ms).
- **d. A linked worktree.** `git worktree add` from a terminal: the row appears on both; 2/2 | 1/1, the walk tree's two
  refreshes 60 ms apart. The linked worktree opened in its own tab: one `watcher started` line, 1/1 on both. A commit in
  it from a terminal, the change the row counts: shown after 372 ms, 1/1 | 366 ms, 1/1.
- **e. 2 000 files written into an ignored directory.** Walk tree only. 0/0 over 12 s. Not asked: creating the ignored
  directory itself, just before, gave 1/0.
- **f. No loop.** Two attempts. First with the linked worktree's tab active and the edit made in the repository behind
  it: the edit 0/0 over 60 s on both, since a background tab gets no refresh on either tree; `git worktree lock` and
  `unlock` at once: 1/1 and then nothing for 60 s | 0/0. Then with the repository's tab active (making it active gave
  2/1 on both): the edit 1/0 and then nothing for 60 s, on both; the lock pair again 1/1 and then nothing for 60 s |
  0/0. The fsmonitor part is not Linux's.
- **g. The hold's case inside the app.** An ignored tree of 10 002 directories, built before launch by the tree builder
  of November's measurement (`docs/archive/walks/2026-11-11-notify-8.2.2-measurement.md`), `rm -rf` of it, then an edit
  to a tracked file.

| | Walk tree | Baseline |
|---|---|---|
| Watcher set up in | 84.9 ms | 164.2 ms |
| `rm -rf` | 140 ms | 155 ms |
| Edit shown after | 449 ms | 462 ms |
| App log lines gained | 2 | 4 |
| `git status` runs, during and 30 s after | 1 | 2 |
| `refs read` lines | 0 | 1 |
| App CPU, from before the `rm` to 30 s after the edit showed | 0.13 s | 0.57 s |
| Threads before and after | 46, 44 | 46, 44 |

- The CPU time is the process's user and system time from `/proc`. `ps` gave 0 s before and after on the walk tree, 0 s
  and 1 s on the baseline.
- The baseline's two extra log lines are a `refs read` and the read of the linked worktrees that follows it. The walk
  tree had no such refresh.
- **i. Open and close 30 times.** Threads (`ls /proc/<pid>/task | wc -l`) before, after, and 10 s later: 48, 48, 46 |
  48, 49, 46. `watcher started` 30 on each. No `watch error` line from these rounds.
- **l. A directory the app cannot read** (`mkdir -m 000`). `git status` in a terminal there: exit 0 with a warning that
  it could not open the directory. Walk tree: `watcher started`, one `watch error` warning naming the directory
  ("Permission denied (os error 13)"), 2/2 at open, 0/0 over 60 s; a second such directory made with the repository
  open: one more `watch error`, 2/1, then nothing for 60 s; no line repeated. Baseline: "watcher unavailable; manual
  refresh only" with the same error, 1/1 at open, 0/0 after, and nothing for the second directory. Both status bars read
  "main · Clean".

### The follow-up on row b's fetch

Asked after the report, because the fetch's 2/2 had no baseline beside it and row d's `git worktree add` had shown the
same pair of refreshes. On each of the two kept binaries, with a new fixture: five times a commit pushed to the origin
from the other clone and then `git fetch -q origin` from a terminal, then three times `git commit -q --allow-empty`. The
fixture's set-up had already pushed one commit, so the first fetch on each tree was the repository's first and brought
two commits; the later ones brought one. "Shown" is how long after the command returned History showed the commit.

| Run | Walk tree: counts | Walk tree: shown | Baseline: counts | Baseline: shown |
|---|---|---|---|---|
| Fetch 1 | 2/2 | 277 ms | 1/1 | 322 ms |
| Fetch 2 | 1/1 | 340 ms | 1/1 | 328 ms |
| Fetch 3 | 1/1 | 352 ms | 1/1 | 334 ms |
| Fetch 4 | 1/1 | 353 ms | 1/1 | 357 ms |
| Fetch 5 | 1/1 | 349 ms | 1/1 | 319 ms |
| Commit 1 | 1/1 | 298 ms | 1/1 | 354 ms |
| Commit 2 | 1/1 | 285 ms | 1/1 | 324 ms |
| Commit 3 | 1/1 | 286 ms | 1/1 | 333 ms |

- The walk tree's first fetch: `refs read` at 13:15:36.106 and 13:15:36.166, 60 ms apart.
- In all 16 runs History showed the commit after the command had returned. Row b's early reading did not happen again.
- All exit codes 0; no `watch error` line on either tree.

## The Windows VM

Rows a to i and m. All ten pass their pass lines; in h no rescan was seen, and in m no refresh.

- **Build:** `rustc 1.99.0`, Git for Windows 2.56.0, Windows 11, WebView2. `npx tauri build --no-bundle`, the release
  profile, `CARGO_BUILD_JOBS=1`: the walk tree 4 min 44 s, the baseline 4 min 52 s. A first try, with the build in the
  background, was killed when the VM ran low on memory; that is not a build error. The builds were run again in the
  foreground on the owner's word there.
- **Harness:** the app driven over CDP (`docs/smoke/cdp.mjs`), started by `smoke-launch.ps1` with `GIT_TRACE` set. The
  store folder was backed up before the first launch and put back after.
- **Fixtures,** under `C:\tmp`: a bare origin; a clone with tracked files, three ignored directories, a branch that adds
  one directory and removes another; a clone that pushes; a clone with `core.fsmonitor` on; clones for rows i and m.

The rows:

- **a. An outside edit shows within about a second.** Walk tree only. After 481, 435 and 443 ms in three runs; the
  reverts gone after 533, 478 and 531 ms.
- **b. A commit, a new branch and a fetch from a terminal refresh without a key.** Walk tree only. The commit in History
  after 414 ms, the branch in the sidebar after 343 ms, the fetched commit after 513 ms. 3/3 for the three together.
- **c. Renames and a branch switch.** Walk tree only: the baseline was not run for this row. A plain rename: the old
  name deleted and the new one untracked, after 501 ms. `git mv` of a directory: its two files as staged renames, after
  484 ms. The switch: the header names the branch after 409 ms; then an edit inside the new directory, shown after 438
  ms.
- **d. A linked worktree.** `git worktree add`: the row in the sidebar after 404 | 422 ms; 3/3 | 3/3. With the linked
  worktree in its own tab, an edit and then a commit in it from a terminal: the commit shown after 472 | 446 ms; 2/1 |
  2/1, one `git status` run for the edit and one for the commit, the `refs read` for the linked worktree's tab alone.
- **e. 2 000 files written into an ignored directory** (1.3 s). Walk tree only. 0/0 and no log line over 15 s.
- **f. No loop.** One outside edit in the linked worktree: 1/0 | 1/0 over 60 s. `git worktree lock` and `unlock` at
  once: 1/1 | 1/1 within 0.1 s, then nothing for 60 s. So here the pair causes one refresh on the baseline too. With
  `core.fsmonitor` on, one run on each tree: opening three repositories gave 5/5 | 4/4, all within 0.4 s of launch; the
  idle minute after gave 0/0 on both.
- **g. The hold's case inside the app.** 10 000 directories (100 directories of 100 each) in an ignored directory,
  deleted with `Remove-Item -Recurse -Force` (3.8 | 3.7 s), then an edit to a tracked file: shown after 442 | 436 ms.
  Over about 24 s: 2/0 | 2/0, one `git status` run during the delete and one for the edit; two log lines on each; no
  `watch error`.
- **h. A burst of 50 000 small files in an ignored directory,** one writer, 20.8 s on the walk tree and 15.5 s on the
  baseline (about 2 400 to 3 200 files a second; why the walk tree's took longer was not looked into). During the burst
  and for 60 s after: 0/0 | 0/0 and no log line of any kind. The window stayed usable: a click on History answered with
  the grid shown in 510 | 488 ms, the start of the driving script included, and the longest gap between two animation
  frames was 35 ms on both. The lists could not be scrolled to any purpose: the fixture has seven commits. Then an
  outside edit: shown after 437 | 452 ms. No rescan was seen.
- **i. Open and close 30 times.** Threads before, after, and 10 s later: 19, 25, 22 | 25, 25, 22. Handles: 500, 520, 504
  | 507, 514, 505. The walk tree's "before" was read 15 s after an earlier close (the reasoned list below has the VM's
  account of it); the later readings are the ones to compare, and both trees end at 22. On each tree: 30
  `watcher started`, 90 `git status` runs, 60 `refs read`, no `watch error`, no hang.
- **m. A repository's folder deleted while it is open.** Windows did not refuse: `Remove-Item -Recurse -Force` succeeded
  in 74 | 82 ms and the folder was gone. For 60 s after, on both trees: 0 `git status` runs, no log line, no hang. The
  window kept showing the repository's history, details and "Clean" status bar; the tab closed cleanly afterwards.
- The whole app log, both trees and every launch: 0 WARN, 0 ERROR, 0 `watch error`, 0 `watcher unavailable`.
- Seen on the way, on both trees: the active repository's tab shows a dot after its name, which the VM takes for the
  mark of the active tab. At 1280 by 800 the Changes view takes History's place, so row b's first pass had History off
  screen and the row was done again with History in view.

## The owner's Mac

Rows k, j, a to g, i and m, with the owner at the Mac: macOS 26.7.1 on an M1 Pro. All but rows j and i pass their pass
lines: row j did not reach the limit and proves nothing about it, and row i cannot be settled.

- **Build:** `rustc 1.99.0`. In a scratch clone, `npm ci`, then `npm run tauri build -- --no-bundle --config
  '{"identifier":"dev.topher.t4gitui.smoke"}'`, the release profile: the walk tree 3 min 03 s, the baseline 2 min 19 s,
  each binary copied out. No probe code in either build.
- **Harness:** keys through System Events, clicks through `cliclick`, screenshots; an isolated home folder for the store
  and the log. Every launch ran under `ulimit -n 256`, the soft limit that `launchctl limit maxfiles` reads there (256,
  with no hard limit); the owner's terminal has a far higher one. No launch was made from the Finder.
- **Fixtures:** 30 small repositories of one commit each; for each tree a repository with a bare origin, a clone that
  pushes, an ignored directory and the branch that adds one directory and removes another; one with `core.fsmonitor` on;
  one with the 10 000 ignored directories; a clone for row m. The linked worktrees were in a temp folder, a place that
  session's own guard allows for `git worktree add`.

The rows:

- **k. The Intel build of the new FSEvents backend** (D3). `cargo check -p git-core --target x86_64-apple-darwin` on the
  walk tree: exit 0, no warning, 13.8 s; cargo's output names `notify v9.0.0` as compiled and
  `objc2-core-services v0.3.2` as checked. The target was already installed.
- **j. The limit of watched repositories** (D2). A layout that restores 25 small repositories in one window. Walk tree:
  25 `watcher started`, 0 `watcher unavailable`, 0 `watch error`, the watchers started in tab order within 0.22 s. Then
  five tabs closed, which leaves 20, and five other repositories opened: each got a `watcher started` line; 5/6 during
  the opens. Baseline, the same steps: 25 started, 0 unavailable, each of the five got a watcher; 5/5.
- **Why the limit was not met** (measured there, with a probe the walk did not ask for: a scratch library interposed on
  `getrlimit` and `setrlimit`, no change to the build). `notify`'s first two reads of the limit gave 256. Then the first
  `FSEventStreamScheduleWithRunLoop` reached, through CoreFoundation's `CFFileDescriptorCreate`, a `setrlimit` of the
  soft limit to 2560, once in the process's life. Every later read gave 2560. By these checks the app does not do this
  itself: its binary imports `getrlimit` and not `setrlimit`, and three small test programs (a plain Rust `main`, an
  `NSApplication` with its run loop, a bare `WKWebView`) each kept 256.
- **a. An outside edit shows within about a second.** Walk tree only. The first `git status` run 0.59 s after the edit;
  the screenshot at 1.0 s shows the badge, the working-tree row with one change and the status bar's "1 unstaged". 1/0.
- **b. A commit, a new branch and a fetch from a terminal refresh without a key.** Walk tree only. 1/1 for each of the
  three, read 2 s after each. The screenshot shows the commits, the branch and the origin's commit in History and the
  sidebar.
- **c. Renames and a branch switch.** The same on both trees in all three cases (screenshots compared). A plain rename:
  the old name deleted and the new one untracked. `git mv` of a directory: its three files as staged renames. The
  switch, 1/1, then an edit inside the new directory: the first `git status` run after 0.41 s (baseline 0.40 s).
- **d. A linked worktree.** `git worktree add`: the row appears; 1/1 | 1/1. Opened in its own tab: `watcher started`. A
  commit in it from a terminal: 1/1 | 1/1, the `refs read` for the linked worktree alone.
- **e. 2 000 files written into an ignored directory.** Walk tree only. 0/0 and no log line over 10 s.
- **f. No loop.** One outside edit: 1/0 | 1/0 over 60 s. `git worktree lock` and `unlock` at once: 1/1 | 0/0 over 60 s,
  and it ended. With `core.fsmonitor` on and its daemon running: 2/1 on both when the tab was shown, then nothing over
  70 s.
- **g. The hold's case inside the app.** An ignored tree of 10 000 directories present at launch; `rm -rf` took 1.55 |
  1.54 s; then an edit to a tracked file: the first `git status` run after 0.40 s on both. Two log lines over 20 s on
  both, no `watch error`, the process idle after. The CPU time over the delete was not read.
- **i. Open and close 30 times.** Threads before and after: 31, 35 | 28, 32. Open descriptors (`lsof` lines): 124, 120 |
  67, 66. On each tree 30 `watcher started`, no `watch error`, no WARN or ERROR. The threads ended 4 higher on both
  trees, where the plan's pass line is a count that returns to its value before, within a few; no later reading was
  taken.
- **m. A repository's folder renamed, renamed back, then deleted,** each watched for 60 s. Walk tree: 0 `git status`
  runs after the rename, 2 after the rename back, 0 after the delete; no log line. Baseline: 0, 1 and 0; no log line. On
  both the window kept showing the repository's old content, "Clean", with no error, and answered after each step.
- All the Mac's runs together, both trees and the probe's launches: 1 261 log lines, 0 WARN, 0 ERROR, 0 `watch error`, 0
  `watcher unavailable`.
- Seen on the way: macOS once refused to bring the app to the front while the screen was locked; after the owner
  unlocked it everything worked. A background tab shows a blue dot on both trees; whether it is the dot the Windows VM
  saw was not looked into.

## What is reasoned, not measured

- **The Mac's limit is 213 watched roots.** That is 2560 divided by 12, from the measured `setrlimit` and from `notify`
  9.0.0's code, which reads the limit at every watch (`fsevent.rs:592` and `:981`, read here too). So the first watch is
  counted against 21 and every later one against 213. No run opened more than 25, and no launch was made from the Finder
  itself: each was from a shell with the soft limit set to 256.
- **Why some bursts refresh twice on the walk tree.** Read from the two debouncers: 0.7.0's worker wakes every 62.5 ms,
  a quarter of the app's 250 ms hold, whether or not anything is pending (its `lib.rs:670-687`); 0.8.0's sleeps until
  the first event and counts its 62.5 ms steps from there (`lib.rs:1311-1335`). On 0.8.0 the first event of a burst so
  falls due at a step, and an event that came more than a few milliseconds behind it falls due at the next, 62.5 ms
  later. On 0.7.0 a burst is split only when a step happens to fall inside it. A prediction made from this reading
  before the follow-up, that a burst over several paths would refresh twice nearly every time, was wrong: one fetch of
  five did. The Linux VM's guess at why the first fetch split, not checked: a first fetch writes more paths, so its
  events are spread more widely.
- **Why no refresh followed a deleted folder.** On Windows 9.0.0 sends its removal event when the pending read of the
  folder ends with "access denied" (its `windows.rs`, the completion routine); whether that read ended at all, or the
  event came and the app let it pass, was not looked into. On the Mac the session did not look into it either.
- **The Mac's open files.** 57 more `lsof` lines over five tabs is about 11 a tab, and `lsof`'s lines are not all
  descriptors. 9.0.0 allows one watched root for each 12 of the soft limit, "a twelfth rather than a tenth" in its
  comment's words (`fsevent.rs:979-988`): a share of the limit, not a count of what a root holds; that the two numbers
  are close may be chance. What the new backend holds open was not looked into.
- **Windows, the one `git status` run during the delete in row g,** on both trees: the removal of the ignored directory
  itself, which the ignore rule no longer matches once the path is gone. The VM's reasoning.
- **Windows, that the burst did not overflow the read buffer:** the VM's inference from seeing no refresh at about 2 400
  to 3 200 files a second. Whether a faster burst would overflow it is not known.
- **Linux, the baseline's extra refresh in row g:** most likely a rescan after the kernel's queue overflowed during the
  delete. The measurement shows the same pair: in every run that deleted 10 000 directories at once, 8.2.0 had one
  rescan event and 9.0.0, set up as the app sets it up, had none. The walk did not look into the cause.
- **Windows, the walk tree's lower thread count before row i** (19 against 25): the VM's account is that 15 s after an
  earlier close the thread pool had shrunk further. Not checked.
- **Linux, row b's early reading:** the VM's guess is a shell stamp that came late in that one run.
- **Windows, the 5/5 against 4/4 at the open of three repositories:** one run on each tree; it may be the split
  described above or noise.

## Where the walks differ from the plan's step 5

- **Row g was asked of all three systems.** The plan says "Linux first".
- **Row h did not reach what it was written for:** no rescan was seen.
- **Row j did not reach the limit,** so, as the plan says of that case, it proves nothing about it.
- **Row c is not marked for both trees in the plan.** The walk's instructions asked for the baseline all the same: Linux
  and the Mac ran it, Windows did not.
- **Row i:** each system opened and closed in its own way: Linux closed the last tab and reopened from the start screen,
  Windows kept another tab open, the Mac used the keyboard. Linux and Windows added a reading 10 s after the 30 rounds,
  which the plan does not ask for. The Mac took none, and added a count of `lsof` lines.
- **The Mac's walk** was driven by that session's scripted keys and clicks with the owner at the machine, where the plan
  says by hand with the owner.
- **Row f's fsmonitor part** opened three repositories on Windows, where the checklist's row has one, and the Mac's idle
  time was 70 s.
- **The Mac's launches** were from a shell with the soft limit set to 256, not from the Finder.
- **Row f on Linux:** the first attempt had the edited repository in a background tab, which the row does not ask for;
  the second is the row as written.
- **Row g on Windows** deleted the tree with `Remove-Item -Recurse -Force`, where the plan says `rm -rf`.
- **Row h's burst came from one writer.** The plan says "as fast as a script can"; whether that VM can write faster was
  not tried.
- **Row k:** the Intel target was already installed, so `rustup target add` was not run.
- **Row m on Windows:** the plan allowed for Windows refusing the delete. It did not refuse.
- **The Mac's probe of the limit** (the interposed library and three test programs) was the session's own addition.
- **The follow-up on the fetch** is not a row of the plan.

## Triage (the owner, 2026-12-06)

- **The Mac's limit: accepted and closed, with no row among the accepted limits.** The reading of 213 watched roots is
  kept in `docs/plans/open-items-done.md`, section BG.
- **Two refreshes on some bursts: accepted, with a reopen trigger,** doubled refresh cost noticed on a large repository
  (`docs/plans/open-items.md`, section Q).
- **Windows, the burst that brought no rescan: accepted as recorded,** read from the code and not seen.
- **The Mac's thread count and its `lsof` count: accepted as recorded.**
- **The reviewers' untaken notes on this record, on the measurement record and on the plan, the one Linux timing, and
  Windows' missing baseline for row c: left as recorded.**
- **Outside the walks, machine and session names in older records:** the live smoke checklist is scrubbed in a chore of
  its own; the archived plans and walks stay as written.
- Taken on the recommendation, without a question, and listed to the owner: a deleted repository's folder going
  unnoticed is an open row already (`docs/plans/open-items.md`, section AJ), which gets a dated note; the port's parent
  as the baseline; row g on all three systems; the follow-up to the Linux VM.

## Clean up

- **Linux VM:** every copy of the app quit; the driver, openbox and Xvfb stopped; the fixtures, both linked worktrees
  and the scratch home folders deleted; the unreadable directories made readable before the delete. The installed app's
  store was backed up and is unchanged (13 files, the same checksums). The checkout is clean at the walk tree's commit.
  The two binaries, the traces and the logs are kept in that session's scratch folder.
- **Windows VM:** the store put back (the two files that matter compared equal); the fixtures deleted; the fsmonitor
  daemon stopped; the checkout back where it was before the walk. On the owner's word there the scratch folder (scripts,
  both builds, the trace, the screenshots) and the store backup were deleted, so no Windows figure can be read again
  from its source; the day's app log is kept.
- **The Mac:** no store existed before the first launch, and none exists after. Every copy of the app quit; the
  fsmonitor daemons stopped and the setting removed. On the owner's word there the scratch clone, the fixtures, the
  logs, both binaries and both linked worktrees were deleted. The probe library and the test programs are in that
  session's scratch folder.
- Nothing was committed, pushed or commented from any of the three, and no tracked file was changed.
