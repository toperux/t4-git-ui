# Plan: lift the `notify` hold — `notify` 9.0.0 with `notify-debouncer-full` 0.8.0

_Drafted 2026-12-06 against `origin/main` `de0d81e4`. Status: **draft, in review. Not started: it waits for the owner's
go.**_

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
  after the wait (`windows.rs:623-644`, `:930-935`; upstream #1051). That is the fix 8.2.2 carried. Read, not seen: the
  race was never observed here.
- **Windows, lost events now ask for a full refresh.** When Windows drops change details because the read buffer
  overflowed, 9.0.0 sends a rescan event (`windows.rs:723-728`), and the app then refreshes status and refs (`watch.rs`
  sets `rescan`; `src/store/statusStore.ts:213`). 8.2.0's `windows.rs` has no rescan at all: those events were lost
  without a word. The buffer grows from 16 KiB to 64 KiB for each watch. So a burst of file changes that used to be
  missed in part now costs one or more full refreshes. Not measured: step 5, row h.
- **All systems: a file created and removed inside the 250 ms debounce window now reports a removal.** 0.7 dropped both
  events. The app then refreshes where it did nothing before. Under `.git` the names the app filters (`*.lock`,
  `objects`, `fsmonitor--daemon`) stay filtered, so git's lock files still start nothing. The risk to rule out is a
  refresh that itself creates and removes a file the watcher reports, which would loop. Not measured: step 5, row f.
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
  the debouncer's rename pairing (the app uses `NoCache`, so renames arrive as a removal and a creation, as before).

## Decisions

**For the owner.**

- **D1. The pass mark of the measurement.** Proposed: 9.0.0 passes when, at both tree sizes, its median wait for the
  next change and its watcher thread's median CPU time are each at most twice 8.2.0's, in the same runs as November's
  (8.2.2 was 2.8 and 8.5 times 8.2.0's wait, and 8 and 21 times its CPU time), and when, in the paced runs that do not
  overflow the kernel's queue, its CPU time is at most twice 8.2.0's. Anything else stops the plan before any code
  changes and goes to the owner with the numbers.
- **D2. The macOS limit of 21 watched repositories,** if step 5 confirms it. (a) Accept it as a limit with a row in
  `open-items.md` §Q: no code; past the 21st open repository the Mac refreshes only by hand, and only the log says so.
  By notify's own account 8.2.0 past that count risked macOS closing unrelated files of the process, which the limit
  replaces with a clean refusal. (b) Raise the app's soft limit of open files at start on macOS (about ten lines and a
  direct `libc` dependency in `src-tauri`), which moves the limit to several hundred: new code in the start path, to be
  walked on the Mac. (c) Show the user when a repository has no watcher: a change to the interface, its own plan.
  Recommended: (a), since no one has reported opening that many repositories, with (b) as the row's fix if it is ever
  met.
- **D3. No Release dry run.** The release builds a universal macOS app, so it compiles `notify`'s new FSEvents backend
  for `x86_64-apple-darwin`, which CI (Apple silicon only) does not. Proposed: the Mac runs
  `cargo check -p git-core --target x86_64-apple-darwin` in step 5, and no dry run is made, because nothing in
  `release.yml` or the bundling changes. The other choice is a dry run after the merge, started and approved by the
  owner, about 25 minutes of runner time.

**Taken as obvious, for the owner to overturn.**

- A. The requirements are written `notify = "9"` and `notify-debouncer-full = "0.8"`, in the form of the manifest's
  other lines; the pin and its comment go.
- B. `watch.rs` keeps its `is_access()` test, with a clause in its comment that the default configuration no longer
  delivers such events and the test guards a later change of configuration. Smallest change.
- C. The measurement repeats November's runs (Set A) and adds paced runs that stay under the kernel's queue (Set P),
  which need no `sudo`, with one 8.2.2 run at each size in Set P as a control that the method shows the cost at all.
- D. The work is on a branch `notify-9` with no pull request; CI by dispatch on the branch; the merge is a fast-forward
  of `main`.
- E. The upstream behaviour changes under "What moves" are taken as they come and each is checked by a walk row; a row
  that fails stops the plan and goes to the owner.
- F. After the lift, later `notify` versions come through Dependabot's cargo group like any other crate.

## Steps

Nothing below starts before the owner's go. A push, and a dispatch of CI, each need the owner's word at that moment.

1. **Measure on the Linux VM.** No change to the repository.
   - The program, the tree builder and the run's steps are in November's record. Three cargo projects with the same
     `src/main.rs` except the constructor call: 8.2.0 with 0.7 (as in November), 8.2.2 with 0.7, and 9.0.0 with 0.8, the
     last set up exactly as the port sets up the app (`Config::default().with_timeout(250 ms)`, `NoCache`, a recursive
     watch on the root). The locks are recorded.
   - **Set A,** November's runs: 10 000 and 30 000 directories, `rm -rf` of the tree, then a probe file once a second;
     three runs for each of 8.2.0 and 9.0.0 at each size, alternating. The columns are November's: watch set up, `rm`,
     probe latency, probes written, thread CPU, events, rescan events, Info lines.
   - **Set P,** paced: the same trees, deleted one package directory at a time with a pause after every 50, so that no
     run has a rescan event; a run with one is thrown away and repeated with a longer pause. Three runs for each of
     8.2.0 and 9.0.0 at each size, and one run of 8.2.2 at each size. Measured: the watcher thread's CPU time from the
     start of the delete until it has been still for 5 s, and the probe latency after the last package.
   - The thread is found by its name; both versions name it `notify-rs inotify loop` (read).
   - The record: `docs/archive/walks/<date>-notify-9-measurement.md`, with the program's differences from November's,
     the raw rows, the medians, what was reasoned and what was not run.
   - **Stop:** D1's pass mark missed, or a run that errors: to the owner with the numbers, before step 2.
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
   - c. A rename of a tracked file from a terminal → the Changes list shows the removal and the new file.
   - d. A repository whose git directory lies outside its work tree (a linked worktree): `git worktree add` from a
     terminal → the row appears; a commit in the linked worktree → its refs refresh.
   - e. 2 000 files written into an ignored directory → no `git status` run and no `refs read` line follows (counted as
     in the smoke checklist's fsmonitor row: `GIT_TRACE` and the app log).
   - f. *Both.* No loop: after one outside edit, count the `git status` runs and `refs read` lines over 60 s of quiet;
     then `git worktree lock` and `unlock` at once (a file created and removed inside the window), and count again.
     Pass: a bounded count that ends, no more than on `main` plus one refresh for the lock pair. On a repository with
     `core.fsmonitor` on (Windows and the Mac), the checklist's fsmonitor row as written: none after the first 10 s.
   - g. *Both, Linux first.* The hold's case inside the app: an ignored tree of 10 000 directories in an open
     repository, `rm -rf` of it, then an edit to a tracked file → the edit shows within about 2 s, and the app log gains
     no flood of lines.
   - h. *Both, Windows.* A burst: 50 000 small files created as fast as a script can in an ignored directory. Record the
     `repo://changed` events with `rescan` true, the `git status` runs, and whether the window stays usable; then an
     outside edit shows as in row a. Pass: the window stays usable and the refreshes end with the burst.
   - i. *Both.* Open and close the same repository 30 times: the app's thread count (and on Windows its handle count)
     returns to its value before, within a few; no `watch error` line in the log.
   - j. *Both, the Mac.* The limit: a layout file that restores 25 small repositories; count the `watcher started` and
     `watcher unavailable` lines, and read the app's soft limit of open files (`launchctl limit maxfiles` and the
     running process). The result goes to D2.
   - k. *The Mac.* `cargo check -p git-core --target x86_64-apple-darwin` (D3).
   - The record: `docs/archive/walks/<date>-notify-9-walk.md`. No private host, user or session name in it.
6. **Triage** with the owner, one item at a time: every row that failed, every difference from `main`, everything a
session waved off.
7. **Merge:** fast-forward `main` to the branch locally; the push on the owner's word; CI on `main` green on three
systems. The branch is deleted after a lookup shows no pull request behind it, on the owner's word if it was pushed.
8. **Records,** reviewed until a pass finds nothing:
   - `open-items.md` §AV: the hold's row leaves; what stays open from the walks gets rows in a new dated section, each
     with a reopen trigger; §BA's Tauri row no longer waits on this plan;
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
- A Release dry run (D3), unless the owner rules for one.

## Review record
