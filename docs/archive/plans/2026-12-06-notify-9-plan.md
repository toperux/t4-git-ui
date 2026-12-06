# Plan: lift the `notify` hold — `notify` 9.0.0 with `notify-debouncer-full` 0.8.0

_Drafted 2026-12-06 against `origin/main` `de0d81e4`. Status: **carried out on 2026-12-06. The port is
`1ee49651`, and the records are in `open-items-done.md` §BG and §AV and in `open-items.md` §BG and §Q.**_

**Goal:** move the file watcher from `notify` 8.2.0 to 9.0.0, after measuring that 9.0.0 no longer pays for a mass
delete on Linux the way 8.2.1 and 8.2.2 do, and after walking the watcher on the three systems; then remove the hold
from the five places that keep it. The hold's row is `open-items.md` §AV; the owner ruled on 2026-12-04 that it is
lifted in its own plan (D1 of `docs/archive/plans/2026-12-04-deps-holds-plan.md`), after #54 and #55 and before the
Tauri 2.13 plan (D5).

## Where it stands

- **The hold:** `notify = "=8.2.0"` and `notify-debouncer-full = "0.7"` in `crates/git-core/Cargo.toml` (with a
  four-line comment), two `ignore` entries in `.github/dependabot.yml` (with an eight-line comment), and `Cargo.lock`.
- **Why it was held:** on Linux, 8.2.1 and 8.2.2 walk every watched path once for each deleted watched directory.
  Measured on 2026-11-11 (`docs/archive/walks/2026-11-11-notify-8.2.2-measurement.md`): after a delete of 30 000
  directories the next change was reported after 10.8 s by 8.2.2 and after 1.3 s by 8.2.0.
- **What the hold keeps:** a race in 8.2.0's Windows stop path (a watch stopped as a repository closes can start a read
  on a handle it has closed; read from the code, never seen).
- **The newest versions** (the crates.io index, read 2026-12-06): `notify` 9.0.0, `notify-debouncer-full` 0.8.0,
  `notify-types` 2.3.1. No 9.0.1 exists.
- **The app's only use** of both crates is `crates/git-core/src/watch.rs`: one `Watcher` for each open repository,
  started in `src-tauri/src/commands/repo.rs:145` and stopped at `:199`.

## What moves

Read on 2026-12-06 from the published crates (`notify` 8.2.0 and 9.0.0 from the local cargo registry;
`notify-debouncer-full` 0.8.0 downloaded, its checksum compared with the index) and from upstream's upgrade guide at the
tag `notify-9.0.0` (`docs/UPGRADING_V8_TO_V9.md`). A reading says what the code does, not that it was seen to. Two
things were run, in a throwaway worktree on Windows that is now deleted; nothing was committed.

- **The port is two lines** (run: `cargo check -p git-core --tests` passes, and the 13 `watch::` tests pass on Windows).
  `new_debouncer_opt` now takes a `notify_debouncer_full::Config`, the handler and the cache:
  - the import gains `Config`;
  - the call's five arguments (`DEBOUNCE`, `None`, `handler`, `NoCache::new()`, `notify::Config::default()`) become
    three: `Config::default().with_timeout(DEBOUNCE)`, `handler`, `NoCache::new()`.
  - Nothing else in `watch.rs` stops compiling: `notify::Error`'s `kind` is still public and `notify_err` already has a
    wildcard arm.
- **The lock** (run: the same check rewrote it): `notify` 8.2.0 → 9.0.0, `notify-debouncer-full` 0.7.0 → 0.8.0,
  `notify-types` 2.1.0 → 2.3.1; `fsevent-sys` 4.1.0 leaves; `objc2-core-services` 0.3.2 and `xxhash-rust` 0.8.21 arrive.
  Six entries, nothing else.
- **The minimum Rust is 1.91** (8.2.0: 1.85). CI and the release build install `stable`, no manifest sets
  `rust-version`, and the local toolchain is 1.99.0. The VMs' and the Mac's toolchains are checked in step 5.
- **Linux, the hold's reason.** 9.0.0 keeps the watched paths in an ordered set and takes a removed directory's subtree
  from it (`inotify.rs:1400-1427`, `subtree(&self.watch_paths, &path)`); its changelog: "stop scanning every watch when
  a watched path is removed, renamed, or unwatched; the cost now depends on the size of its subtree" (#1094). The line
  8.2.2 logged at Info is at trace level when the kernel had already removed the watch (`:1576`). **It reads as fixed.
  Step 1 measures it.**
- **Linux, fewer kernel events.** The debouncer's default configuration now asks the backend for change events only
  (`EventKindMask::CORE`, `lib.rs:207`), and 9.0.0 builds the inotify mask from that (`inotify.rs:50-93`): no `IN_OPEN`
  and no `IN_CLOSE_WRITE`. 8.2.0 always asked for both (its `inotify.rs:425-432`). So opens of files and directories no
  longer queue events, which leaves more room before the kernel's queue overflows. `watch.rs`'s `is_access()` test then
  never matches. The port must not pass `notify::Config::default()` through `with_notify_config`: that would ask for the
  access events again.
- **Windows, the stop race.** 9.0.0 marks a watch as stopping before it cancels the read, and closes the handles only
  after the wait (`windows.rs:623-644`, `:930-935`; upstream #1051). In substance that is the fix 8.2.2 carried; 9.0.0
  also changes how the wake-up handle is shared. Read, not seen: the race was never observed here.
- **Windows, lost events now ask for a full refresh.** When Windows drops change details because the read buffer
  overflowed, 9.0.0 sends a rescan event (`windows.rs:723-728`), and the app then refreshes status and refs (`watch.rs`
  sets `rescan`; `src/store/statusStore.ts:213`). 8.2.0's `windows.rs` has no rescan at all: those events were lost
  without a word. The buffer grows from 16 KiB to 64 KiB for each watch. So a burst of file changes that used to be
  missed in part now costs one or more full refreshes. Not measured: step 5, row h.
- **All systems: a file created and removed inside the 250 ms debounce window now reports a removal.** 0.7 dropped both
  events. The app then refreshes where it did nothing before. Under `.git` the names the app filters (`*.lock`,
  `objects`, `fsmonitor--daemon`) stay filtered, so git's lock files still start nothing. The risk to rule out is a
  refresh that itself creates and removes a file the watcher reports, which would loop. Not measured: step 5, row f.
- **Errors now reach the app where 8.2.0 gave up or said nothing.** `watch.rs` answers every batch of errors handed to
  it, outside one of the app's own operations, with a "watch error" warning in the log and a full refresh.
  - Linux: 8.2.0 ended a recursive watch at the first directory it could not add (its `inotify.rs:407-414`), so a
    repository with a directory the user cannot read got no watcher at all (reasoned from the code, not run). 9.0.0
    reports that directory to the handler and watches the rest (`inotify.rs:1166-1178`, `walk.rs:14-22`): such a
    repository now has a watcher, with a warning and a full refresh at open, and again when a directory that cannot be
    watched appears later.
  - Windows: failures to start a read, fatal read errors and malformed notifications are now handed to the handler
    (changelog, #935 and #1077); 8.2.0 did not report them.
  - Not measured: step 5, row l.
- **A linked worktree has nested watches.** Its git directory (`.git/worktrees/<name>`) and the common `.git` around it
  are both watched (`watch.rs:231-236`), and 9.0.0 rewrote how nested and shared watches report (changelog, #1038,
  #1072, #1097). Whether one change there now arrives more than once is not read: step 5, row d counts.
- **A watched root that goes away now reports it:** on Windows when it is deleted (a removal event,
  `windows.rs:943-961`; a rename is not reported, by reading), on macOS when it is deleted or renamed (an event marked
  "root changed"; the guide). The app then refreshes a repository whose folder is gone. Not measured: step 5, row m.
- **macOS, a new backend with a limit.** FSEvents is reached through `objc2-core-services` in place of `fsevent-sys`,
  and the backend file is rewritten (651 lines → 3377 with its tests). 9.0.0 refuses to watch more than
  `floor(soft RLIMIT_NOFILE / 12)` stream roots in one process, 21 at the usual soft limit of 256, "to avoid an FSEvents
  bug that closes unrelated file descriptors" (its `lib.rs:69-87`); the watch that goes over fails with `MaxFilesWatch`.
  The app has one root for each open repository, more when a git directory lies outside its work tree, so **the 22nd
  repository open at once would get no watcher**: `start_watcher` logs "watcher unavailable; manual refresh only" and
  nothing is shown to the user. Whether the app's soft limit is 256 on the Mac is not checked, and 8.2.0 has no such
  test: step 5, row j, and decision D2.
- **Event paths keep the form of the watched path.** The app watches canonical paths with the `\\?\` prefix removed
  (`watch.rs`'s `normalized`) and compares by path components, so nothing changes by reading. On Windows the separators
  follow the watched path, which has backslashes, as before.
- **Not read:** the whole of 9.0.0's `fsevent.rs`, `kqueue.rs` and `poll.rs` (the last two are not used by the app), and
  the debouncer's rename pairing, which 0.8.0 changed (the app uses `NoCache`, so a rename should still arrive as a
  removal and a creation: reasoned; step 5, row c shows what the user sees).

## Decisions

**For the owner. Ruled on 2026-12-06: the proposal in each, as written below.**

- **D1. The pass mark of the measurement.** The test watches a tree of directories, deletes it, and then writes a small
  file (the probe) once a second until the watcher reports one. It runs in two ways: the tree deleted at once, as in
  November, and the tree deleted slowly enough that the kernel's event queue never overflows. 9.0.0 is tested in two
  set-ups: as the app will run it, and asking the kernel for the wider set of events 8.2.0 asked for, so that the
  removal path is compared under the same load. The measure that decides is CPU time, because the wait is coarse:
  8.2.0's 1.3 s in November was, by that record's reasoning, a first probe lost to a full queue, which 9.0.0 as the app
  will run it may never fill. Proposed, for both set-ups of 9.0.0, at both tree sizes (10 000 and 30 000 directories),
  in both ways of deleting:
  - the watcher thread's median CPU time at most twice 8.2.0's of the same day. It is counted from the end of the
    watch's set-up (the delete at once) or from the start of the delete (the slow delete) until it has not grown for 5
    s. For the delete at once, November's numbers put the mark at about 0.8 to 1.0 s, where 8.2.2 used 3.5 s and 10.8 s,
    and 8.2.0's own runs spread from 0.42 to 0.51 s; for the slow delete the baseline is first measured that day;
  - the debouncer thread's, counted the same way, at most twice 8.2.0's or 100 ms more, whichever is larger (that thread
    does little, so a bare ratio would fail on noise);
  - the median wait for the probe no longer than 8.2.0's plus one second, one step of the probe.
  - The record states every mark in milliseconds once the day's 8.2.0 runs are in. A miss in either set-up, the wider
    one too though the app never runs it, stops the plan before any code changes and goes to the owner with the numbers.
  - **Ruled: as proposed.**
- **D2. The macOS limit of 21 watched repositories,** if step 5 confirms it. (a) Accept it as a limit with a row in
  `open-items.md` §Q: no code; past the 21st open repository the Mac refreshes only by hand, and only the log says so.
  notify's documentation gives the limit's reason as an FSEvents bug that closes unrelated files of the process; whether
  8.2.0 past that count would meet the bug is reasoned, not established. (b) Raise the app's soft limit of open files at
  start on macOS (about ten lines with `libc`, which `git-core` already depends on under Unix), which moves the limit to
  several hundred: new code in the start path, to be walked on the Mac. (c) Show the user when a repository has no
  watcher: a change to the interface, its own plan. Recommended: (a), since no one has reported opening that many
  repositories, with (b) as the row's fix if it is ever met. **Ruled: (a).** The ruling covers the limit as row j
  confirms it; any other result of that row goes to the owner in step 6.
- **D3. No Release dry run.** The release builds a universal macOS app, so it compiles `notify`'s new FSEvents backend
  for `x86_64-apple-darwin`, which CI (Apple silicon only) does not. Proposed: the Mac runs
  `cargo check -p git-core --target x86_64-apple-darwin` in step 5, and no dry run is made, because nothing in
  `release.yml` or the bundling changes. The other choice is a dry run after the merge, started and approved by the
  owner, about 25 minutes of runner time. **Ruled: no dry run; the check on the Mac.**
- **D4. Four changes in what the app does come with the upgrade and cannot be switched off** (a fifth, the macOS limit,
  is D2).
  - (i) A file created and removed within 250 ms causes one refresh where there was none: the lists reload and, in the
    usual case, look the same. By reading.
  - (ii) On Windows, a burst of changes that overflows the read buffer causes full refreshes, status and refs, where
    events were lost in silence and the lists could stay stale. By reading.
  - (iii) An error from the watcher's backend causes a warning in the log and a full refresh, where 8.2.0 either stopped
    the watcher or said nothing. On Linux a repository with a directory the user cannot read gains automatic refresh,
    which by reading it did not have. The Windows half (failed and malformed reads) is read from the code and has no
    walk row: such errors cannot be made at will.
  - (iv) A repository whose folder is deleted while it is open (Windows and macOS), or renamed (macOS), causes a refresh
    of a folder that is gone. What the app then shows is not known.
  - Proposed: take them. Each has a walk row in step 5: the no-loop row (f), the burst row (h), the unreadable-directory
    row (l, Linux) and the vanished-folder row (m). A row that fails goes to the owner in step 6, before any merge. The
    other choice is to keep the hold.
  - **Ruled: take them, all four** (the fourth was asked apart, after the first three).

**Taken as obvious, for the owner to overturn.**

- A. The requirements are written `notify = "9"` and `notify-debouncer-full = "0.8"`, in the form of the manifest's
  other lines; the pin and its comment go.
- B. `watch.rs` keeps its `is_access()` test, with a clause in its comment that the default configuration no longer
  delivers such events and the test guards a later change of configuration. Smallest change.
- C. The measurement repeats November's runs (Set A) and adds paced runs that stay under the kernel's queue (Set P),
  which need no `sudo`, with one 8.2.2 run at each size in Set P as a control that the method shows the cost at all; a
  control that does not show it voids Set P (step 1).
- D. The work is on a branch `notify-9` with no pull request; CI by dispatch on the branch; the merge is a fast-forward
  of `main`.
- E. After the lift, later `notify` versions come through Dependabot's cargo group like any other crate.

## Steps

Nothing below starts before the owner's go. A push, and a dispatch of CI, each need the owner's word at that moment.

1. **Measure on the Linux VM.** No change to the app. The VM's `rustc --version` is checked first: 9.0.0 needs 1.91.
   - The program, the tree builder and the run's steps are in November's record. Four cargo projects with the same
     `src/main.rs`, the constructor call chosen by cargo features, their locks recorded:
     - *8.2.0:* 8.2.0 with 0.7, as in November, the baseline;
     - *9-app:* 9.0.0 with 0.8, set up exactly as the port sets up the app (`Config::default().with_timeout(250 ms)`,
       `NoCache`, a recursive watch on the root);
     - *9-wide:* the same with `with_notify_config(notify::Config::default())`, which asks the kernel for the events
       8.2.0 asked for, so the removal path is compared under the same load and the same overflow. In the measurement
       only;
     - *8.2.2:* 8.2.2 with 0.7, the control.
   - **Set A,** November's runs: 10 000 and 30 000 directories, `rm -rf` of the tree, then a probe file once a second;
     three runs for each of 8.2.0, 9-app and 9-wide at each size, in turn. The columns are November's (watch set up,
     `rm`, probe latency, probes written, thread CPU, events, rescan events, Info lines) and one more, the debouncer
     thread's CPU time. Both CPU times are read when the watcher thread has been still for 5 s (November read its one at
     the probe, and again 5 s later). The counts of events and of rescan events are not comparable between set-ups that
     ask the kernel for different events; the record says so.
   - **Set P,** paced: the same trees, deleted 25 package directories at a time, the next 25 once the watcher thread has
     gone idle, so that no run has a rescan event during the delete; a run with one is thrown away and repeated with 10
     at a time. The watch's own set-up events are let drain first, and a rescan event among them is counted apart, not
     against the run. Three runs for each of 8.2.0, 9-app and 9-wide at each size, and one run of 8.2.2 at each size.
     Measured: both threads' CPU time from the start of the delete until the watcher thread has been still for 5 s, and
     the probe latency after the last package.
   - **The control:** in Set P at 30 000 directories, 8.2.2's watcher thread must use at least three times 8.2.0's CPU
     time. If it does not, Set P does not show the cost it is there to show, and it is void: to the owner.
   - The threads are found by name: `notify-rs inotify loop` and `notify-rs debouncer loop` in every version here
     (read). Linux keeps 15 bytes of a name, so the program matches `notify-rs inoti`, as November's did, and
     `notify-rs debou`.
   - The record: `docs/archive/walks/<date>-notify-9-measurement.md`, with the program's differences from November's,
     the raw rows, the medians, D1's marks in milliseconds, what was reasoned and what was not run. It is reviewed
     against the raw rows until a pass finds nothing, and committed on `main` locally, whether or not the plan goes on.
   - **Stop:** D1's pass mark missed, the control void, or a run that errors: to the owner with the numbers, before step
     2.
2. **Port, on a branch `notify-9` from `main`.**
   - `crates/git-core/Cargo.toml`: the two requirement lines (A); the hold's comment removed.
   - `crates/git-core/src/watch.rs`: the import and the constructor call as under "What moves"; the comment on the
     `is_access()` test (B).
   - `Cargo.lock`: the six entries, written by cargo; every other entry unchanged (compared).
   - `.github/dependabot.yml`: the two `notify` entries and their comment removed; the Tauri entries and their comments
     stay.
   - Local gates on Windows, as CI runs them: `cargo fmt --all --check`,
     `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`. The frontend
     is untouched; CI runs its gates all the same.
   - Commit locally.
3. **Change review loop** on the branch's diff, by a reader agent, until a pass finds nothing.
4. **CI on the branch,** after the owner's word for the push and the owner's dispatch: green on Windows, macOS and
Linux. The 13 `watch::` tests run against the real file system on each.
5. **Walks,** release builds of the branch, on the Windows VM, the Linux VM and, by hand with the owner, the Mac. A row
marked *both* is also run on a build of `main` where the first run shows something to compare. Each session first checks
`rustc --version` is 1.91 or later.
   - a. An edit to a tracked file from outside the app → the Commit badge and the Changes list within about a second
     (`smoke-test.md`, the external-editor row).
   - b. A commit, a new branch and a `git fetch` from a terminal → History and the sidebar refresh without a key.
   - c. From a terminal: a rename of a tracked file → the Changes list shows the removal and the new file; `git mv` of a
     directory → the same for its files; a switch to a branch that adds one directory and removes another, then an edit
     to a file inside the new directory → the edit shows as in row a.
   - d. *Both.* A repository whose git directory lies outside its work tree (a linked worktree): `git worktree add` from
     a terminal → the row appears. Then, with the linked worktree open in its own tab (only then are its git directory
     and the common `.git` around it both watched), a commit in it from a terminal → its refs refresh. Counted as in row
     f: that one change gives no more `git status` runs and `refs read` lines than on `main`.
   - e. 2 000 files written into an ignored directory → no `git status` run and no `refs read` line follows (counted
     with `GIT_TRACE` for the `git status` runs and the app log for the `refs read` lines, as `smoke-test-post-v1.md`'s
     macOS fsmonitor step does).
   - f. *Both.* No loop: after one outside edit, count the `git status` runs and `refs read` lines over 60 s of quiet;
     then `git worktree lock` and `unlock` of row d's linked worktree at once (a file created and removed inside the
     window), and count again. Pass: a bounded count that ends, no more than on `main` plus one refresh for the lock
     pair. On a repository with `core.fsmonitor` on (Windows and the Mac), the checklist's fsmonitor row as written:
     "the repo opened and left idle a minute → no repeating scans in the log".
   - g. *Both, Linux first.* The hold's case inside the app: an ignored tree of 10 000 directories in an open
     repository, `rm -rf` of it, then an edit to a tracked file → the edit shows within about 2 s, and the app log gains
     no flood of lines.
   - h. *Both, Windows.* A burst: 50 000 small files created as fast as a script can in an ignored directory. Count the
     `refs read` lines in the app log and the `git status` runs during and after the burst: changes in an ignored
     directory report nothing, so each of them is a rescan. Note whether the window stays usable; then an outside edit
     shows as in row a. Pass: the window stays usable and the refreshes end with the burst.
   - i. *Both.* Open and close the same repository 30 times: the app's thread count (and on Windows its handle count)
     returns to its value before, within a few; no `watch error` line in the log.
   - j. *Both, the Mac.* The limit: a layout file that restores 25 small repositories; count the `watcher started` and
     `watcher unavailable` lines, and read `launchctl limit maxfiles`. The limit in force is read from the count at
     which the first `watcher unavailable` line appears (times 12), since a running process's limit is not easily read
     from outside. Then, with 20 open, close five and open five others: each gets a watcher, which shows that a closed
     repository gives its place back. If no `watcher unavailable` line appears with 25 open, the limit was not reached
     and this row proves nothing about it: the record says so. The result settles whether step 8 writes the §Q row (D2,
     ruled).
   - k. *The Mac.* `rustup target add x86_64-apple-darwin`, then `cargo check -p git-core --target x86_64-apple-darwin`
     (D3).
   - l. *Both, Linux.* A repository with a directory the app cannot read: `mkdir -m 000 <dir>` inside it, the app run as
     an ordinary user (no `sudo` needed). Record whether a `watcher started` or a `watcher unavailable` line follows the
     open, the `watch error` lines, the refreshes at open and over 60 s of quiet, and whether `git status` itself
     succeeds there. Then make a second such directory with the repository open. Pass: a watcher; one `watch error` line
     for each such directory, none repeating; refreshes that end, counted against `main` for the same steps (the new
     directory's own creation also causes one).
   - m. *Both.* A folder that goes away under an open repository, on throwaway clones. Windows: delete the folder from a
     terminal; if Windows refuses because files are open, that is the result. The Mac: rename the folder and rename it
     back, then delete it. Pass: the app neither hangs nor refreshes without end; what it shows is recorded.
   - The record: `docs/archive/walks/<date>-notify-9-walk.md`. No private host, user or session name in it.
6. **Triage** with the owner, one item at a time: every row that failed, every difference from `main`, everything a
session waved off.
7. **Package and merge:** once the review loops are closed, the branch's commits are squashed into logical ones (the
port; the records), rehearsed in a throwaway worktree with the final tree compared; then fast-forward `main` to the
branch locally; the push on the owner's word; CI on `main` green on three systems. The branch is deleted after a lookup
shows no pull request behind it, on the owner's word if it was pushed.
8. **Records,** reviewed until a pass finds nothing:
   - `open-items.md` §AV: the hold's row leaves; what stays open from the walks gets rows in a new dated section, each
     with a reopen trigger; the macOS limit, if row j confirms it, gets a row in §Q with the raised limit of open files
     as its fix (D2) and, as its reopen trigger, someone meeting the limit (proposed here; the ruling named the fix, not
     the trigger); §BA's Tauri row no longer waits on this plan;
   - `open-items-done.md`: a new dated section closes the hold, with the measurement, the walks and the rulings;
   - `docs/smoke/smoke-test-post-v1.md`: the worktree row's note that a lock and unlock inside a second leave no event,
     corrected if row f shows otherwise;
   - the memory note on the dated check of the holds, cut down to the Tauri hold;
   - this plan to `docs/archive/plans/`.

## Not in this plan

- Tauri 2.13: its own plan, next.
- A report to upstream: parked by the owner on 2026-11-14.
- A raised kernel queue on the Linux VM (November's Set B, which needs `sudo`): Set P covers the case without it.
- A change to how the app shows a repository without a watcher (D2, c).
- A Release dry run: ruled out (D3).

## Review record

- **Pass 1, 2026-12-06** (a reader agent, against `watch.rs`, the workflows, the hold's row, November's record and the
  crates' sources): 3 must-fix, 7 should-fix, 4 notes. All taken.
  - Must-fix: the upstream behaviour changes were listed as "obvious" and are now the owner's decision D4; row h named a
    channel that cannot be observed and now counts log lines; the pass mark could be met without the removal path being
    tested (the wait is coarse, and 9.0.0 with the app's set-up may never overflow), so the measurement gained the
    9-wide set-up, the debouncer thread's CPU time and a rule for the control.
  - Should-fix: errors handed to the handler (a new bullet and row l); nested watches in a linked worktree (row d
    counts); directory renames and a branch switch (row c); the squash before the merge and where step 1's record is
    committed (steps 1 and 7); the fsmonitor row quoted as written; the rename pairing and D2's reason marked as
    reasoned.
  - Notes: the Intel target installed before row k; a renamed root (row m); a close and reopen below the limit (row j);
    the wording on the Windows fix.
  - Two suggestions were taken in another form: the marks are given in milliseconds in the record, once the day's 8.2.0
    runs are in, not in this plan; the debouncer thread's CPU time is measured in place of the whole process's.
- **Pass 2, 2026-12-06:** 1 must-fix, 7 should-fix, 5 notes. All taken.
  - Must-fix: a folder that goes away under an open repository was named under "What moves" and missing from the owner's
    decision; it is D4's fourth item.
  - Should-fix: Windows reports a deleted root, not a renamed one (the bullet and row m); row d marked *both*; D1 says
    when the CPU time is read, gives the debouncer thread a floor, and the thread names are matched by their first 15
    bytes; D1 and D4 explain their terms and say what the user sees; November's "lost probe" is marked as reasoned; row
    l needs no `sudo` and adds a directory made while the repository is open; the measurement record gets its own
    review.
  - Notes: the toolchain check in step 1; errors during one of the app's own operations are dropped; how row j reads the
    limit; a miss in the wider set-up alone also stops the plan; where `libc` already is.
- **Pass 3, 2026-12-06,** on the text changed since pass 2: 0 must-fix, 3 should-fix, 5 notes. All taken: row l's pass
  counts warnings and compares refreshes with `main`; D1 names the tree sizes, says from when the CPU time is counted
  and which baseline is known; D4 says a failed row goes to the owner, marks what is by reading, and that the Windows
  errors have no row; row d opens the linked worktree in its own tab; row f names its worktree; row j says when it
  proves nothing.
- **Pass 4, 2026-12-06,** on the sentences changed since pass 3: no findings.
- **The owner's rulings, 2026-12-06:** D1 to D4, the proposal in each. They are written into "Decisions", the status
  line, step 8 and "Not in this plan".
- **Pass 5, 2026-12-06,** on the rulings' text: 0 must-fix, 1 should-fix, 3 notes. All taken: row j no longer reads as
  if D2 were open; the §Q row names a reopen trigger, marked as proposed here; D2 says any other result of row j goes to
  the owner. The words "Proposed" stay beside the "Ruled" marks: each shows what was ruled on.
- **Pass 6, 2026-12-06,** the closing pass over the whole plan: no must-fix and no should-fix; 2 optional notes, not
  taken, for the owner at triage.
- **The owner's go, 2026-12-06,** and step 1 run. The status line says so, and step 1 now says what was run: one
  `src/main.rs` with cargo features, and Set P paced by the watcher thread's idleness, the set-up's rescan event counted
  apart. The measurement record lists the three differences from the text as approved.
- **Pass 7, 2026-12-06,** on those edits, in the same passes as the measurement record's review: 1 should-fix, taken
  (the status line said "(a) in each" where only D2 has lettered options); "cargo features" in the plural. Closed by a
  pass with no findings.
- **Steps 2 to 4, 2026-12-06:** the port on the branch `notify-9` (`1ee49651`); the local gates on Windows green (430
  tests passed, 0 failed); the change review, one pass, nothing to change; the branch pushed on the owner's word and CI
  dispatched by the owner, run 47648939271, green on three systems.
- **Step 5, 2026-12-06:** the walks on the Linux VM, the Windows VM and the owner's Mac
  (`docs/archive/walks/2026-12-06-notify-9-walk.md`). Row j did not reach the limit: 25 watchers for 25 repositories,
  and by a measurement on the Mac and a reading of `notify` the limit is 213 watched roots, not 21. Rows h and m did not
  show the refreshes that D4's second and fourth changes expected. A double refresh on some bursts was new.
- **Step 6, 2026-12-06:** the triage, six rulings by the owner, the recommendation in each (the walk record, *Triage*).
  D2's row in §Q is not written; the double refresh is accepted with a row there.
- **Step 7, 2026-12-06:** nothing to squash, the port and the walk record being one commit each; `main` fast-forwarded
  to the branch locally.
- **Step 8, 2026-12-06:** the records: `open-items.md` (§AV's row moved out, §Q's new row, §BG, notes on §AJ and §BA),
  `open-items-done.md` (§AV, §BG), the walk record's triage, the smoke checklist's note on a lock and unlock inside a
  second, the memory note on the dated check cut down to the Tauri hold. This plan moved to `docs/archive/plans/`.
- **Landed, 2026-12-06:** `main` pushed on the owner's word; CI on `main`, run 47680240658, green on three systems;
  the branch `notify-9` deleted on the owner's word, no pull request behind it.
