# Plan: after v1 — open items (t4-git-ui)

_This is the one list of what is still open. The rows that were open on 2026-09-26, except §C's roadmap, were scheduled
in `2026-09-26-close-out-plan.md`. Rows added after that plan's phases 0–5 ran (the last on 2026-10-04) are not
scheduled: each waits on its reopen trigger or names its to-do. §Q's accepted limits wait on their reopen triggers._

_Done, fixed, walked and closed rows live in `open-items-done.md`, under the same section letters — a letter with
nothing open left is only there. When a row here is done, move it there. Accepted limits with a reopen trigger are open,
in §Q; those with none are closed, in the done file._

_This file's history is in `open-items-history.md`._

## B. Verification and release
- **Unticked smoke lines — recounted 2026-12-04: one**, BP 4 in `smoke-test-post-v1.md` (the fix batch's tooltip row:
  the Mac passed, Linux failed 0 of 4; kept open with §Z T15, G3 merged in, D33, D35). None in `smoke-test.md`. BU 1 was
  found unticked in that recount, though its walk of 2026-10-17 passed (`docs/archive/walks/2026-10-17-bu-walk.md`), and
  was ticked on 2026-12-04. AZ 11's Linux line was ticked 2026-10-06. Its macOS line was ticked 2026-10-04 in close-out
  Phase 5 (`docs/archive/walks/2026-10-04-phase-5-macos-walk.md`). AC ticked 2026-10-01 at the v0.10.15 release gate's
  AppImage half. BH 12 (the update badge in a new window) ticked 2026-10-01 at the v0.10.15 release gate. A grep for
  `- [ ]` also matches `smoke-test-post-v1.md:299`, which is prose. (Four records are marked `[n/a]` since close-out
  Phase 0; the three this machine could reach were walked in Phase 1 — both in the done file.)

- Linux (WebKitGTK) rendering: walked on 2026-09-05 under WSLg (Ubuntu 24.04, X11 backend) — fonts, both themes, graph,
  panels, styled scrollbars (thumb + hover), all the splitters (the walk said "five"; named 2026-10-04: the sidebar,
  grid/details and the details pane's two in History, files|diff and diff|message in Changes) and the dock drag,
  native-menu suppression (toolbar / panel header / statusbar / bare diff body → nothing; text field and selected diff
  text → GTK menu), app context menu on a commit row: all as on Windows. **Walked again 2026-09-27 on native Wayland**
  (Ubuntu 26.04.1, GNOME, a VMware guest; driven by WebDriver, the two GTK menus that should show checked by eye): all
  of the above pass except the dock's range and collapse, which were walked instead under automation on Xvfb, not with
  real Wayland input (`docs/archive/walks/2026-09-27-linux-wayland-rendering-walk.md` and its addendum). Real GPU
  hardware and a HiDPI panel: an accepted limit, moved to §Q (*Linux: real GPU hardware and a HiDPI panel not walked*),
  2026-09-28. **macOS rendering: walked 2026-10-04** in close-out Phase 5 on the owner's Mac (macOS 26.7.1, WKWebView, a
  debug build of `a6a7a76`): the same list, plus the native title bar above the toolbar, ⌘, ⌘W ⌘1 ⌘Q and a tab torn off
  — all pass; its findings were triaged (`docs/archive/walks/2026-10-04-phase-5-macos-walk.md`, M1).
- **The updater writes nothing to the app log.** A check, a download and an install left no line in the app log on
  Windows in the v0.10.16 gate (2026-10-03), which followed them only through the UI, process ids and file times (the
  Linux walk checked its log for `ERROR`/`WARN` only). Reasoned from the code: check, download and install errors reach
  only the UI (`AppError`, `commands/update.rs`), and only a failed relaunch is logged (`lib.rs:357`), so an update that
  fails on a user's machine before the relaunch leaves no trace of its stage. Nothing failed. **Reopen:** an update
  failure reported, or met in a walk, whose stage the log can't tell.

## C. Roadmap — v1 out-of-scope, unchanged, unscheduled
Custom titlebar (revisited in M6, native kept) · i18n · plugins.
- **Palette search prefixes** — `#` searches commits (subject / SHA), `/` opens a file in the Files
  tab. The first palette ships with actions, views, go-to-branch and recent repositories only. Moved from §J
  2026-09-28 (close-out Phase 2a decision).

## E. Added 2026-09-10 — dated decisions
- **`ubuntu-22.04` retirement — dated, and cross-repo.** **Parked until 2027-02-01** (the owner,
  2026-12-23): a plan for the replacement is queued and starts then; do not offer it before. Deprecated from
  **2026-09-17**, brownouts 2027-03-23 / -03-30 / -04-06 / -04-13, unsupported 2027-04-17
  (`actions/runner-images#14254`; dates checked 2026-12-23).
  `release.yml` builds Linux on it deliberately, for the glibc floor the `.deb` links against.
  `checks.yml` pins it only to match that matrix — it bundles nothing, it builds and tests, so the
  glibc reason never applied there; its comment claimed it anyway until corrected on 2026-09-11.
  Either way **do not switch to `ubuntu-latest`**: the replacement (a `container: ubuntu:22.04` job,
  or `cargo-zigbuild`) has to be picked once for all three t4 repos. Recorded in
  `docs/archive/plans/ci-alignment-round-2.md` §5; nothing breaks on the deprecation date itself.
  - (2026-09-27, updated 2026-10-05) **Whatever replaces it keeps `libwayland-client` out of the AppImage.** The build
    host's copy breaks newer hosts (`open-items-done.md` §P). The repack that stripped it went with tauri-cli 2.12.1,
    whose linuxdeploy (`07333c6`) excludes it itself; `release.yml`'s *Check the AppImage has no libwayland-client*
    fails the run if it comes back. Any older-than-the-user build host needs that check, a `container: ubuntu:22.04` job
    included.
  - (§K, 2026-09-16) **Still pinned** in `checks.yml:28` and `release.yml:116`, and **the sibling app
    is in exactly the same state** (asked and answered 2026-09-16: still pinned, no decision recorded,
    the reasoning lives only in its archived `ci-alignment*.md`). So the cross-repo decision is genuinely
    unmade. The deprecation is a **label warning, not a break** — the first hard failure is the
    2027-03-23 brownout. If the Linux leg moves into a `container:`, check rustfmt is in
    the image: the sibling app runs `Format` on the Linux leg only.
- **The Certum code-signing certificate expires 2027-09-22.** After that, Release fails on Windows — most likely at
  *Bundle and sign* (Certum's service won't sign with an expired certificate), else at *Check the Windows
  signature*; releases already signed stay valid (the signatures are timestamped). **Renew by 2027-08-22**, then
  update the thumbprint in `release.yml` (*Check the Windows signature*) and in the sibling app's. Added
  2026-09-30 (close-out Phase 1b, D5).

## Q. Accepted limits — open, each with a reopen trigger

_Added 2026-09-28 (`docs/archive/plans/2026-09-28-claude-md-wording-plan.md`)._
- **The rule:** an accepted limit with a reopen trigger is open and lives here; one with no trigger is closed and
  lives in `open-items-done.md`, in the section it came from or a new dated section. A row marked "do not
  re-offer" keeps that note here: it is raised again only if its trigger fires.
- **When one closes** (its trigger fired and it was fixed, or the trigger no longer applies): it moves to
  `open-items-done.md` §Q; the pointer at its origin stays.
- **Plans:** accepted-limit tables inside live plans stay in those plans. When a plan is archived, its accepted
  limits that have a reopen trigger move here, since archived plans are frozen.
- **Scope:** the rule covers this file, the done file and the plans. A smoke doc's inline "accepted" note describes
  a walk's expected result and stays where it is.

The rows moved in on 2026-09-28 came from elsewhere in this file and from the done file, and later rows from the
phases that accepted them; each origin keeps a pointer.

- **Linux: real GPU hardware and a HiDPI panel not walked.** The WebKitGTK rendering walks ran under WSLg
  (2026-09-05) and on a VMware guest (2026-09-27). Accepted 2026-09-27, until a report, in the Wayland rendering walk
  (`docs/archive/walks/2026-09-27-linux-wayland-rendering-walk.md`, *Not covered*). **Reopen:** a user reports a
  GPU-specific or HiDPI bug. *From §B, Linux rendering.*
- **F7 of the 2026-09-27 fix batch: no focus ring after Ctrl/⌘-only chords on WebKitGTK.** Focus moved by script
  back from a text field after only Ctrl/⌘ chords (a click, then Ctrl+K twice; a paste, then Ctrl+Enter in the
  commit window) comes back unmarked. Chromium is expected to ring it; unwalked. The fix would be to also mark in
  `focusin` when `relatedTarget` is an input or textarea. Accepted 2026-09-27 (the fix batch). **Reopen:** a
  report, or the next WebKitGTK focus work. *From `open-items-done.md` §O.*
- **Linux harness: ssh cases not covered under the moved `HOME`.** Other ssh hosts, a fetch/push through the app
  itself, the unisolated `~/.ssh`, and ssh signing under the moved `HOME` (the last two documented in
  `smoke-linux.md` §2). Accepted in the 2026-09-27 triage of the T4 row (ssh under the moved `HOME`).
  **Reopen:** a harness walk that needs one of them. *From `open-items-done.md` §P, the T4 row.*
- **AppImage fix untested on an Ubuntu 22.04 host and with the NVIDIA proprietary driver.** Accepted 2026-09-26 (the
  22.04 host) and 2026-09-27 (NVIDIA), in the AppImage plan (L5). **Reopen:** a report from either. *From §P, the
  AppImage row (now in the done file §P).*
- **AppImage always under XWayland; some GPUs need `WEBKIT_DISABLE_DMABUF_RENDERER=1`.** The app forces
  `GDK_BACKEND=x11` itself inside an AppImage (`src-tauri/src/main.rs`), since the GTK hook of tauri-cli 2.12.1 no
  longer does. On a VMware SVGA II guest, XWayland also needs `WEBKIT_DISABLE_DMABUF_RENDERER=1`; the system `.deb`
  under `GDK_BACKEND=x11` is blank too. Decided 2026-09-27: no `WEBKIT_DISABLE_DMABUF_RENDERER` switch in the app (it
  would slow every AppImage user); the README documents the variable instead. **Reopen:** a report that the README
  workaround isn't enough. The second trigger, Tauri's AppImage dropping the forced `GDK_BACKEND=x11`, fired with
  tauri-cli 2.12.1 (2026-10-04); the owner kept X11, always (N1 of `docs/archive/plans/2026-10-04-tauri-2.12-plan.md`),
  so the row stands. *From §P, the AppImage row (now in the done file §P).*
- **No timeout on git ops.** A stuck ssh or https op ends only on Cancel. By choice (triage 2026-09-27): a timeout
  would misfire on a slow fetch or clone. **Reopen:** a report of a hang the ssh fail-fast change doesn't cover.
  *From `open-items-done.md` §P, the ssh prompts row.*
- **A crash after the restore report still loops.** The report fires when the log walk starts
  (`repoStore.ts:347`); a crash later in the walk or the refs load happens after the breaker's mark clears.
  **Reopen:** a loop is reported that gets past the breaker. *From `open-items-done.md` §P.*
- **The breaker can trip without a crash.** A kill during a slow restore (any OS; on a bare Xvfb, the stall with a
  second window stuck on *Starting*, `open-items-done.md` §O) can't be told from a crash; and without single-instance
  (no session bus, `window.rs:287-288`), a second process finds the first one's live mark. Either way the session is set
  aside once, with the file kept. **Reopen:** a false trip is reported. *From `open-items-done.md` §P.*
- **`Ctrl+,` does nothing while the start screen opens a repository.** While a repository opens, the *Opening…*
  overlay (`App.tsx:232`, `z-index: 50`, above dialogs at 40, swallowing clicks) covers the start screen, so
  Settings opened then would sit invisible under it, holding the keyboard, until the repo window replaces it.
  Only Init (`StartScreen.tsx:94-96`) and the overlay's 150 ms fade-in are uncovered. Accepted 2026-09-28 (Q1), no
  code. **Reopen:** the gap feels long. *From §L (in the done file).*
- **macOS notarization: won't do for now.** Needs a paid Apple Developer account. The app is signed with the shared
  self-signed certificate (stable identity, so folder grants survive updates), and the release body carries the
  quarantine step. Closed 2026-09-26 (close-out Phase 0). **Reopen:** there is a Mac user. *From the done file §B.*
- **Push sends a bare branch name.** `git push origin main` is ambiguous when a tag is also named `main`. git
  refuses that push ("src refspec main matches more than one"), so nothing is ever pushed to the wrong place; the
  case is rare; and the fix — always `refs/heads/…` — makes every push preview longer, the line the user reads
  before confirming. Closed 2026-09-20, will not fix (the 2026-09-20 review, F4 / decision D5). **Do not
  re-offer** unless the trigger fires. **Reopen:** the refusal is reported as confusing. *From the done file §I.*
- **The `Menu.tsx` ceiling: a submenu panel takes the parent's width.** A submenu panel is `.menu`-wide, so the
  parent's width stands in for its width; the `ponytail:` comment in `Menu.tsx` still names it. Closed 2026-09-26,
  will not fix (close-out Phase 0). **Reopen:** a submenu's labels clip. *From the done file §I.*
- **A working-tree write in the 50 ms after an op isn't shown until Refresh.** `watch.rs` drops events stamped
  before `un-suppress + SUPPRESS_GRACE` as the operation's own, and the post-operation status read has already run.
  Narrowed 2026-09-21 (`bbb7e7f`, BD 18): inside the grace the watcher drops only the kinds the operation declared,
  so what is missed is a foreign write *of a declared kind* in those 50 ms — everything, for the operations that
  declare every kind (pull, merge, checkout). No person is that fast; a tool started by the commit can be, and since
  `cdba0d3` an operation ends while a hook's backgrounded child may still be writing. Accepted 2026-09-21 (Q12).
  The fix, when reopened: one more status read a grace after the operation ends, or classify by path instead of by
  time. **Reopen:** a report of a working-tree write missed after an op, e.g. from a hook's background child
  (trigger added 2026-09-28; the source names only the fix). *From the done file §N.*
- **Opening a dirty repository walks the graph twice.** `src/store/repoStore.ts:263`, `startLog({ kind: "all" },
  {})`, runs before the status is known (the line as of 2026-09-11). The fix needs `open_repo` to report
  dirtiness, and `status()` is the full scan (1.5 s at 47k tracked files, no early-exit "is it dirty" in libgit2),
  so it would trade a re-walk in the background, after the grid is up, for a scan the grid waits on. Clean
  repositories already walk once. Closed 2026-09-11, will not fix. **Do not re-offer** unless the trigger fires.
  **Reopen:** the walker learns to add the working-tree column without restarting. *From the done file §I (the
  reasoning is in its §E).*
- **A ref or remote dialog closes, and its input is lost, when its op is refused.** These dialogs call `onClose()`
  before `runOp` (e.g. `src/screens/RepoWindow/dialogs/RefDialogs.tsx:243-244`, `RemoteDialogs.tsx:29-30`); if another
  operation is running, `runOp` refuses with *Operation in progress* (`src/store/opsStore.ts:227-229`) after the dialog
  has closed. No known path to a busy refusal is left: the detached-HEAD banner's **Create branch…** button
  (`RepoWindow.tsx:366-367`, `banners.ts:53`) was the last ungated opener, fixed 2026-09-29 (`d7cfc61`; the row is now
  in the done file's §I). Every other opener is gated: the grid and sidebar menus (`RevisionGrid.tsx:310`,
  `Sidebar.tsx:428`, `:618`), the toolbar, the palette and Ctrl+B; shortcuts are ignored while a dialog is open
  (`useShortcuts.ts:36`); nothing starts an op in the background. Recorded in the worktrees + submodules notes (shipped
  2026-09-13). The fix, when reopened: stay open on a `busy` refusal, as `WorktreeDialogs.tsx:150-152` does (`runOp`
  already returns `error.kind === "busy"`; the source's "`ran` flag on `runOp`" is superseded). **Reopen:** it bites — a
  report of a dialog closing on a refused op. *From the done file's context notes.* **Reached again 2026-10-08** (the
  app-wide fixes, §AG T15, W1): the backend `checkout` now refuses mid-merge, cherry-pick, revert or rebase, and *Create
  branch…* with *Check out* ticked closes before that refusal (`RefDialogs.tsx:57-60`), so its typed name is lost (seen
  in BR 3 on Windows, `docs/archive/walks/2026-10-08-br-walk.md`); the other checkout dialogs lose only a pick. A walk
  sighting, not a user's report: kept as accepted by the owner. The fix, when reopened, then also covers a `refused`
  error.
- **The crash breaker doesn't catch a webview-only crash.** It catches the app process dying. If only the webview
  dies (WebView2's renderer process, WebKit's web process) while the app lives on, the window goes blank, and
  closing it counts as that window's report (`window_closed` settles it by design), so a repository that kills just
  the renderer on load still loops. Catching it would need each webview's crash event (WebView2 `ProcessFailed`,
  WebKitGTK `web-process-terminated`): no Tauri event carries it, so platform code through `with_webview`.
  Accepted 2026-09-29. **Reopen:** a renderer-crash loop is reported. *From close-out Phase 2a's change review (L1).*
- **The newer blame or history read can lose the cancel race to an older one sent in the same instant.** Each read
  cancels the one before it in the order the requests start (`RepoHandle::supersede_blame` / `supersede_history`),
  but each invoke is its own task on the multi-thread runtime, so two sent in the same JavaScript tick can start in
  either order; the newer then ends *Cancelled*, shown in the grid or the blame pane. No caller sends two in one
  tick today. Accepted 2026-09-29. **Reopen:** a *Cancelled* shows for the current blame or history. *From close-out
  Phase 2a's change review (L2).*
- **The sidebar comes back at its last actual width, not only a dragged one.** A width is kept across a view switch
  that hid the sidebar (`RepoWindow.tsx`, the `width` ref), from the panel's `onResize`, so a width a narrow window
  squeezed comes back squeezed; a 0-px report (a minimised window) is ignored. Recording only drags would need
  gesture tracking like the output dock's. Accepted 2026-09-29. **Reopen:** a sidebar comes back at a width the
  user didn't set. *From close-out Phase 2a's change review (R4).*
- **An older history call can restart a newer one's walk.** `start_log` takes the log generation (`LogCache::begin`)
  after `compute_labels`, so of two quick path calls the older one, finishing its labels last, takes the newer
  generation and stops the newer walk; its own `path_history` is then cancelled, and the newer view's next page
  fetch sees a stale generation and restarts its walk (`repoStore.ts:286-288`). At most a brief reload of the
  newer history. Accepted 2026-09-29. **Reopen:** a history view flickers or reloads after quick path changes; the
  fix is to take the generation at the top of `start_log`, with the token swap. *From close-out Phase 2a's change
  review.*
- **Two stacked dialogs would both close on one Esc.** Each open `Dialog` adds a capture-phase document `keydown`
  listener for Esc on `<body>` (`Dialog.tsx`), and `stopPropagation` doesn't stop other listeners on the same node.
  The app never stacks dialogs today (`DialogHost` renders one; the start screen's Clone and Settings exclude each
  other; Commit & Push swaps in one commit). Accepted 2026-09-29. **Reopen:** a flow opens a dialog over another;
  then act only when this form is the last `form[role=dialog]`. *From close-out Phase 2a's change review.*
- **The sidebar-width test mocks `react-resizable-panels`.** jsdom can't lay out panels, so `RepoWindow.test.tsx`
  stubs the library; that a real drag reports `onResize` in pixels was checked by smoke group BH 10 and the
  library's types only. Accepted 2026-09-29. **Reopen:** a `react-resizable-panels` upgrade — re-walk BH 10. *From
  close-out Phase 2a's change review.* **2026-11-11:** the trigger fired with #41 (4.15.0 → 4.16.1), and BH 10 was
  re-walked on the Windows VM: pass (row a of `docs/archive/walks/2026-11-11-deps-41-42-walk.md`). No BH 10 re-walk
  was found for the library's four earlier moves since the row was accepted: to 4.14.2 (`5204425c`, 2026-10-05),
  4.14.4 (#32, `1fa34308`), 4.14.6 (#34, `267de797`) and 4.15.0 (#37, `4e9bc10a`). The row stands for the next
  upgrade. (The plan writes 4.14.1 for the first move: that is the commit's floor, and the lock took 4.14.2.)
  **2026-11-13:** the trigger fired again with #46 (4.16.1 → 4.21.0), and BH 10 was re-walked on the Windows VM: pass
  (row a4 of `docs/archive/walks/2026-11-13-deps-npm-walk.md`). The row stands for the next upgrade. **2026-12-05:** the
  trigger fired again with #55 (4.21.0 → 4.27.0), and BH 10 was re-walked on the Windows VM: pass (row a4 of
  `docs/archive/walks/2026-12-05-deps-54-55-walk.md`). The row stands for the next upgrade. **2026-12-12:** the trigger
  fired again with #62 (4.27.0 → 4.27.2), and BH 10 was re-walked on the Windows VM: pass (row a4 of
  `docs/archive/walks/2026-12-12-deps-58-61-62-walk.md`). The row stands for the next upgrade.
  **2026-12-22:** the trigger fired again with #67 (4.27.2 → 4.27.4), and BH 10 was re-walked on the Windows VM: pass
  (row a4 of `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`). The row stands for the next upgrade.
- **A Flatpak or snap build would need its own way to start host programs.** The 0.10.14 scrub (`host_command`)
  handles an AppImage's environment only; inside a Flatpak or snap sandbox a host program is reached through
  `flatpak-spawn --host` or not at all. None is planned. Accepted 2026-09-29. **Reopen:** a Flatpak or snap build is
  planned. *From the 0.10.14 hotfix plan's triage (T6).*
- ***Open* inside an AppImage parks one thread per open while `xdg-open` runs.** `open_on_host`
  (`src-tauri/src/commands/repo.rs`) skips the `open` crate's double fork: `git_core::tools::detach`'s thread waits
  on `xdg-open`, which in its generic fallback can wait for the opened program. A parked thread costs little, and
  opens are user clicks. Accepted 2026-09-29. **Reopen:** the thread count or memory grows noticeably over a long
  session. *From the 0.10.14 hotfix plan's triage (T7).*
- **A blame test failed once on Windows inside the test helper's `index.add_path`** — its reopen trigger fired
  twice on 2026-10-01; no longer an accepted limit, moved to §V (*A Windows flake inside `TempRepo` test helpers*).
  *From the 0.10.14 hotfix's change review (triage T-B).*
- **Inside an AppImage, every process the app starts is forked, not `posix_spawn`ed.** Two causes, both from the
  0.10.14 hotfix (`crates/git-core/src/lib.rs`): std forks whenever a child's `PATH` is changed and the program is
  named without a path, and `host_env` always rewrites `PATH` inside an AppImage (git by default, the tools' `sh`,
  `xdg-open`, the VS Code fallback); `drop_inherited_fds`' `pre_exec` hook makes std fork the rest (the relaunch,
  a git path set in Settings). Each start copies the app's page tables: reasoned at about 1–3 ms, not measured.
  Under strict overcommit (`vm.overcommit_memory=2`) a fork of a large process can fail with `ENOMEM` (reasoned, not
  seen). Linux AppImage only. Accepted 2026-09-29. **Reopen:** AppImage users report slow status or refresh on Linux,
  or a spawn failing with out-of-memory — then measure spawns against 0.10.13. *From the 0.10.14 hotfix's change
  review (pass 7, after the BI 8 re-walk).*
- **The end-to-end file-handle test's control doesn't go through git.** `crates/git-core/tests/host_env.rs` checks
  that an inherited pipe reaches a plain `test` before the fake mount and doesn't reach git's alias after it; if git
  or `sh` ever closed inherited descriptors themselves, the test would pass without the hook. git's `run_command`
  closes none today, and with the hook's call removed the test failed (run on WSL, 2026-09-29). Accepted 2026-09-29.
  **Reopen:** a git upgrade changes how it starts hooks or aliases — then run the same alias before the mount as the
  control. *From the 0.10.14 hotfix's change review (pass 8).*
- **One unexplained crash-reporter entry at an AppImage quit.** At the Quit that ended the final build's BI 1–7 walk
  on the VM, apport logged *executable was modified after program start*, 28 ms before the unmount: most likely a
  process running from the image (the app or a WebKit helper) crashed as it exited (reasoned, not verified; the
  process and signal weren't recorded). No dialog. Not reproduced in 6 later quits (the same spawn-heavy sequence with
  and without strace, and on the desktop); in the five on Xvfb all three image processes held the keepalive. Details:
  `docs/archive/walks/2026-09-29-group-bi-walk.md`. Accepted 2026-09-29. **Reopen:** it is seen again, or a user
  reports a crash at an AppImage quit — then run with `strace -f -e trace=none -e signal=all` attached from launch
  through the quit. The same entry came from a 0.10.13 AppImage (no fd change) stopped with SIGTERM, 111 ms before its
  image unmounted, during the v0.10.14 gate (`docs/archive/walks/2026-09-29-v0.10.14-release-gate-linux.md`), so it
  isn't unique to the hotfix. *From the 0.10.14 hotfix's BI re-walk.*
- **What the Release build still fetches unpinned.** `toolchain: stable` (whatever rustup resolves that day); the apt
  packages, unpinned and with no version floor (`squashfs-tools`' floor, triage U5, went with the AppImage repack at
  tauri-cli 2.12.1), `python3-cryptography` an import check; and two downloads the Windows bundler makes during *Bundle
  and sign* with the keys in env, `nsis-3.13.zip` and `nsis_tauri_utils.zip` v0.6.1 (`nsis_tauri_utils.dll` v0.5.3
  before bundler 2.11.0; both from `tauri-apps` GitHub
  releases; the DLL is then signed with our certificate as an NSIS plugin; `nsis-3.11.zip` seen in dry run
  36674994686's log, `nsis-3.13.zip` in 41004735897's). The
  bundler checks both against a SHA-1 (read in tauri-bundler 2.9.4, `nsis/mod.rs`; 2.10.1, which tauri-cli 2.12.1 locks,
  has the same URLs, `nsis_tauri_utils` v0.5.3; 2.10.2, which tauri-cli 2.12.2 locks, has `nsis/mod.rs` byte-identical,
  and dry run 38902302809's Windows leg made the same two downloads). The `Downloading` check on the bundle log runs on
  Linux only, so a third Windows download would not be caught. Accepted 2026-10-01 (close-out Phase 1b, triage T3).
  **2026-10-30:** the toolset is `nsis-3.13.zip` since bundler 2.10.3 (tauri-cli 2.12.3, #34); the bundler still
  checks its SHA-1. Dry run 41004735897's Windows leg made exactly those two downloads. Re-accepted 2026-10-23 by the
  owner (D9 (a) of `docs/archive/plans/2026-10-23-deps-35-34-plan.md`), same reopen trigger. **2026-10-31:** bundler
  2.10.4 (tauri-cli 2.12.4, #37) changes no file under `nsis/` but the template and language files, so the trigger
  does not fire (D7 of `docs/archive/plans/2026-10-30-deps-36-37-38-plan.md`); dry run 41168581743's Windows leg
  made exactly the same two downloads, `nsis-3.13.zip` and `nsis_tauri_utils.dll` v0.5.3. No re-acceptance.
  **2026-12-06:** bundler 2.10.6 (tauri-cli 2.12.6, #55) changes no download address or hash (`nsis/mod.rs`'s five
  constants are the same as in 2.10.4, read), so the trigger does not fire
  (`docs/archive/plans/2026-12-04-deps-54-55-plan.md`); dry run 47609076207's Windows leg made exactly the same two
  downloads, `nsis-3.13.zip` and `nsis_tauri_utils.dll` v0.5.3. No re-acceptance.
  **2026-12-11:** bundler 2.11.0 (tauri-cli 2.13.0) fires the trigger: the plugin's fetch moves to
  `nsis_tauri_utils.zip` v0.6.1, and the bundler now first takes a `makensis.exe` found on `PATH` or under `NSIS_PATH`,
  with no hash check (read in its `nsis/mod.rs`). Re-accepted 2026-12-07 by the owner (D2 (a) of
  `docs/archive/plans/2026-12-07-tauri-2.13-plan.md`), with a check added to *Bundle and sign*: on Windows it fails if
  `makensis` is on `PATH` or `NSIS_PATH` is not empty. Dry run 48867496491's Windows leg passed the check and made
  exactly two downloads, `nsis-3.13.zip` and `nsis_tauri_utils.zip` v0.6.1. Same reopen trigger.
  **2026-12-22:** bundler 2.11.1 (tauri-cli 2.13.1, #67) changes `nsis/mod.rs` in its tests only, so the two downloads
  keep their addresses and hashes and the trigger does not fire (read by a reader agent;
  `docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`). Dry run 51130926333's Windows leg made the same two downloads,
  `nsis-3.13.zip` and `nsis_tauri_utils.zip` v0.6.1. Since 2.11.1 the Linux GStreamer plugin is also carried inside the
  bundler, and the workflow's pin and fetch of it were removed (D5 (a) of that plan; four pinned tools remain). The dry
  run's `.deb` and `.rpm` each hold the plugin with the sha256 the removed pin had
  (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The merges and the dry run*). No re-acceptance. Same reopen
  trigger.
  **Reopen:** a bundler change moves either fetch or adds a Windows download, or a toolchain release breaks the build.
  *From Phase 1b's change review (`docs/archive/plans/2026-09-30-phase-1b-plan.md`, "Not in this phase").*
- **On Linux and macOS a tool open holds the repository's git2 lock ~300 ms.** Detecting an early-failing custom
  tool (exit 126/127 within 300 ms, unix only) waits under the lock; other git2 reads of that repository stall
  meanwhile. A `ponytail:` comment in `crates/git-core/src/tools.rs` names it. Accepted 2026-10-01 (close-out
  Phase 2b, D4). **Reopen:** a report of a stall while opening a tool — then narrow the lock (spawn after it's
  dropped). *From the 2026-10-01 Phase 2b plan (row 3), §S.*
- **A custom tool that exits at once for another reason still shows *Opened*.** The 300 ms exit-126/127 check
  (unix only) misses the Windows `.cmd` shim with a missing target, a user-typed macOS `open -a`, and any early
  exit other than 126/127. Accepted 2026-10-01 (close-out Phase 2b, D17). **Reopen:** a report of a silent failed
  tool start. *From the 2026-10-01 Phase 2b plan (row 3), §S.*
- **Arrowing over a clipped menu row wraps it and moves the rows below.** A keyboard-focused menu row whose name
  clips past 280 px grows to 2+ lines while focused, shifting every row below it. Accepted 2026-10-01 (close-out
  Phase 2b, D5). **Reopen:** a report, or a menu whose rows commonly clip. *From the 2026-10-01 Phase 2b plan
  (row 4), §M.*
- **Changes lists a non-UTF-8 path under a replaced name; staging it, its diff and its history fail.** The Files
  tab now skips non-UTF-8 paths and says so (a count note); Changes still lists them under a replaced name, since
  hiding a change is worse than a failing stage. Accepted 2026-10-01 (close-out Phase 2b, D11(a)). **Added
  2026-10-03 (close-out Phase 3, Q26):** a staged rename whose old name isn't UTF-8 reads as its new path Added. The
  panel's rename hint carries the old name lossily, so the commit panel's two-path diff finds no Deleted side and
  shows the new path Added with no rename header (the whole-repository rebuild before Phase 3 paired it); line
  staging stays consistent with what is shown. On Windows only for a name already in the index. **Reopen:** a
  report. *From the 2026-10-01 Phase 2b plan (row 11), §I.*
- **A kill during the interactive rebase's read pass leaves the changes in the autostash until Abort.** The read
  pass (listing the todo) runs a real `rebase -i --autostash`; git's clean-tree check precedes the editor, so the
  read pass needs the flag. Proven recoverable (`git rebase --abort`) by a unix test. Accepted 2026-10-01
  (close-out Phase 2b, D12). **Reopen:** a stranded autostash is reported, or the dock's Cancel becomes reachable
  during the read. *From the 2026-10-01 Phase 2b plan (row 12), §I.*
- **Closing a window lets its repository's running op finish unseen.** `drop_repo` (from `close_repo` or a closed
  window) never cancels an in-flight op; letting it finish is the safer failure — killing a rebase, merge or commit
  halfway strands exactly the autostash row's state. The comment on `drop_repo` is corrected to say so. Accepted
  2026-10-01 (close-out Phase 2b, D13). **Amended 2026-10-03 (close-out Phase 3, T7, L5, Q20):** the status scan is
  now the exception — a close cancels it and kills its git. And a reopened handle's ops wait for a stat-cache repair
  or an op the closed one left running, instead of overlapping it: the op lock (`scan_lock`) is shared by every handle
  on one git directory, and `mutate` holds it for the whole op (`src-tauri/src/commands/stage.rs:56-77`). No `Busy`
  shows while such an op waits; its own spinner or progress bar runs until the other op ends. See also *The
  stat-cache repair holds `index.lock` for its run* below. **Reopen:** an op left running by a closed window reported
  finishing unseen, or a request to stop an op by closing its window. *From the 2026-10-01 Phase 2b plan (row 13),
  §I.*
- **After a selection shrinks to one row by itself, the header offers Stage all.** The Changes header shows
  *Stage selected* / *Unstage selected* only at 2+ rows selected; if the selection shrinks to one without a header
  action (staging one of two selected rows with its own +, or a watcher refresh), the header silently reads
  *Stage all* — still true when clicked, and Unstage undoes it. Accepted 2026-10-01 (close-out Phase 2b, D14).
  **Reopen:** a walk or report stages the whole list meaning the shrunken selection. *From the 2026-10-01 Phase 2b
  plan (row 14), §I.*
- **Commit can be enabled for a moment after an external merge abort; git refuses.** The staged count (status) and
  the merging flag (refs) refresh separately; the conflicts pairing's `stranded` is now guarded by `freshStatus`,
  but `canCommit` isn't — guarding it too would grey Commit for one status scan at every merge/rebase start and
  end. Accepted 2026-10-01 (close-out Phase 2b, D15). **Reopen:** a failure toast traced to that window. *From the
  2026-10-01 Phase 2b plan (row 15), §I.*
- **A mouse-opened menu's unmarked first item is still activated by Enter.** After grid arrows, a mouse
  right-click opens a `ContextMenu` with its first item focused but no longer keyboard-marked (row 4's fix,
  `b1241e4`: a pointer-opened menu no longer marks its first item); Enter still activates it, same as a
  mouse-only session on `main`. Accepted 2026-10-01 (close-out Phase 2b triage, B1). **Reopen:** a report of an
  unintended action from Enter after a right-click. *From the Phase 2b triage.*
- **`DetailsPane` double-mounts under React StrictMode in dev, while blame is shown under a path filter.** Dev-only;
  harmless duplicate work. Accepted 2026-10-01 (close-out Phase 2b triage, B4). **Reopen:** it confuses
  development. *From the Phase 2b triage.*
- **The Files tab's first visit to a commit takes ~270–300 ms at ~100k files.** Each commit's listing is fetched,
  sent and built once (a revisit, an expand or a collapse then takes 20–30 ms). Measured 274 ms median (worst 300)
  on `perf-synth` in smoke group BL 7, after fix 6a (Stage A: 407 ms clean, 520 ms with 12k working-tree changes).
  Accepted 2026-10-02 (close-out Phase 3, B3); rejected: a per-folder lazy listing (a large change for the least-seen
  case) and a binary payload (gain unmeasured). **Reopen:** a first visit reported slow, or measured ≥ 250 ms on a
  repository well under 100k files. *From close-out Phase 3 (row 6a).*
- **Some ref moves still take the merged badges' full walk.** Fix 1b keeps the badges as a reachability matrix over the
  tip oids and adds a new tip with one hiding walk; a backward move, a reset, an amend, a new branch or a fetched branch
  based on a commit no boundary tip reaches, and a fetch moving more than 16 tips fall back to the full walk: a walk of
  491–614 ms in a refs read of 549–660 ms on `perf-synth` and `perf-git` (BL 1's backward moves). The commonest in the
  UI are the grid's *Create branch here…* and *Reset … to here…* on a non-tip row. A `ponytail:` comment in
  `crates/git-core/src/refs.rs` names it. On a history with clock skew (a commit stamped older than its parent; git/git
  has some) the full walk can lose reachers, and the hiding walk also leans on dates (reasoned), so the two paths can
  differ there; BL 1 compared badges on `perf-synth` only (no skew). Accepted 2026-10-02 (close-out Phase 3, L1).
  **Reopen:** a sidebar reported late after one of those actions on a real repository, or a merged badge reported wrong.
  *From close-out Phase 3 (fix 1b).*
- **A few stale index entries are re-hashed by every status scan.** Scans no longer write the index (D-1); the stat
  cache is repaired (`git update-index -q --refresh`) only after a scan whose git run took ≥ 1 s (`REFRESH_AFTER`). A
  few stale entries that don't make a scan that slow are re-hashed by every scan until a slow scan or a terminal
  `git status` refreshes them (cheap: the stale files only). Accepted 2026-10-02 (close-out Phase 3, L2). **Reopen:**
  warm scans measured or reported slow on a real repository with no repair following. *From close-out Phase 3
  (fix 3).*
- **The app's status scans don't save `core.fsmonitor` / `core.untrackedCache` state.** Both still apply to the scan,
  but a lock-free scan (`GIT_OPTIONAL_LOCKS=0`) writes no index, so their saved state (the fsmonitor token, the
  untracked cache) isn't updated by it (reasoned, not measured). Accepted 2026-10-02 (close-out Phase 3, L3).
  **Reopen:** a repository with either set reported or measured slower to scan in the app than `git status` in a
  terminal. *From close-out Phase 3 (fix 3).*
- **The stat-cache repair holds `index.lock` for its run.** Only after a slow scan (≥ 1 s): an app op started meanwhile
  waits for it, and a terminal `git add` during it fails on `index.lock`. It took 0.5–7.2 s in the BL walks (2.8 s
  after all 100k files of `perf-synth` were touched, on Windows). Its lock is shared by every handle on one git
  directory (L5), so a reopened repository's ops wait for it too — *Closing a window lets its repository's running op
  finish unseen*, above. Accepted 2026-10-02 (close-out Phase 3, X2); rejected: running it outside the op lock (the
  app's own ops would then fail on `index.lock` instead of waiting). **Reopen:** an `index.lock` error reported from a
  terminal during the app's repair, or an op reported waiting on one. *From close-out Phase 3 (fix 3).*
- **While no stat-cache repair has run, every status scan re-hashes the stale files.** A repair is skipped while an op
  holds the lock, records nothing when it fails on a terminal's `index.lock` (exit 128), and backs off after a scan
  that is still slow after one (D-3, D-4: at most one per 5 minutes, D-6). Until one runs, every scan re-hashes the
  stale files: ~6 s per scan at 100k files touched (`git status` measured 5.9 s; BL 4's stale scan 4.8 s). Accepted
  2026-10-02 (close-out Phase 3, L4). **Reopen:** repeated `slow status` lines with no `status repair` between them
  on a real repository. *From close-out Phase 3 (fix 3).*
- **A staged rename can read differently in Changes and in History.** Changes' rows follow git's status (fix 3), and
  a staged rename's diff in the commit panel always pairs (L6). History and the commit panel's staged line counts
  (`changed_files(Staged)`) keep libgit2's rules: near the similarity threshold (reasoned), and for a symlink or
  score-0 rename, they show the file added + deleted where Changes shows a rename. A staged submodule move
  (`git mv sub sub2`) has no blobs to pair: the commit panel's diff shows only its new path Added, with no rename
  header, under an `old → new` row (Q19). Accepted 2026-10-02 (close-out Phase 3, L6, Q19). **Reopen:** a report of a
  rename shown one way in Changes and another in its diff or in History. *From close-out Phase 3 (fix 2).*
- **Above 3000 edited renames, a staged move reads as Added + Deleted in Changes.** The scan runs with
  `status.renameLimit=3000` (L7: measured with git 2.55 on 3000 files moved, renamed and edited — 0 pairs at the
  default 1000 in 0.11 s, all 3000 unlimited in 3.9 s per scan; quadratic, ~40 s at 10k extrapolated). Above it git
  pairs none of the renames with new names, while libgit2 still pairs per target (verified with git 2.55, libgit2's
  `diff_tform.c` read by the review), so such a move reads Added + Deleted in Changes and as a rename once committed,
  in History. Accepted 2026-10-02 (close-out Phase 3, L7). **Reopen:** a report of a move of more than 3000 renamed
  files shown unpaired. *From close-out Phase 3 (fix 3).*
- **`linked.rs:120`: the worktree / submodule snapshot has no cache.** `snapshot` opens a repository per worktree and
  re-reads every submodule on each refs refresh. It runs unawaited after the refs read, so its cost is a late
  Worktrees / Submodules section, not a late branch list. Measured 2026-10-01 on `perf-linked` (30 worktrees, 20
  submodules): `linked read` 112.8 ms median after F5 (worst 113.5), 107–109 ms on a relaunch, 448 ms once on a cold
  first launch. Closed as measured fine 2026-10-02 with its `ponytail:` comment kept, an accepted ceiling (close-out
  Phase 3, Q16). **Reopen:** a warm `linked read` ≥ 250 ms. *From §I.*
- **Fix 1b's reachability matrix grows with the square of the distinct branch tips.** Measured 2026-10-02 on
  `perf-b3000` (`perf-repo.mjs --branches 3000`: 3002 distinct tips on one line of history, the densest shape): the
  matrix held between refreshes costs +150 MB of private memory (~33 bytes a pair, ~4.5M pairs), and every refresh, a
  ref change or not, ~170 ms of `retain` plus the bitset fill, inside a 1.9 s refs read whose other ~1.6 s is the
  collect fix 1b doesn't touch. 0.10.15 on the same fixture: 87–113 s per refresh. At ~333 distinct tips
  (`perf-synth`) the matrix costs 2–3 ms and no measurable memory; ~17 MB at 1000 dense tips is reasoned, not
  measured. Accepted 2026-10-02 (close-out Phase 3, Q25); rejected: storing the cached matrix as bitsets now, and
  skipping the refill on an unchanged tip set. **Reopen:** a repository with ≥ 1000 branches reported slow or
  memory-heavy, or a refresh measured ≥ 250 ms in the matrix. *From close-out Phase 3 (fix 1b).*
- **A status scan or stat-cache repair running when the app exits can outlive it.** On Quit, or the last window
  closing, a scan or repair runs on until it ends. `drop_repo` never stops a repair
  (`src-tauri/src/commands/repo.rs:177-179`), and whether it even runs on Quit is unresolved: `on_window_destroyed`
  drops each repository before its `exiting` check (`src-tauri/src/lib.rs:121-131`), but the macOS walk logged no
  `closed repo` on ⌘Q in 3 launches (measured); a scan's kill may not land before the exit either (reasoned). The
  repair took 0.5–7.2 s in the walks and holds `index.lock` until done; killing it mid-write would leave a stale
  lock. Accepted 2026-10-03 (close-out Phase 3 triage, C-1). **Reopen:** an `index.lock` error reported right after
  quitting. *From close-out Phase 3's change review.*
- **A commit takes ~170 ms to its toast and ~240 ms to the sidebar on a large repository.** On `perf-synth` (BL 1's
  re-walk): click → toast ~170 ms, click → sidebar 233–247 ms; the refs read after it is ~60 ms, so the rest is the
  commit itself. Accepted 2026-10-03 (close-out Phase 3 triage, C-4). **Reopen:** a commit measured or reported
  ≥ 250 ms from click to toast. *From close-out Phase 3's BL walk.*
- **Tab adoption is Windows-only.** `window_at` (`src-tauri/src/commands/window.rs:627`, its `ponytail:` comment)
  answers only on Windows, so on macOS and Linux a tab dropped on another window's tab strip opens in a new window
  instead of moving there, and a window's only tab dropped on another window does nothing (smoke `:1660-1663` and
  `:1666-1670`, the ⌂ rows). The way round is two steps: close the tab, then open the repository from Recents in the
  other window (opening a repository open elsewhere only brings that window forward, `:1650-1651`). Rejected: building
  it on macOS (`objc2` / `objc2-app-kit`, already in `Cargo.lock`) and on X11 (`x11rb`, likewise) — native code with
  Cocoa's bottom-left, point-scaled coordinates that only a Mac walk could prove; Wayland hides the global pointer
  position. Accepted 2026-10-04 (close-out Phase 5, D1; triage T7). **Reopen:** a macOS or X11 user asks to drag a tab
  into another window. *From §I (the `ponytail:` ceilings).*
- **A screen reader's click opens a dropdown or submenu unmarked.** Since close-out Phase 5 D6 every menu marks its
  first item only when the last input was a key (`lastInputWasKey()`). A click that a screen reader fires with no
  keydown first (NVDA's browse mode, VoiceOver's VO+Space) now opens the menu with its first item focused but not
  highlighted; the old opener rule happened to cover it. The focus and the accessibility tree are unchanged: visual
  only. Reasoned, not tried with a screen reader. Accepted 2026-10-04 (close-out Phase 5 triage, T1). **Reopen:** a
  screen-reader user reports a missing menu highlight. *From close-out Phase 5's change review.*
- **One tear-off drag right after a relaunch made no window.** On the Mac (`cac41ed`, the BN 8 walk), the first drag
  after a relaunch left the tab in its strip and opened no window; not reproduced. Accepted 2026-10-04 (close-out Phase
  5 triage, T24). **Reopen:** a tear-off that does nothing is reported, or seen a second time. A data point, not counted
  as the second sighting (the owner, 2026-10-06): 1 of 43 XTEST tear-off drags on the Linux VM's bare Xvfb (no window
  manager, a setup the same day showed to be unreliable) made no window
  (`docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`, job 4). *From close-out Phase 5's BN walk
  (`docs/archive/walks/2026-10-04-phase-5-macos-walk.md`).*
- **Tear-off across two displays not walked.** A torn-off window is clamped to the screen under the drop point
  (close-out Phase 5, triage T10/T11): physical units on Windows, logical ones on macOS and Linux, where a screen's
  physical rect is its logical one times its own scale. Walked on one display only (the Mac and the Windows VM have
  one each, BN 8); which screen it lands on with two, and mixed scales, is reasoned from the tao / tauri source, not
  measured. Accepted 2026-10-04 (BN 8 ticked on the owner's word). **Reopen:** a second display is available for a walk,
  or a torn-off window is reported opening on the wrong screen. *From close-out Phase 5's BN walk.*
- **On X11 with a window manager, a torn-off window can overhang an edge by about a title bar.** `place()` clamps the
  size the window was built with plus its decorations as read (`src-tauri/src/commands/window.rs`), and on X11 the
  window manager adds its frame only after the window is mapped, so the clamp is short by it: dropped at the bottom or
  right edge, the window can stick out by about a title bar. Reasoned from the code, not measured: the Linux VM's Xvfb
  has no window manager (BN 8 on `4705c6c` was flush there); Windows and macOS read their frame up front and were
  measured flush. Accepted 2026-10-04 (close-out Phase 5 triage, T27). **Reopen:** a clipped title bar is reported, or a
  walk under a window manager measures it.
- **With no main window, a torn-off window can overhang by up to about 100 px.** `spawn` copies `main`'s size into the
  new window; with `main` closed (a tear-off from a second window) the builder gets none, so Tauri's default (800 × 600,
  reasoned) is used, while `place()` clamps the 700 × 500 floor in its stead (its `ponytail:` comment): near the
  bottom-right corner the window can overhang by the difference. Reading the real size isn't safe there (an X11 window
  not yet configured reads tiny, the bug `4705c6c` fixed). Fix sketch: always give the builder a size. Reasoned, not
  walked. Accepted 2026-10-04 (close-out Phase 5 triage, T29). **Reopen:** reported, or the next change to the
  tear-off code.
- **On X11 with no window manager, a `main` saved bigger than the screen can launch stuck on the start spinner.**
  Measured 2026-10-04 on the Linux VM (Xvfb 1600 × 1000, WebKitGTK 2.52.6): saved at 1700 × 1100, 13 of 14 launches on
  `4705c6c` stalled, and 3 of 3 on `a6a7a76` (v0.10.17's source), so it predates Phase 5. The page's JavaScript and
  rendering run on, but its calls to Rust never arrive (an `invoke` from the stuck page goes unanswered and unlogged);
  Rust's threads are idle, not deadlocked. A resize WebKit acts on wakes it. Under openbox the window manager shrinks
  the window to the screen and 3 of 3 loaded. **Measured 2026-10-06** (jobs 4–6,
  `docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`): the trigger is window area, with a threshold between
  1.73 and 1.87 Mpx (not "the further past the screen, no fixed threshold" as first guessed). Under gdb the main thread
  is waiting on an X reply (`XGetWindowProperty`, `net_wm_hint`), not a deadlock, with Xvfb at about 92% CPU. The same
  signature (Xvfb pinned, the new page never reaching Rust) hit 33 of 150 detaches on a bare Xvfb, against 0 of 150 on
  GNOME/Xwayland and 0 of 150 under openbox; an unmap+map frees a page stuck this way. Why a window manager prevents it
  is reasoned, not measured. §O's "a restored second window sometimes never starts" (0 of 50 restores on bare Xvfb in
  job 4; its detach cousin is the stall above) was folded into this row 2026-10-06 (`open-items-done.md` §O).
  `smoke-linux.md` §2 says to keep the saved window within the screen; the Linux harness now runs openbox for
  multi-window and restore rows. Accepted 2026-10-04 (close-out Phase 5 triage, T26); refined 2026-10-06. **Reopen:**
  seen on a real desktop or under a window manager.
  - **2026-11-11:** on the Linux VM a bare Xvfb also stalled a single window that fits the screen. The page's calls
    ran in Rust, but most replies never came back: 1–4 of about 12 `invoke`s answered in 30 s, on `origin/main`
    (`1fb3c0ed`) and on the #41/#42 walk build alike, against 36 of 36 and 38 of 38 under openbox
    (`docs/archive/walks/2026-11-11-deps-41-42-walk.md`, *Deviation*). Measured with both binaries; the cause is not
    looked into. There was no window manager, so the trigger does not fire. `smoke-linux.md` now puts every WebDriver
    row under openbox.
- **N6's Linux full screen, set from the window manager's own menu, isn't seen.** tao's `fullscreen()` on Linux
  reflects only the app's own full screen (`linux/window.rs:699-710`), so a window manager's full screen is
  recorded as a screen-sized normal rect, and relaunched clamped to the work area. Accepted 2026-10-05 (the Tauri
  2.12 triage, N6's design). **Reopen:** a Linux report of a window coming back screen-sized. *From
  `docs/archive/plans/2026-10-04-tauri-2.12-plan.md`, "Triage (2026-10-05) and its fixes" (Records).*
- **N8's first session after an update from 0.10.18 records `x11` as the user's `GDK_BACKEND`.** The relaunch from
  0.10.18's old hook passes `GDK_BACKEND=x11`, which N8 then records as if it were the user's own value, and hands
  it back to children in later sessions. Accepted 2026-10-05 (the Tauri 2.12 triage, N8's design). **Reopen:** a
  tool started from the app under XWayland right after an update. *From
  `docs/archive/plans/2026-10-04-tauri-2.12-plan.md`, "Triage (2026-10-05) and its fixes" (Records).*
- **TLS roots for the update check on a non-Debian distribution (#1).** Updater 2.13 dropped the `SSL_CERT_*`
  defaults the old hook set; walked only on Debian-family hosts. Accepted 2026-10-05 (the Tauri 2.12 triage).
  **Reopen:** a report of a failing update check from a non-Debian distribution.
- **CI loses its only `appimage-digest.py --check` on the built image (#2).** The strip script that ran it was
  removed; the gate's walk still checks the *published* AppImage. Accepted 2026-10-05 (the Tauri 2.12 triage).
  **Reopen:** the gate's `--check` fails on a published AppImage.
- **New AppImage stderr line, `GStreamer element appsink not found. Please install it.` (#4).** Seen on the
  branch's AppImage in BO 10, new with the 2.12 bundle; its cause not traced. Accepted 2026-10-05 (the Tauri 2.12
  triage). **Reopen:** media is needed in the webview, or a GStreamer-related crash is reported.
- **The GStreamer plugin in the `.deb` and the `.rpm` is never loaded.** Since Tauri 2.13 (tauri-bundler 2.11.0) both
  packages carry `libgsttauriasset.so` (194 696 bytes) under `/usr/lib/T4 Git UI/gstreamer-1.0`, with no setting to
  leave it out; the owner ruled on 2026-12-07 to ship it (D1 of `docs/archive/plans/2026-12-07-tauri-2.13-plan.md`).
  The app reaches it only under the Cargo feature `protocol-asset`, which is off, so no walk loaded it: the installed
  `.deb` ran with no GStreamer line on its terminal or in its log. Accepted 2026-12-11 (the Tauri 2.13 triage).
  **Reopen:** media is needed in the webview, or `protocol-asset` is turned on.
- **An install of the `.rpm` has never been tested.** No machine of the walks installs one. Since Tauri 2.13 the package
  also carries the GStreamer plugin and owns two folders, `/usr/lib/T4 Git UI` and `gstreamer-1.0` in it. Read in the
  `.rpm` of dry run 48867496491: its file list, the same requirements and provides as v0.10.27's, and no install
  script. Not known: how an install, an upgrade from an earlier version or a removal behaves, for one whether a removal
  leaves the folders. The `.deb` with the same files was installed and started in the walk. Accepted 2026-12-12 (the
  triage of the Tauri 2.13 dry run). **Reopen:** a report from a user of the `.rpm`, or a machine that can install one.
- **With GNOME File History off, every AppImage picker opens in the mount (#6).** Pre-existing in 0.10.18 (the
  bundled XSETTINGS), not a 2.12 regression; N4's `GSETTINGS_BACKEND=memory` fix doesn't reach it. Accepted
  2026-10-05 (the Tauri 2.12 triage). **Reopen:** a report of a picker opening inside the AppImage.
- **The AppImage ignores the user's GNOME settings (#7).** As 0.10.18 did; the GNOME proxy is moot under the
  app's CSP. Accepted 2026-10-05 (the Tauri 2.12 triage). **Reopen:** a report that a GNOME setting isn't honoured
  in the AppImage.
- **The folder-picker sidebar shows a `usr` entry (#41).** Cosmetic: it's the app's own working folder inside the
  AppImage mount, pre-existing. Accepted 2026-10-05 (the Tauri 2.12 triage). **Reopen:** a report, or start-folder
  work on the pickers.
- **One thread per `Moved`/`Resized` event during a drag (round 2, R1).** N6's settle timer (`sample_soon`) spawns
  a `std::thread` per event, so a drag can have roughly 20–40 threads alive at once; a per-label pending timer
  (~10 lines) would avoid it. Accepted 2026-10-05 (the Tauri 2.12 triage, round 2). **Reopen:** a drag stutters, or
  the thread count spikes.
- **G3 (a menu item's first XTEST click needing two):** merged into T15, `open-items.md` §Z, at the post-gate docs
  commit (D33); both stay open (D35).
- **Return in the Fetch dialog's remote dropdown seemed to start a fetch once on Linux.** At the v0.10.20 Linux gate
  (bare Xvfb), `git` started before the Fetch click, right after a Return in the dropdown; a second try didn't. On
  the Windows VM (2026-10-06, `cc6d58f`, CDP) Return there never submits: the dropdown is a custom combobox whose
  Enter and Space only open the list or pick (`src/components/ui/Input/Input.tsx`, `Select`), while Return on a
  native field, such as the Prune checkbox, submits the dialog by design (`Dialog` is a `<form>`, "Enter submits").
  Which element had the focus on Linux wasn't recorded; one Tab too far, or WebKitGTK treating Enter on a
  `type="button"` differently, are both reasoned only. Accepted 2026-10-06 (the v0.10.20 gate triage). **Reopen:** a
  fetch started by Return in the remote dropdown, seen again. *From
  `docs/archive/walks/2026-10-06-v0.10.20-release-gate-linux.md`.*
- **External diff/merge tools set outside the app are read only at startup.** A tool set directly in git config
  (not through Settings) shows no effect until the app is relaunched: Settings › Diff & merge and the diff
  button still show the old tool (or None) until then. Measured on Linux (D1 of the walk below): a `difftool`
  added to the isolated `.gitconfig` by hand left the button saying "No diff tool set" and Settings showing None
  until quit + relaunch, after which it read "Open in nosuch" (`settingsStore.ts:87-96`). Accepted 2026-10-06 (the
  Linux track's C+D walk). **Reopen:** a report that a tool set outside the app isn't picked up. *From
  `docs/archive/walks/2026-10-06-linux-track-c-d-walk.md`.*
- **A local clone into its own source folder makes an empty repository.** The Clone dialog auto-fills the folder
  name from a local path inside the chosen parent; git creates the destination, finds it as an empty source and
  "clones" an empty repository, which the app opens. Measured on Windows; git's own behaviour; pre-existing.
  Accepted 2026-10-06 (the ssh-fail-fast triage, T11). **Reopen:** a report of an empty repository after a local
  clone.
- **The *Checkout local…* picker blanks every option's counts when one comparison fails.** It fetches every
  candidate's ahead/behind in one `Promise.all` with an empty `catch` (`OpsDialogs.tsx`, `CheckoutLocalDialog`), so
  one failed walk (a missing or corrupt object) leaves every option as a plain name with the general warning and a
  danger button, and no message says why. Fails safe; unmeasured how often a walk fails. Accepted 2026-10-07 (the
  checkout-remote-elsewhere triage, T2). **Reopen:** a picker shows blank counts in real use, or any comparison
  failure is reported.
- **The *Checkout local…* picker starts every candidate's comparison at once.** Each opens its own repository
  handle (~100 ms cold, per the comment at `repo.rs:219-220`), so 50 trackers of one remote means 50 opens together
  and counts that may lag; until they land, plain names and a danger button. Not measured at that size; 50 trackers
  of one remote is a pathological setup. Accepted 2026-10-07 (the checkout-remote-elsewhere triage, T3).
  **Reopen:** a real repository with enough trackers of one remote that the counts lag visibly.
- **The error toast names only the last refusal block's files.** When one checkout prints two refusal blocks (local
  changes, then untracked files), the toast's file list (§AG T7, `classify_failure`, `crates/git-core/src/cli/ops.rs`)
  follows git's last `error:` line, so the first block's files aren't named; the dock has both. Reasoned, not seen.
  Accepted 2026-10-08 (the app-wide fixes triage, C4). **Reopen:** a report of a toast missing files.
- **Mid-bisect on a clean tree the status bar shows only "Bisect in progress".** No counts (there are no entries)
  and no Clean (an operation is in progress, §AG T19); mid-merge the staged merge shows its counts. Seen on both BR
  walks. Accepted 2026-10-08 (the app-wide fixes triage, W2). **Reopen:** someone reads the bisect bar as dirty.
- **After a checkout mid-bisect, the bisect banner reads "testing <the checked-out commit>".** That commit is HEAD,
  not one bisect picked. Pre-existing (a checkout mid-bisect was always allowed); BR 4 made it visible on both
  walks (`docs/archive/walks/2026-10-08-br-walk.md`). Accepted 2026-10-08 (the app-wide fixes triage, W6).
  **Reopen:** a user is confused by it, or the next bisect work.
- **The status bar's right side shifts when Clean hides or shows.** Since §AG T19, editing the first file of a clean
  tree swaps `✓ Clean` for the counts, so the right-hand group changes width; the left side doesn't move. Not
  measured; neither walk reported a layout issue. Accepted 2026-10-08 (the app-wide fixes triage, C1). **Reopen:** the
  shift is reported as jumpy.
- **Right after a merge commit, the merge's counts show for a moment with no Clean.** The commit clears the merge
  state at once, but the status scanned during the merge stays until the next scan; the counts read it as is, while
  Clean waits for a scan of the current state (`freshStatus`, D4 of the app-wide fixes). Reasoned by the change
  review, not timed. Accepted 2026-10-08 (the app-wide fixes triage, C2). **Reopen:** stale counts seen for more than
  a moment.
- **A hung repository open locks the window's mouse input.** Since the activity indicator's D8, `tabsStore.openTab`
  raises the *Opening…* overlay before waiting on the backend, so if `open_repo` hangs (a dead network share, say)
  the overlay swallows every click until it answers; keyboard shortcuts, Ctrl+Q and the window's close button still
  work. The same lock already held once the backend had answered. How long a dead share hangs is not measured.
  Accepted 2026-10-09 (the activity indicator plan, D10). **Reopen:** a user reports a stuck *Opening…* overlay.
- **After the *Opening…* overlay closes, the branch list loads on with no bar.** On `perf-synth` (100k files) the
  overlay closes once the grid is in (about 450 ms), and the refs read runs 0.9–1.9 s longer, with only the sidebar's
  "Loading branches…" (`Sidebar.tsx:396-402`); the grid isn't blocked meanwhile (reasoned). Measured at step 0 of the
  activity indicator walk (`docs/archive/walks/2026-10-09-bs-walk.md`, S1). Accepted 2026-10-09 (the activity indicator
  triage). **Reopen:** a user misses that branches are still loading.
- **The activity bar can blink between two back-to-back ops.** Create tag + push, delete remote tag + local tag, and add
  remote + fetch run two ops in a row (`RefDialogs.tsx:244-247`, `:308-314`, `RemoteDialogs.tsx:30-33`); `runOp` clears
  `busy` between them, so the bar unmounts and its 150 ms show delay starts again (`RepoWindow.module.css:22`). Reasoned
  by the change review, not seen; in each pair one op is local and fast (the tag create, the local tag delete, the
  remote add), so the bar mostly shows once rather than twice. The status bar's spinner does the same. Accepted
  2026-10-09 (the activity indicator triage). **Reopen:** someone notices the bar blinking.
- **Linux / macOS: a group kill could reach a reused process-group id.** `ProcessTree::kill` sends `kill(-pgid,
  SIGKILL)` to git's group (`crates/git-core/src/cli/runner.rs:600`). Safe while git is unreaped or anything is left
  in its group; but a Cancel after git was reaped (the ≤5 s pipe drain) or the kill after a failed wait (on
  Unix most likely git already reaped elsewhere) would reach whatever group took that id, if the group was empty and
  the id reused within seconds. Reasoned, never seen; the Cancel arm had the exposure before the runner exit paths
  added the failed-wait kill. Accepted 2026-10-09 (the runner exit paths triage). **Reopen:** an unrelated process
  reported killed on a Cancel.
- **A slow emitter can cut git's own output without saying so.** Since the bounded output queue
  (`QUEUE_LINES`, `crates/git-core/src/cli/runner.rs`), git's last output can wait in its pipe for queue space; if the
  emitter is more than `DRAIN_CAP` (5 s) behind, the cap ends the reading: `CliOutput`'s text lacks the rest but
  `stdout_truncated` stays false, and the dock's last line is the cut read's unterminated fragment. Needs an emitter
  under ~400 lines/s with 80-byte lines; not measured — the plan estimates ~80× margin at 1 ms a batch, and the
  slow-emitter test passes at that rate.
  Accepted 2026-10-09 (the plan's Q1 and its change review's N2). **Reopen:** an op's output in the dock or a parsed
  result is missing its end after a slow UI.
- **The event queues past the runner may be unbounded.** The runner's output queue is bounded (`QUEUE_LINES`), but each
  batch then goes through Tauri's `emit_to` (`src-tauri/src/commands/ops.rs:88-105`) and the webview's event
  delivery, whose buffering is the framework's: a stalled webview could let them grow. Never seen, not measured.
  Accepted 2026-10-09 (the runner exit paths triage). **Reopen:** memory grows during a long op with a frozen UI.
- **The commit menu's "Already in `main`" check is untimed on a large repository.** Each right-click on a commit that
  isn't HEAD's own asks `ahead_behind(commit, HEAD)`, one history walk (`CommitContextMenu`,
  `src/screens/RepoWindow/RevisionGrid/RevisionGrid.tsx`); until it answers, Merge, Rebase onto and Cherry-pick stay
  enabled, and a click then only gets git's "Already up to date" or an empty pick. Between distant commits of a big
  history the greying could land late; not measured. Accepted 2026-10-15 (the checkout-remote-first-group triage,
  `docs/archive/plans/2026-10-15-checkout-remote-first-group-plan.md`, RX). **Reopen:** the greying shows up visibly
  late on a large repository.
- **The watch test `ignored_dir_and_lock_files_are_silent` failed once on macOS CI.** It failed on #32's first run
  (38734571211, attempt 1, `crates/git-core/src/watch.rs:395`) and passed on the re-run. It then passed 30 of 30 inside
  the full `git-core` suite on macOS (run 38908721633). At its CI rate that still happens ~9 % of the time, and the
  cause wasn't looked into. Accepted 2026-10-17 (F4 of `docs/archive/plans/2026-10-16-flaky-cancel-test-plan.md`).
  **Reopen:** it fails again. **2026-12-14:** the trigger fired: the test failed again on macOS CI on 2026-12-11 (#62's
  run 48865156577, attempt 1) and passed on the re-run. Over the CI runs since 2026-09-01 that is two failures in about
  220 macOS attempts, about one in a hundred; the "~9 %" above is the chance of 30 passes in a row at the rate assumed
  in October, not a failure rate. A print-only run on a Mac on 2026-12-12 did not fail in 160 runs; in 15 of them,
  events of the test's own setup commit reached the watcher after it had started, the latest 147 ms after. The cause is
  not proven. Accepted again by the owner on 2026-12-12 (D1 (b) of
  `docs/archive/plans/2026-12-12-deps-58-61-62-plan.md`), with one change to the test: its failure message now prints
  the report it received. The row stands for the next failure, whose message says what arrived.
  **2026-12-22:** the trigger fired: the test failed a third time on macOS CI, on the walk branch of #63, #66 and #67
  (run 50971333649, attempt 1), and passed on the re-run. Its message: `unexpected change: Ok(RepoChange { kinds:
  [Refs], rescan: false })`. By `classify` none of the four files the test writes can give `Refs`, while the setup's
  writes under the git directory can, so a report of the setup arrived after the helper's quiet wait had ended. The same
  cause was recorded in September for two other watcher tests (`open-items-done.md` §H). The owner ruled to fix the
  helper and keep the print: the helper the watcher tests start through now waits for two markers (the index written
  again, then a file in the workdir) before its quiet wait (`46caf6a0`). The fix cannot be proven: a loop on the Mac
  passed 200 of 200 runs (on the patch before two comment amends), and unpatched 50 of 50 passed too, so it shows that
  nothing else broke, not that the fault is gone (`docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`, *The watcher
  helper* and *Review record*). The row stands. **Reopen:** it fails again.
- **The watch test `suppressed_drops_events_and_stop_is_clean` failed once on macOS CI.** It failed on 2026-12-17 on
  #64's run (50052054415) with no message, so what arrived is not known. Accepted by the owner, 2026-12-22 (D2 (b) of
  `docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`). Since `46caf6a0` it prints the report it received, and it
  starts through the helper that waits for markers. **Reopen:** it fails again in CI.
- **The watch test `a_write_made_during_the_op_stays_dropped_after_unsuppressing` failed once on a Mac under load.** In
  1 of 160 runs of the crate's test binary, four at once, on 2026-12-12, with "our own write must not come back as a
  change". The run's log was deleted with the rest of that run, so what arrived was not read. It is not known to have
  failed in CI; the failures of the *Test* step from September 2026 were not read. By reading, not measured: an event
  the watcher sees more than 50 ms after the operation ends comes back as a report (`SUPPRESS_GRACE`,
  `crates/git-core/src/watch.rs:41`), and a late event of the test's setup commit would fail it too; in the app the same
  lateness is one refresh more after an operation, not a wrong state. Accepted by the owner, 2026-12-12 (D5 (a) of
  `docs/archive/plans/2026-12-12-deps-58-61-62-plan.md`). **Reopen:** it fails in CI.
- **The History / Changes view is not kept across a restart.** Every tab reopens in History, as before the per-tab
  view; the view lives in the tab's session snapshot only, like its selection, scroll, filters and commit draft.
  Persisting it would add a key to `layout.json` (the file whose parse error loses a whole session) and Rust gates.
  Accepted by the owner, 2026-10-17 (D2 (a) of `docs/archive/plans/2026-10-17-per-tab-view-plan.md`). **Reopen:**
  someone wants the views back after a restart.
- **A tab switch between History and Changes resets the splits and the focus.** Ctrl+Tab between a tab in History and
  one in Changes unmounts one view's panes and mounts the other's, as Alt+1 / Alt+2 already do: the details split
  returns at 60 % and the focus drops to `<body>` (both seen in BW 10), the commit panel's splits at their defaults
  (reasoned). The grid's row and selection come back. Accepted by the owner, 2026-10-17 (Design 11 of
  `docs/archive/plans/2026-10-17-per-tab-view-plan.md`). **Reopen:** someone wants the splits or the focus kept across
  a tab switch.
- **A dropped tab still waiting is lost when its window closes.** A tab dropped in from another window during an
  operation waits for it (`openWhenIdle`, `src/screens/RepoWindow/actions.ts`); if that window closes first the tab
  is gone, and if the app quits first it is missing after a restart (it stays in Recents). Reasoned, not seen.
  Accepted by the owner, 2026-10-17 (the per-tab view's change review). **Reopen:** someone loses a dropped tab.
- **Linux is not walked for the diff viewer polish.** WebKitGTK's hover, click targeting and scroll timing for the
  staging diff's hunk headers and buttons, the content view's click and the drill-down's landing are unmeasured; the
  walk was Windows only. Accepted by the owner, 2026-10-17 (T1, D5 (a) of
  `docs/archive/plans/2026-10-17-diff-viewer-polish-plan.md`). **Reopen:** a Linux report about the staging diff or
  the file content view.
  **2026-12-25:** the Linux walk of BV 5c found Shift+Tab stuck on the staging diff after a click on a line (§BQ). A
  pointer, on the owner's ruling of 2026-12-25: it came from a walk of another group, not from a report, and is no walk
  of this row's points.
- **The scroll anchor is walked on Linux under Xvfb only, and not on macOS.** WebKitGTK's scroll timing and clamp on a
  reload were unmeasured, and the BV walk Windows only, until the Linux walk of 2026-12-25 (the last note below).
  Accepted by the owner, 2026-10-18 (T1, D5 (a) of `docs/archive/plans/2026-10-17-diff-scroll-anchor-plan.md`).
  **Reopen:** a Linux or macOS report of the diff jumping or blanking on a reload, or a walk of BV on a Linux desktop or
  on macOS.
  **2026-12-23:** the Linux walk of 2026-12-22 scrolled a diff to its end by wheel and by keys (row i of
  `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`) but did not reload one, so the anchor is still unmeasured on
  WebKitGTK. **To do** (the owner, 2026-12-23): walk it on the Linux VM, on the builds and fixtures it kept from that
  walk, as its own task after this round.
  **2026-12-25:** walked on the Linux VM, a release build of `a74d120c` over WebDriver under Xvfb
  (`docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`). BV 1, 2, 3, 4, 4b, 4c, 5, 5b, 6 and 7 passed on the Windows
  numbers, the recorder at 0 blank, 0 gap and 0 overlap. BV 5c is not a pass: its pass 7 a and pass 11 passed, and its
  two Shift+Tab parts did not run as written (§BQ). The clamp was read: with the diff at its end, whitespace on reloaded
  it shorter and landed at the new end, the last row flush (18 089 = 18 340 − 251); off again, the top row was kept and
  the view stopped 184 px short of the end (36 305 of 36 740 − 251). The owner took that reading as settling the clamp,
  2026-12-25. Retitled on the owner's ruling, 2026-12-25, to what is left: the walk drew under Xvfb, so how a real
  screen draws a reload is not seen, and macOS is not walked. BV 5c's Shift+Tab parts are §BQ's.
- **A same-row-count reload near the end of a file can land short.** The anchor's clamp reads the body's old height,
  before `measure()` (`DiffBody`'s layout effect), so a reload that keeps the row count but changes the heights can stop
  short of the anchored offset near the end. Reasoned, not seen. Accepted by the owner, 2026-10-18 (T2, the scroll
  anchor's change review). **Reopen:** a reload seen landing short near the end of a file.
- **AltGr on a hunk button is reasoned only.** The button guard reads AltGr through `getModifierState("AltGraph")`,
  tested in jsdom; CDP can't send AltGr, so no walk checked it. Accepted by the owner, 2026-10-18 (the scroll
  anchor's change review). **Reopen:** a user with an AltGr layout reports a hunk-button key misbehaving.
- **Two identical hunks can send the anchor to the wrong one.** `hunkMap` pairs hunks with exactly the same lines
  (context included) in order, so the top line can land on the twin; the cursor carry has the same limit. Reasoned, not
  seen. Accepted by the owner, 2026-10-18 (L1 of `docs/archive/plans/2026-10-17-diff-scroll-anchor-plan.md`).
  **Reopen:** the top line or the cursor seen landing on an identical twin hunk; then accept a match only when one
  side's start line is unchanged.
- **macOS is not walked for the diff viewer's deferred rows.** The view switch's kept top line, the bar that moves a
  covered cursor line, Escape clearing a line selection and the whitespace default that follows another window were
  walked on Windows (BX) and, on 2026-12-25, on Linux under Xvfb (the last note below). Reasoned, not seen: the app
  styles its scrollbars (`src/theme/base.css:32-35`), which WebKit likely draws taking room, as on Windows; with overlay
  scrollbars the bar's scrollbar term would be 0 and a transient overlay could cover a line's last pixels. Accepted by
  the owner, 2026-10-19 (D4 (a) and the triage of `docs/archive/plans/2026-10-18-diff-viewer-deferred-plan.md`).
  **Reopen:** a Linux or macOS report about the view switch, the bar, Escape or the whitespace default, or a macOS walk
  of the diff viewer.
  **2026-12-23:** the walks of 2026-12-22 scrolled a diff on the Linux VM (row i) and coasted one on the Mac
  (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`), and walked none of the four things this row names. **To do**
  (the owner, 2026-12-23): walk them on the Linux VM, on the builds and fixtures it kept from that walk, as its own task
  after this round. macOS stays unwalked: the Mac has no scripted page.
  **2026-12-25:** Linux is walked: BX 1 to 8 passed on the Linux VM, a release build of `a74d120c` over WebDriver under
  Xvfb (`docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`), so the title names macOS alone. BX 5 passed on its second
  run: the first run's clicks missed the line, which the owner ruled a void attempt, 2026-12-25. BX 8 was walked as its
  totals. The scrollbar reasoning above is not settled by it: no row of BV or BX has a horizontal scrollbar in it
  (reasoned from the fixture's short lines; the walk read none). The two Linux readings of a diff's horizontal
  scrollbar, 10 px with the last row ending above it, are rows i of `docs/archive/walks/2026-12-05-deps-54-55-walk.md`
  and `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`.
- **A tab moved to another window can still be lost, or lose what it carries, in a few narrow cases.** The hand-over
  carries the tab's draft, filter, selection, view and grid top row
  (`docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md`, Design 2), but:
  - a target that fails to open the moved repository keeps its claim on it until the window closes (P2-3);
  - a source window closing in the gap while a failed build gives its claim back leaves the repository answering
    "open elsewhere" for the rest of the session (P3-7);
  - an operation started in the source during the hand-over can leave two windows owning the repository (P3-8);
  - a carry that lands after another tab came forward in the target (a drop onto a window still restoring, a keyboard
    switch during the open) is dropped, and the tab opens fresh (P15-1);
  - a tab moved before its selected commit's page has loaded opens on row 0, and one moved within a round trip of a
    commit carries the old HEAD (change review, R1-BO2);
  - a walk restart in the target before the carried walk's first page lands lines the grid up on the default walk's
    rows, so a tab with a non-default spec or filter can drift off its carried row (change review, R1-BO8);
  - a failed build whose `tab-spawn-failed` reaches the source before the source's close of the tab finishes brings
    the tab forward and then closes it, losing the carry; older than the carry (change review, R3-O4).

  Reasoned, not seen. Accepted by the owner, 2026-10-21 and 2026-10-22 (D3 (a), P2-3, P3-7, P3-8, P15-1 of the plan;
  the change review's triage). **Reopen:** a moved tab or its draft is lost, or a repository won't open (opening it
  does nothing, or brings forward a window that doesn't show it), or a moved tab stays open in both windows, or an
  operation's output lands in another window's dock.
- **A tab switch before the app's waiting selection is reached drops it.** `restore` clears the selection a moved tab
  or a commit is waiting to land on (`src/store/repoStore.ts`, `restore`), until the commit's page lands: a moved tab
  comes back on row 0 when there is a second tab to switch to (every way in: a drop onto another window, onto a window
  still restoring, the spawn-failed reopen, a keyboard open during the wait); after a commit, the tab comes back on the
  old HEAD. Reasoned, not measured. Accepted by the owner, 2026-10-21 (P5-5 (a), P6-2 (a), P17-2 (a) of
  `docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md`). **Reopen:** someone loses a carried selection, or sees
  the old HEAD after a commit, that way.
- **A grid top row near or past row 1000 can be lost on a move or a tab switch.** Every walk progress sets the row
  count to the rows walked so far, in steps of 1000, so a carried or restored top row within a screen of row 1000, or
  past it, with the walk still running, is clamped and nothing puts it back. A tab switch has the same gap. Reasoned,
  not measured. Accepted by the owner, 2026-10-22 (P29-1 (a) of
  `docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md`). **Reopen:** a moved or switched-back tab opens away
  from its row near or past row 1000 (rows, not commits: under a filter they differ).
- **The History grid may hide a row behind a horizontal scrollbar.** The visible-box size watch (AO7) went into the
  diff and the file content view only; the grid might scroll sideways in some layouts, and then a row brought in by
  the keyboard could stop behind its scrollbar. Never seen. Accepted by the owner, 2026-10-22 (F14 and D4 (a) of
  `docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md`, the change review's triage). **Reopen:** the grid is seen
  scrolling sideways, or a row is seen behind its scrollbar.
- **`open` 5.4.5's fast-failure branch is not reached on the Linux VM.** *Open* with the system handler reports
  "Couldn't open the file" when every launcher in the fall-through exits non-zero within 250 ms (a working fallback
  opens the file); on the VM `xdg-open` exits 0 in 0.22 s, so only the success branch ran. Measured on the VM (the walk
  record's Linux row 2, `docs/archive/walks/2026-10-31-deps-36-38-walk.md`); the other branch needs a launcher that
  fails that fast. Accepted by the owner, 2026-10-31. **Reopen:** a Linux report of a silent *Open*, or a VM with no
  handler for the file type. *From the Dependabot #36–#38 walk.*
- **A near-simultaneous cancel can leave the dock and the toast disagreeing.** If an op fails on its own in the
  milliseconds before the kill lands, the dock says "cancelled" and the toast says "Operation failed". Reasoned from
  the code, not seen. The root fix would carry the backend's cancelled flag on the exit event. Accepted by the owner,
  2026-10-31 (the dock label's change review). **Reopen:** a report of the two disagreeing.
- **At a full stack of 8 error toasts, a refused Retry or Pull evicts the oldest error.** The refusal's info toast
  takes a slot and the oldest error goes, possibly the refused one itself. Reasoned, not seen. Accepted by the owner,
  2026-10-31 (the toast naming's change review). **Reopen:** a report of a lost error toast at a full stack.
- **A Retry can still be lost during a short mutation.** Branch, tag and remote operations through libgit2 and the
  non-streamed rebase-todo run hold the repository lock without an ops record, so a Retry pressed during one still
  reaches the backend's refusal and loses its Retry. The windows are milliseconds (the rebase-todo run is longer with
  autostash). Reasoned from the Rust code, not seen. Accepted by the owner, 2026-10-31. **Reopen:** a lost Retry during
  a branch, tag, remote or rebase-todo operation. *From the walk-triage fixes, 2026-10-31.*
- **A Retry after a tab moves to another window can see no running op.** The op's record stays in the old window, so a
  Retry in the new window finds nothing running and reaches the backend's refusal. Reasoned, not seen. Accepted by the
  owner, 2026-10-31. **Reopen:** a lost Retry after a tab move. *From the walk-triage fixes, 2026-10-31.*
- **An op record whose exit event never arrives keeps refusing changes in its repository.** If the exit event's emit
  fails (the backend only logs it), the record stays and every Retry and first click in that repository is refused with
  "Wait for … to finish" until the window reloads or 50 later ops push the record out. The dock shows the op running
  forever, so the user can see why. Reasoned, not seen. Accepted by the owner, 2026-10-31. **Reopen:** a repository that
  refuses every change with "Wait for … to finish" after an op ended. *From the walk-triage fixes, 2026-10-31.*
- **A start in the instant after Quit opens nothing.** From `tauri-plugin-single-instance` 2.5.5 (#42) the app keeps its
  single-instance lock until after its exit handler, on every OS; 2.5.4 let it go before (read from the plugin's
  source). A start that lands between Quit and the lock's release is handed over to the copy that is leaving, which
  opens no window for it (the `exiting` check in the second-start callback, `src-tauri/src/lib.rs`), and the new process
  exits. The user starts the app and nothing appears, once; the next start works. Accepted by the owner, 2026-11-10 (D4
  (a) of `docs/archive/plans/2026-11-10-deps-41-42-plan.md`). Not taken: releasing the lock early on every exit, which
  is 2.5.4's order with its `layout.json` race. **Reopen:** a start that opens nothing, reported by a user or seen in a
  walk outside a timing row; or a report of a hidden leftover process, or of an installer that failed to start.
  **2026-12-22:** two triggers fired in the walk of #63, #66 and #67, *a start that opens nothing* and *a report of a
  hidden leftover process*: on Windows, after a script told both windows to close at once, the process stayed alive with
  no window and a later start opened nothing. It has its own row in §BO. The row stands.
  **2026-12-23:** that row is diagnosed (`docs/archive/walks/2026-12-23-windows-leftover-process-walk.md`): the process
  was stranded by a close message to a hidden window of `tao`'s, not by a start in the instant after Quit. In the two
  stranded processes that still had the single-instance window, a second start returned in 75 and 89 ms, opened nothing
  and did not write `layout.json`, which fits this row's `exiting` check (reasoned from the readings; the flag itself
  was not read). The row stands.
  - **Timed on the Linux VM** (a debug build; `docs/archive/walks/2026-11-11-deps-41-42-walk.md`, Linux row 3): a
    start 0, 5, 20, 50 and 200 ms after Ctrl+Q, 5 rounds each. In 25 of 25 the new copy came up with a window, and
    the old one was gone 26–51 ms after the new start, so the window was not hit once. Why the old copy wins is
    reasoned. Not timed on Windows or macOS, nor on a release build.
  - **The guard (D8 (a)):** without it, a start during the old copy's exit hangs both copies on Linux, the old one
    with its window still on screen: 3 of 3 chains on a throwaway build with the fix removed (the walk's relaunch
    row, build 3). The callback now hands its work to the main thread and opens nothing while the app is exiting
    (`2f6740bb`, in #42's merge `e147d30a`). On Windows the new check is reasoned, not walked: under 2.5.4 that start
    reached a window build waiting on a stopped loop, so no window either. On macOS it is read, not walked.
  - **A failed installer launch on Windows (D7 (a)):** the update path hides the windows and now also drops the
    lock just before it starts the installer. If the installer fails to start, the app runs on hidden and without
    its lock, so a start after that becomes a second full app that restores the saved layout while the first lingers
    hidden; before, it opened a start-screen window in the hidden copy. Reasoned, not run: it needs Windows to refuse
    a setup exe that was just verified. Not taken: a guard on the update path that restores the windows or exits
    when the install fails.
- **A focus test may fail now and then under `jsdom` 31** (accepted by the owner, 2026-11-12; #45,
  `docs/archive/plans/2026-11-11-deps-43-45-plan.md`). Since 31.0.0 `jsdom` moves the focus off a control that
  disabled itself, on its own, at its next focus check once the test yields; `jsdom` 30 never did. A test that
  disables a focused control and then waits can therefore get a `blur` it did not ask for. 13 tests are watched.
  **Nine of them disable a focused control and then wait** (read from the tests, not run):
  - `SettingsDialog.test.tsx`, the four that use `escAfterSelfDisable`;
  - `CommitPanel.test.tsx`, the three that use `pressAndDrop`, and `staging a row the focus was on hands the focus
    back to the list, not to <body>`;
  - `StashesDialog.test.tsx`, `Esc still closes after Apply disables itself`.

  **Four share the corrected comments but never wait while a control is disabled:**
  - `dialogs.test.tsx`, `Esc still closes after Move up takes a row to the top and disables itself`;
  - `Dialog.test.tsx`, the three under the comment at `:89-90`: `Esc on body closes the dialog`, `Tab on body focuses
    the first body field` and `while busy, Esc on body focuses the dialog and doesn't close it`.

  **What was run:** the full suite ten times and those five files fifty times on Windows, 0 failures; `main`'s CI and
  the PR runs of #45 and of the rebased #44, on three OS, all green. So each test ran about 70 times. That rules out a
  test that fails often, not one that fails once in fifty runs or more rarely, or only on a slower runner: a test that
  fails 1 time in 50 passes the 60 local runs about 3 times in 10. Not taken: rewriting the tests so that no real blur
  can land in a wait. **Reopen:** one of the 13 fails in CI.
- **On Linux, the sidebar's resize bar cannot be grabbed from just left of it while the sidebar shows a scrollbar.**
  With the sidebar's list long enough to overflow, WebKitGTK draws an 11 px scrollbar whose right edge meets the
  bar's left edge, and a mouse press 2 px left of the bar lands on the scrollbar and starts no drag. Presses 1 px
  inside each edge of the bar and 2 px right of it grab, and with no scrollbar all four grab. Measured on the Linux
  VM on #46's build (`react-resizable-panels` 4.21.0) and on a build of `main` at `387291d3` (4.16.1): the same miss,
  2 of 2, on both, so the library's move did not bring it. On Windows the same press grabbed; whether the sidebar
  showed a scrollbar there was not read. Reasoned, not checked: WebKitGTK keeps a press on a native scrollbar from
  reaching the page. Accepted 2026-11-13 by the owner. Not taken: space between the scrollbar and the bar.
  **Reopen:** a report that the bar is hard to grab on Linux, or the next sidebar layout work. *From
  `docs/archive/walks/2026-11-13-deps-npm-walk.md`.* **2026-12-05:** seen as before on the Linux VM, on the walk tree of
  #54 and #55 (`react-resizable-panels` 4.27.0): with the dock open the press 2 px left of the bar landed on the
  scrollbar and moved 0, 2 of 2, and every other press grabbed (row a2 of
  `docs/archive/walks/2026-12-05-deps-54-55-walk.md`). No change to the row.
- **A focused control that the new layout does not have stays lost** (accepted by the owner, 2026-11-14; D4 of
  `docs/archive/plans/2026-11-14-focus-loss-plan.md`). When the window's width rebuilds the details pane or the commit
  panel, or the Changes view swaps between a clean and a dirty tree, the control that held the focus takes it back
  only if the new layout has exactly one control of the same kind and name; a file row's control hands it to its
  list. A control with neither leaves the focus on `<body>`, as before the fix; Tab continues from about its place.
  - **Measured across a width:** *Copy SHA* into the narrow layout, where the commit details fold: `<body>`, and Tab
    lands on *Show commit details* (both VMs, 2026-11-14). *Show commit details*, which only the narrow layout has:
    `<body>` across 780 → 1400 (the Linux VM, 2026-11-14, in the measurement before the fix).
  - **Read from the code, not walked,** across a width: the other controls of the folded commit details (the parent
    links, the "+N" ref chip, a stash's buttons); the bars *Resize file list*, the two-column layout's own *Resize
    commit details* into the narrow layout, *Resize commit message* and *Resize message row*; *Commit options* from
    two columns to three, and the controls under it from three to two; an open *Message history* menu.
  - **Measured across the clean and dirty swap** (both VMs, 2026-11-17): with the focus on the *Unstaged files*
    list, a tree that turns clean leaves it on `<body>`; the next Tab landed on *Resize commit message* on Windows
    and on the view's *Close* on Linux.
  - **Read from the code, not walked,** across that swap: going clean, the rows of the file lists, the diff and its
    header, and *Open commit window*; below 800 px, the folded commit options, and the bar that the other tree does
    not have (*Resize commit message* going dirty, *Resize message row* going clean).

  Not taken: a rule for where the focus goes when its control has no counterpart. **Reopen:** a report of a lost
  focus after a resize or while the Changes view changes, or the next focus work on these panes. *From
  `docs/archive/walks/2026-11-14-focus-loss-walk.md` and `docs/archive/walks/2026-11-14-focus-loss-measurement.md`.*
- **The commit menu can offer a branch that another worktree holds** (accepted 2026-11-30, the owner). Until the
  list of linked checkouts has loaded, the menu's filter for branches checked out elsewhere has nothing to filter
  with (`commitMenu.ts`, `checkedOut`; `linked` starts as `null`), so *Reset branch to here…* and the moves to a
  remote can name such a branch. Git refuses the move (`git branch -f`), so nothing changes. Read from the code, not
  walked. Not taken: hiding every branch move until the list has loaded, which would cost every repository those
  items right after it opens. **Reopen:** a report of the refusal, or a change that forces such a move past git's
  own refusal. *From the 2026-09-20 review (its item 3), never given a row; found in the 2026-11-30 memory prune.*
- **After a key, a list can ignore one mouse move** (accepted 2026-12-01, the owner). In a `Select`, a key in the open
  list, or a letter that types a shut list open, holds the highlight against a mouse move at an unchanged or unknown
  position: WebKitGTK and WKWebView send such a move after a scroll (`open-items-done.md` §AY). With no position seen
  since the list opened, the user's own first move is only noted and the second takes the option. Measured on both VMs
  at `efd5a84f`: after a typed open, and after ↑ in a list that ↓ opened, the second move takes it; after Home, which
  scrolls, Linux needs one move (the engine's own is the noted one) and Windows two. macOS, walked on 2026-12-02 at
  `1c2ccbfb`, read as Linux on all three. Read from the code, not walked: a pointer that left the list and comes back to
  the very pixel an option last saw it at has one move ignored. A hand move is many events, so the highlight follows
  about a pixel late. Also measured: no move of the engine's follows a typed open on WebKitGTK 2.52.6 or on macOS's
  WKWebView, so the hold there guards nothing on those engines; the owner left it in. Since then, on 2026-12-02 at
  `9b05314c`, the Mac's log has moves of the engine about 100 ms after a letter typed a shut list open, with the pointer
  resting on the trigger and so over no option (`docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`); whether
  one can fall on an option there is not measured. Not taken: tracking the pointer over the whole window. **Reopen:** a
  report that a list ignores the mouse. *From `docs/archive/walks/2026-12-01-git-floor-select-pointer-walk.md`.*
- **A scroll that goes on across a typed letter keeps the typed match** (accepted 2026-12-02, the owner). In a `Select`,
  a wheel event less than 200 ms after the one before continues a scroll, so that a trackpad's coast past a typed letter
  does not take the highlight from the letter's match (`open-items-done.md` §AY). The page cannot tell a coast from a
  scroll the user keeps making. So after a letter typed inside such a run, a swipe continued without a pause, or a mouse
  wheel turned on in quick notches, does not hand the highlight back to the pointer, and when it stops the list returns
  to the typed match; a new scroll begun less than 200 ms after the last wheel event counts as the old one and does the
  same. On every platform; on Windows the highlight does not follow the wheel in any case, so only the return is new
  there. A pause of 200 ms or more before a wheel event, or a real move of the pointer, hands the highlight back as
  before. Measured at `9b05314c`: the scripted case on both VMs is this one (smoke group CC, row 13); by the owner's
  hand on the Mac the shortest pause before a new swipe that handed the highlight back was 382 ms, and the reports name
  no shorter pause before a new swipe. Not taken: a shorter gap, which shrinks the case without removing it and, as
  reasoned, risks the old fault for a coast with slower events (across the key the gap was over 71 ms once on the Mac,
  and 110 to 117 ms in the Linux script). **Reopen:** a report that a list jumps back to a typed match, or will not
  follow the wheel, after a letter typed during a scroll. *From
  `docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md` (its first and third limits) and
  `docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`.*
- **Until a coast stops, a list can show other options than the typed match** (accepted 2026-12-02, the owner). A page
  cannot stop a scroll that is under way (looked up, not measured in this app), so after a letter typed during a coast
  the match holds the highlight while the list moves on, and the list scrolls to the match about 200 ms after the last
  wheel event. Enter before that picks the match, in view or not (read from the code, not walked: Enter was read only
  after the return). Measured by the owner's hand on the Mac at `9b05314c`: the coasts ended 0.6 to 2.2 s after the key;
  at the bottom of the list, in 7 of 10 coasts, the list did not jump to the match at the key and stayed near the bottom
  until the return; in the 12 coasts with a return the match was in view after it. Not taken: pulling the list to the
  match on every wheel event under the hold, which nobody has tried, may judder against the engine's scroll, and may not
  work at a bouncing end. **Reopen:** a report from use that a list showed the wrong options after a typed letter, or
  that Enter picked an option the user could not see. *From
  `docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md` (its second limit) and
  `docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`.*
- **A list's typed match during a coast: what was not walked** (accepted 2026-12-02, the owner). Walked at `9b05314c`:
  one Mac's built-in trackpad by the owner's hand, and a real wheel scripted on both VMs. Not walked: a touchpad on
  Linux or Windows, a mouse whose wheel coasts, another Mac trackpad; Enter after a coast at an end of the list (read
  once in the middle of the list and on both VMs; smoke group CC row 14 is ticked with a note that says so); the control
  and the new swipe after a pause more than once each by hand; and a coast whose wheel events pause for 200 ms or more
  inside it, which by the code would release the hold and could lose the match as before the fix (none was seen in 13
  coasts, the longest gap being 69 ms). **Reopen:** a report from such hardware, or a report that a typed match was lost
  during a coast. *From `docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md` (its fourth limit) and
  `docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`, *Not covered*.*
- **Some bursts of changes reload twice, about 60 ms apart** (accepted 2026-12-06, the owner). With
  `notify-debouncer-full` 0.8.0 a burst of file changes that lasts longer than a few milliseconds and less than about 62
  ms can be handed on in two batches, and the app then runs `git status` and reads the refs twice where one reload would
  do. Seen on the Linux VM three times, on a `git worktree add` and on two fetches; two of the three had a build with
  0.7.0 beside them, which reloaded once. Four later fetches and three commits reloaded once on both. Possibly the same,
  one run each: one more reload at the open of three repositories on Windows, and one more `refs read` at the open of
  five on the Mac. Why, read and not measured: 0.8.0's worker counts its 62.5 ms steps from a burst's first event, where
  0.7.0's ran free. Not measured: the cost on a repository where `git status` takes seconds. Not looked into: whether
  the frontend's 100 ms delay before a status refresh (`STATUS_DEBOUNCE_MS`) should have merged the pair. A fix would
  hand the two batches on as one. **Reopen:** doubled refresh cost noticed on a large repository. *From
  `docs/archive/plans/2026-12-06-notify-9-plan.md` and `docs/archive/walks/2026-12-06-notify-9-walk.md`.*
- **An in-app update on Windows waits for the main thread without a limit.** Since Tauri 2.13.1 (#66) the cleanup before
  exit queues a task on the main thread and waits for it, and the updater runs that cleanup before it starts the
  installer. A user would see this if the main thread were stuck: the download reaches 100 % and the window stays on
  screen and does not answer until the main thread is free; if it never is, the old copy has to be ended by hand and the
  update is not installed. Reasoned from `tauri` 2.13.1 (`src/app.rs:1260-1268`) and `tauri-plugin-updater` 2.14.1; the
  stuck case was not seen and cannot be produced in a walk. In the walk's four update runs on the Windows VM the old app
  was gone 0.66, 0.76, 0.70 and 1.45 s after 100 % (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The update's
  exit (Tauri 2.13.1)*). Accepted by the owner, 2026-12-22 (D6 (a) of
  `docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`). **Reopen:** an update that leaves the app hung at 100 %, in a
  walk or a report, or an upstream release that bounds the wait.
- **The Windows picker driver takes two mistyped calls for a path.** A value given without its option name
  (`-Title "Open repository" Confirm`) binds to `-Path`; and a quoted path that ends in a backslash, called from
  `cmd.exe`, or from Windows PowerShell 5.1 when the path has a space in it, arrives with the rest of the line inside it
  and no `-Button`. Either way, on a folder or file picker, `docs/smoke/fixtures/smoke-picker.ps1` writes that text into
  the dialog's box, presses nothing and exits 0 (read in its code); its output shows it, *path set and read back* with
  no *posted* line. Both bindings were measured with a script that only prints its arguments, under both PowerShells
  (2026-12-24 and 2026-12-25); the driver itself was not run on them. `docs/smoke/smoke-cdp.md`, *File dialogs*, warns
  of the backslash. Accepted by the owner, 2026-12-25 (triage of
  `docs/archive/plans/2026-12-24-windows-picker-driver-plan.md`). **Reopen:** a walk step that misfires because of
  either.
- **What the trial of the Windows picker driver did not try.** The list is in `docs/smoke/smoke-cdp.md`, *File dialogs*,
  *Not tried*: under PowerShell 7 anything of the driver but one confirm of each kind of dialog; the pickers other than
  *Open repository*, *Clone into folder* and *Locate the git executable*; `-Path` with no `-Button` on a folder or file
  picker; several refusals and failures the code has; a missing file in a folder that exists; saving over an existing
  file; a dialog of an elevated program; any display language but English. Accepted by the owner, 2026-12-25 (triage of
  `docs/archive/plans/2026-12-24-windows-picker-driver-plan.md`;
  `docs/archive/walks/2026-12-24-windows-picker-driver-walk.md`, *Not tried*). **Reopen:** the first walk that needs one
  of them, or a step of the driver that behaves otherwise than the guide says: record what it did and correct the guide.
- **The Windows picker driver cannot give a Save dialog another name or folder.** `WM_SETTEXT` on the dialog's name box
  changes what the box reads back, not what is saved (5 of 5 confirms after a write: four writes to the box and one to
  its combo box; the one path into another folder named a folder that does not exist), so `smoke-picker.ps1` confirms a
  Save dialog under its default name only, and a row that needs another name or folder is a hand walk. Typing into the
  box and UI Automation were not tried. Accepted by the owner, 2026-12-24 (the probe's ruling) and 2026-12-25 (triage of
  `docs/archive/plans/2026-12-24-windows-picker-driver-plan.md`;
  `docs/archive/walks/2026-12-24-windows-picker-driver-walk.md`, *The Save dialog*). **Reopen:** a walk row that needs a
  Save under another name or folder: try typed characters or UI Automation then.

## S. Added 2026-09-29 — v0.10.13's AppImage release walk

- **Review the limits the 0.10.14 hotfix's change review accepted in bulk.** 21 small items (edge cases,
  pre-existing behaviour, trades already chosen, doc style) were accepted as closed without a one-by-one ruling, to
  be looked at later: `docs/plans/open-items-done.md` §T. **Next:** the owner goes through §T and moves any item
  back here. *(Owner, when time allows.)*

## V. Added 2026-10-01 — close-out Phase 2b

Found in close-out Phase 2b (plan `docs/archive/plans/2026-10-01-phase-2b-plan.md`): the Linux track's two walks the
plan owed it, every item the triage sent here with a *DEFER §V* ruling (from the BK walk and the review passes),
and the §Q flake row whose trigger fired.

- **A Windows flake inside `TempRepo` test helpers.** First seen 2026-09-29
  (`blames_the_working_tree_and_marks_the_uncommitted_line` panicked at `test_util.rs:84` during the 0.10.14
  hotfix's gates, passed on re-run; accepted then as likely a pre-existing file-timing flake, unconfirmed). Its
  reopen trigger fired twice on 2026-10-01, both inside Phase 2b's gates: (a)
  `blame::tests::a_path_that_is_not_there_is_a_cli_error`, `add_path: "LF would be replaced by CRLF in 'a.txt'"`
  inside `TempRepo::commit` (passed on re-run); (b) `cli::runner::tests::editor_is_disabled`, `git init: … could
  not read (expected 55 bytes, read 32)` at `test_util.rs:46` (passed on re-run). Case (b) closed 2026-10-03 (close-out
  Phase 3, C-5; done file §V): its cause, reasoned from the error text and not reproduced, was the global-config test
  pointing libgit2's process-wide config search path at a temp folder while other tests ran, and that test now runs
  in its own test binary (`crates/git-core/tests/global_config.rs`). Case (a), the CRLF `add_path` error, has a
  different cause, unknown. **Next:** none until it recurs. **Reopen:** the CRLF `add_path` error seen again in a test
  run. *From §Q (accepted 2026-09-29, the 0.10.14 hotfix's change review, triage T-B).*
- **The AppImage's bundled GLib can't load the host's GIO modules.** On Ubuntu 26.04 both 0.10.15 and 0.10.16 print on
  stderr `Failed to load module` for `libgvfsdbus.so` (`undefined symbol: g_task_set_static_name`),
  `libdconfsettings.so` (`g_assertion_message_cmpint`) and `libgioremote-volume-monitor.so` — seen in the v0.10.16 gate
  walk, 2026-10-03; likely the bundled GLib being older than the host's (reasoned, not checked). Open (`xdg-open` →
  `gio open`) and an HTTPS fetch worked; features that go through GVFS (network locations, trash on a mount) or dconf
  were not tried. **Reopen:** a Linux report of a feature failing that goes through GVFS or dconf, or a change to the
  bundled GLib. *From the v0.10.16 gate.* **Since the Tauri 2.12 bump** (0.10.19): the bundler's gtk hook bundles the
  build host's GIO modules and points `GIO_MODULE_DIR` at them, so the host's are no longer tried and the three
  `Failed to load module` lines are gone (the dry run's CI-built AppImage, run 37296029478, 2026-10-05). It bundles
  `libdconfsettings.so`, but the app sets `GSETTINGS_BACKEND=memory` (N4), so dconf is not read; no GVFS module is
  bundled, so GVFS features stay unavailable as before, though the picker's *Other Locations* still listed the mounted
  volumes.

## X. Added 2026-10-03 — close-out Phase 3

Deferred in close-out Phase 3 (plan `docs/archive/plans/2026-10-01-phase-3-plan.md`), each with a reopen trigger: one
from its measuring walk (`docs/archive/walks/2026-10-01-phase-3-measure.md`), the rest from its decisions, its change
review's triage and the walk of smoke group BL (`docs/archive/walks/2026-10-03-group-bl-walk.md`).

- **The interactive rebase dialog's todo read takes ~400 ms at 500 commits.** Row 7 (`canSquash` per row) measured fine,
  but under the dialog's open the backend's todo read (the read pass, a real `rebase -i --autostash`) took 392–418 ms of
  a 457–502 ms open on `perf-rebase` (1 pick + 499 fixups), 2026-10-01. Deferred: the read sits outside row 7's scope,
  which covered `canSquash` only (`docs/archive/plans/2026-10-01-phase-3-plan.md` §Stage B decisions). **Reopen:** the
  dialog's open reported slow, or measured ≥ 250 ms on a real rebase.
- **Discard on an intent-to-add file empties it (D-7), and a deleted one reads as a plain deletion (Q15).** Since
  fix 3 an intent-to-add file (`git add -N`) reads as working-tree Added; Discard on it empties the file — libgit2
  restores the empty placeholder (`crates/git-core/src/stage.rs:209-236`; reasoned) — while the row reads "added".
  Pre-existing bytes. One deleted on disk prints `1 .D N... … e69de… e69de…`, the same line as a committed empty
  file deleted on disk, so the mapping can't tell them apart: it reads as a working-tree deletion (before: index
  Added + workdir Deleted), and Blame and History are offered against HEAD for a path HEAD doesn't have (Blame
  fails). Rejected for Phase 3: discarding it like an untracked file; reading the index entry's intent-to-add flag
  under the `git2` mutex. **Reopen:** a report of a file emptied by Discard, or of Blame failing on such a row.
- **The commit panel's line counts take ~10 s on a large unstaged list (Q23).** Found in BL 4 on `perf-synth` with 12k
  changes (2000 modified, 10k untracked): 9.4–10 s per counts call (the first successful one 15.3 s), the same on `main`
  (9.6–9.8 s). libgit2 loads each working-tree file's filter attributes without an attribute session
  (`diff_file.c:362`), ~0.8 ms per file on Windows; the path list (D-10) costs nothing. While it runs, the panel's
  counts lag behind the list. Rejected for Phase 3: counting untracked lines in-process, `git diff --numstat`, a count
  cap. **Reopen:** the counts reported or measured ≥ 5 s on a real repository.
- **A listed file growing during the counts call fails the whole call (Q23).** libgit2 stops with "file changed
  before we could read it" (`diff_file.c:345`), blanking every count for that round. Seen once in BL 4: a 35 s call
  ended `ok=false` during edits to a listed file (the link reasoned, not checked). Pre-existing. **Reopen:** counts
  reported blank after an edit.
- **A WebKitGTK web-process abort on quit, seen once.** On the Linux VM (WebKitGTK 2.52.6, a debug build of
  `8246a97`), a quit with the output dock at its cap (25,010 rows) aborted `WebKitWebProcess` with `free(): corrupted
  unsorted chunks` (SIGABRT): 1 in 32 quits at the cap, 0 in 30 repro cycles (10 of them with `content-visibility`
  forced off). No stack: the crash reporter dropped the core (over its size limit), `ptrace_scope` was 1, and the
  debug symbols weren't installed. Next time: `sysctl kernel.yama.ptrace_scope=0` and gdb on the web process before
  the quit, or systemd-coredump (or a larger apport limit), plus `libwebkit2gtk-4.1-0-dbgsym` (or debuginfod).
  **Reopen:** a second sighting or a crash report.
  **2026-12-22:** the trigger fired: a second sighting, on the Linux VM, on the control build (`origin/main`
  `9474d915`): `WebKitWebProcess` died with SIGSEGV (WebKitGTK 2.52.6) after the app was closed by ×. The times,
  corrected: apport was called about 2.4 s after the × and about 1.5 s after the app had exited (the first reading,
  about 1 s after the close, was wrong). That points to teardown, but with no stack it is not shown. The crash file was
  read: no core again, because apport dropped it ("core dump exceeded 3601 MiB"), so the crash site cannot be told. Not
  repeated in any later exit (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The crash file on Linux*). The
  owner ruled that the row stays open; a third sighting needs a larger core limit or `systemd-coredump` set up before
  the quit to give a stack. **Reopen:** another sighting, or a crash report.

## Y. Added 2026-10-04 — close-out Phase 4 Stage B

Deferred from close-out Phase 4 Stage B's change review triage (plan `docs/archive/plans/2026-10-03-phase-4-plan.md`),
each with a reopen trigger.

- **In dark mode the unfocused selection tint is close to the hover tint.** `--bg-selected-unfocused` sits close to
  `--bg-hover`. Seen on the Direction B canvas render; the app uses the same tokens. **Reopen:** a user can't tell
  a selected row in an unfocused list from a hovered one in dark mode.

## Z. Added 2026-10-04 — close-out Phase 5

Deferred in close-out Phase 5's triage (plan `docs/archive/plans/2026-10-04-phase-5-plan.md`, walk record
`docs/archive/walks/2026-10-04-phase-5-macos-walk.md`), each with a reopen trigger. The first three are macOS polish,
for one plan together.

- **The shortcut hints read "Ctrl+" on macOS (D8, triage T9).** About 72 hints are hard-coded in 17 files: the menus,
  the palette, tooltips, the start screen. On macOS the app takes ⌘ as well as Ctrl for its chords (`ctrlOrCmd`,
  `src/lib/keys.ts`), so the hints work but aren't what a Mac user expects. Fixing the menus alone would mix Ctrl and ⌘
  labels, so it needs its own plan covering every hint. Seen in the Mac walk (M1). Deferred 2026-10-04 (D8). **Reopen:**
  a macOS user reports the hints, or the next macOS fix batch — then plan it with the two rows below.
- **Mac detection is written three ways (triage T5).** `IS_MAC` (`src/lib/externalTools.ts:110`), an inline test for the
  ⌘ / Ctrl label (`src/screens/RepoWindow/DetailsPane.tsx:269`), and `isMac()` (`src/lib/keys.ts:16`, read per call so
  tests can stub the user agent; added by Phase 5's Option fix). The same regex each time; one would serve. Deferred
  2026-10-04, tied to D8: the hints plan merges them. **Reopen:** with the row above.
- **The macOS app menu has no *Settings…* and no *Show All* (triage T14).** The menu bar's app menu is the default one
  (a debug build's is titled `t4-git-ui`). A custom one is about 50 lines of Rust, keeping the Edit menu. The catch: an
  item with the ⌘, accelerator gets the key before the page does (reasoned, not tried), so it must open Settings through
  the app's own action, or ⌘, stops reaching the page's handler. Seen in the Mac walk (M1). Deferred 2026-10-04 for its
  own plan. **Reopen:** a macOS user asks for it, or the hints plan above is picked up.
- **A commit row's hover tooltip can cover its context menu (triage T15).** In the Mac walk (M1) the row's native
  `title` tooltip sat over the menu's first item; seen once. Fix sketch: no `title` on `GridRow` while the grid's menu
  is open. Deferred 2026-10-04. **The 2026-10-06 fix batch's row 4** strips the anchor's `title` while the context menu
  is open (D4, D14, D33): walked on the Mac, pass (no tooltip over the menu); walked on Linux under openbox with the
  gate's 1920×1200 recipe, **failed 0 of 4** — the DOM confirms the `title` is stripped, but a one-motion
  move-and-right-click still shows WebKitGTK's own already-scheduled tooltip with the old text (inferred cause: it reads
  the text off the motion event before `contextmenu` strips the attribute). Kept by the owner anyway (D35); stays open.
  *Walk: `docs/archive/walks/2026-10-06-bp-walk.md`.* **G3 merges in here (D33)** — a menu item's first XTEST click
  under Xvfb only highlighted it, a second activated it (the v0.10.19 Linux gate). Accepted 2026-10-05 (the v0.10.19
  gate). Reproduced 1 of 1 at the v0.10.20 Linux gate (bare Xvfb, 2026-10-06): the file row's native tooltip sat over
  the menu next to *Open* just before the click; that the tooltip takes the click is inferred, not traced (D14). The D14
  pre-check reproduced it on v0.10.20 under openbox with the gate's 1920×1200 recipe, pointing at an app/WebKitGTK
  interaction, not the harness. BP 4's Linux walk failed the same way, as above. The v0.10.21 Linux gate recorded it
  again, 0 of 4, under openbox (D35 — a record, not a release blocker):
  `docs/archive/walks/2026-10-07-v0.10.21-release-gate-linux.md`. Both T15 and G3 stay open (D35). **Reopen:** a report
  of a menu item needing two clicks, a tooltip over a context menu, or a reproduction that doesn't match the tooltip
  theory. *From `docs/archive/walks/2026-10-05-v0.10.19-release-gate-linux.md`.*

## AA. Added 2026-10-05 — the Tauri 2.12 triage

Deferred in the Tauri 2.12 triage (plan `docs/archive/plans/2026-10-04-tauri-2.12-plan.md`, "Triage (2026-10-05) and its
fixes"), with its reopen trigger.

- **A release run builds ssign and the Tauri CLI from source every time.** Measured on the dry run (run 37296029478):
  `cargo install tauri-cli` took 9 m 28 s on Windows, 6 m 42 s on macOS and 5 m 37 s on Linux, and the ssign build
  2 m 54 s, because rust-cache restored nothing. A tag reads caches only from its own ref or `main`, and an unused
  cache is evicted after 7 days. Options: an `actions/cache` keyed on ssign's pinned rev, upstream's prebuilt ssign
  zip pinned by hash, or the prebuilt `@tauri-apps/cli` that `npm ci` already installs. The last two trust a binary
  built upstream; whether the npm CLI carries bundler 2.10.4 (cargo's tauri-cli 2.12.4 builds with it), which the
  AppImage pins are read from, wasn't checked.
  Deferred 2026-10-05. **Reopen:** the next change to the release workflow, or a release run's build time becoming a
  problem. **2026-10-16:** #32's CLI pin bump fired the trigger, and the owner kept it deferred (D5 of
  `docs/archive/plans/2026-10-15-npm-group-32-plan.md`). Re-measured on dry run 38902302809 (tauri-cli 2.12.2):
  10 m 19 s on Windows, 7 m 22 s on macOS, 5 m 59 s on Linux, ssign 3 m 01 s. **2026-10-30:** the pin to 2.12.3
  (#34) fired the trigger again, and the owner kept it deferred (D7 of
  `docs/archive/plans/2026-10-23-deps-35-34-plan.md`). Re-measured on dry run 41004735897 (tauri-cli 2.12.3):
  10 m 37 s on Windows, 6 m 58 s on macOS, 3 m 50 s on Linux, ssign 2 m 56 s. **2026-10-31:** the pin to 2.12.4
  (#37) and #36 fired the trigger again, and the owner kept it deferred (D6 of
  `docs/archive/plans/2026-10-30-deps-36-37-38-plan.md`). Re-measured on dry run 41168581743 (tauri-cli 2.12.4):
  8 m 11 s on Windows, 7 m 29 s on macOS, 6 m 02 s on Linux, ssign 2 m 11 s. **2026-12-06:** the pin to 2.12.6 (#55)
  fired the trigger again, and the row stays deferred (decision F of `docs/archive/plans/2026-12-04-deps-54-55-plan.md`,
  taken as obvious and listed to the owner). Re-measured on dry run 47609076207 (tauri-cli 2.12.6): 7 m 21 s on Windows,
  6 m 22 s on macOS, 4 m 43 s on Linux, ssign 2 m 26 s.
  **2026-12-11:** the pin to 2.13.0 fired the trigger again, and the row stays deferred (decision F of
  `docs/archive/plans/2026-12-07-tauri-2.13-plan.md`, taken as obvious and listed to the owner). Re-measured on dry
  run 48867496491 (tauri-cli 2.13.0): 8 m 17 s on Windows, 2 m 58 s on macOS, 6 m 39 s on Linux, ssign 2 m 27 s. Why
  macOS took under half its earlier times was not looked into.
  **2026-12-22:** the pin to 2.13.1 (#67) fired the trigger again, and it stays deferred (taken as obvious in
  `docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`, and listed to the owner). Re-measured on dry run 51130926333
  (tauri-cli 2.13.1): 10 m 57 s on Windows, 8 m 15 s on macOS, 4 m 10 s on Linux, ssign 2 m 52 s.

## AE. Added 2026-10-06 — the fix batch

Deferred in the 2026-10-06 fix batch (plan `docs/archive/plans/2026-10-06-fix-batch-plan.md`, *Not in this batch* and
the BP walk), each with a reopen trigger.

- **The split *Fetch* button and the Stash menu's *Pop latest* / *Apply latest* disable their trigger with no dialog
  in the picture (D21).** `Toolbar.tsx:362-367`: the menu closes and the op disables `stashBtn` in one commit, so
  `useRestoreFocus` focuses a disabled button and ends on `<body>`. The split *Fetch* button's own locus: it
  disables itself while focused (`Toolbar.tsx:270-278`). The row's design question (where the focus should go) is
  still open. **Reopen:** a keyboard user's report, or the next focus work.
- **`selectWorkingTree(false)` can drop a sidebar stash preview in History (D23).** `repoStore.ts:512`, via
  `dropWorkingTreeIfClean` (`statusStore.ts:190`): a clean-tree status drops the preview. **Reopen:** a report of a
  stash preview vanishing, or the next stash work.
- **A focus ring shows on the *Fetch options* chevron after a mouse Cancel or submit, on the Mac (D36).** Seen in the
  BP walk (W1, `docs/archive/walks/2026-10-06-bp-walk.md`): `data-kbd=false`, a blue ring visible after a mouse
  Cancel (BP 3) and a mouse submit (BP 2, BP 3); WebKit's own `:focus-visible` after a script focus (inferred).
  Before this batch, the same actions left the focus on `<body>` (no ring, but keyboard stranded). Idea:
  `focus({ focusVisible: false })`, untested on WKWebView. **Reopen:** the ring is found distracting, or the idea is
  checked.

## AF. Added 2026-10-07 — the v0.10.21 gate

Found walking the v0.10.21 release gate (`docs/archive/walks/2026-10-07-v0.10.21-release-gate.md` and its `-linux`
record), each with a reopen trigger.

- **M1: a saved tab didn't come up active on the Mac.** `layout.json` named the `t4-git-ui` tab active, but another
  of the 4 tabs came up active at launch, and stayed so across the update's restart. Seen once; not investigated;
  unknown whether it is new. **Reopen:** seen again, or reproduced.
- **L1: the Linux AppImage update writes the new image at the installed path, not beside it.** While it is written
  the path holds a short file: about 1 s at the v0.10.21 gate (20:04:07.565–08.516, the first sample at 0 bytes),
  about 0.43 s at the v0.10.20 gate, about 0.1 s on 2026-11-14 on the update from 0.10.25
  (`docs/archive/walks/2026-11-14-v0.10.26-update-walk.md`), about 0.49 s and 0.55 s in two runs on 2026-11-17 on
  the update from 0.10.26 (`docs/archive/walks/2026-11-17-v0.10.27-update-walk.md`; the updater there is 2.14.1,
  whose source was not read for this row, and both runs showed the new inode and the staging directory as before).
  About 1.16 s on 2026-12-15 on the update from 0.10.27 (`docs/archive/walks/2026-12-15-v0.10.28-update-walk.md`), with
  the same updater, 2.14.1.
  A crash or power loss inside that window would leave a broken AppImage (reasoned, not tried).
  - **The mechanism, read in `tauri-plugin-updater`'s source, not run** (2.13.1, the updater at the gates, and
    2.14.0, the one in 0.10.25, do the same): the installed image is renamed into a `tauri_current_app` directory on
    its own device, the new bytes are written to the image's path as a new file, and the directory is removed when
    the install returns; a failed write renames the old image back. So the row's first wording, "truncates the file
    before rewriting it", read the gate's 0-byte sample wrongly: the gates' watchers did not read the inode, and the
    2026-11-14 walk, which did, saw a new one. For a moment between the rename and the new file the path does not
    exist.
  - **After such a crash the old image is probably still in that directory** beside the image (or in the temp or
    cache folder, where one of those is on the image's device), to be put back by hand. Reasoned from the source;
    only the directory was seen, and no crash was tried.
  - **Ruled by the owner, 2026-11-14:** stays deferred with both reopen triggers. An earlier ruling the same day had
    dropped the second, on a reading of the walk that the source then contradicted.

  **Reopen:** a broken AppImage reported, or the updater gains an atomic replace.

## AH. Added 2026-10-09 — the activity indicator

Deferred in the triage of the activity indicator (plan `docs/archive/plans/2026-10-09-activity-indicator-plan.md`, its
reviews and the BS walk, `docs/archive/walks/2026-10-09-bs-walk.md`), each with a reopen trigger. All predate the
branch, or are cosmetic.

- **The "Changed" dot on a clean tab right after launch (S2).** On the Windows BS walk `perf-synth`'s tab showed the dot
  straight after launch with a clean status, before the walk touched that repository. Seen once; cause not looked into.
  **Reopen:** seen again on a repository nobody changed.
- **A see-through frame in the *Opening…* overlay (S4).** Mid-fade the translucent card lets the status bar's "Working
  tree clean" icon show through over the "O" of "Opening…", like a second spinner for a frame (Linux, a debug build,
  where opens took about 1 s). The fade is the overlay's own; D8 shows the overlay more often on slow opens. **Reopen:**
  someone notices the double icon.
- **A deleted folder's Recents entry says "not a git repository" (S6).** The toast reads "Couldn't open repository — not
  a git repository: <path>" (all three BS walks), the app's not-a-repo error (`GitError::NotARepo`,
  `crates/git-core/src/error.rs:21`, raised when libgit2's discover finds nothing, `repo.rs:103-111`) for a path that
  isn't there at all. The walks opened it from the repo window (`switchRepo` → `toastError`, `actions.ts:274-280`),
  whose toast has no action; only the start screen's Recents add "Remove from list" (`StartScreen.tsx:67-81`) — reasoned
  from the code, not seen. **Reopen:** a user is confused by the wording, or asks to drop a dead entry from the repo
  window.
- **A tab tear-off drag stuck on its first release (S7).** On the macOS BS walk the first synthetic release outside
  the window didn't land (the drag image stuck); a second completed it. Synthetic events (`cliclick`) only; the
  session guessed they were the cause. **Reopen:** a real-mouse tear-off sticks on macOS.

## AJ. Added 2026-10-09 — the runner exit paths

Deferred in the triage of `docs/archive/plans/2026-10-09-runner-exit-paths-plan.md` (its reviews and walk,
`docs/archive/walks/2026-10-09-runner-exit-paths-walk.md`), with a reopen trigger. It predates the branch.

- **A deleted repository folder goes unnoticed until an action, which then toasts twice.** On both walks the tab
  kept its history and "Clean" after its folder was deleted — no toast, banner or log line (Windows ~25 s watched,
  Linux checked at 4 s): the watcher logs nothing when the root itself goes (why isn't checked). The next op then
  shows the runner's "repository folder not found: <path>" and, from the refs refresh `runOp` runs after an op on the
  active tab (`src/store/opsStore.ts:272-276`, through libgit2), a second toast with the raw OS error ("Couldn't refresh
  references / failed to resolve path '…': The system cannot find the file specified." / "No such file or
  directory"). A fix would have the watcher notice the root is gone and the tab say so (a banner, or an offer to
  close it), which also spares the second toast. (The "Changed" dot the Windows walk saw on the *other* tab, `work`,
  means an event — `repo://changed` or `log://progress` — arrived for it in the background (`src/App.tsx:161-169`,
  `TabStrip.tsx:99`); uncommitted changes don't set it. It wasn't checked before the delete, so it may predate it;
  cause unknown.) With `notify` 9.0.0 the tab still keeps its content and "Clean" on Windows and on macOS, each watched
  for 60 s on 2026-12-06 (`docs/archive/walks/2026-12-06-notify-9-walk.md`, row m). **Reopen:** a user confused by a
  deleted repository's tab, or the next work on the watcher. **2026-12-14:** the trigger's second half fired with the
  port to `notify` 9 (`1ee49651`, 2026-12-06), which was work on the watcher and left this row as it was, with the note
  above; no judgment on the trigger was recorded then. Kept deferred, the owner, 2026-12-14, on the recommendation of
  that day's review sweep: the port changed the library under the watcher, not what the watcher does when its root goes.
  The row stands for the next work on the watcher's own code.

## AK. Added 2026-10-13 — the commit-message rules and the parked rewrite

Deferred when the owner parked `docs/archive/plans/2026-10-13-rewrite-commit-messages-plan.md` (six review passes, the
seventh's findings open), and in the triage of the commit-message rules commits.

- **Old commit messages keep their Claude trailers.** 455 `Co-Authored-By: Claude` and 24 `Claude-Session:` lines in 453
  of the 469 commits on all refs (as of `1fc2384`). A history rewrite was planned and rehearsed, then parked: GitHub's
  `refs/pull/4..26/head`, which the owner can't delete, keep the old commits fetchable anyway. New commits are covered
  by `CLAUDE.md` → *Commit messages* and by Claude Code's attribution turned off in the owner's user settings
  (`"attribution": {"commit": "", "pr": "", "sessionUrl": false}`; by the T4 Markdown Viewer session's reading,
  `sessionUrl: false` is what stops `Claude-Session:`, not tested here). The plan's own open work stays in it: review
  pass 7's 11 unfixed findings and 2 unanswered questions (its status block), and a §Q row for ruling e once the plan
  runs. **Reopen:** the owner asks GitHub Support to purge `refs/pull/*` and it's done, or the owner wants the rewrite
  regardless.
- **`docs/reflow.mjs` can't rewrap a quote that already spans several lines.** Its header says a quote's later lines
  take `> `, but a later line that already starts with `>` is refused as a block start (`BLOCK`, `reflow.mjs:16`):
  "4: starts a block (>)" on the parked plan's status block. So it can wrap a one-line quote, not rewrap a wrapped one.
  **Reopen:** the next time a multi-line quote needs rewrapping.
- **Old lines over 120 code points remain.** About 285 lines in `src/README.md` and about a dozen in
  `docs/plans/open-items-done.md` (lines 68–852), left by earlier edits. Counted 2026-10-31. **Reopen:** the next edit
  of either file: reflow the paragraph being touched.

## AL. Added 2026-10-15 — checkout-remote-first-group, deferred

Deferred in change review loop 2 of `docs/archive/plans/2026-10-15-checkout-remote-first-group-plan.md`, with a
reopen trigger. It predates the branch.

- **A late `log://progress` can roll the History grid back.** `onProgress` (`src/store/repoStore.ts:548-551`) sets
  `total` and `complete` straight from the event, so a non-complete progress event delivered after the walk's
  complete page (an invoke response and an event travel separately) could lower the total or mark a finished walk
  unfinished. Reasoned from the code, never seen; the O1 fix (`0f3d67b`, `open-items-done.md` §AL) doesn't change it.
  Fix in its own plan. **Reopen:** History rows vanish, or the walk shows as loading after it finished.

## AT. Added 2026-10-30 — Dependabot #33–#35

From `docs/archive/plans/2026-10-23-deps-35-34-plan.md`; the closed rows are in `open-items-done.md` §AT.

- **`observeVisibleRect` in DiffViewer may be redundant with virtual-core 3.19.6**, which measures the client box by
  default (`src/lib/observeVisibleRect.ts`; D6 (a)). Read from source, not run. Deferred 2026-10-23 by the owner. Not
  taken: dropping it in the #34 change, which needs its own tests and BY 7's rows again. **Reopen:** the next
  virtualizer work, or a walk showing virtual-core's default does the same. **2026-10-31:** #37 moved virtual-core to
  3.19.7, which does not touch the rect code, and a dependency bump is not virtualizer work, so the trigger does not
  fire (D7 of `docs/archive/plans/2026-10-30-deps-36-37-38-plan.md`; the walk's rows b and c saw 0 blank rows). No
  change to the row. **2026-11-11:** the same for #41's move to 3.19.10: 3.19.8–3.19.10 do not touch the rect code
  (decision I of `docs/archive/plans/2026-11-10-deps-41-42-plan.md`; the walk's rows b and c saw 0 blank frames). No
  change to the row. **2026-11-13:** the same for #46's move to 3.19.11, which changes no rect or observer code
  (decision F of `docs/archive/plans/2026-11-12-deps-npm-group-plan.md`; rows c and d of
  `docs/archive/walks/2026-11-13-deps-npm-walk.md` saw 0 blank frames). No change to the row. **2026-12-05:** #55 moved
  virtual-core to 3.19.16. Unlike the moves before it, this one changes the rect observer (its first delivery is
  followed by a re-measure; read, not run). A dependency bump is still not virtualizer work, so the trigger does not
  fire (decision E of `docs/archive/plans/2026-12-04-deps-54-55-plan.md`, taken as obvious and listed to the owner). The
  case the helper was written for, a diff with a horizontal scrollbar reaching its last line, passed on both VMs (row i
  of `docs/archive/walks/2026-12-05-deps-54-55-walk.md`). No change to the row. **2026-12-06:** #56 moved virtual-core
  to 3.19.17, which touches neither the rect code nor the scroll hold: its changes are in `measureElement` and
  `resizeItem`, which the app does not reach (read, not run). The trigger does not fire (E of
  `docs/archive/plans/2026-12-06-deps-56-57-plan.md`, taken as obvious and listed to the owner). This move was not
  walked (D1 (a) of that plan, the owner). No change to the row.
  **2026-12-22:** #67 moved virtual-core to 3.21.1. The rect observer's built code is the same as in 3.19.17 (read by a
  reader agent; `docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`). No change to the row.

Seen on the way in `docs/archive/walks/2026-10-30-deps-35-34-walk.md` and deferred in the triage (2026-10-30):

- **A diff cursor scrolled out of the mounted range loses the keyboard.** With the cursor on a line, scroll the diff far
  enough that its row unmounts (past the overscan): the focus falls to `body`, and ↓ then scrolls the pane 40 px
  instead of bringing the cursor back into view. Measured on the installed 0.10.24 and on the #34 build alike (row j's
  far case), so it predates virtual-core 3.19.6. The near case, the cursor a few rows outside the view and still
  mounted, works. **Reopen:** the next diff-viewer cursor or focus work. **2026-11-13:** seen again on the Windows VM
  on #46's build: after a wheel scroll of 6000 px the focus was on `body` and ↓ scrolled the pane 40 px; the near case
  passed (row d of `docs/archive/walks/2026-11-13-deps-npm-walk.md`). No change to the row. **2026-12-05:** on the
  Windows VM the far case now scrolls 0 px, on the walk tree of #54 and #55 and on a build of `main` at `0be786e6` alike
  (four runs on each: three by wheel, one with `scrollTop` set to 6000). The focus still falls to `body` and ↓ does not
  bring the cursor back; only the 40 px scroll is gone, and it was reproduced on neither build. What changed it since
  2026-11-13 is not traced. The near case passed on the walk tree (row d of
  `docs/archive/walks/2026-12-05-deps-54-55-walk.md`; the comparison with `main` ran the far case only). No change to
  the row's trigger.
  **2026-12-22:** seen again on the Windows VM on the walk tree of #63, #66 and #67: after a wheel scroll to 6499 the
  focus was on `body` and ↓ scrolled 0 px; the near case passed (row d of
  `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`). No change to the row.

Added 2026-10-30 — from `docs/archive/plans/2026-10-30-tabs-dock-deferred-plan.md` (Plan C's P1-2, deferred in its
triage):

- **A corrupt `remoteTags:<id>` value rejects a repository open.** `repoStore.openRepo`'s cached-badges read
  (`repoStore.ts:409`, `if (cached && !("remote" in cached) …)`) throws a `TypeError` when `recents.json` holds a
  truthy primitive under the key (`1`, `"x"`, `true`), after `set({ repo })`; the open rejects and the tab closes.
  Walked as BZ 1's failure (`Cannot use 'in' operator to search for 'remote' in 1`). Not reachable without editing the
  file by hand: only `refreshRemoteTags` writes the key, with an object. Deferred 2026-10-30 under the owner's
  2026-10-21 rule.
  **Reopen:** the next `repoStore` or `lib/kv` work, or a corrupt store value seen in the wild.

## AW. Added 2026-11-11 — Dependabot #41 and #42

From `docs/archive/plans/2026-11-10-deps-41-42-plan.md` and `docs/archive/walks/2026-11-11-deps-41-42-walk.md`; the
closed rows are in `open-items-done.md` §AW, and the accepted limit (a start in the instant after Quit) is in §Q. The
row on fake timers is from #43 and #45 (`docs/archive/plans/2026-11-11-deps-43-45-plan.md`), whose accepted limit (a
focus test under `jsdom` 31) is in §Q too. #46 (`docs/archive/plans/2026-11-12-deps-npm-group-plan.md`) left an
accepted limit in §Q (the sidebar's resize bar beside a scrollbar on Linux) and a row on the dock's End key, since
fixed (`open-items-done.md` §AX).

- **On Windows each in-app update leaves its installer behind in `%TEMP%`.** After the update to 0.10.27 the folder
  `T4 Git UI-0.10.27-updater-…` still held the installer (6.7 MB), and the one from the update to 0.10.26 three days
  before was still there too. Measured on the Windows VM; whether the updater, the installer or Windows is meant to
  remove them was not looked into, and the folders of older updates were not looked for. Deferred 2026-11-17 under
  the owner's 2026-10-21 rule. **Reopen:** the next work on the update path, or a report about disk space. *From
  `docs/archive/walks/2026-11-17-v0.10.27-update-walk.md`.*
  **2026-12-15:** the update to 0.10.28 left one such folder again (6755176 bytes); the two folders named above were
  gone by then, how is not known. Read in `tauri-plugin-updater` 2.14.1, `src/updater.rs`: the folder is kept on purpose
  (`:1130-1138`), and the installer's file, which would be removed when its handle is dropped (`:1192`), stays because
  the process ends directly (`:1050`). The first trigger fired with the fix for the main window's place; kept deferred,
  the owner, 2026-12-15. **Reopen:** a report about disk space.
  **2026-12-22:** the walk's four updates left four more such folders, and the Windows VM removed all nine in its
  cleanup, the five from 2026-12-15 and the four from this day (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`,
  *Cleanup*). The trigger did not fire. Same reopen trigger.
- **A timer left behind under fake timers stops `jsdom`'s focus check and `requestAnimationFrame` for the rest of a test
  file.** Since 31.0.0 both run from one interval that `jsdom` starts with the global `setInterval`. If it is created
  while `vitest`'s fake timers are on and never advanced, `jsdom` still counts it as running after `vi.useRealTimers()`,
  and starts no new one. `cancelAnimationFrame` clears it only when no focus check is pending, and a stuck focus check
  stays pending (read from `jsdom`'s `Window.js`, not run; an example of the pattern is `Menu.test.tsx:370-375`). No
  test file today has later tests that need either (read). Deferred 2026-11-12 under the owner's 2026-10-21 rule.
  **Reopen:** a test that waits for `requestAnimationFrame`, or for `jsdom` to move the focus, after fake timers in the
  same file, and hangs or fails.
  **2026-12-22:** #67 moved `jsdom` to 31.3.0, and the mechanism changed. Read in its
  `lib/jsdom/browser/RenderingScheduler.js`, a new file: one shared timeout of 1000/60 ms is held in a field, no new one
  is started while the field is set, and it is cleared when it fires, or when nothing is pending. So by reading, a timer
  made under fake timers and never advanced still blocks a new one while anything is pending on it; the row's wording
  (one interval, the global `setInterval`, `Window.js`) describes 31.0.x. Not run; whether `vitest`'s fake timers
  replace the timer `jsdom` uses was not checked. Same reopen trigger.

## AX. Added 2026-11-13 — the output dock's resize bar and the keyboard focus

From `docs/archive/plans/2026-11-13-dock-end-key-focus-plan.md` and
`docs/archive/walks/2026-11-13-dock-end-key-focus-walk.md`; the closed rows are in `open-items-done.md` §AX. The row
below is what `docs/archive/plans/2026-11-14-focus-loss-plan.md` left: the dock, the width change and the Changes
view's swap are fixed (`open-items-done.md` §AX), and one accepted limit is in §Q (a control with no twin in the new
layout).

- **A control that goes away under the focus still leaves the keyboard on `<body>` in these places.** Arrows and
  letters then do nothing until the next Tab or click. Each needs its own answer to where the focus should go; none
  is fixed. Measured on both VMs on 2026-11-14 unless a line says otherwise
  (`docs/archive/walks/2026-11-14-focus-loss-walk.md`, `docs/archive/walks/2026-11-14-focus-loss-measurement.md`).
  - **A switch of view:** Alt+1 or Alt+2 with the focus on a control only the old view has. The same when a commit
    that cleans the tree closes the Changes view by itself (the setting *Close the Changes view after a commit that
    leaves nothing to commit*): the focus was in *Summary*, and on Linux the next Tab landed on the revision grid.
  - **A dialog's opener replaced while the dialog is open:** the diff window opened from *Open diff window*, the
    window resized across 1340 px, Escape → `<body>`; with no resize the focus returns to the opener (tried on the
    Windows VM only). On Linux the next Tab landed on the first tab of the tab strip. Reasoned, not measured: the
    same for any dialog, menu or palette that returns the focus to the control that opened it, when a rebuild
    replaces that control meanwhile.
  - **A control that turns disabled under the focus.** *Stage all* while it runs: a click focuses the button, it
    reads *Operation in progress* (disabled, read from the code) and the focus goes. *Stash…* when the tree turns
    clean: the button stays, reads *Nothing to stash*, is disabled, and the focus goes; the next Tab landed on the
    view's *Close* (both VMs, 2026-11-17).
  - **A toast's *Dismiss* when the toast leaves by itself** (seen on the Windows VM during the measurement, not
    driven as a row). The question there is whether a toast that holds the focus should wait.
  - **The toolbar and the sidebar across a width** (reasoned only): `Toolbar.tsx` picks its contents by width, and
    the sidebar folds to a rail below 1000 px.
  - **The log across a tab switch** (WebView2 only, where the log can hold the focus; read): it is rebuilt per
    repository.
  - **A menu open over a pane that is rebuilt** (read): the menu is drawn outside the pane, and the rebuild takes
    away the row that owns it.

  Seen beside these, not a loss of focus:
  - on the Linux VM the first click on *Stage all*, made just after a click into *Summary*, staged nothing, and the
    second staged all six files (seen once, not looked into);
  - on the Linux VM the fixture's error toast (a remote that cannot be reached) stayed up and lay over a file row's
    *Stage* button at 820 px, so a press landed on the toast;
  - a rebuilt pane also starts its diff and its *Body* field at the top, and a message column rebuilt into the
    narrow layout starts with its commit options folded (reasoned from the rebuild, not measured);
  - where Ctrl+` puts the focus when it reopens the dock is unchanged.

  Deferred 2026-11-13, and again at the triage of 2026-11-14, under the owner's 2026-10-21 rule. **Reopen:** the
  next keyboard-focus work on the views, the dialogs or the toolbar, or a report of a lost focus in one of these
  places.

## AY. Added 2026-11-30 — the memory prune

From a prune of Claude's memory notes on the owner's desktop (2026-11-30). The September leftovers it turned up are
ruled: two were fixed and walked on 2026-12-01 (`docs/archive/plans/2026-11-30-git-floor-and-select-pointer-plan.md`;
`open-items-done.md` §AY), one accepted limit is in §Q (the commit menu and a branch another worktree holds), and the
closed ones are in `open-items-done.md` §AY. The last row here came out of the walk and the review of the list's fix;
what that fix leaves as an accepted limit is in §Q (one mouse move ignored after a key). Two more such rows are closed
in `open-items-done.md` §AY: macOS was walked on 2026-12-02, and a trackpad's coast was fixed and walked that day. The
row on the walk tips was done on 2026-12-03 and is there too; what its triage accepted is in `open-items-done.md` §AZ.

- **On Windows a list's highlight does not follow the wheel** — deferred 2026-12-01 by the owner. Measured on the
  Windows VM (WebView2 158) at `fe8e4ca5` and `efd5a84f`: with the pointer resting on an option of a `Select`, a wheel
  scroll leaves the active option where it was, with a key before it or without. Read from the code, not walked: Enter
  then picks that option, not the one under the pointer, and a click picks the one under the pointer. On Linux and macOS
  the highlight follows, through the engine's move after the scroll. Not walked on a build from before the fix; reasoned
  to be as old as the list, since only a mouse move ever changed the highlight and Windows sends none after a scroll. To
  do: check what a native Windows list does, then decide; a fix has to respect the hold a key sets, and the way the
  wheel releases it at that time. Kept out of the trackpad fix's plan by the owner on 2026-12-02
  (`docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md`), though that plan changes `Select`. **Reopen:** the
  next change to what the wheel does to the highlight of a `Select` on Windows (that plan's change does not count: it
  leaves that as it is), or a report.

## BA. Added 2026-12-04 — Dependabot #49 and #53

From `docs/archive/plans/2026-12-04-deps-holds-plan.md`. Nothing of it is open: #51, #52 and the Release dry run after
them are in `open-items-done.md` §BA, the `notify` hold in its §AV and §BG, the Tauri hold in its §BI, and the groups
Dependabot rebuilt from #49 and #53, which are #54 and #55, in §BF here and in the done file's §BF.

## BE. Added 2026-12-05 — README screenshots, deferred

From the status-and-history sweep of 2026-12-05, which deleted the README's line promising screenshots "with the first
release". Deferred by the owner that day.

- **The README shows no picture of the app.** No screenshot is in the repository. To do: choose the views (History,
  Changes, a diff), the theme (light, dark or both) and the platform; capture on a release build against the fixture
  repository, so that no private repository name or path shows; commit the images and link them under the README's
  intro. `docs/smoke/cdp.mjs`'s `--shot <file.png>` step captures the page without the title bar; whether that reads
  well in a README is not judged. **Reopen:** the README's opening is next reworked, or the owner asks.

## BF. Added 2026-12-06 — Dependabot #54 and #55

From `docs/archive/plans/2026-12-04-deps-54-55-plan.md` and its walks
(`docs/archive/walks/2026-12-05-deps-54-55-walk.md`); what is closed is in `open-items-done.md` §BF. Each row was
deferred by the owner: the first on 2026-12-04 (D2 of the plan), the others at the walks' triage on 2026-12-05.

- **macOS: after an in-app update the restarted app may open behind other windows.** `tauri` 2.12.6 adds `-g` to the
  `open -n` its restart runs (read in its `process.rs`; upstream: "so it doesn't take focus from the app the user is
  working in"). The app restarts in one place, after an in-app update (`src-tauri/src/commands/update.rs:226`). Not run,
  so what it looks like is not known. The restart is done by the version being replaced, so it first shows on the update
  from the first release built with Tauri 2.12.6 or later to the one after it. Deferred 2026-12-04 by the owner (D2
  (a)), merged in #54. **Reopen:** that update walk, on the Mac; if the app comes back behind other windows, a fix is
  planned.
- **Linux: the WebKit web process died once in a walk, with no trace.** On the Linux VM (WebKitGTK 2.52.6, Ubuntu 26.04,
  a debug build of the walk tree), about 10 minutes after launch with four tabs open: partway through a run of WebDriver
  wheel actions over History (1500 commits; 70 × 600 px down, 70 up, 50 ms apart) the page froze on its last frame, no
  `WebKitWebProcess` was left, and the window no longer answered a real wheel. The app process stayed up and closed
  cleanly. No line on the app's stderr or in the journal; about 5.7 GB of memory free. A comparison the same day lost
  none: 20 runs on the walk tree and 20 on a build of `main` at `0be786e6`, the same pid throughout on each, resident
  memory (VmRSS) 665,092 to 710,776 kB against 681,924 to 724,860 kB. Overall 1 loss in 25 runs on the walk tree and 0
  in 20 on `main`, which neither ties the loss to #54 or #55 nor clears them. Cause unknown; reasoned, none checked: the
  engine, the driver's synthetic wheel, or `virtual-core` 3.19.16's wheel hold, which runs in WebKit only. `coredumpctl`
  is not installed on the VM. If only the web process dies the app does not notice (§Q, *The crash breaker doesn't catch
  a webview-only crash*). Deferred 2026-12-05 by the owner, the merges going ahead. **To do, before the next release**
  (the owner's ruling): a soak on the Linux VM with core dumps kept. How, proposed here and not ruled: the same wheel
  runs for longer, on a build of the commit to be released, and a loss with a core goes to the owner. **Reopen**
  (proposed here; the ruling said "before the next release"): the next release's gate, or a report of a frozen window on
  Linux. **2026-12-14:** the soak ran before v0.10.28, on a release build of `5007e357` on the Linux VM: 850 runs of the
  same wheel pattern in two hours, no loss, the same web process throughout, with cores kept by apport and proven first
  (`docs/archive/walks/2026-12-14-linux-web-process-soak.md`). Not proof that the fault is gone: the loss of 2026-12-05
  was on a debug build, and each wheel step here was sent and released, which that day's script may not have done. The
  owner's "before the next release" is met, and v0.10.28 goes ahead. The row stays deferred, the owner, 2026-12-14.
  **Reopen:** a report of a frozen window on Linux, or a web process lost in a walk.
  **2026-12-23:** in the walk of 2026-12-22 a web process died on the Linux VM, but after its app had exited (a crash on
  quit, on the control build), not during a session; it is recorded on the row *A WebKitGTK web-process abort on quit,
  seen once* (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The crash file on Linux*). Not counted as this
  row's trigger, the owner, 2026-12-23. Same reopen trigger.
- **macOS: History rows are blank for a moment during very fast trackpad coasts.** By the owner's eye on the Mac (an M1
  Pro, macOS 26.7.1, debug builds, 100,000 commits): "the drawing of the commits were delayed while scrolling really
  really fast but they appear when slowed down or coming to a stop". The same on a build of `main` at `0be786e6`, before
  #55. The last row is reached, and no jump was reported. The owner: "the rendering is acceptable though, I didn't even
  notice something was wrong until I asked what a missing line is". Not measured: no probe and no frame count, so
  whether `virtual-core` 3.19.16's 150 ms scroll hold in WebKit makes it better or worse than 3.19.11 is not known.
  Deferred 2026-12-05 by the owner. **To do** (the owner's ruling): a measured probe on the Mac, on both builds, one
  with each `virtual-core`. How, proposed here and not ruled: count the frames with a blank row during a coast;
  WKWebView has no CDP, so the probe has to be built into the app. **Reopen** (proposed here; the ruling named none):
  the next walk on the Mac, the next History grid or virtualizer work, or a report. **2026-12-06:** `virtual-core` is at
  3.19.17 since #56, which does not touch the scroll hold (read, not run); the probe still compares a build with the
  hold and one with 3.19.11.
  **2026-12-22:** #67 moved `virtual-core` to 3.21.1, and the trigger *the next walk on the Mac* fired. The Mac walk
  coasted History by eye on both builds (the walk tree, and a build of `origin/main` with 3.19.17 as the control). Both
  showed the blank rows. On the walk tree the owner found them "the same rendering speed behavior as before" and
  acceptable; of the control the owner said "not sure if placebo but this one seems to render faster". Not measured
  there: no probe, no frame count, one coast each by eye, the control walked second. A measurement on the Linux VM (the
  two builds alternating, WebDriver wheel at 600 px every 50 ms and 3000 px every 16 ms, three runs of each on each
  build) found no blank, gap, overlap or short frame and, in the VM's judgment, no measurable difference. Its limits:
  Xvfb rendered in software with no vsync and does not reproduce a Mac trackpad coast with momentum or the Mac's
  compositor, and the faster run was mostly idle (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The Mac* and
  *After the walks: three checks*). The owner ruled to go ahead on what was measured; the probe stays a to-do. Same
  reopen trigger.
- **The details pane's side column does not come back to its width after the window was narrow.** In History with a
  commit selected the pane has a layout for each width (`DetailsPane.tsx`): two columns, with a side column of 300 px by
  default, and a narrow one, with a file column of 220 px. Make the window narrow and wide again, and the side column is
  240 px with #55 (`react-resizable-panels` 4.27.0); before it (4.21.0) it came back at about 445 px. Neither is the 300
  it started at. With #55 a width dragged in one layout also carries into the other (360 px dragged with the window at
  1280 leaves the diff 379 px at 780), where before no dragged width survived the change. Between the two- and the
  three-column layout both builds are stable. Measured on the Windows VM on both builds, live, with no reload (sequences
  A, B and D of the walk record; in C, after a page reload at 780, both builds came back at 300); not walked on Linux or
  macOS. Not traced in the library; reasoned from the plan's reading of the package's sources (a group remembers its
  layout and restores from it the panels that hold a pixel size) and from `DetailsPane.tsx:57-58`: the pane's three
  layouts share one root group, which survives the change. The owner ruled on 2026-12-05 to merge with this row.
  **Reopen:** the next details-pane layout work, or a report.

## BG. Added 2026-12-06 — the `notify` hold lifted

From `docs/archive/plans/2026-12-06-notify-9-plan.md` and its walks (`docs/archive/walks/2026-12-06-notify-9-walk.md`);
what is closed is in `open-items-done.md` §BG, and the hold's own row in its §AV.

- **Accepted with a reopen trigger, in §Q:** *Some bursts of changes reload twice, about 60 ms apart*.

## BI. Added 2026-12-11 — the Tauri hold lifted

From `docs/archive/plans/2026-12-07-tauri-2.13-plan.md` and its walks
(`docs/archive/walks/2026-12-07-tauri-2.13-walk.md`); what is closed is in `open-items-done.md` §BI. The two faults
below were deferred by the owner at the walks' triage on 2026-12-10. Both are the same on a build with Tauri 2.12.7, so
neither came with the update.

- **Linux: a window stored unmaximized can come back maximized.** When the window labelled `main` was gone at quit and
  only later windows were left, the first saved window takes `main`'s place at the next launch, and the old `main` entry
  in `.window-state.json` (maximized) decides its placement, not the window's own saved rect: a window saved at 1276 x
  779, not maximized, came back 1853 x 1168, maximized. Seen under X11 and under Wayland; the same two files replayed
  gave the same result on both builds. Read in `src-tauri/src/commands/window.rs`, where the first entry seeds `main`
  without its rect. **Reopen:** the next window-restore work, or a user's report. **2026-12-12:** the fault also shows
  by script, under Xvfb with openbox on the Linux VM, and the same with `tauri-plugin-window-state` 2.5.0 and 2.5.1: a
  window saved at 1000 x 650, not maximized, came back 1600 x 979, maximized (row R3 of
  `docs/archive/walks/2026-12-12-deps-58-61-62-walk.md`). The quit came 4 s after `main` was closed; at 0.1 s, tried on
  the 2.5.1 build only, `main` came back as well, which is the app's rule for a window closed just before a quit.
- **Linux, Wayland only: a second window that is not maximized grows at every relaunch,** by 52 x 89 px: 1232 x 861,
  then 1284 x 950, then 1336 x 1039. The X11 run kept 1232 x 861 exactly. Why is not established. **Reopen:** the next
  window-restore work, or a Wayland report.
- **Accepted with a reopen trigger, in §Q:** *The GStreamer plugin in the `.deb` and the `.rpm` is never loaded*, and
  *An install of the `.rpm` has never been tested*.
- **Added to a row of §AT:** *The start screen's cards wrap at 800×600*. That row closed on 2026-12-18
  (`open-items-done.md` §AT).

## BN. Added 2026-12-19 — Dependabot #63, #64 and #65

From `docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`; the closed row is in `open-items-done.md` §BN.

## BO. Added 2026-12-22 — Dependabot #63, #66 and #67

From `docs/archive/plans/2026-12-18-deps-63-64-65-plan.md` and its walks
(`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`); what is closed is in `open-items-done.md` §BN.

- **On Windows a close message to `tao`'s hidden window leaves the app unable to exit.** The process has two 16 × 16
  windows the user never sees, which Windows reports as visible. A `WM_CLOSE` to the one of class `Tao Thread Event
  Target` destroys it, and when the app's windows are closed afterwards the process stays alive with no window: its exit
  handlers do not run (reasoned: `.window-state.json` is not written), and a later start opens nothing until the process
  is killed. Found on 2026-12-22, when a walk's script posted to every visible window of the process, and diagnosed on
  2026-12-23 on the published v0.10.29 (`docs/archive/walks/2026-12-23-windows-leftover-process-walk.md`): 2 of 2 with
  that window closed alone and the app then closed by its ×, and 5 of 5 with the script. A close to the app's two
  windows alone exited cleanly, 5 of 5, and the run with `tao`'s window closed alone stranded the app with its two
  closes 3 s apart, so two windows closing together is not needed for the fault. Real close gestures left no such
  process in 23 tries (2026-12-22), and `taskkill` without `/F` closed none of the app's windows, 5 of 5. `tao` knows
  the fault (its issue 1467, which names real tools that send that window a close, `CloseMainWindow()` among them;
  reported there, not measured here) and fixed it on 2026-12-22 (its pull request 1485), not yet in a release; the app
  has `tao` 0.38.0. No change to the app, the owner, 2026-12-23: wait for the library's fix. Until then the walk guide
  (`docs/smoke/smoke-cdp.md`) forbids a close to every window of the process and `CloseMainWindow()`. Plan:
  `docs/archive/plans/2026-12-23-windows-leftover-process-plan.md`. **Reopen:** a dependency update brings a `tao`
  release with that fix: repeat the run that closes `tao`'s window alone, and if the app then exits cleanly, close this
  row and relax the guide; or a report of the app not opening while its process is alive.
- **macOS: a restored zoomed window, un-zoomed, comes back at the left edge.** A window zoomed through Window > Zoom,
  quit and restored zoomed, then zoomed again from the menu, got its earlier size back but came back at x = 1 where it
  had been at 756. Seen once, on the walk tree only; not repeated on the control, so not known whether it is new. `tao`
  0.38.0, `wry` 0.58.2 and `tauri-plugin-window-state` 2.5.1 are unchanged in both locks; `tauri-runtime-wry` is not
  (2.13.0 → 2.14.0). Deferred 2026-12-22 by the owner. **Reopen:** the next walk on the Mac reads it on both builds, or
  a report.
- **Accepted with a reopen trigger, in §Q:** *The watch test `suppressed_drops_events_and_stop_is_clean` failed once on
  macOS CI*, and *An in-app update on Windows waits for the main thread without a limit*.

## BP. Added 2026-12-25 — private names in the archived records

- **Machine and session names in the archived records.** Archived plans and walk records name the machines the walks ran
  on and the sessions that ran them, several with the owner's name in them: by pattern, 72 lines in 36 files under
  `docs/archive/` (counted 2026-12-25, not all read). Two records also give a Mac's OS build and chip, and one a
  certificate's city. They are older than the practice of keeping such names out of new records. The home paths that
  named a user, 17 lines in 10 files, were changed to `me` on 2026-12-25; git history keeps what it has (the owner's
  ruling of 2026-10-03). Deferred by the owner, 2026-12-25: a scrub of the rest first needs a ruling on which names
  count, and an agreed list of patterns. **Reopen:** the next close-out pass over the repository's public text.

## BQ. Added 2026-12-25 — the Linux walk of the diff viewer (BV and BX)

- **On Linux, Shift+Tab does nothing from a diff line that was just clicked (seen under Xvfb).** In the staging diff,
  after a click on a changed line, Shift+Tab does not move the focus to the hunk's buttons. Plain Tab moves it on, to
  the next hunk's Stage hunk, and Shift+Tab works again once the focus has moved by a key (↓ then ↑, or Tab and back).
  Found by the Linux walk of BV 5c and probed the same day on WebKitGTK under Xvfb
  (`docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`, *BV 5c: the Shift+Tab probe*); its reading, reasoned from the
  cases it ran: the focus is stuck exactly when it reached the line by a mouse press on a node inside it (its text,
  number or sign; a real click or WebDriver's), and free after a focus move by a key, after a script `focus()` from
  elsewhere, or after `blur()` then `focus()` on the line, which kept scrollTop, the line selection and the bar.
  Clearing or moving the text selection did not free it. Reasoned, not verified: WebKit keeps the pressed node as the
  place Tab starts from. Windows passed BV 5c's click and two Shift+Tab presses (2026-10-18); macOS is not walked, and
  neither is a Linux desktop with a real keyboard: every reading is under Xvfb, where Shift+Tab reaches the page as key
  `Unidentified`. Not fixed: `blur()` then `focus()` on a click would pass through the region's blur handler, which
  drops its hold on the focus a microtask later, after the `focus()` has taken it back
  (`src/screens/RepoWindow/DiffViewer/DiffViewer.tsx`, `held`; read, not run), and its effect on a dragged text
  selection and on the cursor's ring is not measured; a fix needs a plan, a Linux walk of BV 5c and a Windows walk of
  the rows that hold the focus. Deferred by the owner, 2026-12-25, who asked for a fix only if it was quick. **Reopen:**
  a report of Shift+Tab or another key not reaching a hunk's buttons on Linux or macOS, a reading of it on a Linux
  desktop, the next change to the diff viewer's focus handling, or a macOS walk of BV 5c.
- **Line references from the checklist into the walk guides have gone stale, and the Linux guide does not say how to
  load the frame recorder.** `docs/smoke/smoke-test-post-v1.md` cites `smoke-cdp.md` and `smoke-linux.md` by line number
  in twelve places (groups AE, BP, BW, BX and BY). Those of BW, BX and BY into `smoke-cdp.md` (84-89, 96-104, 115-118
  and 129) no longer point at what they name, checked 2026-12-25; the others were not checked. `smoke-cdp.md` gives the
  recorder's install as `--eval @docs/smoke/recorder.js`, which is `cdp.mjs`'s form: `wd.mjs eval` takes an expression
  and no `@file`, and `smoke-linux.md` only points to that section. Found by the review of the Linux walk's texts,
  2026-12-25; the references are older than that walk. Deferred by the owner, 2026-12-25. **Reopen:** the next edit of
  either guide or of those checklist groups, or a walker misled by one.

## Order

For the rows that were open on 2026-09-26, the order is set by `docs/plans/2026-09-26-close-out-plan.md` (phases 0–6).
Rows added after its phases 0–5 ran have no set order.
