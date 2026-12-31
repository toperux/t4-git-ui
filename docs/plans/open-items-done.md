# Open items — done and closed (t4-git-ui)

_Everything here is shipped, fixed, walked, answered, or closed as will-not-fix / accepted. Section letters match
`open-items.md`, so an older reference to "open-items §N" finds its row in one of the two files, or a note of where it
went in `open-items-history.md`. Text is moved as written; hashes and line numbers are those of the day. Open accepted
limits — those with a reopen trigger — are in `open-items.md` §Q; a row moved there leaves a pointer here._

_This file's history is in `open-items-history.md`._

## A. Performance
- ~~**`refs read` waits behind the status scan**~~ (seen 2026-09-07, `acme-portal`: `slow status`
  and `refs read` both 17.7 s). Done 2026-09-07 (this commit). Two causes: the scan held the shared
  git2 mutex, and the scan itself was slow because the index's stat cache was stale and libgit2
  never wrote the refreshed one back (no `update_index`) — after a formatter / branch switch touched
  every file, each scan rehashed all of them: 17 s cold, 2.4 s warm, on every watcher event, until
  someone ran `git status` in a terminal. Now the scan writes the stat cache back like `git status`
  (under the shared lock — libgit2 writes without checking for concurrent index changes, so the
  app's staging must not interleave) and the refs snapshot reads on a private `Repository`: one
  slow scan, then 50 ms, and the sidebar never waits for it.

The three rows below were closed 2026-10-03 by close-out Phase 3 (`docs/archive/plans/2026-10-01-phase-3-plan.md`),
measured first (`docs/archive/walks/2026-10-01-phase-3-measure.md`) and walked as smoke group BL
(`docs/archive/walks/2026-10-03-group-bl-walk.md`). The fixtures: `perf-synth` (100k commits, 332 local branches, 100k
files) and `perf-git` (a git/git clone).

- **`reachers` merged-badge walk** (2026-09-02 review P1): the merged computation walked every commit newer than the
  *oldest* tip — remote branches included — and reran whenever any tip oid changed (every commit, fetch, checkout).
  (The row also said "under the git2 mutex": stale — `get_refs` opens a private `Repository` and takes only the
  `ahead_behind` cache lock; corrected here.) **Fixed 2026-10-02** for close-out Phase 3 (`f2e5d02` fix 1a,
  `c6bfdef` fix 1b; smoke group BL 1). Stage A: on `perf-synth` a commit's toast → sidebar took 2346 ms median and
  every refs read ~1.8–1.9 s — the walk ~0.5 s of it, the floor ~1.1 s of per-branch upstream lookups, each taking a
  fresh config snapshot; on `perf-git` 787 ms. Fix 1a reads the upstreams from one config snapshot per refresh; fix 1b
  keeps a reachability matrix over the distinct tip oids and adds a new tip with one hiding walk (B1, X1, Q22), falling
  back to the full walk on a backward move and the like (an accepted limit, `open-items.md` §Q). BL 1's re-walk: on
  `perf-synth` toast → sidebar 68.5 ms (worst 74.5), refs read 61 ms after a commit, ~62 after a checkout, ~89 on F5,
  74 after a fetch-like move and 71 after a merged-PR move; on `perf-git` 70 / 53 ms; the merged badges identical to
  0.10.15's (662 rows). The matrix at thousands of branches is a §Q row (Q25).
- **Hunk / line diff rebuilds** (2026-09-03 review P1): every hunk / line stage, unstage and discard rebuilt the
  file's diff, and for a path that looked added / deleted the whole-repo diff a second time, to find a rename's other
  half. **Fixed 2026-10-02** for close-out Phase 3 (`f3cc948`, fix 2; smoke group BL 2, BL 3). Stage A: on `perf-git`
  a hunk stage, a line stage and a hunk discard took 98 / 124 / ~42 ms (fine); on `perf-synth` a line of a
  working-tree deletion 918 ms (the whole-repo rebuild 225–304 ms, per action and again for the reload), a line
  unstage of a staged deletion 398 ms. The commit panel's Staged and Unstaged diffs no longer rebuild the whole
  repository: a staged rename's old path comes from the status, and the working tree no longer pairs renames (B2,
  D-2). BL 2: 218 / 216 ms median (the rebuild 4–5.5 ms; the rest is the status scan and the reload). No per-burst
  cache or hunk list was needed.
- **Virtualized output dock** (review P5): the dock renders 25,000 lines in all (Q24) as plain DOM. Virtualize only if a
  long-running op's output is visibly slow to scroll. **Fixed 2026-10-02** for close-out Phase 3 (`6d1a7d5`, fix 4;
  smoke group BL 6). Stage A on `perf-git`: no jank up to 10 ops, frame gaps of 654 / 784 ms in 2 of 5 scroll samples at
  the 50-op cap. Fix 4 sets `content-visibility: auto` on each op block (the browser skips the off-screen ones) and
  drops the oldest finished ops once the total passes 25,000 lines (Q24; the newest op and running ops are never
  dropped); not virtualized. BL 6's first walk, before the cap (50 ops, 250,100 rows), still had one 696 ms gap in 10
  samples, a major GC; at the cap (5 ops, 25,010 rows) the worst of 10 samples was 49.2 ms, no frame over 50 ms. On
  WebKitGTK (BL 10) the dock at the cap scrolls and selects, and supports `content-visibility`.

## B. Verification and release
- **Walk `docs/smoke/smoke-test-post-v1.md`** (this machine): every feature shipped on 2026-09-02 —
  ten groups, A–J — walked 2026-09-05/06, see docs/archive/walks/2026-09-05-full-rewalk.md. Group K (the
  2026-09-06 review fixes) and the reworded F1 / H2 walked 2026-09-06 over CDP, six findings fixed
  (`docs/archive/walks/2026-09-06-group-k-walk.md`); K12 walked under WSLg the same day.
  Group G's mode check needs WSL or a Unix box — done 2026-09-05 under WSLg, see the full-rewalk plan.
- **Smoke steps no CDP walk can reach** — the done half: most walked on 2026-09-06 (by hand:
  folder pickers, clone Cancel, theme flash / switch / first frame, the large-repo checks; over CDP:
  "Git not found", I's tag push; Resolve in editor ×2 over CDP with VSCodium). What is left is in
  `open-items.md` §B.
- ~~macOS signing~~ — **done 2026-09-11**: a self-signed certificate shared with the sibling app,
  `APPLE_CERTIFICATE` / `APPLE_CERTIFICATE_PASSWORD` set on the repo, and a verify step that reddens
  the macOS leg rather than ship an unsigned bundle. Signing is what keeps the app's identity
  stable, which is what macOS keys folder-access grants to. Everything published up to v0.5.0 is
  unsigned; the first signed release resets Mac users' grants once. (Notarization stays open —
  `open-items.md` §B.)
- Release-run history, kept as the record rather than as open work: `release.yml` ran for v0.1.0 on
  2026-09-02, all four legs green, nine assets; every macOS build up to and including v0.5.0 was
  unsigned. v0.1.2 followed on 2026-09-06, ten assets. `v0.1.1` was tagged, never published and
  then deleted: its run staged the bundles into Vite's `dist/`, fixed in `c23992d`. When the
  `publish` job dies to the Actions spending limit the built bundles stay on the run: raise the
  limit and re-run the failed job, no rebuild.
- **Dogfooding, the credential half** — reported by the user 2026-09-24: the app has been in daily use on
  a work laptop against a work repository hosted on **Azure DevOps**, and fetch, pull, push and tag push
  through GCM all work there. A second host besides the local bare remotes the smoke tests use. Not
  hit in that use: a rejected push and a cancelled fetch — **walked 2026-09-24 as smoke group BE**
  against `toperux/t4-git-ui`, both pass (`docs/archive/walks/2026-09-24-group-be-walk.md`, which also
  records three observations: the rejection toast outlives a successful pull and push, it covers the
  grid's top row, and closing windows one by one drops the earlier ones from `layout.json`).
- **Installer on a clean Windows 11** — walked 2026-09-24 as smoke group BF, in Windows Sandbox (a Windows 11
  24H2 image with the Edge browser but **no WebView2 runtime**), driven over `wsb.exe` + CDP
  (`docs/archive/walks/2026-09-24-group-bf-walk.md`). The published 0.10.10 setup installs silently without
  admin, **fetches WebView2 itself**, and registers a Start menu entry and an uninstall entry. The first launch
  shows *Git not found*. With git installed and the app restarted it clones a public repo over https; the grid,
  a syntax-coloured diff and the Files tab all work, and Updates reports up to date. The uninstall removes the
  program and its entries and keeps the app data. The installer's pages and SmartScreen were walked by hand the
  same day (BF 3): Edge warns on the download, no SmartScreen prompt on run, per-user only, it installs WebView2,
  **Run** is ticked at the end, and the interactive uninstall offers to delete the app data. **Retry on *Git not found*** cannot see a git installed after launch: git runs from the
  PATH the process started with. Decided 2026-09-24 to fix the wording rather than the lookup, so the screen now
  says *"Install it from git-scm.com, then restart T4 Git UI"* (`GitMissingScreen.tsx`).
- ~~Dependabot's `glib` 0.18 alert~~ — dismissed 2026-09-10; an accepted limit with a reopen trigger, moved to
  `open-items.md` §Q (*Dependabot's `glib` 0.18 alert, dismissed*), 2026-09-28.
- **Four smoke boxes that were records, not work** — **closed 2026-09-26 as records, marked `[n/a]`** (close-out
  Phase 0; the smoke legend defines the marker). All in `smoke-test-post-v1.md`:
  - AG's *a late status does not take you out of the working-tree row* (`:1152`): its recipe is unachievable —
    git refuses a non-interactive rebase over the dirty tree the box needs;
  - AG's *no spurious re-walk as the state changes* (`:1163`): the re-walk it saw was correct (HEAD had moved),
    so what the box observes cannot decide it;
  - the viewport-anchor walk's 9 (`:1745`): not drivable (a ~90 ms window), covered by `repoStore.test.ts`;
  - AZ 9, *a skipped path says so* (`:1857`): no hand recipe, covered by `check_staged`.

  (Line numbers after the Phase 1 ticks of the same day, as the entry below uses.)
- **The updater 2.12.0 walk before the next tag** — **walked 2026-09-26, pass** (close-out Phase 1,
  `docs/archive/walks/2026-09-26-phase-1-walk.md`). Dependabot #17 moved `tauri-plugin-updater` 2.11.0 → 2.12.0.
  A local build of `f9034e8` (now `59e9383`, docs-only fixes folded in) versioned 0.10.11 updated itself to the published 0.10.12 through
  `throttle-proxy.mjs`: offered on launch, *couldn't reach GitHub* offline, refused while a fetch ran, *the
  download was interrupted* on a cut download with the offer re-enabled, and a full install that restarted into
  the installed 0.10.12 with both windows (exe and uninstall entry 0.10.12, Check now offers nothing). The next
  tag is no longer blocked by it. The user's install is 0.10.12 since.
- **The three smoke boxes this machine could reach** — **walked 2026-09-26, pass** (close-out Phase 1, same
  record): DPI (`smoke-test.md:283`, a real move to a 150 % monitor, canvases re-rendered at 1.5×), AI's manual
  folder toggle across a Fetch (`smoke-test-post-v1.md:1225`), and AJ's Remove from list on a dead recent
  (`:1256`, the dead recent seeded into `recents.json` rather than through the native picker).
- **macOS notarization** — closed 2026-09-26, won't do for now; an accepted limit with a reopen trigger, moved to
  `open-items.md` §Q (*macOS notarization: won't do for now*), 2026-09-28.
- **Close-out triage 2026-09-26 and 2026-09-28** — **done 2026-09-28**. The skips and accepted limits of Phases
  0–1 and PR #18's leftovers, eighteen decisions (T1–T11, U1–U5, A1, A2), in
  `docs/archive/plans/2026-09-26-triage-plan.md`. The work they called for: the Settings Esc bug to Phase 2a, the
  signing row reworded, `smoke-launch.ps1 -Proxy`, U1–U5 carried into the close-out plan, finished plans archived.
- **The user's own update to the next release (the close-out release gate)** — **done 2026-09-29**: the installed
  0.10.12 updated to v0.10.13 through Check now → Install and came back as 0.10.13 with its windows; the first
  update whose signatures carry `version:` (all three `.sig` read `version:0.10.13`).
  - **Closed accepted item (the user, 2026-09-29):** the real-install run of 0.10.12's plain-words update *errors*
    didn't happen (the update went the happy path); group BG walked them on local builds
    (`docs/archive/walks/2026-09-25-group-bg-walk.md`), and 0.10.13 carries the same code. No reopen trigger. The
    Install-over-a-draft half closed 2026-10-01 (below).
  - **Closed 2026-10-01** (*Install's confirm over a typed commit message, on a real install*), at the v0.10.15
    release gate: with the installed 0.10.14, a commit summary typed in Changes, then Settings › *Update to
    0.10.15…* asked before dropping the typed message (`docs/archive/walks/2026-10-01-v0.10.15-release-gate.md`).
    The confirm itself is F10, fixed 2026-09-25 (§I).
- **Windows code signing** — **done 2026-10-01** (close-out Phase 1b, `docs/archive/plans/2026-09-30-phase-1b-plan.md`).
  The row as it stood: the NSIS setup is not Authenticode-signed, so every new Windows user meets SmartScreen's "Windows
  protected your PC" and has to pick *More info › Run anyway*. The updater's minisign signature is a different thing: it
  protects updates, not the first download. Close-out Phase 1b ports the sibling app's setup — its
  `.github/workflows/release.yml` is the reference implementation, and the user's `signing-and-repo-setup.md` (a working
  copy outside the repo) lists the repo settings and the verify steps (Certum certificate, thumbprint `F06C…8151`,
  expires 2027-09-22). Recorded 2026-09-24 from group BF. What an unsigned setup actually met there (BF 3, in Windows
  Sandbox): **Edge warned on the download**, and running it brought **no SmartScreen prompt**. So today the friction is
  the browser's download warning. SmartScreen on run may still differ on a real machine, whose settings the Sandbox need
  not share.
  - **Closed 2026-10-01:** Release signs the setup and every exe in it with the Certum certificate through `ssign`, in
    the `signing` environment (the owner approves every run), and *Check the Windows signature* fails the leg unless
    each is `Valid`, timestamped and carries thumbprint `F06C…8151`. Both dry runs passed it — Release run 36674994686
    on `phase-1b` and 36753506004 on `main` — and smoke group BJ 4–6 walked them
    (`docs/archive/walks/2026-09-30-phase-1b-walk.md`). The first signed release was v0.10.15 (2b's, 2026-10-01); its
    gate read the installed exe `Valid`, thumbprint `F06C…8151`, timestamped
    (`docs/archive/walks/2026-10-01-v0.10.15-release-gate.md`). The certificate's expiry is a dated row in
    `open-items.md` §E.
- **UI-vs-canvas comparison pass (v1 plan M6 leftover)** — screenshots of the real app against the screens canvas, one
  pass, fix what differs or update the canvas: done as close-out Phase 4. Stage A ran 2026-10-03 (the Results and
  Rulings in `docs/archive/plans/2026-10-03-phase-4-plan.md`); Stage B's app fixes and canvas updates landed 2026-10-04,
  and smoke group BM was walked the same day (`docs/archive/walks/2026-10-04-group-bm-walk.md`). Moved here 2026-10-04.
- **`ubuntu-latest` on Ubuntu 26: closed 2026-11-14.** The row (added 2026-10-06, the owner) asked whether
  `release.yml`'s three jobs on that label, `version`, `verify` and `publish`, still pass once GitHub moves it to
  Ubuntu 26. Read from the job logs on 2026-11-14: all three ran on the image `ubuntu-26.04` and passed, in the dry
  run 42969587138 (2026-11-11) and in v0.10.26's Release run 43498119204 (2026-11-13). No other job in
  `.github/workflows` uses the label (`checks.yml` and the Linux build pin `ubuntu-22.04`, `open-items.md` §E). The
  runs before 2026-11-11 were not read. Closed with the owner's word to check it, 2026-11-14.

## C. Roadmap
~~Submodules · worktrees~~ — shipped 2026-09-13, see `open-items-history.md`.
~~Bisect · GPG config UI · multi-repo tabs~~ — shipped 2026-09-14, see `open-items-history.md`.
Custom titlebar — revisited in M6, native kept (the row stays in `open-items.md` §C).

## D. Small UI observations from the 2026-09-05 walks — done 2026-09-05
Collected in `docs/archive/walks/2026-09-05-v1-smoke-rewalk.md` (Observations) and the re-walk chat. All
taken in one pass with the full re-walk's six findings (`docs/archive/walks/2026-09-05-full-rewalk.md`, "Applied"):
the menu focus restore now yields to a dialog's own field, the lists and the diff reclaim the
focus after Enter-staging, Shift+↑/↓ clamps at the hunk edge, the renamed-folder toast detail is
the path alone. Kept here as the record of what was seen.

- **Dialog focus lands on the Close icon**, not the first field, in the Create branch (from the
  commit-row menu) and Stash dialogs. Both fields carry `autoFocus`, so the likely cause is the menu
  closing after the dialog mounts and the Dialog's mount fallback (`Dialog.tsx`, first `FOCUSABLE`
  = Close) taking over. Check the order of `onClose()` vs `open()` in the menu `run()` helpers.
- **Enter-staging drops focus to `<body>`**: Enter on a file row stages and the list loses focus
  (Space keeps it). Re-focus the list after `act()` in `FilesColumn.tsx`'s key handler.
- **Push / pull success toasts** were not seen ~3 s after a push and a fast-forward pull; fetch,
  tag-push, stash, cancel and amend toasts all appeared. Confirm by hand once; if real, look at
  `OpsDialogs.tsx` `success:` for those two `runOp` calls.
- **Renamed-folder toast** reads "Not a git repository / not a git repository: <path>" — title and
  detail say the same thing; drop the repeated phrase from the detail.
- **Shift+↑ across a hunk boundary** restarts the selection in the other hunk instead of stopping
  at the edge. Probably right (a range cannot span hunks); decide, and either document it in the
  style guide or clamp the cursor.
- The full re-walk of both checklists on 2026-09-05 (`docs/archive/walks/2026-09-05-full-rewalk.md`) adds six small
  findings and a few more observations of this size; the push / pull toast item above is retracted
  there (the toasts do appear).

## E. Added 2026-09-10
- **Three open issues**, all filed 2026-09-10 by someone outside the project, none answered:
  **#3** nest recent repositories under an `Open recent >` submenu instead of listing them flat;
  **#2** collapse branch folders by default rather than expanded; **#1** add issue form templates so
  filed reports arrive tagged. The first two are product decisions, not bugs.
  **All three delivered in v0.7.0 (2026-09-13)**: #1 the issue forms, #2 the *Sidebar folders*
  setting, #3 the recents submenu. ~~The issues are still open on GitHub; closing them is the
  user's call.~~ **All three closed on GitHub 2026-09-13** (verified 2026-09-16); nothing left here.
- **Four code leftovers** from the two review passes before v0.1.4. Three are fixed in `b00459a`
  and its review follow-up (2026-09-11); the fourth is closed as won't-fix. None loses data:
  - ~~`src/screens/RepoWindow/dialogs/rebaseTodo.ts:80`~~ — a fixup below a *dropped* row was
    refused, though git accepts it. **Fixed in `b00459a`:** the head-walk now skips dropped rows,
    and `groupOf` returns a contiguous span, so the `drop` line survives in the rewritten todo.
  - ~~`src/store/repoStore.ts:263`~~ — `startLog({ kind: "all" }, {})` runs before the status is
    known, so opening a dirty repository walks the graph twice. **Closed 2026-09-11, will not fix
    — do not re-offer.** The fix needs `open_repo` to report dirtiness, and `status()`
    (`status.rs:100`) is the full scan: `update_index(true)`, untracked recursion, rename
    detection, 1.5 s at 47k tracked files, with no early-exit "is it dirty" in libgit2. So it
    trades a re-walk that happens in the background, after the grid is already up, for a scan the
    grid waits on — worst on exactly the large repositories it was meant to help. Clean
    repositories already walk once (the flag starts falsy and `walkSeedWanted()` agrees), so only
    dirty ones pay, and defaulting the flag to true just moves the second walk onto clean ones.
    Revisit only if the walker learns to add the working-tree column without restarting. (In `open-items.md` §Q
    since 2026-09-28.)
  - ~~`src/components/ui/Input/Input.tsx:142`~~ — `if (e.altKey) return;` cost every dropdown in the
    app its conventional alt-arrow open, so the rebase list could own that chord. **Fixed in
    `b00459a`:** the interactive-rebase list now claims Alt+↑/↓ in the capture phase and stops it
    there — but only when the move can actually happen, so a refused one falls back through to the
    row's own Select. The combobox has its conventional chords again: Alt+↓ opens the list and
    Alt+↑ commits the active option, the way a native select and the ARIA pattern both do.
  - ~~`src/screens/RepoWindow/banners.ts:72`~~ — a stale but non-null status still let the rebase
    banner flash the amend wording for a beat. **Fixed in `b00459a`, completed in the review
    follow-up:** `WorkdirStatus` carries the `RepoState` it was scanned in, and the banner takes the
    pause wording only when that agrees with the refs. The first attempt read the state *after* the
    scan, so a state change during those 1.5 s stamped pre-change entries with the post-change
    state and the two agreed — the stamp is now taken before the scan. `computeBanners` resolves
    the status once, so the conflicts banner below shares the rule instead of counting a stale one.
- **One freshness rule, not four** — **landed and walked 2026-09-11.** From the 2026-09-11 review of
  those fixes.
  `WorkdirStatus` now carries the `RepoState` it was scanned in, but only `computeBanners` consults
  it. Three other places pair a status against the refs with no such check, and each will want its
  own guard as it surfaces: `statusStore.ts:84` `walkSeedWanted()` (decides whether the graph walk
  restarts), `statusStore.ts:152` `dropWorkingTreeIfClean()` (drops the working-tree selection), and
  `WorkingTreeRow.tsx:45` ("merge to commit" against "N changes"). A fourth reads the status alone:
  `RebaseInteractiveDialog.tsx:44` decides autostash from it, so a stale read stashes a clean tree or
  skips a dirty one. The fix is one selector every consumer routes through — the status, or `null`
  when its state disagrees with the refs — rather than a guard bolted onto each call site. Held back
  deliberately rather than folded into the review fixes: the two `statusStore` callers decide when
  the walk restarts and when a selection is dropped, which the hand-walked smoke checks cover far
  better than the unit tests do, so this wants its own change and its own walk.
  **Landed 2026-09-11** as `src/lib/freshStatus.ts` — pure, so store-free `banners.ts` routes through
  it too. Consumers: the banners; `walkSeedWanted()` and `useShowWorkingTree()`, which share one
  `rowShown` helper so the walk seed and the rendered row cannot drift; `dropWorkingTreeIfClean()`;
  and the rebase dialog's autostash, where unknown counts as **dirty** (`--autostash` is a no-op on a
  clean tree, while omitting it on a dirty one makes git refuse the whole rebase). A sixth consumer
  turned up in the doing: `Toolbar.tsx:46` pairs `selectChangeCount` with the refs exactly as
  `RevisionGrid.tsx:45` does. Both resolve by keeping the **last known** count rather than flashing
  "0 changes", so neither needed a guard — but the toolbar's count also gates the Commit and Stash
  buttons, so that is where to look if a stale count is ever seen enabling them wrongly.
  **Walked 2026-09-11** as smoke group AG (`caa3a56`) — the walk this was held back for. Four of the
  six boxes pass: the pseudo-row moves exactly once in each direction, the counts never flash `0`,
  the rebase dialog's autostash still follows the tree, and the rebase banner never flashes the amend
  wording (on Abort both banners clear in a single transition). The other two are not defects. One
  box's recipe is unachievable — git refuses a non-interactive rebase over a dirty tree, so its
  precondition and its transition cannot coexist — and the "no spurious re-walk" box cannot be
  decided by what it watches, because the rebase moves HEAD and a re-walk is then correct behaviour.
  Better than either: the rule was caught working in **both** directions — a status reporting
  `1 conflicted` while the bar still read `Clean` was treated as *not known yet*, and on abort the
  row held through the reverse-stale window and left exactly once. The stale-status half of the
  autostash box stays test-only (`dialogs.test.tsx`): it needs the dialog opened inside the refresh
  window, which no hand walk can hit.
- ~~**`backup-findings` — a local branch to delete after the next push.**~~ Deleted after the
  2026-09-12 push; `pre-squash-2026-09-13` is the same kind of copy (taken before the 52→14
  squash, tree byte-identical to `main` at `71e7ec8`) and goes the same way. A safety copy taken before
  the 2026-09-11 squash. Nothing in the repo referred to it, so it was set to sit there
  indefinitely; that is the only reason it is written down here. **Verified 2026-09-11: it holds
  nothing `main` lacks.** Its five commits (`b9edca2` … `73b85c6`) are the pre-review forms of
  `main`'s five (`8c79df3` … `bdf7367`), and every line unique to it is the superseded version —
  `cx(s.wrap, className)` in `DisabledHint.tsx` (the merge that stylesheet emission order made
  unreliable), `.itemWrap` missing its `min-width: 0`, and `src/README.md` missing the component's
  entry. ~~Keep it until `main` is pushed, then `git branch -D backup-findings`.~~ Done.

## F. Added 2026-09-12 — the unpushed range finally got a review

- **13 findings, in `docs/archive/plans/2026-09-12-review-findings.md`.** The 12 unpushed commits had never
  had a review pass over what *shipped*: the reviews on record either produced them or predate them.
  Four read-only reviewers, split by dimension, every claim re-traced by hand before it was written
  down. **Seven to fix before push** (R1–R7), six recorded and deliberately not fixed (R8–R13).
  The one that matters most is **R1, a regression in `2c1b498`**: opening a dirty repository leaves
  the graph walk unseeded, so the working-tree row draws with no line down to HEAD until any later
  refresh. Gates were green the whole time and stayed green — 581/581, `tsc` clean, `cargo test`
  passing — which is exactly how all of this shipped, and the reason that file leads with it.
  **R2 needs a decision that cannot be made from a test:** the `min-width` floor added to stop the
  header button jogging is paid by the panel title at every width, worst in the resting state, and
  choosing between the jog and the stolen width needs a measurement at a 220px panel on a real build.
  (Superseded by §G, which folds R1–R13 in; R2 closed per the 2026-09-12 batches.)

## G. Added 2026-09-12 — full codebase review, consolidated

- **61 items, in `docs/archive/plans/2026-09-12-consolidated-findings.md`.** Six blind area reviewers over
  the whole tree (git-core, cli+log, Tauri commands, stores, RepoWindow, dialogs/ui) plus a second
  diff pass; every high/med re-traced by hand. It supersedes §F's fix list — R1–R13 are folded in.
  **8 P0** (security or data integrity): ref names starting `--` reach git as options and
  `rebase --exec=` runs a command; a status scan can write a stale index over a CLI stage/commit;
  the diff body shows file A while its buttons act on file B during a load; discard on a renamed
  file (two ways); `unstage_paths` has no rollback on a locked index; stash Drop has no confirm; R1.
  **19 P1, 34 P2.** All landed (see §H); the `to revisit` rows live in `open-items.md` §I.

## H. Added 2026-09-12 — after the push

- **A `#[cfg(unix)]` block is invisible to Windows clippy.** The 14-commit push of 2026-09-13 went
  red on Linux and macOS only: a `let mut` flag assigned inside a `#[cfg(unix)]` test block is
  `unused_assignments` under `-D warnings`, and the local gate never compiles that branch
  (`db99d93`, `let linked = cfg!(unix)`). **Became release-skill step 4 on 2026-09-26** (close-out
  Phase 0): tag only after `main`'s CI is green on all three OS.

- **Three CI test flakes** — found in the rerun history and **fixed 2026-09-25** for v0.10.12 (test-only, no app
  change). Each had passed on its rerun.
  - **macOS `watch::tests::rename_is_reported`** (PR #7, 2026-09-12: `[Refs, Workdir]`) and **macOS
    `watch::tests::workdir_edit_is_reported`** (CI run 34859003358, 2026-09-14: `[Refs]`). Same cause: on a
    loaded runner, FSEvents delivered the setup commit's ref write after `start`'s 500 ms quiet window, into
    the test's own window. The second test also took only the first event, so it saw nothing but that `Refs`.
    Both now drop `Refs` (`without_setup_refs`), since ref classification is `commit_reports_refs_and_index`'s
    to check. `workdir_edit_is_reported` now collects until a second of quiet, and checks every change is
    free of `rescan`. Not reproducible on Windows. **Closed 2026-09-26**, after three green macOS runs:
    CI runs 36188124064 and 36225640149, and the v0.10.12 release run 36188618283.
  - **Windows `cancel_kills_push_and_its_hook`** (release run 35117912609, v0.10.3, 2026-09-16): *cancel took
    1.10 s* against an 800 ms bound. The hook sleeps 30 s, so the point is killing the tree rather than
    waiting for it. The bound is now 3 s.

The 61 items of §G are landed (29 follow-ups from a second review pass too), squashed to nine
commits and pushed with the CI port from the sibling app (`a904701`).

- ~~**The main ruleset's bypass list — check it.**~~ Answered 2026-09-12: the owner is on the
  bypass list by design, so the PR and review rules apply to bots and everyone else, not to them.
  #6 was an admin merge. Why `gh pr merge` on #8 was still refused under the same account is not
  known — approving it by hand worked, and that is the route for bot PRs. A direct push to `main`
  prints "Bypassed rule violations" — expected.
- ~~**Two release-workflow changes are unexercised until a tag.**~~ Exercised by **v0.6.0
  (2026-09-12)**: the `Cargo.lock` / `package-lock.json` version check passed on the dry run
  (34696639994) and on the tag run (34698147016), the 13.0 macOS floor bundled, and the macOS
  certificate import and signature verify — never run on a runner before — passed on both. The
  release skill's dry-run-before-first-tag rule was followed; the user installed 0.6.0 the same day.
- ~~**npm majors, one PR at a time, Vitest 5 first.**~~ **Done 2026-09-24** except TypeScript 7. The first grouped npm PR (#7) bundled
  TypeScript 5.8→7.0, Vite 7→8, Vitest 4→5, `@vitejs/plugin-react` 4→6 and `@types/node` 24→26
  with seven patch bumps, and two `DiffViewer.test.tsx` intra-line emphasis tests failed on every
  OS: the token `[0];` came back as four tokens. The group is now minor+patch only (`04a7eda`),
  the seven safe bumps landed as #8, and the five majors will arrive as single PRs (weekly run, or
  Insights → Dependency graph → Dependabot → *Check for updates* on npm — no CLI). A test-only
  difference points at the test runner, so take Vitest 5 first; if it is green, the tokenizer's
  behaviour changed under one of the others and the test's expectation needs a decision, not a fix.
  - (§K, 2026-09-16) **Still all open**: `typescript ~5.8.3`, `vite ^7`, `vitest ^4`,
    `@vitejs/plugin-react ^4`, `@types/node ^24`. No open PR of any kind; the last Dependabot PR was #8
    on 2026-09-12.
  - (2026-09-24) **The single PRs arrived 2026-09-17**, all open: #10 Vitest 5, #11 Vite 8, #12
    plugin-react 6 (all three red), #13 `@types/node` 26 and #9 the npm group of 7 (both green). No
    TypeScript 7 PR — Dependabot's default limit is five open npm PRs, and five were open.
  - (2026-09-24) **Vitest 5, Vite 8 and plugin-react 6 landed on `main` as one commit** (`3a802e8`,
    after the test fix `1847fa8`). #11 and #12 cannot pass apart: plugin-react 4 accepts no Vite 8 and
    plugin-react 6 needs it. #10's two red tests were the answer to the question above, and it is
    neither: the `.rs` grammar is a dynamic import, and under Vitest 5 it had resolved by render, so
    `[0];` came back as four syntax spans, each highlighted. The app draws those as one highlight
    (background only), so the tests now load the grammar first and join touching highlights. Gates
    green, `tauri build --no-bundle` built and launched, syntax + intra-line highlight seen on a `.rs`
    diff. #13 (`@types/node` 26, `9796066`) and #14 (the group of 14 that replaced #9, `27f2d1f`) merged by the user the same day; gates green on the result. TypeScript 7 left — `open-items.md` §H.
- **TypeScript 5.8 → 7.0.2** (#15, opened 2026-09-24 once the other majors freed Dependabot's five npm
  PR slots) — landed on `main` the same day with its one fix. TS 7 no longer includes `@types/*` on its
  own (`types` defaults to empty), so the one file that runs Node APIs, `src/lib/dialogCapability.test.ts`
  (`node:fs`, `process`), lost them: three `tsc` errors on every OS, tests green. It now carries
  `/// <reference types="node" />` rather than `"types": ["node"]` in `tsconfig.json`, which would hand
  `process` to app code too. `npm run build` and 928/928 green. An editor running an older TypeScript
  language server shows false errors (no `Promise`, no `JSON`) until it picks up the workspace's TS 7.
- **v0.7.0 (2026-09-13)**: release run green on every leg, 16 assets, `latest.json` at
  `releases/latest` resolves to 0.7.0 for all four platform keys; notes edited after publish.

## I. Deferred with a reason — the rows since closed

- `src/store/repoStore.ts:263` opening a dirty repository walks the graph twice — closed 2026-09-11, will not
  fix, do not re-offer (§E has the reasoning); an accepted limit with a reopen trigger, moved to `open-items.md` §Q
  (*Opening a dirty repository walks the graph twice*), 2026-09-28.
- Push sends a bare branch name — closed 2026-09-20, will not fix, do not re-offer; an accepted limit with a
  reopen trigger, moved to `open-items.md` §Q (*Push sends a bare branch name*), 2026-09-28.
- **F7 / Linux residual risk** — accepted 2026-09-21; an accepted limit with a reopen trigger, moved to
  `open-items.md` §Q (*F7 / Linux residual risk*), 2026-09-28.
- **F7 / updater restart** — **walked 2026-09-24** (`docs/archive/walks/2026-09-24-update-walk.md`): the installed
  0.10.10 updated itself to the published 0.10.11 with two windows open. The process was gone and a new one up
  within 5 s, with both windows, on 0.10.11. The single-instance lock let go on the way out, as read from the
  sources on 2026-09-21. The same walk ticked BD 10 (Install refused while a fetch runs in another window), AZ 10,
  and AC's failed-check and failed-install boxes, through `docs/smoke/fixtures/throttle-proxy.mjs` as the network.
- **F10 / a typed commit message lost to an update restart** — **fixed 2026-09-25** for v0.10.12
  (`docs/archive/plans/2026-09-25-update-and-staging-fixes.md` Task 5, walked as BG 5). Decided 2026-09-25: *confirm*,
  not refuse. Each window reports the repositories it holds a typed message for (background tabs included,
  untouched prefills not), and Install asks *"Installing restarts T4 Git UI. The commit message typed in <repos>
  will be lost."*. Two more decisions of that day, on the update flow:
  - **Broadcast**: a successful check's answer reaches every window (`update://checked`, plus the kept answer for
    a window that opens later) instead of each window checking.
  - **Keep the offer after a failed re-check**: the release still exists, and the error line says why the check
    failed. No change.
- **F8 / test cost, Windows only** —
  `a_background_child_holding_the_pipe_does_not_hold_the_op` takes ~12 s of wall time: `run()`
  returns in ~0.6 s, but tokio's blocking-pool pipe read outlives the op until the `sleep 12`
  orphan exits and `#[tokio::test]` teardown waits for it. In the app that is one parked pool
  thread per orphan, not the op or the repo lock. Was `sleep 20`; 12 is as low as it goes while the
  assert bound is 10 s.
- **S5** no Blame on a working-tree target in `FileRowMenu`, while the commit panel offers it — **closed
  2026-09-25 as moot**. The "no working-tree Files surface" decision leaves no working-tree row for that menu
  to be opened on.
- **`Menu.tsx` ceiling** — closed 2026-09-26, will not fix; an accepted limit with a reopen trigger, moved to
  `open-items.md` §Q (*The `Menu.tsx` ceiling*), 2026-09-28.
- **S1, blame and history ops are never cancelled** — **fixed 2026-09-29** for close-out Phase 2a (`f52c050`;
  unit-only, not walked). `RepoHandle` gained `latest_blame` / `latest_history` tokens, each superseded (and the
  older one cancelled) by the next blame or history request.
- **S3, the truncated flag fires on stderr too** — **fixed 2026-09-29** (`4eba53e`; unit-only, not walked).
  `CliOutput::truncated` is renamed `stdout_truncated`, set from stdout only.
- **F3, hunk buttons stay enabled on a non-UTF-8 file** — **fixed 2026-09-29** for close-out Phase 2a (`058b9a7`,
  walked as smoke group BH 7). `FileDiff::lossy` is on the wire; the commit panel hides hunk buttons and line
  selection on it, with a note.
- **The detached-HEAD banner's buttons aren't disabled while an op runs** — **fixed 2026-09-29** for close-out
  Phase 2a (`d7cfc61`, walked as smoke group BH 9). `StateBanners` gates every banner button that starts an op on
  `running`, with the *Operation in progress* title, like the grid and sidebar menus. `open-items.md` §Q's *A ref
  or remote dialog closes…* entry now points here: no known path is left.
- **`ponytail:` ceiling, `watch.rs:124`** (an app-side rewrite of `.gitmodules` didn't refresh the Submodules list
  until the next refs event) — **fixed 2026-09-29** for close-out Phase 2a (`4fe4034`, walked as smoke group BH 8).
  `kinds_for` reports `Refs` for a `.gitmodules` path, so Discard and conflict resolution reload the list.
- **`ponytail:` ceiling, `App.tsx:175`** (an update answer landing between a new window's `lastUpdateCheck()`
  reply and its `update://checked` listener attaching could be missed) — **fixed 2026-09-29** (`072b1b8`;
  unit-only, not walked). The reply is issued only after the listener attaches, and an event heard before the
  reply wins over it (R2).
- **`ponytail:` ceiling, `Input.tsx:221`** (an AltGr character never reached type-ahead) — **fixed 2026-09-29**
  (`efe1896`; unit-only, not walked). A Ctrl+Alt chord with a single-character key now passes the Alt branch. The
  macOS Option-typed variant is deferred, `open-items.md` §R. The optional hand walk with a real AltGr layout was
  skipped (triage 2026-09-29, accepted closed): the unit test's synthetic Ctrl+Alt event is what Windows sends.
- **`ponytail:` ceiling, `Toolbar.tsx:100`** (a repository switch in the `icons` tier measures the repo-name span late,
  so the toolbar stays in `icons` after switching to a short-named tab until the window is widened past the old
  breakpoint) — **fixed 2026-10-01** for close-out Phase 2b (`e4ac54f`, row 5, smoke group BK 4). `.icons .repoName` now
  hides with `position:absolute; visibility:hidden` instead of `display:none`, so it keeps measuring its real width (up
  to 160px) while taking no layout space; the `ponytail:` comment is gone; the `w > 0` guard stays, now only for an
  empty name.
- **`ponytail:` ceiling, `StashDialogs.tsx:39`** (a dirty-only or moved submodule, or an untracked nested
  repository, was listed as stashed, though `git stash` changes none of them) — **fixed 2026-10-01** for
  close-out Phase 2b (`45ab79d`, D6(a), smoke group BK 5). `stashFiles` leaves out every submodule entry with no
  staged change (dirty-only, moved, untracked nested repositories alike); a submodule with a staged pointer is
  still kept (git does stash that). Both stash surfaces show a muted note, *Submodules and nested repositories
  aren't stashed*, when any was left out; only-submodule changes now disable the button with *Nothing to stash*
  instead of a false *Stashed changes* toast. The `ponytail:` comment is gone.
- **S4: `blameAt` acts before it knows the reveal hits.** Closing the commit dialog, switching to History, seeding
  and pinning the file and turning blame on all happened before `revealOid` was awaited, so a miss left every side
  effect in place (plus a wrong *clear the filter* toast on a stash target, since `refs/stash` isn't walked).
  **Fixed 2026-10-01** for close-out Phase 2b (`870aff8`, D7(a), smoke group BK 6, change review passes 5–7).
  `blameAt` reveals first and acts only on a hit, or when the oid is already on screen (`treeTargetOf`); later
  passes fixed the seed being overwritten when the store already held the blamed commit (computed after the
  reveal, from what the store still holds) and a tab switch during the reveal, which now returns silently instead
  of acting on the wrong tab.
- **`walker.rs:94`: a `Refs` spec that never reaches HEAD** (the working-tree column's lane stayed open to the
  bottom of the graph) — **fixed by deletion 2026-10-01** for close-out Phase 2b (`dd04cc7`, D9(a)). `RevSpec::Refs`
  was unreachable from the UI (only `all` / `head` are built); the Rust variant, its TS member, the doc mentions
  and the `Refs` assertions in five tests are deleted; `chunking_early_stop_and_cancellation`'s `exact` case now uses
  `t.detach(exact)` with `RevSpec::Head` instead. The `ponytail:` comment is gone.
- **`linked.rs:134`: no main row when the main worktree's HEAD can't be read** (missing for a bare repository, a
  `--separate-git-dir` checkout, a submodule's linked worktree, or a corrupt HEAD) — **fixed the submodule case
  2026-10-01** for close-out Phase 2b (`8292622`, D10(a), smoke group BK 8). The main row's path now opens the
  common dir itself and takes its `workdir()`, so libgit2 honours `core.worktree` (set in a submodule's config);
  the comment is corrected (bare has no main row by design, `--separate-git-dir` is unknowable, git's own
  `worktree list` has the same gap). The `ponytail:` comment is gone.
- **S2: non-UTF-8 paths.** The Files tab silently missed a non-UTF-8 path from the working-tree listing, and a
  commit's tree listed it as `caf�.txt` with every click failing; a non-UTF-8 *directory* aborted the whole
  listing. **Fixed 2026-10-01** for close-out Phase 2b (`7d532a4`, D11(a) + D16, smoke: Linux-only, in
  `open-items.md` §V). Both listings now skip a non-UTF-8 path (and, for a directory, everything under it, counted
  as files) and carry a `skipped` count; the Files tab shows *N files with names that aren't UTF-8 aren't shown*.
  Changes still lists a non-UTF-8 path under a replaced name — accepted, `open-items.md` §Q.
- **R12, pairing 2 (conflicts): the `stranded` note could offer Restore conflict on a stale status/refs pairing.** Right
  after a merge commit (`commit()` refreshes status before refs), a brief window (status fresh, refs still *merge*) with
  markers still in the file could offer *Marked resolved, but the conflict markers are still here* → **Restore
  conflict**, which could overwrite a finished merge's file. **Fixed 2026-10-01** for close-out Phase 2b (`35b061b`,
  D15(a)). `stranded` is now also gated on `freshStatus(status, refs.state) !== null`. Pairing 1 (`canCommit`) is left
  unguarded — accepted, `open-items.md` §Q.
- **B3** the interactive-rebase read pass runs a real `rebase -i --autostash` — accepted 2026-10-01 (close-out
  Phase 2b, D12; a unix test proving the recovery, `8ad504e`); an accepted limit with a reopen trigger, moved to
  `open-items.md` §Q (*A kill during the interactive rebase's read pass leaves the changes in the autostash until
  Abort*).
- **C6** `close_repo` never cancels the repo's in-flight ops — accepted 2026-10-01 (close-out Phase 2b, D13; the
  comment corrected, `45414b1`); an accepted limit with a reopen trigger, moved to `open-items.md` §Q (*Closing a
  window lets its repository's running op finish unseen*).
- **R10** selected-mode header after a partial stage — accepted 2026-10-01 (close-out Phase 2b, D14); an accepted
  limit with a reopen trigger, moved to `open-items.md` §Q (*After a selection shrinks to one row by itself, the
  header offers Stage all*).
- **Q23** the details pane blank while a newly selected commit loads — moved to §Q 2026-09-28; closed 2026-10-01
  (`ce34b92`), done §Q.
- **E6** O(n²) tree build for a flat directory (`fileTree.ts`, `Sidebar.buildTree`) — **fixed 2026-10-02 for the
  Files and Changes trees** for close-out Phase 3 (`785a9f1`, fix 6a; smoke group BL 7), and **closed as measured
  fine for the sidebar** (row 6b). The row's shape was wrong: `buildFileTree` is quadratic in sibling *folders*, not
  in a flat directory's files; `Sidebar.buildTree` in the refs of one folder. Stage A on `perf-synth` (100k files): a
  Files tab first visit 520 ms, a revisit 245 ms and a folder expand 255 ms — every expand rebuilt the whole tree; the
  100k build alone 141.6 ms (142 on WebKitGTK). Fix 6a looks folders up in a `Map`, sorts with one `Intl.Collator`,
  and builds once per listing. BL 7: expand ~26 ms, collapse 21, revisit 28, the build 35.7 ms; the first visit 274 ms
  (worst 300), an accepted limit (`open-items.md` §Q, B3). The sidebar's build: 0.3 / 2.3 / 22.0 ms at 330 / 1000 /
  5000 refs in one folder (WebKitGTK the same).
- **R13** `canSquash` O(n) per row — **closed 2026-10-02 as measured fine** (close-out Phase 3, row 7). On
  `perf-rebase` (1 pick + 499 fixups): `canSquash` + `validate` for every row 4.2 ms (5 on WebKitGTK); the dialog's
  render ~64 ms of its open, one action change 24.4 ms. The ~400 ms backend todo read under the open is a new row,
  `open-items.md` §X.
- **`ponytail:` ceiling, `linked.rs:120`** (the worktree / submodule snapshot, no cache) — measured fine 2026-10-02
  for close-out Phase 3 (row 8), the comment kept; an accepted limit with a reopen trigger, moved to `open-items.md`
  §Q (*`linked.rs:120`: the worktree / submodule snapshot has no cache*), 2026-10-03 (Q16).
- **`ponytail:` ceiling, `window.rs:627`** (was `:520`; the pointer position for tab adoption is Windows-only) —
  accepted 2026-10-04 (close-out Phase 5, D1), moved to `open-items.md` §Q (*Tab adoption is Windows-only*). The last
  open row of §I: the section left `open-items.md` the same day.

## J. Added 2026-09-14 — from the UI direction B review

- **Per-view sidebar state** (Direction B follow-up) — **fixed 2026-09-29** for close-out Phase 2a (`56bbea5`,
  walked as smoke group BH 10): `viewStore` keeps a `railOverride` per view, per window, in memory; a sidebar width
  dragged in one view survives a view switch that hid it.
- **Palette search prefixes** — moved to `open-items.md` §C (roadmap), 2026-09-28 (close-out Phase 2a decision).
- ~~**Stash dialog shows nothing of what it stashes.**~~ `Stash changes…` took a message and two
  checkboxes but never listed the working tree it was about to push; the user stashed blind. The
  dialog now lists the files the push will take and its button reads `Stash N files`, and the
  Stashes browser's list opens with a Working tree row carrying the same form and the Changes
  panels. Done 2026-09-15 (this commit).

## K. Added 2026-09-16 — a state check against the repo, not against this list

Written after re-reading every row above against the working tree, `git log`, the workflows,
`package.json` and GitHub. What had gone stale:

- **Repo state.** `main` is in sync with `origin/main` at `9dd59ae`, working tree otherwise clean,
  **v0.10.2 released** (2026-09-15, the newest of eleven releases). No local branches but `main`.
  `docs/plans/2026-09-16-session-handoff.md` describes a mid-session state that no longer exists
  (four unpushed commits, the rail fix unimplemented) — everything it parked has since landed and
  been released; it is superseded by this section and moved to `docs/archive/plans/`.
- **Shipped since this list was last swept** — 0.10.0 Direction B, then 0.10.1 (`d47c7bd`: the
  Changes bar ×, sidebar selection tint, stash surfaces) and 0.10.2 (`ae24dde..f4917d3`: one sidebar
  toggle and the rail flyout, toast dismiss-anywhere at 5 s, the row-menu groups for bisect and
  cherry-pick/revert, pane resize moving only the grid and the diff, the dock height heal). Walks:
  `docs/archive/walks/2026-09-15-group-av-walk.md`, `-pane-resize-walk.md`,
  `-toast-and-toolbar-fix-walk.md`, `2026-09-16-review-fix-walk.md`.
- ~~**The rail override latches**~~ — **fixed in `f4917d3`**, walked as R1 of the 2026-09-16 record.
  The width-driven effect in `RepoWindow.tsx` is gone and `setRailOverride` with it; `toggleRail` is
  the only way back to automatic. The deliberate trade: an override now holds across a breakpoint
  round trip until the user toggles it back. A second reviewer read that as a regression — it is not.
- ~~**The toast auto-dismiss timer is never cleared**~~ — **fixed**: `toastStore.ts` keeps the handles
  in a `timers` map and an early dismiss cancels its own expiry. Unit-tested only; nothing to see in
  the app.
- **Issues #1–#3 are closed** on GitHub (2026-09-13). §E's "still open, closing them is the user's
  call" is spent.
- **Still open, re-confirmed in the code** (2026-09-16): §J's palette prefixes (`#` / `/` — no prefix
  handling in `CommandPalette/`), §J's per-view sidebar state (one global `railOverride`), §I's S1 blame
  cancellation (no token anywhere in the stores), and every §A performance row (untouched, and each
  still wants a measurement first). Those rows stay in `open-items.md`.
- ~~**The grid's scroll position is neither tab state nor anchored to the rows**~~ — reported by the
  user on 2026-09-16 as *"pulled, switched tabs, came back somewhere else"*, fixed the same day:
  `topRow` in `repoStore`, a `start`-aligned reveal in the tab snapshot, and `reanchor` after a walk
  restart. Walked over CDP against a 10 956-commit repository —
  `docs/archive/walks/2026-09-16-viewport-anchor-walk.md`, which also records what the first version
  got wrong (one-pass anchoring never fires, because the restarted walk's first page comes back
  short) and three CDP techniques worth keeping.
- ~~**`FetchDialog` still preselected one remote**~~ — it now defaults to *All remotes* when a
  repository has more than one, and to that one remote otherwise (`OpsDialogs.tsx`, plus a
  `dialogs.test.tsx` case). Landed 2026-09-16.

## L. Added 2026-09-17 — from the Ctrl+, / auto-close review and walk

- **`Ctrl+,` is dead while the start screen is opening a repository.** Accepted 2026-09-28 (Q1), no code; moved to
  `open-items.md` §Q (*`Ctrl+,` does nothing while the start screen opens a repository*). This is the origin
  pointer, since the open-items §L section that named it is gone.
- **Linux `Super+O` / `Super+N` / `Super+Q` reach the app** — **fixed 2026-09-29** for close-out Phase 2a
  (`11b5b42`; unit-only, not walked; the Linux WebDriver check is in the close-out Linux track). `keys.ts` gained
  `ctrlOrCmd(e)` (`e.ctrlKey || (e.metaKey && /Mac/.test(navigator.userAgent))`), used at the four spots that had
  treated `metaKey` alone as Ctrl.
- **`commitStore` is the only store that writes `viewStore`** — an architectural note, not a defect; moved here
  2026-09-25 because nothing is open about it. The auto-close lives in `commit()` because that is the single
  place every commit route lands; the alternative was threading `onCommitted` through three components. If a
  second store ever wants the view, the writes belong behind a named action on `viewStore` instead.
- **`smoke-dialog.ps1` did not match today's confirm boxes** — **fixed 2026-09-25.** Tauri's `ask()` is a task
  dialog, whose buttons are `CCPushButton` child windows, not `Button`. To UI Automation they are Panes with no
  patterns. So the script's class-`Button` search found nothing, and `SendKeys {ENTER}` could press only the
  default.

  The readings that led there:
  - 2026-09-17: the Discard confirm, answered by `SendKeys {ENTER}`;
  - 2026-09-19: the Resolve conflict box, the same;
  - 2026-09-25: group BG's *Install the update* box, where an `InvokePattern` press happened to work;
  - 2026-09-25: a Discard hunk confirm, where `InvokePattern` failed with "Unsupported Pattern".

  The script now finds the box and the button by name through UI Automation (the app's own boxes only), sends
  `BM_CLICK` to the button's own handle, and waits for the box. Checked on the Discard hunk confirm: **Cancel**
  kept the edit, **Discard** reverted it. `smoke-cdp.md` › Native dialogs says the same.

## M. Added 2026-09-19 — review of `v0.10.1..HEAD`, its fixes, and the walk of group AZ

- **Failure toast detail cut mid-sentence, or a `warning:` line taken instead** — **fixed 2026-09-29** for
  close-out Phase 2a (`7c7294e`, walked as smoke group BH 6). `classify_failure`'s middle fallback now skips
  leading empty, fetch-chatter and `warning:` lines, then joins lines up to a blank one, at most 4.
- **The default remote can overwrite a quick pick** — **fixed 2026-09-29** (`d116c2d`; unit-only, not walked — a
  millisecond race). `useDefaultRemote` gained a `touched` ref; the late `get_default_remote` answer is skipped
  once the field was changed by hand.
- **Esc is dead in Settings after Check now** (triage T2) — **fixed 2026-09-29** for close-out Phase 2a
  (`5ada2e9`, walked as smoke group BH 4 and BH 5). `Dialog.tsx` gained a document `keydown` listener that acts on
  Esc / Tab when the focus has fallen to `<body>` (a focused control disabling itself drops it there, and
  `Dialog`'s own `busy` rule only restores it in one case). Unverified on WebKitGTK, deferred to `open-items.md`
  §R.
- **A libgit2 error toast ended in git2's own `; class=Os (2); code=NotFound (-3)`** — **fixed 2026-09-25**
  for v0.10.12. `GitError::Git2` displays `git2::Error::message()` alone, not its `Display`, which appends
  the class and code. The IPC `kind` already says `git`. Test: `error::tests::a_libgit2_error_shows_its_message_alone`.
- **Pull from a remote that isn't the upstream's failed** (BG re-walk, 2026-09-25) — **fixed the same day** for
  v0.10.12. The Pull dialog now names the local branch there, as Push does, in place of a bare `git pull <remote>`,
  which git refuses. Test: `dialogs.test.tsx` › *pulls the local name when the current branch does not track the
  chosen remote*. The 2026-09-26 review added an unborn branch (`refs.head.branch`) and a first-render remote that
  follows the upstream, not `remotes[0]`, so an Enter before `get_default_remote` answers pulls the right remote.
  Walked 2026-09-26 (the BG walk record).
- **A failed op's toast detail could be a progress line** (same walk) — **fixed the same day**. With no
  `fatal:` / `error:` line, `classify_failure` now skips a fetch's own chatter (`remote:`, `From`, the indented
  ref updates, `…% (…)` progress) before taking the first line. Test: `cli::ops::tests::rejected_and_other`, the `pull` case.
- **The "unticked lines, recounted" bullet** (fourteen, 2026-09-19) — superseded 2026-09-25 by §B's recount in
  `open-items.md` (eleven). AZ 10 and AC's two network boxes were walked on 2026-09-24.
- **Menus: rows shift over a clipped name; the first item opens wrapped.** A mouse right-click after grid arrows opened
  a `ContextMenu` with its first item marked and highlighted as if by keyboard, wrapped when clipped. **Fixed
  2026-10-01** for close-out Phase 2b (`b1241e4`, D5(a), smoke group BK 3): a `ContextMenu` opened by a pointer no
  longer marks its first item (a `byKey` parameter on `useMenuDismiss`, defaulting to `openedByKey`; `ContextMenu`
  passes `lastInputWasKey`; superseded 2026-10-04 by close-out Phase 5 D6: every menu asks `lastInputWasKey` alone, and
  `byKey` / `openedByKey` are gone), and the highlight/wrap CSS rules key on `[data-kbd]:focus` only, with an
  `.item:focus-visible { box-shadow: none }` override so the global focus ring (`theme/base.css`) doesn't land on the
  natively `:focus-visible` first item. Arrowing onto a clipped row still wraps it and shifts the rows below — accepted,
  `open-items.md` §Q.
- **An external `git reset` of 1800 files took about four seconds to show in Changes** (seen in the AZ walk, on 0.10.7
  as well) — **fixed 2026-10-02** for close-out Phase 3 (`9be1867` fix 5, `a369138` fix 3; smoke group BL 5). Stage A
  on `perf-reset` (1800 tracked files): the `git add -u` control 424 ms, a mixed reset 2540 ms, `reset --hard` 5889 ms
  — each watcher batch started another scan while earlier ones still ran (7–10 at once). Fix 5 runs one scan at a time
  per repository, with at most one queued; fix 3 makes each scan cheaper. BL 5: the control 413 ms, a mixed reset 397
  ms (worst 407), `reset --hard` 97 ms (worst 229); no two of the walk's 230 scans overlapped.

Eight findings, all fixed (staging back on libgit2's ignore check, the `index.lock` match on both the CLI
and the libgit2 side, window restore, the grid's mount row, clipped menu names); a second review of the
fixes and the walk added three more. The walk is `docs/archive/walks/2026-09-19-group-az-walk.md`.

- **Window restore, accepted limits.** A Quit or a crash inside four seconds of a deliberate close brings
  that window back — indistinguishable from closing the windows one by one. More than four seconds between
  two closes of a quit by hand reads as a deliberate close of the earlier ones. `layout.json` is written
  with a plain `fs::write`, not tmp + rename: the grace timer's write could be cut by a process exit in
  the same few microseconds, and an unreadable file restores nothing. A `set_layout` that lands after its
  window's `Destroyed` re-inserts the label for the session (older than this work). Decided against:
  de-duplicating a repository held by both a closed entry and a live window, and the sibling app's
  counter design (a report from another window inside the grace drops the closed one).
- **Staging, accepted cost.** libgit2 reads the ignore files per path: 1861 untracked files under 61 nested
  `.gitignore` stage in 0.62 s against 0.48 s on 0.10.7; 1800 modified files in 0.57 s against 0.60 s.
- **`smoke-cdp.md` said a local build cannot rewrite the installed app's `recents.json`.** It can, and
  `layout.json` with it: only the WebView2 profile is isolated. Corrected there, with the backup recipe.
- **The open box in group AZ, row 11 (Linux and macOS: 3a, 3b, 3d, 3i and bullet 6, by hand).** Done 2026-10-06.
  macOS was walked 2026-10-04 in close-out Phase 5 (`docs/archive/walks/2026-10-04-phase-5-macos-walk.md`, M2).
  Linux failed on 6 on 2026-09-26 (fixed in #18, 2026-09-27) and hit the restored-window hang (§O); re-walked
  2026-10-06 on `cc6d58f`, row 3 under Xvfb + openbox: all pass, light and dark
  (`docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`). Both lines ticked.

## N. Added 2026-09-20 — full codebase review at v0.10.9, fixed 2026-09-21

- **10 findings, in `docs/archive/plans/2026-09-20-codebase-review-findings.md`**; fix plan beside it
  (`2026-09-20-review-fixes-plan.md`), its five decisions made 2026-09-20 (refuse the no-newline
  selection; refuse non-UTF-8 hunk staging as a toast; a content print per hunk; single instance
  with the second launch opening another window; Push keeps the bare name when the upstream's
  matches). **Landed 2026-09-21** as ten commits `5c014d6..2e62a88` (pushed 2026-09-21): F1 literal
  pathspecs — discard, unstage, conflict checkout, file history, submodule update (`5c014d6`); F2
  a line selection beside a missing final newline is refused instead of glued (`0619b89`); F3 hunk
  staging in a non-UTF-8 file is refused instead of staging U+FFFD (`4d090a8`); F9 a per-hunk
  content print catches a diff rebuilt since it was shown (`9722116`); F4 Push writes to the
  upstream's name when it differs, bare name otherwise, toast names what was written (`6a806bd`);
  F6 `op://event` reaches only the window that owns the op (`7d698cf`); F8 an op ends when git
  exits, not when a backgrounded child's pipe closes (`cdba0d3`); F7 a second launch opens another
  window of the running app instead of a second process (`1730ab1`); F5 the merge dialog no longer
  offers Squash with Always create a merge commit (`824ffca`); F10 Install is refused while a git
  operation is running in any window (`2e62a88`). Smoke group BD walked 2026-09-21 over CDP
  (`docs/archive/walks/2026-09-21-group-bd-walk.md`): rows 1–9 pass — row 8's **in front**, which a scripted second start cannot show (the foreground
  lock), by hand the same day; row 10 needs a published update (still open, `open-items.md` §N).
- **Deferred, moved to §I** (two, unchanged from the plan): the hunk buttons staying enabled on a
  non-UTF-8 file (F3); a typed commit message lost to an update restart (F10).
- **Found on the walk, not fixed** (older than this batch): a working-tree write in the 50 ms after
  an operation ends is never shown until **Refresh**. Narrowed 2026-09-21 (row 4 below); what is left is an
  accepted limit with a reopen trigger, moved to `open-items.md` §Q (*A working-tree write in the 50 ms after an op
  isn't shown until Refresh*), 2026-09-28.
- **From "still open from this batch"** (2026-09-21) — the rows since done:
  1. ~~**BD 8, "in front"**~~ — passed by hand 2026-09-21: the exe double-clicked while the local
     build ran, the new start-screen window came up on top.
  2. ~~**The push**~~ — pushed 2026-09-21, `1c8d292..f238ee8`; the tag's `checks` jobs are the first
     run of the new runner tests (a `sh` alias, `seq`, `sleep 0.1`) and the bracketed-name tests on
     Linux and macOS.
  3. ~~**The next release**~~ — **v0.10.10**, tagged 2026-09-21 at `f238ee8`. (The walk it unblocks is
     still open, `open-items.md` §N.)
  4. ~~**The watcher's 50 ms gap**~~ — narrowed 2026-09-21 (`bbb7e7f`, BD 18): inside the grace the
     watcher drops only the kinds the operation declared, so a working-tree write after a stage or a
     commit shows. What is left, accepted (Q12): moved to `open-items.md` §Q, 2026-09-28 (the row above).
  5. ~~**F8's test costs 20 s per Windows `cargo test`**~~ — now `sleep 12` (the assert bound is
     10 s): 8 s back. §I.
  6. ~~`graphify update .`~~ — run 2026-09-21 after the follow-ups.
- **Follow-ups, 2026-09-21** (`docs/archive/plans/2026-09-21-walk-followups-plan.md`; `edb9502`, `bbb7e7f`, and two folded in, below):
  History and Blame on a file row now open the History view — since the views were split they set
  their state there and stayed on Changes; History also closes the dialog it was clicked in, Blame
  the commit dialog only, because a diff window shows the blame itself (BD 17). The watcher (row 4),
  the 12 s test (row 5) and a test on Install's refusal helper — that `install_update` calls it
  still waits for BD 10.
- **Squashed before the push, 2026-09-21.** Three later commits were folded into the fix they
  correct: the submodule `:(literal)` fix (was `1adbeff`) into F1 `5c014d6`, the 12 s test sleep (was
  `abdffe8`) into F8 `cdba0d3`, the refusal helper's test (was `53d7ac7`) into F10 `2e62a88`; every
  docs commit after the review's own became one. The fix hashes in this file are the pushed ones.
  The walk records, the follow-up plan and every "on a build of …" keep the hashes of the day —
  those builds were of the commits as they stood: `7cc503b` = the ten fixes before the submodule
  fix, `1adbeff` = with it, `53d7ac7` = with the follow-ups (the code now at `bbb7e7f`). Old → new:
  `9f617ec` `5c014d6` · `8a19f62` `0619b89` · `e1f42ba` `4d090a8` · `6f8b324` `9722116` · `2f545b2`
  `6a806bd` · `0cf7942` `7d698cf` · `bb27c36` `cdba0d3` · `aa605eb` `1730ab1` · `20340ec` `824ffca` ·
  `7cc503b` `2e62a88` · `42ecbbc` `edb9502` · `c3e1120` `bbb7e7f`.
- **Second walk, 2026-09-21** (BD 11–16, `docs/archive/walks/2026-09-21-group-bd-second-walk.md`):
  one defect in this batch's own fix — `git submodule update` ignores `--literal-pathspecs` (the
  flag and `GIT_LITERAL_PATHSPECS` both, git 2.55), so Update on `subs/[ab]` moved `subs/a`. Now
  `:(literal)<path>`, with a test that runs git. The conflict checkouts and the file history do
  honour the flag (walked).
- **Closed, will not fix** (one): Push's bare branch name against a same-named tag — see §I (in `open-items.md` §Q
  since 2026-09-28).
- **A staged diff's body stayed stale after an outside `git add`** (found on the BD second walk) — **fixed
  2026-09-25** for v0.10.12 (`docs/archive/plans/2026-09-25-update-and-staging-fixes.md` Task 1, walked as BG 1).
  - Reproduced first on 0.10.11: only a rewrite plus `git add` with *no* status read in between was stale. That
    leaves the entry identical, since a file staged whole has no workdir stamp. With a read in between, it already
    reloaded.
  - The entry now carries `indexStamp`, the staged blob's oid.
  - Landed with it, from the 2026-09-24 walks:
    - a successful pull or push of the same remote and branch retires the *Rejected — Pull first* toast (BE
      observation 1, BG 3). It was per repository at first, then per remote and branch after the final review. So
      neither pushing `feature` nor pulling from `origin` clears `main`'s rejection on `mirror`;
    - the updater's network failures read *couldn't reach GitHub* / *the download was interrupted* (update-walk
      observation 1, BG 2);
    - every window learns an update check's answer (update-walk observation 3, BG 4).
  - **Closed without a change** (user, 2026-09-25), so they aren't re-offered:
    - the error toast stack sits over the grid's top row, where it caught a right-click in the BE walk (BE
      observation 2): leave it;
    - Escape once didn't close Settings (update-walk observation 4): not a bug. The user was using the machine
      at the time, and the key went to a diff window.
  - BG was walked on a build of `8c75071`, as the walk record says. After the squash, that code plus the 16-digit `indexStamp`, the cross-window install guard and the rejection toast kept per remote and branch is `76dee06`
    (`a7d6ffc` staging · `73ebed3` toast · `dbf931d` update flow · `76dee06` final-review fixes).
- **`linesShown` is unreachable from the panel** — **closed 2026-09-25, nothing to do.** A truncated diff is
  whole-file only in the panel (`wholeOnly`), so the hunk print always covers the whole hunk. The cut-hunk path
  has unit tests, and no surface reaches it. Reopen if a surface ever offers hunk actions on a truncated diff.
- **Lines for the release's notes** (shipped as v0.10.10): a second launch now opens another window of the running
  app (was: a second process); Push writes to the upstream's branch name when it differs; hunk /
  line actions are refused when the file changed under the diff, beside a missing final newline,
  and in a non-UTF-8 file; Squash is unavailable with "Always create a merge commit"; Install waits
  for running git operations.

## O. Added 2026-09-26 — the Linux walk of group AZ 11: closed 2026-10-06

The walk is `docs/archive/walks/2026-09-26-group-az-linux-walk.md`: a debug build of `1e795ad` on Ubuntu 26.04.1,
WebKitGTK 2.52.6, driven under Xvfb (`docs/smoke/smoke-linux.md`). Rows 3a, 3b, 3d and 3i pass. It found two bugs,
both reproduced without WebDriver. Fix plan, with a status section:
`docs/archive/plans/2026-09-26-linux-menu-focus-and-restore-plan.md`.

The 2026-09-27 fix batch and its decisions (D-a, D-b, R5b): `docs/archive/plans/2026-09-27-pr18-fix-batch-plan.md`.

- **Menus show no keyboard focus on WebKitGTK: fixed** (branch `linux-smoke-and-fixes`, merged in #18 on
  2026-09-27).
  - **The bug:** `Menu.tsx` focused items by script, WebKitGTK never gives those `:focus-visible`, and every highlight
    and the clipped-name wrap were keyed on it.
  - **The fix:** `focusItem` marks a keyboard-focused item `data-kbd`, and the CSS styles `[data-kbd]:focus` beside
    `:focus-visible`.
  - **Checked:** AZ 6 passes in full on Linux (2026-09-26, direct launch, real X keys).
  - ~~**Linux audit** of other script-focused widgets~~ **Done 2026-09-27**
    (`docs/archive/walks/2026-09-27-t18-linux-focus-audit.md`). After a click, keys that move focus by script
    showed no ring on ten paths (the sidebar tree, both tab strips, the diff cursor, Esc back to an opener, …).
    Fixed for every widget at once: `src/lib/kbdFocus.ts` marks keyboard focus `data-kbd` on every `focusin`, and
    each `:focus-visible` rule has a `[data-kbd]:focus` twin. All ten re-walked and pass on Linux.
  - ~~**Windows re-walk of AZ 6** over CDP.~~ **Done 2026-09-27** (`docs/archive/walks/2026-09-27-t19-windows-walk.md`),
    against the installed 0.10.12 as the baseline:
    - AZ 6 and all ten audit paths look as before (Chromium already rang them).
    - *Tab, then click* was already so on Windows.
    - The one visible change was a click then **Ctrl+Comma**, which rang Settings' Close. The user decided
      against it: only Ctrl/⌘ + a navigation key (arrows, Home, End, PageUp, PageDown) counts as keyboard input;
      every other Ctrl/⌘ chord is ignored. The same on every OS — a visible change on Windows too (R5b).
- **A restored second window sometimes never starts: closed 2026-10-06 as a harness artifact, not an app bug.**
  - **The bug, as it first looked:** `w1` stays on the *Starting* spinner for good.
    - **Rate:** 3 of 16 two-window restores before step C were real hangs (a live `w1` that never got its
      repository title; the one under WebDriver on the *Starting* spinner). A later 7 of 20, measured with a
      kill-and-relaunch loop, likely raced `killapp`'s own kill against the next launch; whether those 7 were alive
      wasn't recorded. With the wait added to `killapp`, 0 of 20 raced. On WSL, 0 of 40 two-window runs hung for
      real (4 of them, with the old helper, were the race and never reached `spawn`).
    - **Log:** nothing from `w1`. Under WebDriver its `plugin:store|load` never returned, and async commands then
      stalled app-wide while a sync one still answered, so the main thread was alive.
    - **Seen again 2026-10-04 on a tear-off** (close-out Phase 5, BN 8's shrink case on `4705c6c`, Xvfb with no
      window manager, triage T30): under WebDriver the torn-off window opened at the right size but its page never
      started (blank, untitled, an eval in it hung), 1 of 1; by direct launch 0 of 4. The same day a `main` saved
      bigger than the screen stalled on launch with the page's calls to Rust lost (`open-items.md` §Q, T26) — the
      same signature, as the 2026-10-06 diagnosis found.
  - **Done, on `linux-smoke-and-fixes` (plan step C):** `spawn` writes the new window's tabs to `layout.json` at
    once, and after
    `restoreTabs` the frontend reports once, so a window that never starts keeps its tabs. Checked: 20 of 20
    restores kept them; if those 7 were the race, the guard checked nothing for them, and it is untested against a
    real hang.
    - **Gated since 2026-09-27** (found in #18's review, fixed on the branch): no `layout.json` write happens
      until `main` has read the last session (`take_layout`). Without the gate, a second launch during startup
      wrote `[]` over the saved session before `main` read it, and every window and tab of the last session was
      lost. Plan: `docs/archive/plans/2026-09-27-pr18-windows-plan.md`.
    - **Gated since 2026-09-27** (`afc40f3`, Step 1 of `docs/archive/plans/2026-09-27-pr18-fix-batch-plan.md`): `take` no
      longer deletes `layout.json` and seeds `main`'s saved entry in memory, so every write from the read on holds
      it; nothing shrinks while the session restores.
  - **Diagnosed 2026-10-06 (jobs 4–6):** the stall needs Xvfb with no window manager: a new window's page never called
    Rust (`take_pending`) after Rust had built and shown the window in 33 of 150 detaches on bare Xvfb, 0 of 300 with a
    window manager (a real desktop or openbox). Ruled a harness artifact: Phase B (a fix) was not needed. Full detail in
    `docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md` and the combined row, `open-items.md` §Q, T26.
    - ~~**Whether it happens on Windows**~~ — not seen: the Windows AZ row 3 re-walk on 2026-10-06 passed
      (`docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`).
- **Triaged 2026-09-26:** every decision and accepted limit is recorded in the plan's *Decisions* section; the order
  of the remaining work is its *Order* section. T14 (a test for the `catch` path) is done. T11 was reversed 2026-09-27
  (D-a): `main` is now seeded first in `take`, so the §P crash loop widens instead, to cover crashes inside `open_repo`;
  its loop-breaker is the real fix. Then Phase A, remeasured on the native Linux host with the fixed helper (D-b); its
  own review decides whether to keep the A/B. If step C raises the rate, its write moves onto the build thread (D2).
  Then Phase B (the T18 audit was done 2026-09-27). Windows: AZ 6 as soon as the branch is up, row 3 after Phase B.
  (2026-10-06: Phase A ran as jobs 4–6; Phase B was not needed; Windows row 3 was re-walked 2026-10-06, all pass.) macOS
  (AZ 11 and the WebKit click-focus check, T12): done 2026-10-04 in close-out Phase 5 (AZ 11 macOS ticked; T12 held on
  WebView2 too, fixed for every menu by D6).
- **F7, accepted 2026-09-27 (the fix batch):** an accepted limit, moved to §Q (*F7 of the 2026-09-27 fix batch*),
  2026-09-28.

**Closed 2026-10-06.** Jobs 4–6 (`docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`) traced the restore
hang to the Linux harness (Xvfb with no window manager); the owner ruled it closes as that artifact, folded into
`open-items.md` §Q's T26 row, with the Linux harness using openbox for multi-window and restore rows from here on.
Job 7 then re-walked AZ 11 Linux (row 3 under openbox, row 6 on bare Xvfb) and T7;
all pass. AZ 11's Linux line is ticked (`docs/smoke/smoke-test-post-v1.md`), and this section moved here.

## P. Added 2026-09-26 — the Linux harness follow-ups: the rows since closed

The whole section closed 2026-10-06: its last open row, T7, was done, and the three rows below, done 2026-09-26,
moved here from `open-items.md` the same day. The harness decisions are in
`docs/archive/plans/2026-09-26-linux-menu-focus-and-restore-plan.md`.

- ~~**Portable fixture script (T2).**~~ Done 2026-09-26 (`linux-smoke-and-fixes`): `smoke-fixtures.sh` uses `awk`
  instead of GNU `sed`, with the same output.
- ~~**Promote the direct-launch helpers (D4).**~~ Done 2026-09-26 (`linux-smoke-and-fixes`):
  `docs/smoke/fixtures/direct.sh`, pointed to from `smoke-linux.md`.
- ~~**`xclip` (T9).**~~ Done 2026-09-26 (triage): it was installed, and is now a listed prerequisite.

- ~~**Drive GTK's native parts through AT-SPI (T5).**~~ Done 2026-10-06 (close-out Linux track, plan
  `docs/archive/plans/2026-09-27-t5-atspi-plan.md`): `docs/smoke/atspi.py` (`dump`, `menu`, `click`, `wait`) and
  `smoke-linux.md`'s *AT-SPI: GTK's native parts*. Walked on the Linux VM on a debug build of `6bffe6d`, Xvfb, a
  private session: the tree and the text-field menu match the spike (8 items, Paste sensitive); tauri-driver's app
  shares the private bus, so `wd.mjs` and `atspi.py` see the same app; Paste through `atspi.py click` filled Search
  commits; `gsettings` switched the theme both ways in about 150 ms. The desktop's `toolkit-accessibility` and
  `color-scheme` were unchanged. Live Wayland, DPI and the AppImage's theme (`GSETTINGS_BACKEND=memory`) stay out of
  reach.

- ~~**Re-test WebDriver with two windows (T7).**~~ Done 2026-10-06 (job 7,
  `docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`): under openbox, 10 of 10 `wd.mjs` runs got 2
  handles (`w1` first, then `main`) and both pages answered; start → both titles shown in 1.48–1.91 s; quit left
  no stale sessions. Multi-window rows get DOM access back under openbox.
- ~~**ssh under the moved `HOME` (T4).**~~ Done 2026-09-27 (`linux-smoke-and-fixes`): ssh finds the real `~/.ssh`
  through the passwd entry, and a GitHub ssh `ls-remote` works with `HOME` moved. `smoke-linux.md` §2 records it,
  with the caveat that ssh isn't isolated. Its accepted cases (other ssh hosts, a fetch/push through the app itself,
  the unisolated `~/.ssh`, ssh signing under the moved `HOME`) are in `open-items.md` §Q (*Linux harness: ssh cases
  not covered under the moved `HOME`*). Moved here 2026-09-28.
- **T15, a reloaded `main` re-spawns every other window** — **closed 2026-09-27** (`afc40f3`, PR #18's fix batch).
  - **The cause:** a dev reload, a WebKit web-process crash that reloads the page, or StrictMode's second `probe`
    under `tauri dev` ran `restoreTabs` → `takeLayout` again, and spawned duplicates of every other window.
  - **The fix:** `take` now returns only `main`'s own current entry on a second call in the same process, and
    spawns nothing.
  - **Walked:** a reload of `main` with two windows up stays at two windows on both OSes. The baseline showed the
    duplicate (`docs/archive/walks/2026-09-27-pr18-linux-rewalk.md` › *After the fix batch*).
- **A window that hangs mid-restore loses its remaining tabs** (a review finding of #18, older than it) — **closed
  2026-09-28** (triage U2), fixed by `afc40f3` (the fix batch's 1b): nothing is reported while a window restores.
  Its seed A poll never went short, for `main` or a spawned window, on either OS
  (`docs/archive/walks/2026-09-27-pr18-linux-rewalk.md` › *After the fix batch*).
- **CLI pin drift** (triaged 2026-09-27, the AppImage plan's Triage L2) — **closed 2026-09-28** by the CLI pin change,
  pushed straight to `main` (`docs/archive/plans/2026-09-27-ssh-prompts-check-and-cli-pin-plan.md`, Part B).
  - **The drift:** `release.yml` pinned `tauri-cli@2.11.4` while `package-lock.json` had `@tauri-apps/cli` 2.11.5,
    against the pin's own comment.
  - **The fix:** the pin is 2.11.5; the AppImage re-sign step passes `--app-version`, so its signature carries
    `version:` like the others; `checks.yml` fails a PR whose pin and lock differ, so it can't drift again unseen.
  - **Verified:**
    - the guard locally against five scratch cases (equal, differ, pin line missing, a prerelease pin against a plain
      lock, a prerelease on both sides);
    - CI on the push to `main` (`ee59475`, run 36391087334): green on all three legs, the guard step included;
    - a `workflow_dispatch` run of `release.yml` on `main` (run 36391567783): all three build legs green, the macOS
      signature step included. The `.exe.sig`, `.app.tar.gz.sig` and `.AppImage.sig` trusted comments all end in
      `version:0.10.12`, and `verify-updater-sig.py` passes on all three against the shipped pubkey (key
      `957D5D27E85EC730`).
    - End to end: the next release's gate.
- **A repository that crashes the app while it restores crashes every later launch** — **fixed 2026-09-29** for
  close-out Phase 2a (triage U1; `a47763b`, walked as smoke group BH 1–3). A `layout.restoring` mark (plus an
  in-memory `awaiting` set) is armed by the first `take`; it clears once every restored window reports, on a
  normal exit, or just before `update.install`. A launch that finds the mark still set moves the session aside as
  `layout.crashed.json` (copied if the rename is refused), clears `lastOpen`, and shows an error toast instead of
  reopening it. Three edge cases stay open, accepted limits in `open-items.md` §Q (*A crash after the restore report
  still loops*, *The breaker can trip without a crash* and *The crash breaker doesn't catch a webview-only
  crash*).
  - **Closed accepted limit (decision Q3):** a repository that crashes when opened by hand still costs two
    crashes before the breaker trips — the breaker covers restores only. No reopen trigger.
  - **Closed accepted limit (triage 2026-09-29):** the copy-fallback test (`a_refused_rename_copies_the_session_aside`)
    is Windows only — holding the file with read-only sharing blocks a rename but not a copy, which has no portable
    equivalent. The lock it guards against (an antivirus or backup tool) is a Windows case, and CI's Windows leg
    runs it. No reopen trigger.
- **`release.yml`'s macOS signing-order comment named 2.11.5 before a run confirmed it** (the CLI pin change's
  triage T1) — **closed 2026-09-28**: run 36391567783's *Verify the macOS signature* step passed at tauri-cli
  2.11.5, so the bundler still signs the `.app` before packing the `.app.tar.gz` and `.dmg`.
- **Only the AppImage's updater `.sig` is verified in CI** (triaged 2026-09-27, the AppImage plan's Triage L4) —
  **done 2026-10-01** (close-out Phase 1b, `docs/archive/plans/2026-09-30-phase-1b-plan.md`). The row as it stood: the
  Windows `.exe.sig` and the macOS `.app.tar.gz.sig` come straight from the bundler and nothing touches the files
  after signing, so the risk the AppImage check guards against doesn't apply. To extend it, run
  `.github/scripts/verify-updater-sig.py` on those legs too, and make it check the signed `version:` on every leg.
  Scheduled in close-out Phase 1b (row 2d), 2026-09-28.
  - **Closed 2026-10-01:** one `verify` job after `build` (no secrets, read-only; the plan's D2) runs the script on
    all three `.sig` files — the setup, the `.app.tar.gz` and the AppImage — against the shipped pubkey, and fails
    unless each trusted comment carries `version:` with the `version` job's output; `publish` needs it. Both dry
    runs (Release runs 36674994686 on `phase-1b` and 36753506004 on `main`) printed `OK` three times, each with
    `version:0.10.14`; smoke group BJ 4–5 (`docs/archive/walks/2026-09-30-phase-1b-walk.md`). Its first release
    run was v0.10.15's (36843045866): all three `.sig` carry `version:0.10.15`.
- **AC :761, the AppImage half** (`smoke-test-post-v1.md:761`) — **ticked 2026-10-01**, at the v0.10.15 release
  gate's AppImage half: the installed 0.10.14 AppImage updated in place to 0.10.15 and **restarted by itself**, the
  first update that can (`docs/archive/walks/2026-10-01-v0.10.15-release-gate-linux.md`). The `.deb` passed and
  `.rpm` was ruled covered earlier (T6, walked 2026-09-26, `docs/archive/walks/2026-09-26-group-ac-linux-walk.md`).
  The 0.10.13 and 0.10.14 release walks (2026-09-29) installed in place but neither restarted by itself, so the user
  held the tick for 2b's release, the first that can.
- **The AppImage opened a blank window on Ubuntu 26.04** (found in the AC :761 walk, 2026-09-26) — **closed
  2026-10-01**. Plan: `docs/archive/plans/2026-09-26-appimage-blank-window-plan.md`.
  - **Symptom:** WebKit's web process aborted with `Could not create default EGL display: EGL_BAD_PARAMETER`, and
    the window stayed blank. The published 0.10.11 and 0.10.12 AppImages were affected; the `.deb` rendered fine.
  - **Cause:** the AppImage is built on `ubuntu-22.04` and bundles its `libwayland-client` (1.20). The host's Mesa
    `libEGL_mesa` uses symbols from 1.23+, so every host with a Mesa that new was hit, not only 26.04. Moving the
    runner wouldn't have helped: 24.04 ships 1.22.
  - **Fix:** `release.yml` repacks the AppImage without `libwayland-client` (what the upstream AppImage excludelist
    drops), rewrites the runtime's `.digest_md5`, re-signs it and verifies the `.sig` against the shipped pubkey.
    `-server` stays: the bundled WebKit needs it. The release body told 0.10.12-or-earlier AppImage users to
    download by hand, since a blank window can't reach the in-app update. Merged in #18, 2026-09-27.
  - **Accepted limits** (still open, in `open-items.md` §Q, 2026-09-28): *AppImage fix untested on an
    Ubuntu 22.04 host and with the NVIDIA proprietary driver*; *AppImage always under XWayland; some GPUs need
    `WEBKIT_DISABLE_DMABUF_RENDERER=1`*.
  - **Left, now all done:**
    - a `workflow_dispatch` run — done 2026-09-27 (run 36257070680): the CI AppImage renders on Xvfb, and on this
      desktop with the variable;
    - the next release: an old AppImage with the `LD_PRELOAD` workaround updates to the fixed one — walked
      2026-09-29 for v0.10.13 (`docs/archive/walks/2026-09-29-appimage-release-walk.md`); size and cold start
      compared against the old one (triage U4): no clear gap;
    - the release after: the fixed one updates in place — walked 2026-09-29 for v0.10.14
      (`docs/archive/walks/2026-09-29-v0.10.14-release-gate-linux.md`), then 2026-10-01 for v0.10.15, which also
      restarted by itself (`docs/archive/walks/2026-10-01-v0.10.15-release-gate-linux.md`);
    - AC ticked 2026-10-01 (row above). `.rpm` is ruled covered by the `.deb` walk (2026-09-27): without `APPIMAGE`
      both take the Download… path (`update.rs:45-50`).
- **The tauri-cli 2.12.0 bump** (added 2026-09-28, the CLI pin plan's B-1 and B-3) — **closed 2026-10-05** by the Tauri
  2.12 change (`docs/archive/plans/2026-10-04-tauri-2.12-plan.md`), which took Dependabot #19 (npm) and #20 (cargo) by
  hand on one branch.
  - **The row as it stood:** 2.12.0 (bundler 2.10.0) came out 2026-09-26; the pin stayed on 2.11.5 until a plan
    checked it (the version binding, `--app-version`, `--locked`, a dispatch run), and re-derived the AppImage tool
    pins from the new bundler's source. `checks.yml`'s guard turned Dependabot's npm group PR red on the CLI bump;
    the `@dependabot ignore` fallback the row described was never applied.
  - **Closed by:** `release.yml` pins tauri-cli 2.12.1 (bundler 2.10.1), matching `@tauri-apps/cli` 2.12.1 in
    `package-lock.json`. *Pin the AppImage tools* holds four tools: linuxdeploy re-pinned to the fixed build
    `07333c6`, the gtk and gstreamer scripts dropped (the bundler embeds them). linuxdeploy `07333c6` excludes
    `libwayland-client` itself, so the AppImage repack and its re-sign are gone, and a new step fails the run if the
    library comes back. The release's dry run and the v0.10.19 gate prove the pipeline (the plan's Verify).
- ~~**ssh prompts the app can't answer well (found in the T4 review; measured 2026-09-27).**~~ Fixed 2026-10-06 on the
  `ssh-fail-fast` branch (`docs/archive/plans/2026-09-27-ssh-fail-fast-plan.md`), walked on Windows and Linux:
  `authFailed` now names its cause (a changed or untrusted host key, an ssh key not accepted, credentials needed or
  rejected) and what to do; a failed clone is classified the same way, showing the first `fatal:` line rather than
  "Cloning into…"; on Unix git runs in its own session (`setsid`), so a terminal launch no longer hangs ssh. No timeout
  on a stuck op stays an accepted limit, in `open-items.md` §Q (*No timeout on git ops*).

## Q. Accepted limits — the rows since closed

Accepted limits that had a reopen trigger (`open-items.md` §Q) and have since closed; the pointer at each origin
stays.

- **`requireSignedVersion` is off.** A signature with no version is still accepted, which leaves a downgrade bypass:
  serve an old, version-less signature. The threat is low, since the manifest is served from GitHub releases over
  HTTPS. From tauri-cli 2.11.5 on, every updater signature carries `version:`, and updater 2.12 rejects a signed
  version that doesn't match `latest.json`. Tracked from 2026-09-27; scheduled 2026-09-28. **Reopen:** its
  precondition holds — every artifact a `latest.json` can point at carries a version, true from the first release
  after the CLI pin change (2026-09-28). Then set it in `tauri.conf.json`: scheduled in close-out Phase 1b
  (2026-09-28). *From `open-items.md` §P.*
  - **Closed 2026-10-01** (close-out Phase 1b, `docs/archive/plans/2026-09-30-phase-1b-plan.md`; `f27dfef`):
    `tauri.conf.json` sets `"requireSignedVersion": true`, so the app refuses an update whose signature carries no
    version. Smoke group BJ 1–3 walked it on a local build (the plan's D4): a version-less 0.10.12 setup offered as
    0.10.14 was refused with the plugin's `MissingSignedVersion` text, then the published 0.10.14 installed. Both dry
    runs' `verify` job (Release runs 36674994686 and 36753506004) proved every `.sig` carries `version:`
    (`docs/archive/walks/2026-09-30-phase-1b-walk.md`). It shipped in v0.10.15, 2b's release (2026-10-01); the update
    from v0.10.15 to the next release is its first real check — passed 2026-10-03 in the v0.10.16 gate.
- **Q23: the details pane goes blank when another commit is selected.** Until the new commit's details arrive, the
  pane is empty instead of keeping the previous commit's on screen. P1-4's fix (`6a95389`) clears `detail` and
  `error` on a new commit id (`src/screens/RepoWindow/DetailsPane.tsx:170-173`, checked 2026-09-28); the blank was
  decided at P1-4 (`docs/archive/plans/2026-09-12-consolidated-findings.md`, `:47`, `:233`, `:520`). ("C6/Q23" in §I
  was a label collision: this Q23 was the second pass's C6, not the consolidated C6, `close_repo`.) Still in
  close-out Phase 2's table, *design needed*. **Reopen:** it flickers on the smoke walk. *From §I.*
  - **Closed 2026-10-01** (`ce34b92`, D8 (a), BK 7): the pane now renders the grid row's own fields (summary, author,
    date, SHA, parents) at once; only the body/committer/*signed* wait for the reply, which (like an error) shows only
    when it matches the selected oid.
- **`status.rs`: no `git status` command-line fallback for very large trees** (a v1 accepted limit). The fallback
  would be `git status --porcelain=v2 -z` behind a flag, only if libgit2 status proves slow on very large trees.
  Measured 2026-09-07: 1.5 s at 47k tracked files, 50 ms at 61k files on disk / 10.7k commits — that is the limit,
  and every watcher event pays it. (2026-09-07: the scans that looked like this were the stale stat cache, not the
  tree size.) Still measured in close-out Phase 3; if it measures fine, it stays here with the numbers added.
  **Reopen:** the `slow status` log line (≥ 250 ms) shows a real machine hitting it, or Phase 3's measurement crosses
  its threshold. *From §A.* (The repository's name, beside the 47k count, removed 2026-10-03 — Phase 3's R2.)
  - **Closed 2026-10-03** (close-out Phase 3, fix 3, `a369138`; smoke group BL 4): Phase 3's measurement crossed it.
    On `perf-synth` (100k files) libgit2's scan took 268 ms warm, twice per edit (its own index write raised a second
    scan), and 552 s with every file touched (~5.5 ms per stale file); `git status --porcelain=v2 -z` on the same tree
    199–208 ms and 5.92 s. Status now always runs through `git status --porcelain=v2 -z`, with no index lock (D-1), and
    a slow scan starts a background stat-cache repair. BL 4: warm 89 ms, once per edit; stale 4.79 s, then one 2.8 s
    repair. Its ceilings are new `open-items.md` §Q rows (the stale entries, fsmonitor's state, the repair's lock,
    scans before a repair).
- **`cancel_kills_long_running_process` can miss its 800 ms bound under load.** It failed once locally while two
  builds ran in parallel, passed alone (0.38 s) and in every run since; never seen in CI. Widening the bound would
  weaken what it proves. Accepted 2026-09-29. **Reopen:** it fails in CI — then widen the bound or retry it. *From
  close-out Phase 2a's gates.* It can also fail when git's port 9418 is already taken: its `git daemon` listens on
  that fixed port, and a WSL test run at the same time shares localhost ports (seen once in the 0.10.14 hotfix's
  per-commit gates; the retry passed). **Reopen:** that failure in CI — then give the daemon a free port.
  - **Closed 2026-10-02** (close-out Phase 3, Q21; `0c9608a`), fixed instead of widened: the branch's heavier tests
    made it flaky in the gates. The test now binds a free port for its `git daemon` and times only cancel → return
    (< 500 ms; the kill itself measured 3–11 ms).
- **N6's Windows update-path persist.** The other half of the §Q row split at the v0.10.20 gate (the install half
  closed there, §AC below): a second window moved after its last tab change, then an update, was unproven since the
  v0.10.20 gate had one window. Accepted 2026-10-05 (D6 (a), the Tauri 2.12 triage). **Closed 2026-10-07** (the
  v0.10.21 gate, `docs/archive/walks/2026-10-07-v0.10.21-release-gate.md`): the Windows half opened a second window,
  moved it with no further change, and after the update it came back at the moved rect — the update path wrote the
  moved rect into `layout.json` before the restart. **PASS.** *From
  `docs/archive/plans/2026-10-04-tauri-2.12-plan.md`, D6.*
- **A tab moved to another window opens in History, not in the view it was in.** The tear-off, *Move to new window*
  and drop-on-a-strip handed over the repository path alone, so the tab opened as a fresh one. Accepted by the owner,
  2026-10-17 (D3 (a) of `docs/archive/plans/2026-10-17-per-tab-view-plan.md`). **Closed 2026-10-22** (Plan B, D2 (b)
  of `docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md`): the hand-over now carries the view with the draft,
  filter, selection and top row (AO1, §AS below). Walked, BY 3–4.
- **F7 / Linux residual risk (the 2026-09-20 review): a malformed `DBUS_SESSION_BUS_ADDRESS` panics at startup.**
  `tauri-plugin-single-instance` 2.4.5 `platform_impl/linux.rs:56` unwraps
  `zbus::blocking::connection::Builder::session()`. With no session bus at all the address still resolves (zbus
  falls back to `$XDG_RUNTIME_DIR/bus`, then `/run/user/<euid>/bus`), the connect fails, and the app starts as
  before — one process per launch, no guard. Only a `DBUS_SESSION_BUS_ADDRESS` that is set but unparseable (empty,
  no `transport:`) panics at startup. All three launched under WSLg 2026-09-21 on a build of `7cc503b`: with the
  session bus a second launch hands over (one process, two windows); with the variable unset and an empty
  `XDG_RUNTIME_DIR` both launches start, two processes; with `DBUS_SESSION_BUS_ADDRESS=garbage` or set empty the app
  panics at `linux.rs:57`. Accepted by the user 2026-09-21. **Reopen:** a user reports a startup crash on Linux,
  or the plugin stops unwrapping. *From the done file §I.*
  - **Closed 2026-11-11, fixed upstream** (decision J of `docs/archive/plans/2026-11-10-deps-41-42-plan.md`): the
    second trigger fired. `tauri-plugin-single-instance` 2.5.4 and 2.5.5 step aside on an address they cannot parse
    and let the app start without the single-instance guard (read, `platform_impl/linux.rs`; the warning they write
    is lost, since the app's logging starts after the plugins' setup). It fired unnoticed when 2.5.4 landed (#35,
    `24e537c4`). Walked on the Linux VM on 2.5.5 (`docs/archive/walks/2026-11-11-deps-41-42-walk.md`, Linux row 4):
    with `DBUS_SESSION_BUS_ADDRESS=garbage` the app starts, a second start is a second process with its own window,
    and stderr has no panic. The set-but-empty variable was not walked again.
- **Windows: a failed job-object kill leaves Cancel doing nothing.** `ProcessTree::kill` calls `job.terminate()` and
  returns without the `start_kill` fallback (`crates/git-core/src/cli/runner.rs:589-592`), and `terminate` ignores
  `TerminateJobObject`'s result (`:651-653`): if it failed, Cancel wouldn't stop git, and the op would run on or hang.
  The job is the app's own, created with full access (`:636`); never seen, reasoned from the code. Accepted 2026-10-09
  (the runner exit paths triage, `docs/archive/plans/2026-10-09-runner-exit-paths-plan.md`). **Reopen:** a Cancel on
  Windows that doesn't stop git.
  - **Closed 2026-12-18:** fixed: a refusal is logged and git is killed directly, with a test (§BM).
- **Dependabot's `glib` 0.18 alert, dismissed.** Unsound `VariantStrIter`, fixed in 0.20; reached through Tauri's gtk
  0.18 pin (`tauri → muda → gtk → atk → glib`), Linux builds only, an API this app never calls. Dismissed
  2026-09-10. **Reopen:** Tauri's pin starts carrying something this app does call (worth a look at each Tauri
  bump). *From the done file §B.*
  - **Closed 2026-12-23:** no longer reached. Since Tauri 2.13.0 (v0.10.28) the lock carries `gtk` 0.19.0 and `glib`
    0.22.11, past the fix in 0.20, and GitHub marked the alert fixed on 2026-12-11. Found at the look this row asks for,
    with Tauri 2.13.1 (#66), which moved neither.

## R. Added 2026-09-29 — close-out Phase 2a's change review: the rows since closed

- **Ctrl+Q does nothing on the start screen.** Quit was bound only in a repo window; on Windows and Linux the start
  screen (including a window whose last tab closed while others stayed open) had no Quit, only the window's ×. **Closed
  2026-10-01** (`25dfe4f`, D1(a), smoke group BK 1): a Ctrl+Q arm in `StartScreen`'s key handler calls the same
  `quitApp()`, armed even while a repository is opening, ignored while Clone or Settings is open. README's shortcuts
  table lists it (the *Both screens* row). *From `open-items.md` §R (the 2026-10-01 Phase 2b plan, row 1).*
- **macOS: an Option-typed character never reached a select's type-ahead.** Option arrives as `altKey` without
  `ctrlKey`, so `Input.tsx`'s Alt branch swallowed it (Phase 2a let only Windows' AltGr, Ctrl+Alt, through). **Fixed
  2026-10-04** for close-out Phase 5 (M4; `ef3711b`, pre-squash). Measured first on the Mac: Option+a gives `key` `å`,
  `code` `KeyA`, `altKey` true; Option+o `ø`, `KeyO`; Option+1 `¡`, `Digit1`. Now on macOS an Alt keydown with a
  one-character `key` and a non-digit `code` is type-ahead (`isMac()` in `src/lib/keys.ts`); Option+digit stays the
  History / Changes switch (D3), and Option+↓ still opens the list. Walked as smoke group BN 4 on the Mac (`ef1855d`;
  `docs/archive/walks/2026-10-04-phase-5-macos-walk.md`). Its accepted edges (Option+digit characters, Option+Space,
  ⌘+Option) are in §Z. *From `open-items.md` §R (Phase 2a's change review).*
- **Esc after a self-disabling control was unverified on WebKitGTK.** The Phase 2a fix (`Dialog.tsx`, a document
  `keydown` listener for Esc / Tab on `<body>`) rested on focus falling to `<body>` when the focused button
  disables itself; walked on WebView2 only (BH 4), not on WebKitGTK. **Verified 2026-10-06** (the Linux track's
  C+D walk, C1): on the Linux VM, Check now's `activeElement` goes BUTTON (disabled) → BODY within 30 ms, and a
  real Escape at +154 ms (target BODY) closes Settings by +300 ms; same result once the check has finished.
  `docs/archive/walks/2026-10-06-linux-track-c-d-walk.md`.

## S. Added 2026-09-29 — v0.10.13's AppImage release walk: the rows since closed

- **Launching the extracted image (`squashfs-root/AppRun`, no `APPIMAGE`) isn't scrubbed.** The 0.10.14 gate
  (`git_core::in_appimage`) needs `APPIMAGE`, which only the AppImage runtime sets, so an image unpacked with
  `--appimage-extract` and started through its `AppRun` passes the image's environment on as before. Dev-only.
  **Closed accepted limit** (triage T5 of `docs/archive/plans/2026-09-29-appimage-env-hotfix-plan.md`, 2026-09-29). No
  reopen trigger.
- **The AppImage's environment leaks into the processes it spawns; the post-update restart fails on Ubuntu 26.04.**
  The AppImage bundles 22.04's `libsystemd.so.0` (249) and its `AppRun` puts `$APPDIR/usr/lib` on
  `LD_LIBRARY_PATH`, which every child inherits. Ubuntu 26.04's `/usr/bin/env` (rust-coreutils 0.10.0, a backport
  installed on the VM 2026-09-29) needs `LIBSYSTEMD_254`, so Tauri's restart (it runs the new AppImage, whose
  `AppRun` is `#! /usr/bin/env bash`) dies: the app exits and nothing relaunches. The update itself is in place;
  launching the file by hand works. Reproduced on the VM; `cat` and `ls` fail the same way, `bash`, `dash`, `git`
  and `ssh` don't. Not a 0.10.13 regression (0.10.12 restarts the same way; it worked on 2026-09-26 before the
  backport). `.deb` / `.rpm` unaffected. **Scope checked on the VM 2026-09-29:** every HTTPS fetch, pull and push
  fails (the bundled `libnghttp2.so.14` shadows the one the host's `libcurl` needs); hooks that call coreutils
  fail and a `#!/usr/bin/env bash` hook can't start; a custom diff tool fails silently; git from a terminal and the
  `.deb` (0.10.11) pass. **Decided 2026-09-29: hotfix 0.10.14**, scrubbing the image's paths from the environment
  of every process the app starts — plan `docs/archive/plans/2026-09-29-appimage-env-hotfix-plan.md`. The restart is the
  *old* app's, so the fix helps only updates from 0.10.14 on.
  `docs/archive/walks/2026-09-29-appimage-release-walk.md` (`41025ce`).
  **Closed 2026-09-29:** fixed on `hotfix/0.10.14`; smoke group BI rows 1–8 walked green on the final build (Release
  run 36548652011, after two earlier builds; one unexplained crash-reporter entry at one quit, not reproduced), row 9
  on Windows (the later changes are Linux-only) — `docs/archive/walks/2026-09-29-group-bi-walk.md`. Ships in 0.10.14.
- **A failed commit's toast shows a hook's first output line, not why it failed.** When a hook refuses, git prints
  nothing of its own, and the toast showed stderr's first line. **Closed 2026-10-01** (close-out Phase 2b,
  `acbfae0`, D2(a), smoke group BK 2): `commit` now reports the last non-empty stderr line when there's no
  `fatal:` / `error:` one; merge and pull instead show git's own line (e.g. *Not committing merge…*), not the
  hook's last line, through `classify_failure`, which also catches a failing post-checkout hook (checkout, and
  `worktree add`) with *Checked out, but the post-checkout hook failed: …* instead of showing the success line as
  a failure. Triage T1 of the 0.10.14 hotfix plan. *From `open-items.md` §S (the 2026-10-01 Phase 2b plan,
  row 2).*
- **A custom tool that fails to start still says *Opened …*.** The tool was detached and its exit status never
  read. **Closed 2026-10-01** (close-out Phase 2b, `237d6d7`, D3(c)/D4(a)/D17; unit-tested; the Linux walk is in
  `open-items.md` §V): on unix, the first ~300 ms is watched for exit 126/127 (the shell's and loader's "couldn't
  start" codes), reported as *`<prog>` could not start (exit N) — check the tool's command in Settings*; a late
  exit (kdiff3 unsaved, Beyond Compare *files differ*) still can't be told apart, so it isn't reported. Windows is
  unchanged. The ~300 ms under the git2 lock, and the exits the check still misses, are accepted limits in
  `open-items.md` §Q. Triage T2 of the 0.10.14 hotfix plan. *From `open-items.md` §S (the 2026-10-01 Phase 2b
  plan, row 3).*

## T. Added 2026-09-29 — the 0.10.14 hotfix's change review: accepted in bulk, to be reviewed

Accepted as closed by the owner on 2026-09-29 without a one-by-one ruling, kept apart so they can be reviewed later
(open-items §S points here). From change review passes 1–6 of
`docs/archive/plans/2026-09-29-appimage-env-hotfix-plan.md`.

1. `open_on_host` with no launcher at all returns a NotFound error instead of the `open` crate's panic; the
   launcher list is never empty.
2. On Linux, *Open* on a broken symlink or an unreadable file now shows *could not open* (D12's check) instead of
   failing silently.
3. If the app's exit request fails, Tauri calls `process::exit` without an `Exit` event, so an AppImage doesn't
   relaunch after an update; the update is in place (already in the plan's step 4).
4. A user with no `XDG_DATA_DIRS` gets `/usr/share` alone in children (the hook's entry survives the scrub), which
   drops the spec default `/usr/local/share`.
5. If `APPDIR` can't be canonicalized, the gate is shut: no scrub, and *Download…* instead of *Install* — fails
   safe.
6. A contrived non-root `APPDIR` that contains the program (say `/tmp`) would scrub more than the image's entries.
7. Each spawn inside an AppImage snapshots the environment, canonicalizes `APPDIR` and checks `OWD` is a folder,
   blocking, on tokio workers too (the per-spawn check chosen when W1 was reverted).
8. One Windows clippy error at a squash-rehearsal step didn't reproduce on two re-runs (likely a build-folder race).
9. W3: a start folder deleted between the check and the spawn fails the spawn with *not found*.
10. W4 / W5: a relative tool path with a `/`, and relative `PATH` entries such as `.`, are resolved against the
    image's folder by the tool lookup but against `OWD` by the started tool.
11. W6: the tool lookup drops empty `PATH` entries even when the scrub leaves `PATH` alone — moot, AppRun always
    puts an image folder on it.
12. W7: `host_env`'s doc links to the private `start_dir`, which warns only under `cargo doc` (CI doesn't run it).
13. W8: tools start in `OWD`, not the repository (`git difftool` uses the worktree's top); no regression.
14. W9: the relaunch passes the old arguments as given; the app reads none.
15. No unit test of `host_env` checking the folder per spawn (it would set process variables); `start_dir` is
    tested and BI 4 walks it.
16. A user folder literally named `.mount_*` as `OWD` falls back to `/`.
17. BI 6's environment check on an app started through D-Bus proves nothing (it gets the session's); the strace
    line is the proof.
18. No test for the *What's new* button; *Download…* is tested and both call the same function.
19. The smoke control reads the app's start-up environment only; the image's paths are all there from the start.
20. Doc style: `clippy.toml` lines (TOML inline tables can't wrap), two close-out table rows and the two launch
    commands are over 120 characters; BI 5's label *Editor-less git*; close-out item 5's count of AppImage walks;
    the §S row's record line has no *Record:* lead-in (tidied when it moves); `tools.rs` line citations shift
    with the code (the dated-line-number convention).
21. A reviewer's claim that the Linux-only code had never compiled was wrong: the WSL gate built and tested it on
    every pass. No action.

## U. Added 2026-10-01 — close-out Phase 1b's change review: accepted, closed

Ruled one by one by the owner; detail in the *Triage* section of `docs/archive/plans/2026-09-30-phase-1b-plan.md`. (T2
and T7 were fixed; T3 is an open accepted limit, `open-items.md` §Q, *What the Release build still fetches unpinned*;
T10 is the sibling app's README comma, to be pushed there on the owner's word.)

- **T1** The `signing` environment lets admins bypass its approval (`can_admins_bypass: true`); the owner is the
  only admin and the only reviewer. Accepted 2026-10-01, no reopen trigger.
- **T4** `ssign`'s session token (about 30 minutes) is left on the Windows runner's disk; the `verify` job repeats
  `permissions: contents: read`; its `apt-get install python3-cryptography` is nearly a no-op on `ubuntu-latest`.
  Accepted 2026-10-01, no reopen trigger.
- **T5** The `verify` job stops at the first bad `.sig`, so a run with two names only the first. Accepted
  2026-10-01, no reopen trigger.
- **T6** Between pushing `main` (O5) and deleting the repo-level secrets (O8), the `release` skill's "not at repo
  level" was untrue, and `phase-1b` stayed in the environment's branch policy until O6; both temporary, and both
  ended 2026-10-01. Accepted 2026-10-01, no reopen trigger.
- **T8** By design: with `requireSignedVersion` on, a future walk can't update to a pre-0.10.13 manifest; a wrong
  argument count to `verify-updater-sig.py` prints a traceback; the script compares versions literally where the
  plugin uses semver; README › *Updating* doesn't mention the refusal of a version-less signature. Accepted
  2026-10-01, no reopen trigger.
- **T9** Cosmetic: the plan's Step 8 draft wording of the skill's step 5; long plan lines; one long walk-record
  line; rounded against exact leg times in walk row 4; the close-out plan's Phase 1b table kept as a snapshot.
  Accepted 2026-10-01, no reopen trigger.
- **T11** (the review after the squash) `90a0a71`'s comment on the `verify` job speaks of `requireSignedVersion` as
  on, though it is `f27dfef` that turns it on; the two shipped in one push. Accepted 2026-10-01, no reopen trigger.
- **The records commit's review** (2026-10-01): the close-out plan's Phase 1b section still points at open-items §Q
  for the `requireSignedVersion` row, now in this file's §Q (a dated snapshot, as T9); and the walk record is named
  2026-09-30 though its last rows are dated 2026-10-01 (it notes the UTC difference). Both accepted 2026-10-01, no
  reopen trigger. (The same review's other two leave-as-is items were fixed: open-items §Q's intro count and §B's
  unticked-line count.)

## V. Added 2026-10-01 — close-out Phase 2b: the rows since closed

- **The Stashes browser opened from Changes previewed History's commit, not the stash.** With a commit selected in
  History, switching to Changes and opening the Stashes browser (Ctrl+Shift+S) showed that commit's file list and
  diff — Apply / Pop / Drop acted on the stash above another commit's diff. Pre-existing on `main`, found in the
  BK walk. **Fixed 2026-10-01** for close-out Phase 2b (`6ec35b1`, D18 + D19, smoke group BK 9). `StashesDialog`
  now loads its own stash target, keyed on the preview's oid, skipping the load only when `diffStore` already
  holds that same stash. `diffStore.restore` also now bumps its request counters, so a reply still in flight
  during an outside tab switch can no longer land in the wrong tab's store or leave the first tab stuck on
  *loading*; the next loader (History's reload, the browser's next open) re-fetches it.
- **The `TempRepo` flake's case (b)** (`cli::runner::tests::editor_is_disabled`, `git init: … could not read
  (expected 55 bytes, read 32)` at `test_util.rs:46`, in Phase 2b's gates; the row is `open-items.md` §V, *A Windows
  flake inside `TempRepo` test helpers*) — **closed 2026-10-03** for close-out Phase 3 (C-5; `e3ba77e`). Cause,
  reasoned from the error text, not reproduced: the global-config test pointed libgit2's process-wide config search
  path at a temp folder while other lib tests ran. That test moved into its own test binary
  (`crates/git-core/tests/global_config.rs`), which also redirects libgit2's ProgramData config level, so a
  machine-wide `C:\ProgramData\Git\config` can't leak into it (C-9; not part of the cause). **Reopen:** the
  `git init … expected N bytes` error seen again. Case (a), the CRLF `add_path` error, stays open there.
- **Row 3's unix tool-start walk.** `~/t4-no-such-tool "$LOCAL" "$REMOTE"` on Linux, an error toast within
  ~300 ms (exit 127, caught by D3(c)). **Walked 2026-10-06** (the Linux track's C+D walk, D1) PASS: toast at
  +52 ms, "Couldn't open the diff tool" / "~/t4-no-such-tool could not start (exit 127) — check the tool's
  command in Settings". Found on the way: the tool list is read only at app start, not while running — moved to
  `open-items.md` §Q (*External diff/merge tools set outside the app are read only at startup*).
  `docs/archive/walks/2026-10-06-linux-track-c-d-walk.md`.
- **Row 11's non-UTF-8 walk.** `touch $'caf\xe9.txt'; git add .` on Linux, then the Files tab (working tree and at
  a commit): the file should stay out of both listings, with the *N files … aren't shown* note. **Walked
  2026-10-06** (the Linux track's C+D walk, D2) PASS at a commit: header "310 files", no `caf` row, banner "1 file
  with a name that isn't UTF-8 isn't shown". The working-tree half isn't reachable in this UI: `ChangedFileList`
  is used only in `DetailsPane` and `DiffDialog`, the working-tree row opens Changes (no Files tab), and no UI
  path produces a `workdir` `DiffTarget` — `treeTargetOf`'s working-tree branch looks unreachable (read from code,
  not exhaustive; left as a remark, not a finding). Owner's ruling: closed at the commit.
  `docs/archive/walks/2026-10-06-linux-track-c-d-walk.md`.
- **Stashes browser's left column clips text (triage E2).** The left (list) column could show *"No changes"*
  clipped to *"Nc"*, with a horizontal scrollbar, instead of wrapping or eliding. Found in the BK walk, 2026-10-01.
  **Fixed 2026-10-04** for close-out Phase 4 Stage B (row 66, `docs/archive/plans/2026-10-03-phase-4-plan.md`): `.side`
  takes `flex: 1; min-width: 0` (`StashesDialog.module.css:2`). Walked 2026-10-04 as smoke BM 4. Moved here
  2026-10-04.
- **The Stashes browser's Files tab blame-gutter / "Select in graph" doesn't drill down (triage D-1).**
  Pre-existing, also on `main`. Found in change review pass 6, 2026-10-01. Opened from Changes with a preview on
  stash X, a blame-gutter hunk click or "Select in graph" called `blameAt`, hit another commit Y and cleared the
  preview, so the browser snapped back to the stash while History's grid behind it moved to Y and stayed pinned
  there.
  **Fixed 2026-10-06** for the fix batch (row 5, D5): the drill-down now leaves the browser and lands in History
  on the commit, instead of re-previewing the stash. Walked 2026-10-06 (BP 5, pass, on Windows):
  `docs/archive/walks/2026-10-06-bp-walk.md`.
- **A closed Stashes browser leaves History's pane on the stash (triage D-2).** Pre-existing, also on `main`.
  Found in the BK 9 walk, 2026-10-01. Its open sibling D23 is in `open-items.md` §AE. Closing the browser after
  previewing a stash left History's details pane on the stash instead of its pre-open state. **Fixed 2026-10-06**
  for the fix batch (row 6, D6, D15, D16, D18, D23, D25, D27, D28, D30): the browser now captures `preview` and
  `compare` at mount and restores them on dismiss (`showHistory` clears the preview only when called from inside
  the browser); its remaining edges — a tab switch keeping the preview in the snapshot of the tab left (D18), the
  compare guard reading null while the selected row's page is still loading (D25), and the
  working-tree-row-already-selected case where Escape restores a stale stash (D30) — are accepted limits with no
  reopen trigger, below. Walked 2026-10-06 (BP 6, pass, three ways, on Windows):
  `docs/archive/walks/2026-10-06-bp-walk.md`.
- **Fast back-to-back tab switching can lose the grid selection (triage D-3).** Pre-existing, also on `main`. Found in
  the BK 9 walk, 2026-10-01. Switching tabs rapidly (×10, once seen at ×3) could bring a tab back selected on HEAD
  instead of where it was left; no stuck loading, no wrong content shown. **Two causes, both closed:** a failed row
  lookup is no verdict — the fix batch's row 7 (D7) stopped treating a failed `findIndex` as "the commit is gone"; and a
  second, distinct cause found by the BP 7 walk — the reselect/reanchor logic judged a stale `null` lookup against the
  log's post-await `complete` flag, so a result that arrived late looked like a real miss. **Fixed 2026-10-06**
  (`8d5734e`, both causes, D7, D37): reselect and reanchor now read `complete` from before the `await`, with a test for
  each. Walked 2026-10-06: failed intermittently on a build of `5392166` (5 of ~30 sequences), then passed 21 of 21 on
  the re-walk of `34dbdae`, 13 of them under added CPU load (builds of the day, before the squash; the map is in the
  walk record). The first cause (`findIndex`) was inferred, not reproduced; BP 7 reproduced and fixed the second. The
  two residual limits noted in the fix batch's triage (D29) — a stale `undefined` with no restart following can leave
  `selectedIndex` on a renumbered row, and the misleading *Not in the current view* toast on an IPC error from
  `revealOid` — are accepted, no reopen trigger, below. `docs/archive/walks/2026-10-06-bp-walk.md`.
- **`treeSelection` keys are shared across repos and tabs; a last-tab close in Changes doesn't clear `diffStore`
  (triage D-4).** Pre-existing, outside the Phase 2b branch — read during change review pass 3, 2026-10-01, while
  checking row 16's fix. Corrected 2026-10-06: the shared-keys half is unreachable (the keys are the oid or
  `"workingTree"`, which is never loaded; an oid names one tree in any repository); the `diffStore` half was
  real, from either view, and showed no wrong content. **Fixed 2026-10-06** (fix-batch row 8, D8): `diffStore`
  clears itself when the repository closes (`repo` goes to null). Unit-tested, not walked.
- **Merge banner says "resolve conflicts" after a hook refused a conflict-free merge (triage E1).** Found in the
  BK walk, 2026-10-01. A `pre-merge-commit` hook refusing a merge that has no conflicts still showed the
  conflicts banner's wording. **Fixed 2026-10-06** for the fix batch (row 9, D9, D12): a no-conflict wording for
  merge only (narrowed from every op by D12; `crates/git-core/tests/ops.rs:650-674`). Walked 2026-10-06 (BP 9,
  pass, on Windows): `docs/archive/walks/2026-10-06-bp-walk.md`.
- **The worktree row menu offers Lock… on the main worktree row (triage E3).** Found in the BK walk, 2026-10-01.
  git refuses locking the main worktree; the app's menu didn't grey the option out. **Fixed 2026-10-06** for the
  fix batch (row 10): disabled, as *Remove* already is. Covered by its unit test only, not walked.
- **Alt+2 typed into the History search box does nothing (triage F1).** Found in the BK walk, 2026-10-01. **Fixed
  2026-10-06** for the fix batch (row 12, D10, D13): Alt+digit now switches views from text fields too, on
  Windows and Linux (narrowed from every OS by D13 — on Swedish and Finnish Mac layouts
  Option+2 types `@`, inferred). Walked 2026-10-06 (BP 12, pass, on Windows, the Mac and Linux under openbox, the
  Linux step added by D34): `docs/archive/walks/2026-10-06-bp-walk.md`. Whether IBus or fcitx claims Alt+digit
  stays untested (no input method under Xvfb).
- **An empty session's `lastOpen` fallback may only be meant for the first launch (triage F2).** Found in the BK
  walk, 2026-10-01: an empty `[]` session opened `lastOpen`, and a later launch went to the start screen. **Fixed
  2026-10-06** for the fix batch (row 13, D11): the rule is kept (the fallback still
  applies past the first launch), and the comments that suggested otherwise are corrected. The rule: with no
  saved session or an empty one, the app reopens `lastOpen`, the last active repository, unless every tab was
  closed since, which clears it. Comments only; no test, not walked.

The triage's accepted items, ruled one by one by the owner 2026-10-01 (`docs/archive/plans/2026-10-01-phase-2b-plan.md`,
*Triage*). No reopen trigger on any of these.

- **A2 (row 7's path-filter blame fix).** The fix for `blameAt`'s reload race is proven by unit tests only; the
  in-app walk (BK 6) predates the fix. Accepted as sufficient proof.
- **A4 (a redundant `tier` dependency).** `Toolbar.tsx`'s measuring effect still lists `tier` in its dependency
  array though it no longer needs it. Left as is.
- **B2 (the non-UTF-8 skip count includes deleted files).** A non-UTF-8 index entry is counted in `skipped` even
  when it's gone from disk. Harmless; accepted.
- **B3 (a post-checkout hook's own `error:` / `fatal:` line shows without the "Checked out" wording).** When the hook
  itself prints an `error:` or `fatal:` line, `classify_failure` shows that line as-is, without the *Checked out, but
  the post-checkout hook failed* prefix row 2's fix adds when the output has no `error:` / `fatal:` line. Accepted, per
  the plan's own condition.
- **C1 (a blame reveal from A to B back to A within one loop can lose its seed).** A narrow sequencing case in the
  row-7 fix; accepted.
- **C2 (a drop-in tab's late `diffStore` reply lands tagged with the old `repoId`).** Harmless — the browser's
  guard and History's reload both see the mismatched `repoId` and reload. Accepted (documented in row 16's D19).
- **E4 (a freshly opened repository selects the grid's top row, not HEAD).** Pre-existing behaviour, not a regression;
  seen in the BK walk. Accepted.
- **F3 (a tab's × near its centre on a narrow tab closed it under automation).** Not an app fault as found — the CDP
  driver clicked the centre of a 45px tab, which is the × hit area at that width; maybe worth a wider hit area later,
  but not a bug. Accepted.
- **F4 (a Vite build-size warning).** `index-*.js` is 668 kB, over Vite's 500 kB chunk-size warning; checked
  pre-existing, not from this branch. Accepted.

## W. Added 2026-10-01 — the smoke helpers' change review: accepted, closed

Ruled one by one by the owner; detail in the *Triage* section of `docs/archive/plans/2026-10-01-smoke-helpers-plan.md`
(T1, T2, T5, T6, T7 and, from passes 3–6, R1–R4, S1–S4, U1, U3, V1 and V2 were fixed).

- **T3** `docs/reflow.mjs` refuses some ranges that would be safe to rewrap: a multi-line quote, a bare backtick run
  in prose. A refusal writes nothing and names the line. Accepted 2026-10-01, no reopen trigger. (A line merely
  starting with `--` / `==` was refused too until R4 narrowed the guard.)
- **T4** `docs/reflow.mjs` splits words on any whitespace, so a non-breaking space outside a code span becomes a
  plain space; no doc has one. Accepted 2026-10-01, no reopen trigger.
- **Y1** `docs/reflow.mjs`'s hand-wrapped header comment has an uneven right edge (within 120). Accepted 2026-10-01,
  no reopen trigger.

## X. Added 2026-10-03 — close-out Phase 3: fixed, recorded and accepted, closed

Ruled by the owner 2026-10-02 and 2026-10-03; detail in `docs/archive/plans/2026-10-01-phase-3-plan.md` (*Stage B
decisions*). The rows Phase 3 closed are in §A, §I, §M, §Q and §V above, its open rows in `open-items.md` §Q and §X.
The walk records are `docs/archive/walks/2026-10-01-phase-3-measure.md` and
`docs/archive/walks/2026-10-03-group-bl-walk.md`. No reopen trigger on any of these.

- **T7, closing a repository stops its status scan** — **fixed 2026-10-02** (`a369138`, with fix 3; smoke group BL 8,
  BL 10, BL 11). Found in Stage A: five quick reopens of a stale `perf-synth` left five scans running for up to 20
  minutes. `drop_repo` cancels the handle's token, and the scan kills its process tree (a job object on Windows, the
  process group on Unix) and returns `Cancelled`. Walked on Windows (the scan gone 5 ms after `closed repo`), Linux
  and macOS, with no `index.lock` left.
- **L9** T7's kill on Windows also ends an `fsmonitor--daemon` the scan started; git restarts it on the next query.
  Accepted 2026-10-02.
- **Q12, the commit panel's external diff tool and diff header take the old path for staged renames only** — **fixed
  2026-10-02** (`f3cc948`, with fix 2; BL 4). An unstaged-list row of a staged rename edited on disk (`RM`) sent the
  old name, which the index no longer holds, so the tool's left side was empty.
- **Q13** the row label keeps `old → new` in both lists (`FilesColumn.tsx:540`), while Q12's header shows the plain
  path. Accepted 2026-10-02.
- **Recorded behavior changes** (status through git, fix 3, and fix 2):
  - B2 + D-2: a working-tree rename shows as a deletion plus an untracked file, as `git status` shows it, with
    matching line counts (the unstaged diff no longer pairs untracked files); a staged rename is still one row.
  - Intent-to-add (`git add -N`): reads as working-tree Added (before: a staged empty Added plus an unstaged
    Modified). Its Discard and a deleted one are an open row, `open-items.md` §X.
  - Q14: an untracked nested repository (`? x/`) reads as a submodule; its row skips Discard with the submodule note,
    and the stash dialog shows its nested-repository note.
  - Status needs the git executable: without it Changes shows an error where libgit2 worked (the start screen already
    reports *Git executable not found*).
  - D-5 and D-11 are backend-only (no untracked pairing for the `Workdir` target, which no screen uses): no visible
    change.
- **States where git's answer replaces libgit2's** (measured by review pass 18; git's lines for the staged symlink
  rename and the submodule move by passes 30 and 32; libgit2 not pairing them read from `diff_tform.c:561-562`):
  - a staged symlink rename and a staged submodule move: git pairs them, libgit2 didn't (L6, Q19);
  - sparse-checkout / skip-worktree files missing from disk: libgit2 listed each as an unstaged deletion, git lists
    nothing — the largest visible change;
  - clean filter drivers such as git-lfs: libgit2 showed a touched file Modified, git shows it clean;
  - `submodule.<name>.ignore` in `.git/config`: git honors it, libgit2 only `.gitmodules`';
  - a conflicted gitlink: libgit2 added an untracked `sub/` row, git doesn't;
  - a tracked file replaced by a nested repository: git shows one `.T` submodule row with commits, `.D` only without;
    libgit2 showed `.D` + `? n/`;
  - two index entries differing only by case on a case-insensitive file system: libgit2 added a Deleted row for the
    second.
- **Stage A's own calls, A1–A6 and A8–A12** (A7 is fix T7, above), accepted 2026-10-02:
  - A1: refs moved with `update-ref` instead of a fetch (the in-app Fetch untimed).
  - A2: LFS smudge skipped on the real-repo copies.
  - A3: row 6b's in-app paint not timed.
  - A4: the Changes tree timed through the *Show as tree* toggle, not Refresh.
  - A5: a reviewer's claim that the tree-mode preference is shared across profiles, rejected (`smoke-launch.ps1`
    isolates the profile).
  - A6: the vitest timing file dropped; pure timings taken in the app.
  - A8: row 1's toast → sidebar timer not taken on real repo B (its refs read stands in).
  - A9: row 2's partial samples.
  - A10: Windows Defender's share of the stale scan not measured (`git status` under the same Defender: 5.9 s).
  - A11: 6a's revisit at 245 ms, a close call, covered by fix 6a and re-timed in BL 7 (28 ms).
  - A12: ~25 reviewer confirmations from Stage A's plan review passes 1–14, recorded as one line.
- **The 17 design calls** from Stage B's plan review passes (the `REFRESH_AFTER` value, the 16-oid cap, the
  one-revwalk X1 check and the rest), accepted as written 2026-10-02.
- **C-3** a refs read running at a tab's close finishes after it; its result is dropped by the repo-id check
  (`repoStore.ts:379`). Accepted 2026-10-03.
- **C-4, the idle frame rate**, raised as a possible Phase 3 regression: on the owner's desktop the BL walk's first
  build (`bf75367`) drew ~175 frames/s and the re-walk's (`420b545`) ~75, both Phase 3 builds. On the Windows VM (a 60
  Hz display) `main` (`cb3c9e3`) drew 63 fps and Phase 3 (`8246a97`) 60 fps (locked to the display), with no stalls.
  Recorded and closed 2026-10-03; the commit's own time is an `open-items.md` §Q row.
- **C-6** the implementers' deviations: lazy remote lookups in 1a, the parent-closure test oracle in 1b, the dropped
  discard hint, the generic gate, the scan's own repo handle, the cancel token in the gate, 6a serving the Changes
  tree too, `MAX_OPS` kept beside the 25k cap. Accepted 2026-10-03.
- **C-7** change review pass 3's 13 judged-fine items: output-drain edge cases, the scan's own repo handle, dock-cap
  edges, the fsmonitor and macOS-path edge rules, test cosmetics. Accepted 2026-10-03.
- **C-8** change review passes 4–5's four: the repair back-off per handle; unstaging a hinted rename's lines; macOS's
  `.git/fsmonitor--daemon.ipc` socket, which `classify`'s rule doesn't match (walked 2026-10-03 on the Mac, BL 11: 2
  scans and 2 refs reads in the first 10 s, none in the next 52 s); and the Unix kill test in a container whose PID 1
  doesn't reap, where the killed `sleep` would stay a zombie. Accepted 2026-10-03.

### Added 2026-10-06 — the fix batch

- **Each tab open calls `open_repo` twice (C-2).** `tabsStore.ts:88`, then `repoStore.ts:324`; the second found the
  open handle (one watcher, ~3–10 ms; the doubled `opened repo` line was seen on Windows, Linux and macOS, 0.10.15
  included). **Fixed 2026-10-06** for the fix batch (row 11): the summary is now passed through, skipping the
  second call. Covered by its unit test only, not walked.

## Y. Added 2026-10-04 — close-out Phase 4: the accepted rows

**B3** (`docs/archive/plans/2026-10-03-phase-4-plan.md`, Stage B decisions), the owner, 2026-10-03: one closed-accepted
entry for the *Rulings* section's accepted rows, rather than the plan as the only record. No reopen trigger on any of
these.

- **Rows 5, 15, 18, 21, 22, 23, 25, 26, 28, 32, 40, 45** (the Start screen's dark version text colour; History ·
  1280's persisted splitter top; Changes · 1000's and History · 1000's column widths and details-pane top, carried
  across width tiers; Changes · 1000's clipped summary overflow; History · 720's details-pane left column width and
  file-list header wording; the Overflow menu's top offset and its highlighted item; the dock's bordered git input;
  and the Stash preview's metadata, On / Date only, with the pane scrolling instead) — accepted as the app's
  behaviour, the canvas left as drawn. Detail and the per-row findings are in the plan's *Results* table and
  *Rulings* section (B3).

### Stage B change review, accepted 2026-10-04 (closed)

- The ⋯ tooltip reads "Commit options" (message history isn't folded).
- The 3 px diff loading bar lies on the conflict strip's 4 px top padding.
- The folded commit options close again when the width tier changes (the options' values survive).
- Opening ⋯ at 720 scrolls ⋯ and Commit below the 200 px pane (B4).
- The Commit, Diff and Stashes dialogs clip instead of scrolling at very small window sizes (each pane scrolls
  itself).
- The conflict strip has no arrow-key navigation, like the app's other two toolbars.
- Where the plan and the app disagreed the canvas drew the app (palette groups/labels, tight toolbar widths, merge
  placeholder quotes, tree toggle position, pinned pin, Path help, toast Pull).
- ChangesMerge's columns 320 / 340 as Changes · 1280.
- The Settings board's Merge tool Save row below the 900 fold (the app's scroll not measured).
- The 1280 canvas toolbar keeps search 200 / 160 against the app's 240, and its icon buttons give 2 px each to the
  150 filter.
- The docs call the Restore conflict case (a staged file still holding markers) "conflicted".
- The screens/ Empty repository mini's toolbar Commit counts its own 3 changes (was 0), and the root Direction B and C
  boards' Commit badge reads 6 (was 4), matching their working-tree rows.
- The low-fi root Direction B and C boards overlap text at 640 px wide ("REMOTES" under "origin", the branch name
  wrapping), both boards' sidebars render sideways, and the first commit's subject wraps into the working-tree row;
  they predate Stage B and aren't the reference set.
- The screens/ cherry-pick and Empty repository minis take the app's 180 px minimum sidebar, so their working-tree
  subjects show whole; their sidebar labels clip a little more ("diff-vie…"), as the app's do at 180.

### Added 2026-10-06 — the fix batch

- **Under Windows PowerShell 5.1, `docs/smoke/fixtures/smoke-fixtures.ps1` drops the quotes around the `slow`
  remote's upload-pack path (~:93).** Measured 2026-10-04; it worked while the path had no spaces. **Fixed
  2026-10-06** for the fix batch (row 14): single quotes inside, so neither PowerShell 5.1 nor 7 rewrites them (a
  root with a `'` breaks it); run on both 5.1 and 7. Seen in passing during the BP walk (row 14 isn't itself
  walked, only its quoting): `docs/archive/walks/2026-10-06-bp-walk.md`.

## Z. Added 2026-10-04 — close-out Phase 5: fixed, walked and accepted, closed

Ruled by the owner 2026-10-04; detail in `docs/archive/plans/2026-10-04-phase-5-plan.md` (*Decisions*, D1–D11) and the
walk record `docs/archive/walks/2026-10-04-phase-5-macos-walk.md` (*Triage*). The T-numbers here are Phase 5's own
triage rows, not the 2026-09-26 Linux menu-focus plan's T12 / T21. Hashes are pre-squash commits of `phase-5`. The
Option type-ahead fix (M4) is in §R above; Phase 5's open rows are in `open-items.md` §Q and §Z. No reopen trigger on
any of these.

**Fixed and walked** (smoke group BN, on the Mac and the Windows VM):
- **D6, one rule for every menu's keyboard mark — and the Linux plan's T12** — **fixed 2026-10-04** (`ef3711b`; BN 1–3).
  T12: a submenu opened by a click on a row still carrying the keyboard mark opened marked. Measured on `a6a7a76`: on
  Windows the first row came up marked, so it wasn't WebKit's; on the Mac the click dropped the focus to `<body>`
  instead (D10, below). `openedByKey()` counted a marked opener as a keyboard open; dropdowns and submenus now ask
  `lastInputWasKey()` alone, as context menus have since Phase 2b. So a toolbar button reached with Tab and then clicked
  opens its menu unmarked, reversing Phase 2b D5's "the dropdown keeps its opener rule".
- **D7, a select opened by a click takes the focus** — **fixed 2026-10-04** (`c38c750` + fixup `ef1855d`; BN 5). Found
  in the Mac walk (M1): WebKit gives a clicked button no focus, so a select the pointer opened got no keys and didn't
  close on an outside click. The trigger focuses itself in its click handler, and its mousedown is prevented so WebKit
  doesn't blur and close an open list first.
- **D10, a click, → or Enter on a submenu row the hover opened takes the focus in** — **fixed 2026-10-04** (`62d3bc5`;
  BN 6, by hand on the Mac). Found by D9's event logs: a real mouse rests on the row past the 150 ms hover grace, so the
  panel is open before the click; the click changed nothing, and on macOS the press had already dropped the focus to
  `<body>` (15 of 15 with the owner's mouse). `openPanel` now focuses the first row itself when the panel is already
  open.
- **D11, the submenu's "take the focus" flag is spent once used** — **fixed 2026-10-04** (`e8b78d2`, a fixup of
  `62d3bc5`; BN 6's last part). From change review pass 7, older than Phase 5: the flag was never cleared, so a later
  reopen by hover pulled the focus into the panel. The open/close effect clears it.
- **T10 / T11, a torn-off window opened off the screen** — **fixed 2026-10-04** (`4f493ef` + fixup `cac41ed`; BN 8).
  Found in the Mac walk (M1), each once: dropped near the bottom-right corner, the tab left its strip and no window
  showed (it came back after ⌘Q); a torn-off window opened at the drop point at the full 1280 × 800, mostly off the
  screen. The new window is now moved, and shrunk if bigger, into the work area of the screen under the drop point.
  Walked on the Mac and Windows; the shrink case on Windows only, a second display on neither.
- **T13, the output dock couldn't open before a command had run** — **fixed 2026-10-04** (`01930d2`; BN 7), against the
  recommendation to accept it. Its chevron was disabled until an op produced output, which also kept the dock's git
  prompt out of reach.
- **T6, `src/README.md`'s `keys.ts` line omitted `ctrlOrCmd` and `folderKey`** (older than Phase 5; M4 added `isMac`) —
  **fixed 2026-10-04** (`69f0ca1`, a fixup of `ef3711b`).
- **T18, the splitter count** — the Linux rendering row said "five splitters", but Unstaged / Staged isn't one;
  `open-items.md` §B now names them (`1afa0cb`).

**Accepted and closed:**
- **T2** Option+digit characters (¡ ™ £ ¢ ∞ § ¶ • ª º) are never type-ahead on macOS, even in dialogs where no view
  switch runs: D3's cost, so Option+1 / Option+2 keep switching the view.
- **T3** Option+Space adds U+00A0 to the type-ahead buffer on macOS; it matches nothing.
- **T4** ⌘+Option+letter now clears the type-ahead buffer instead of returning early; harmless.
- **T8** The Windows smoke profile follows the OS theme, since localStorage is private to the WebView2 profile:
  expected, not a bug. `smoke-cdp.md` says so (`1afa0cb`).
- **T12** History's grid / details and commit-details splits come back at their defaults after Changes → History (the
  sidebar and the side column keep theirs): the splits aren't stored. `smoke-cdp.md` no longer lists splitter sizes in
  localStorage (`1afa0cb`).
- **T16** A drag onto another window whose tab strip was hidden (one tab) did nothing; not repeated. By design: a
  window's only tab can't be torn off (smoke `:1659`), and adoption is Windows-only (D1, `open-items.md` §Q).
- **T17** An unnamed, hidden 500 × 500 window exists from launch on macOS, in every run; not from this repository's
  code. Noted in the walk record.
- **T19** Since D7's prevented mousedown, a field focused before blurs at the click, not at the mousedown; a press on a
  select dragged off and released elsewhere leaves the focus in the old field.
- **T20** Clicking a select no longer clears a text selection elsewhere (e.g. selected diff text).
- **T21** On Chromium the select's trigger may match `:focus-visible` after Tab then a click; nothing renders
  differently (the CSS cascade; reasoned).
- **T23** `cliclick`'s artifacts on the Mac: a lost mouseup, a missed pointerdown, a swallowed first click after opening
  Settings, clicks under 0.6 s apart paired; a real mouse never lost a click (D9's brief 4). Noted in the walk record's
  harness notes.
- **T25** One Repository › recents click did nothing, once, on the Mac (`cac41ed`); likely T23's swallowed first click.
- **T28** On WebKitGTK a menu's first item opened by a click matches `:focus-visible` (not on Windows), and nothing is
  drawn: the menu's highlight keys on `[data-kbd]:focus` alone. Menu CSS must keep keying on `data-kbd`, not
  `:focus-visible`. Measured on the Linux VM (`1e58f7c`, BN 1).

### Added 2026-10-06 — the fix batch

- **A hover that closes a focused submenu drops the focus to `<body>` (triage T22).** With the focus in a submenu
  (after a click or key on its row, Phase 5 D10), resting the pointer on another row of the parent menu closed the
  submenu; its rows unmounted and the focus fell to `<body>`, so the keys were dead until a click or Escape
  (Escape closes the menu and puts the focus back on its opener, marked). Measured 2026-10-04 on Windows
  (`02c04f6`, BN 6's last part: ↓ dead three times) and seen on the Mac the same day; reasoned to happen on every
  OS. **Fixed 2026-10-06** for the fix batch (row 1, D1): the parent row is refocused before the hover close.
  Walked 2026-10-06 (BP 1, pass, on Windows and the Mac): `docs/archive/walks/2026-10-06-bp-walk.md`.

## AA. Added 2026-10-05 — Tauri 2.12 triage

Ruled by the owner 2026-10-05, after the group BO walks and its round 2 (BO 11–13); detail in
`docs/archive/plans/2026-10-04-tauri-2.12-plan.md` ("Triage (2026-10-05) and its fixes") and
`docs/archive/walks/2026-10-05-group-bo-walk.md`. Numbers are the running triage list's; R-numbers are round 2's.
No reopen trigger on any of these.

**Fixed:**
- **R6, a second launch with every window minimized opened at the minimum size, not the default size** — fixed
  `701ccf5`. With every window minimized there is no cascade reference, and the size was read from the minimized
  `main`, which reads near zero; a minimized `main` is now skipped and the builder's default size (800 × 600) used,
  as when `main` is gone.
- **#14, macOS WebKit: Enter after Escape on a click-opened menu does nothing** (title corrected from "macOS /
  Linux" — the bug is macOS-only, C1 measured that Linux WebKitGTK focuses a clicked button). macOS WebKit gives a
  clicked button no focus, so after Escape returned the focus to the opener, Enter on it (which should reopen the
  menu) did nothing; seen in the Mac walk. Deferred 2026-10-05. **Fixed 2026-10-06** for the fix batch (row 3,
  D3, D17, D19, D20, D22, D24, D26, D31, D32): the `Menu` wrap records the clicked trigger and whether it already
  had the focus, and `useRestoreFocus` takes it as the opener instead of `<body>` on macOS WebKit; no script
  focus is needed, since the first item takes the focus at once. Walked 2026-10-06 (BP 3, pass, on the Mac;
  Windows and Linux as regression looks only, the fix being macOS-only):
  `docs/archive/walks/2026-10-06-bp-walk.md`.

**Accepted and closed (round 1):**
- **#13** Mac `cliclick c:` jumping after keyboard input twice misbehaved in BN 1 (no menu / first item marked);
  clean with `m:` first; likely the driver, unproven.
- **#17** BO 8: whether OK on the "is running" box closed the app through Restart Manager or a plain kill can't be
  told from the walk (the log is buffered, no exit line); the app saved its state on exit either way.
- **#18** BO 8: a pre-existing OneDrive desktop `T4 Git UI.lnk` was rewritten by the setup's passive (`/P`) runs.
- **#21** tao 0.37.1's `set_visible` focus change: the app sets no `with_focused(false)`.
- **#22** `opener`'s `Error::Win32Error` type change: the app doesn't use it.
- **#23** VC-runtime bundling, new in this bump but opt-in, stays off.
- **#24** `libpipewire`, newly excluded by linuxdeploy: 0.10.18 bundles none anyway.
- **#25** `npm update`'s `save` setting wasn't set; `package.json` is unchanged.
- **#26** The local AppImage built on 26.04 takes `plugin-appimage` and the `linuxdeploy` runtime unpinned from
  `continuous` — fine for a walk build.
- **#27** Offering the digest check inside D7 instead of at triage (pass 9 nit 4): not taken; superseded by #37's
  fix (the dry run's `--check`).
- **#28** 0.10.8 shares the app's identifier and may have run its own launch update check during BO 9; the store
  was restored after.
- **#30** Ragged wraps in the plan at lines 49, 81, 111, 116, 197, 313, 317 (render fine).
- **#31** A plan row named two ways ("The tauri-cli 2.12.0 bump" at l.9 vs. "tauri-cli 2.12.0 bump" at l.240), the
  same row.
- **#32** The coder changed the plan's Status to "Final" and wrote "gates ran" before they ran (they then passed).
- **#33** `npm update` took newer non-Tauri packages too: `@types/node` 26.6.4, `jsdom` 30.1.2 (transitive
  `data-urls` 7→8, `tr46` 6→7 majors), `lucide-react` 1.52.0, `react-resizable-panels` 4.14.2, `vite` 8.3.2,
  `vitest` 5.0.3; `why-is-node-running` 3.2.1 stayed below 3.2.2 (vitest pins it).
- **#34** The AppDir check hardcodes the product name "T4 Git UI": a rename would fail it loudly, not silently.
- **#35** `npm run build`'s Vite 500 kB chunk warning, not compared against `main`.
- **#36** `main.rs`'s test is near-tautological (`then_some`), as the plan asked for.
- **#39** N5's unmeasured case: a Linux `user-dirs.dirs` naming a deleted Downloads folder — GTK's own fallback not
  tried (the Mac falls back to home).
- **#40** `open-items-done.md` §P closes the tauri-cli 2.12.0 bump row before the push, the dry run or the
  release — left as is.

**N6's two accepted limits (its design, from the plan's Records paragraph):**
- A move in the last ~300 ms before Quit is lost (the settle timer's window).
- A window quit in full screen comes back windowed, at its last normal rect.

**Accepted and closed (round 2):**
- **R2** The cascade from a maximized window on Windows lands with a visible offset of 23 px across / 16 px down,
  not the full 32 (an 8 px invisible border plus a shrink to the work area). Measured in BO 12.4.
- **R3** The restore/cascade unit tests cover the helper functions, not the Tauri wiring around them; the walks
  (BO 11, BO 12) cover the wiring.
- **R4** A non-finite rect size (only reachable from a 0 scale) makes `read_layouts` drop the whole session, not
  just the bad entry.
- **R5** `runtime-wry`'s `rx.recv().unwrap()` (`lib.rs:2647`) could panic the single-instance callback thread if a
  second launch races the event loop's exit — upstream, not this app's code.
- **R7** The centre lookup used for `screen_at` takes the logical width on Windows, so a point can read nearer the
  top-left than the real centre above 100% scale; always still inside the right monitor.
- **R8** `screen_at`'s fallback, when a rect's point is off every monitor, is `main`'s monitor, not the reference
  window's.
- **R9** `AppState::moves` (N6's per-window settle-timer generation count) is never pruned: one `u64` per window
  label per session.
- **R10** N9's `resolve_dest` edge cases: `""` resolves to home, `"/"` to root, and a non-UTF-8 destination is
  refused.
- **R11** `main.rs` doesn't clear a stale inherited `T4_HOST_*` variable; `host_env` still strips the two names
  from a child it starts itself.
- **R13** WebKit's own helper processes (`WebKitWebProcess`, `WebKitNetworkProcess`) carry `T4_HOST_*`, since
  WebKit spawns them itself, not through `host_env`.
- **R16** Windows system-menu mode (a lone Alt tap, or a window's system menu left open) holds a second launch's
  new window hidden and its `WM_CLOSE` unanswered until the mode ends — the standard Win32 modal loop, predating
  2.12 (diagnosed as BO 12.2's "hang", see the walk record).

**Accepted and closed (the v0.10.19 gate, `docs/archive/walks/2026-10-05-v0.10.19-release-gate-linux.md`):**
- **G1** A new stderr line after the update, "A connection to the bus can't be made" (source not identified, likely
  `atk-bridge` under the private bus): harness noise.
- **G2** The editor opened on Xvfb instead of the real desktop, unlike the v0.10.18 gate: a harness difference
  between the two runs, cause not traced.

## AB. Added 2026-10-06 — ssh fail-fast: accepted, closed

Ruled by the owner 2026-10-06, in the `ssh-fail-fast` triage (`docs/archive/plans/2026-09-27-ssh-fail-fast-plan.md`,
"Execution and rulings"). No reopen trigger on any of these.

- **T2** The Clone dialog's own frontend-built preview (and the "$ git clone …" line) shows the typed password —
  the user's own input, also visible in the URL field.
- **T3** `display_cmd` shortens any URL-like argument carrying userinfo, not just a clone URL (e.g. a commit
  message containing a URL with a username).
- **T4** An unescaped `/` in a URL's password isn't stripped by `redact_url`.
- **T5** `GitError::AuthFailed`'s message is the bare cause, clone-only today (any non-clone command returning it
  would toast the raw cause word, such as "hostKey").
- **T6** Ops reporting through `cli_failure` (rebase -i, checkout -b, worktree remove, tag -a) keep the plain
  "authentication failed", with no cause.
- **T7** Other spawns via `host_command` (`git --version`, `history.rs`, tools, `conflict.rs`) get no `setsid`;
  believed not to reach ssh.
- **T9** The Rust test uses hand-written stderr lines, and an abbreviated/rebuilt changed-host-key banner (not
  captured from a real sshd).
- **T12** The reviewers' and coder's "fine" list across review passes 1–4: test row counts; rustfmt reformatting
  untouched variants; README line drift; a rustc OOM that passed on rerun (toolchain, not code); the `stage.rs`
  quoting side effect from switching to `display_cmd`; git's own ssh `-G` probe also hitting the stub (harmless);
  a cancelled GCM dialog reading as `NoCredentials` (an accepted limit); and a tester's own mangled-path warning.
- **The parent-folder ruling:** a failed clone leaves an empty parent folder that git created, when the chosen
  parent didn't exist before.

## AC. Added 2026-10-06 — the restore hang's close-out and the v0.10.20 gate: closed

Ruled by the owner 2026-10-06, in the triage after the records' review
(`docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`,
`docs/archive/walks/2026-10-06-v0.10.20-release-gate.md` and its `-linux` record). No reopen trigger on any of these.

- **Updater 2.13's install path (the install half of the §Q row, D6 (a) of the Tauri 2.12 plan).** Proven at the
  v0.10.20 gate: 0.10.19's own updater (tauri-plugin-updater 2.13) installed 0.10.20 on Windows, macOS and the Linux
  AppImage, each restarting by itself. The row's other half, N6's Windows update-path persist, stays in
  `open-items.md` §Q for the v0.10.21 gate (closed 2026-10-07, §Q above).
- **The §Q row "the breaker can trip without a crash"** dropped its reopen trigger "the §O fix lands (re-check)": no
  fix is coming. Its other trigger stays.
- **Bare file-name mentions of the restore plan** in three archived plans (the triage plan, the pr18 fix-batch and
  pr18-windows plans) carry no path to rewrite; left as history.
- **AZ 6 on Linux: the menu opened on the grid's last visible row** wasn't walked (that row held other refs); the
  long-branch row in a 560 px window stood in, and the menu still moved up.
- **The stall wasn't checked on native Wayland** (no input tool on the VM) **or on desktops other than GNOME**;
  §Q's T26 reopen trigger covers it.
- **The v0.10.20 Linux gate's ssh check didn't run "no key loaded at all"**: unloading the key would change the VM
  user's agent session. The unit tests and the ssh fail-fast walks cover `noCredentials`.
- **The archived restore plan's body still reads pending in places** (its Status, the T7/T17/T19/T20/T23 rows,
  Order items 4–5); its status line and Outcome section say done.
- **T27's reopen trigger ("a walk under a window manager measures it") is now reachable** with openbox; nothing has
  fired. No action.
- **The plan's Outcome calls "0 hangs in 50 launches" superseded**, though job 4's 0 of 50 restores literally meets
  it. Wording only.
- **Review "fine" items:** the macOS gate record names only this repository's tab; the release-run facts (run ids,
  the Actions incident, assets, signatures) come from the session's own `gh` queries, not the VMs' reports.

## AD. Added 2026-10-06 — the fix batch: closed

Ruled by the owner 2026-10-06; detail in `docs/archive/plans/2026-10-06-fix-batch-plan.md` (row 2) and the walk record
`docs/archive/walks/2026-10-06-bp-walk.md` (BP 2). No reopen trigger.

- **After the Fetch dialog submits, the focus lands on the page body, not back on *Fetch options*.** Seen on the
  Windows VM (a local build of `cc6d58f`, over CDP, 2026-10-06): a keyboard user starting a fetch from the dialog
  lost their place — likely because the opener was disabled while the op ran. **Fixed 2026-10-06** for the fix
  batch (row 2, D2, D20, D21, D29): `Dialog` refocuses a disabled opener once it is enabled again. Walked
  2026-10-06 (BP 2, pass, on Windows, the Mac and Linux under openbox): `docs/archive/walks/2026-10-06-bp-walk.md`.
  The Mac's ring after a mouse submit/Cancel is D36, `open-items.md` §AE.

## AE. Added 2026-10-06 — the fix batch: accepted, closed

Ruled by the owner across the fix batch's plan review passes (`docs/archive/plans/2026-10-06-fix-batch-plan.md`, *Not in
this batch*, D18, D22, D25, D29, D30) and its change review triage (T2–T5) and BP walk (W2,
`docs/archive/walks/2026-10-06-bp-walk.md`). No reopen trigger on any of these.

- **D18** a tab switch while the Stashes browser is open keeps its preview in the snapshot of the tab left
  (`tabsStore.ts:120`, `:71`, `:99-103`); rare (the scrim blocks tab clicks, and shortcuts are off while a dialog is
  open).
- **D22** the Settings gear's Cancel still returns the focus to `<body>` on macOS WebKit (on Linux the click
  focuses the gear, so Cancel returns to it — inferred; C1 measured a plain button); it's an `IconButton`, never
  disabled, so row 3's fix doesn't reach it. macOS-only.
- **D25** the compare guard via `selectSelectedOid` also reads null while the selected row's page is still loading
  (`repoStore.ts:610-612`), so a walk restart while the Stashes browser is open can drop a valid compare on
  dismiss; the result is the plain commit instead of the compare. Not measured to reproduce.
- **D29's two residual limits (row 7):** a stale `undefined` with no restart following can leave `selectedIndex`
  on a renumbered row (inferred, rare); and the misleading *Not in the current view* toast on an IPC error from
  `revealOid` stays.
- **D30** with the working-tree row already selected and a sidebar stash preview (`Sidebar.tsx:521`), opening the
  Stashes browser and a conflicted Apply/Pop inside it (`opsStore.ts:250` → `selectWorkingTree()`, which clears
  `preview`, `repoStore.ts:512`) leaves `wtSelected` true→true, so D28's false→true check doesn't fire and Escape
  restores the old stash while the grid shows the working tree with conflicts. Reasoned from the code, not run;
  rare (three conditions together).
- **T2** Alt+digit from a text field the view switch removes (History's search box on Alt+2, the commit message on
  Alt+1) leaves the focus on `<body>`, same as the grid does today. Window shortcuts still work; the draft is kept.
- **T3** RefChips' "+N more" button: a right-click lands on the inner Chip, whose own title `closest()` strips, so
  the button's own "N more refs" tooltip can still cover the menu. Inferred, cosmetic.
- **T4** Row 2's optional `Toolbar.test.tsx` Host integration test for the Dialog observer wasn't written;
  `Dialog.test.tsx` covers the observer.
- **T5** A commit with an empty author name (imported history only), recycled onto an unloaded commit while its
  menu is open, gets the old " <email>" tooltip back until the page loads. Same mechanism as the row-4 fix, not a
  regression.
- **W2** A typed-but-unapplied History search query was dropped by a view switch, on the Mac (BP 12's walk);
  pre-existing? unknown.

## AG. Added 2026-10-07 — checkout-remote-elsewhere: fixed and accepted, closed

Ruled by the owner in the triage of the checkout-remote-elsewhere change (plan
`docs/archive/plans/2026-10-07-checkout-remote-elsewhere-plan.md`, its change reviews and the BQ walk,
`docs/archive/walks/2026-10-07-bq-walk.md`). The rows below were accepted, with no reopen trigger on any of them; the
ones fixed in the triage follow them.

- **T4** With 2+ local branches tracking a remote ref, any one of them sitting at the commit drops the remote from
  the Merge list (on `main` only the first match counted). The same commit stays mergeable under the local name;
  follows D-multi.
- **T6** (not a finding) The review read the dialog's focus return as possibly landing on a recycled grid row after
  the ahead/behind await; `menu.el` is the grid itself on both paths (`RevisionGrid.tsx:64` right-click, `:140`
  Shift+F10, whose handler is on the grid `<div>`), never a row.
- **T9** `force` (`-B`) without a branch name is a silent no-op in both arg builders; documented, tested, and no
  caller passes it.
- **T10** The Tauri `checkout` command's `force: bool` is required while `ipc.checkout` defaults it; every call goes
  through `ipc.checkout`, as with `track` and `detach`.
- **T11** `actions.test.ts` mocks `ipc.resetBranch` only to assert the checkout action never calls it: a guard
  against the old two-step move coming back.
- **T16** A tracker held in another worktree can be offered before `linked` loads; git refuses it and nothing moves.
  The existing *Reset `<branch>` to `<remote>`…* item behaves the same.
- **T18** `--end-of-options` before the target is the same for `-B` as for the existing `-b`; older-git quirks
  apply to both, and the walks' git 2.55 / 2.53 ran it.
- **T20** The BQ fixture's commit dates differ between cases: on the Windows walk one row read "11m ago" among
  "5m ago" rows. The cause is unknown; the script itself runs in seconds. No row depends on dates.
- **R1** *Reset other local to <remote>…* opens the reset picker titled "Reset branch", as the plain *Reset
  local…* does; unlike its checkout sibling (W5, now "Checkout other local branch"), the title never said
  "local", so it doesn't contradict the item.

Ruled 2026-10-08 on the docs review of the squashed commits (A3 was fixed: the fixture header now says multi and
trio have several branches and dirty shares `shared.txt` on purpose):
- **A1** BQ rows 2–4 were walked only on `201f136`, before T1; the single-candidate confirm dialog with the
  moved-branch check is unit-tested (`dialogs.test.tsx`), not walked. The check itself is shared and was walked
  through rows 1, 5 and 7.
- **A2** The BQ intro and ticks cite pre-squash hashes and the `checkout-remote-elsewhere` branch, as BP does with
  `fix-batch`; the squash map below covers them.
- **A4** The `mk` helper in `bq-fixture.sh` runs to ~130 characters; shell fixtures aren't held to 120.
- **A5** The plan's "What's there today" and Step 8 describe the code before the build (base `98c04ff`): a dated
  starting point, kept as is.
- **A6** T7 (open-items §AG) cites `crates/git-core/src/cli/ops.rs:749-750`, where the toast's message is picked;
  the `error` line it uses is found a few lines earlier in the same function.
- **A7** D2 records the one-vs-several rule as ruled; T5's "other local" refinement is its own ruling.
- **A8** Some plan paragraphs wrap narrower than 120 after edits in different passes; renders the same.
- **A9** On the Linux re-walk an XTEST right-click on a row scrolled out of view did nothing: the History grid is
  virtualized, so no row was drawn there. A harness artifact; a user can't click a row they can't see.

**Fixed in the triage.** Code in `8944725` (T1, T5, T8, T14), `af99b76` (T1's follow-ups) and `439cf94` (W5, N1);
the plan's own wording (T12, T13) in `63e4bb5`.
- **T1** A move refuses if the branch moved since the counts were taken: "<branch> moved since you looked — try
  again", and git never runs. Walked as BQ 7.
- **T5** Several trackers beside a current one read "other local": *Reset other local to <remote>…* and *Checkout
  other local…*. Walked as BQ 8.
- **T8** The picker's confirm button reads "Checkout" on a fast-forward pick, not "Checkout and reset". Walked in BQ 5's
  re-walk.
- **T12** The plan named `ResetToRemote` for the candidates; the code uses `CheckoutToRemote`.
- **T13** D1's reason was worded for the old two-step move (`git branch -f` then `git checkout`).
- **T14** The `commitBranchActions` comment said the current tracker can be checked out; it gets the reset only.
- **W5** The "other local" picker was titled "Checkout local branch"; it now reads "Checkout other local branch".
  Seen on the BQ re-walk; unit-tested, not walked.
- **N1** The moved-branch check's backend comment said the oid came "from the menu"; it now says "where the counts
  were taken", which covers the picker too.

**Squash map.** The plan, the BQ walk record and the rows above cite the branch's pre-squash commits; the branch
was squashed into three on 2026-10-08 (tree identical, rehearsed in a throwaway worktree), the docs review's fixes
folded into the two docs commits:
- `1cc061d` (feat, all code and tests) ← `62e2c30`, `1c26d9a`, `e048be4`, `dd863a5`, `0e5503f` (its code part),
  `4f0d3a4`, `8944725`, `af99b76`, `439cf94`.
- `4cf43a7` (smoke group BQ, fixture, walk record) ← `201f136`, `3784d36`, `8f0847b`.
- `a6d9b7a` (plan and records) ← `ddd9b87`, `38f8526`, `0e5503f` (its plan part), `63e4bb5`, `afc87bf`.
- The walks' builds: `201f136` is the code before the triage fixes (`8944725`, `af99b76`, `439cf94`); `3784d36`
  is the code before `439cf94` (the "other local" picker's title, unit-tested, not walked).

**Closed 2026-10-08 — the app-wide fixes** (plan `docs/archive/plans/2026-10-08-app-wide-fixes-plan.md`, walk record
`docs/archive/walks/2026-10-08-br-walk.md`, smoke group BR). The four rows §AG deferred on 2026-10-07; §AG has no
open row left. Hashes are the branch's pre-squash commits.
- **T7: a failed op's toast cut git's error at its colon — fixed.** An `error:` / `fatal:` line ending in `:` now
  carries the indented file names after it, the first three then "and N more" (`3a2c7d7`). Walked as BR 1 on
  Windows and Linux. Its two-block limit is in `open-items.md` §Q.
- **T15: a checkout during a resolved-but-uncommitted merge quietly abandoned it — fixed.** The row was wider than
  written: plain checkout had no state guard on any path, not only the commit menu, and git also silently drops a
  resolved cherry-pick or revert (measured, git 2.55). The backend `checkout` command now refuses mid-merge,
  cherry-pick, revert or rebase, under the op lock and before the moved-branch check; a bisect still allows it
  (`69b4c5e`). The unused `create_branch --checkout` path, which would have skipped the guard, is gone (`9b2f4ac`,
  D6). Walked as BR 3 (five entry points) and BR 4 on Windows and Linux.
- **T17: a dialog left open across a repo switch would act on the new repo — not reachable.** Every switch closes the
  dialog first: `show()` (`src/store/tabsStore.ts:69-74`) for `activate` and `closeTab`, and `openTab` itself
  (`:99`), with no gap before the new repository is set; the tab strip is under the dialog's scrim and shortcuts
  are off while a dialog is open. A test now pins it (`2f1155a`).
- **T19: the status bar showed "Clean" next to "1 unstaged" — fixed.** "Clean" named no operation in progress; it
  now shows only beside a working tree known clean (`freshStatus`), and the design canvases and style guide follow
  (`38864f6`, `1efe5f5`). Walked as BR 2 on Windows and Linux. Its accepted edges (the right side's shift, a
  moment of stale counts after a merge commit, the bisect bar) are in `open-items.md` §Q.

Accepted, closed, in the triage of the BR walk (2026-10-08), no reopen trigger:
- **W3** An error toast stays up until dismissed (BR 1's stayed over a minute): error toasts don't expire, by
  design (`src/store/toastStore.ts:81`).
- **W4** The mid-operation refusals write no app-log line, as no refusal does (BQ 7's "moved since you looked"
  neither); the toast is the only trace.
- **W5** The commit's dock line shows the temp message file's full path, the local user name included
  (`C:\Users\<name>\AppData\Local\Temp\t4-commit-msg-….txt`). Local UI only; pre-existing.

**Squash map.** The plan, the walk record and the rows above cite the branch's pre-squash commits; the branch was
squashed into four on 2026-10-08 (tree identical, rehearsed in a throwaway worktree):
- `c444fb8` (fix, all code and tests) ← `3a2c7d7`, `69b4c5e`, `9b2f4ac`, `38864f6`, `2f1155a`, `2f898b1` (its test).
- `1e55e6b` (style guide and canvases) ← `1efe5f5` (its design part), `2f898b1` (the style guide), `5a88649`.
- `50649a8` (smoke group BR and the walk record) ← `1efe5f5` (its smoke part), `2f898b1` (its smoke parts),
  `17a62a8`.
- The plan and records commit ← `a634cbb`, `1efe5f5` (its plan note), `77295c1`, and this map.
- The walks' build, `5a88649`, has the squashed code as is: only docs changed after it.

## AH. Added 2026-10-09 — the activity indicator: accepted, closed

Ruled by the owner in the plan reviews and the triage of the activity indicator (plan
`docs/archive/plans/2026-10-09-activity-indicator-plan.md`, walk record `docs/archive/walks/2026-10-09-bs-walk.md`,
smoke group BS). Accepted, with no reopen trigger; the ones with a trigger are in `open-items.md` §Q and §AH.

- **D4** The activity bar shows behind stash drop / clear's native confirmation: `ops.busy` is held then on purpose
  (`actions.ts:104-131`), so a second drop can't hit a shifted index; the status bar already says so.
- **D9** A `full` dialog (the commit dialog, Stashes, the diff view) covers the bar but for its 16 px ends, which the
  scrim dims (`.scrimFull`'s padding). Measured on the Windows BS walk, hit-tested on Linux.
- **D12** The *Opening…* overlay's label switches on a subfolder open ("Opening src…", then "Opening repo…" once
  the backend names the repository), and with two opens in flight the first to finish clears it while the other
  still loads, as `repoStore.openRepo` already did. Rare and cosmetic; counting opens would risk a stuck overlay.
- **S5** After a second window closed with its frame's ×, `layout.json` still listed it (the Linux BS walk, read
  about 3 s after the close): by design, a closed window keeps its place for `CLOSE_GRACE` (4 s,
  `src-tauri/src/commands/window.rs:46-52`) so a close-all one window at a time, or a crash right after a close,
  still comes back whole; a timer then rewrites the file without it (`:704-733`). Checked on Linux the same day: the
  window still listed 1 s after the close, gone at 6 s, the rewrite 4.06 s after it.
- **S3** The command palette's input lost the focus on the Windows BS walk: a harness artifact (a CDP click on an
  option scrolled out of view lands on nothing). Checked twice on the same build, with real input and on
  `perf-synth`'s 690 options: the input takes the focus every time.

**Fixed in the triage.** Found on S3's checks: a click on a palette group header or the footer line moved the focus to
`<body>`, the palette left open but deaf to typing and Esc. The palette now gives the focus back to its input on the
mouse's release whenever the input lost it — a click, a right-click, or a press dragged out over the scrim, the last two
raised by the fix's review and covered on the owner's ruling (`7e4fad1`, then the release handler). Its keyboard twin,
also from that review and fixed on the owner's ruling: Tab in the input moved the focus to the list or out of the
palette; Tab and Shift+Tab now stay in the input. Walked as BS 4 on Windows with real input.

Not acted on, confirmed by the owner:
- **P13** (the plan's review pass 13, a nit not acted on) The plan's status line counted the style guide ruling
  under "every decision taken as recommended"; it was, so the wording stands.
- **B1** (the BS 4 walk's first side observation) The command palette's backdrop (`--scrim`, 50 % black) barely shows
  behind it in the dark theme (a CDP screenshot on the Windows BS 4 walk). Dark-on-dark dimming is subtle by nature; the
  palette stands out on its own.

**Squash map.** The plan, the walk record and the rows above cite the branch's pre-squash commits; the branch was
squashed into five on 2026-10-09 (tree identical, rehearsed in a throwaway worktree):
- `006107a` (feat, the bar and the opening overlay, code and tests) ← `9d8558a`, `6465024`, `621e18f` (its tests).
- `11502b6` (fix, the command palette's focus) ← `7e4fad1`, `834defa` (its test), `62cd8ff`, `86e2032`, `9ebd391`,
  `ca55ef5` and `1983863` (their tests).
- `a04076b` (style guide, README and canvases) ← `f87c804` (its design part), the README parts of `621e18f`,
  `41ff87b`, `ca55ef5` and `1983863`.
- `5676208` (smoke group BS and the walk record) ← `f87c804` (its smoke part), `d7b9ca1`, `621e18f` (its smoke
  part), `41ff87b`, `e90b62f`, `41884df` and the later walk-record and smoke commits.
- The plan and records commit ← the plan's review commits (`145785e`–`e1fd07a`), the triage and records commits, and
  this map.
- The walks' builds: `41884df` has the squashed bar and overlay code as is (only the palette changed after it);
  `86e2032` is the palette fix before Tab; `9ebd391` is the shipped code (later commits changed tests and docs only).

**Fixed 2026-10-17, by the per-tab view** (plan `docs/archive/plans/2026-10-17-per-tab-view-plan.md`, walk record
`docs/archive/walks/2026-10-17-bw-walk.md`), moved here from `open-items.md` §AH:
- **The History / Changes view is one per window, not per tab** (seen on the Windows BS 4 walk and again on the #32
  walk, `docs/archive/walks/2026-10-16-npm-group-32-walk.md`; reopened 2026-10-17). Fixed: each tab keeps its own
  view, in its session snapshot; a new tab starts on History. Walked as BW 1–12, all pass. Fixed in `598dc5e`.
- **A tab dropped in from another window switches repositories mid-op** (`onTabAdopt` and `onTabSpawnFailed` called
  `openTab` with no `refusedWhileRunning` check, so a drop during a fetch put another repository on screen while the
  op ran). Fixed: the drop waits for the operation, the whole commit and any open dialog, with a toast meanwhile
  (`openWhenIdle`, Design 12 of the plan). Walked as BW 12, and again after the drop-slot fix. Fixed in `598dc5e`.

## AI. Added 2026-10-09 — v0.10.23's update walk: closed

Found walking the in-app update on Windows (`docs/archive/walks/2026-10-09-v0.10.23-update-walk.md`); closed by the
owner on 2026-10-15 after the next update walk (`docs/archive/walks/2026-10-15-v0.10.24-update-walk.md`).

- **The update's restart took 9.1 s, not 4 s.** From the click on Update to the new process's first log line, against
  4 s on the 2026-10-08 walk; the download itself took 2.0 s (1.6 s then). Where the rest went (installer or launch)
  wasn't measured. Reopen trigger was the next update walk over 8 s again: 0.10.23 → 0.10.24 took 3.9 s to the first
  log line (download 0.3 s, `work` reopened at 4.1 s). That walk didn't watch the installer window, so the 9.1 s stays
  unexplained; a VM's first-run scan of the new exe remains a guess.

## AJ. Added 2026-10-09 — the runner exit paths: accepted, closed

Ruled by the owner in the plan reviews and the triage of the runner exit paths (plan
`docs/archive/plans/2026-10-09-runner-exit-paths-plan.md`, walk record
`docs/archive/walks/2026-10-09-runner-exit-paths-walk.md`). Accepted, with no reopen trigger; the ones with a trigger
are in `open-items.md` §Q and §AJ.

- **Q3** A failed `child.wait()` ends the dock row with `Exit { code: -1 }`, which opens the dock (`reveal`,
  `src/store/opsStore.ts:101`) beside the op's error toast: the double message D1 avoided for a failed spawn. Both
  messages are right; a failed wait is near-impossible (inferred: nothing in the app provokes the OS wait call
  failing).
- **Output with no newline is rescanned on every read.** The runner's pump keeps an unterminated tail in `pending`
  and `drain` rescans all of it after each 8 KB read (`crates/git-core/src/cli/runner.rs`, `pump` / `drain`): O(n²)
  in the length of a `\n`-less stream or a very long line; the output queue's bound (in lines) doesn't cover it. No
  built-in `-z` command hits it (a grep for `-z` / `--null` finds three): file history's `git log … --name-status -z`
  (`log/history.rs:31-41`) writes a `\n` after every commit (measured, `od -c`), the status scan has its own reader
  (`status.rs:353-358`), and staging's `-z` is git's input. Whether a built-in command can stream one very long line
  wasn't checked. A typed Run command would be slow with `-z` output (`git ls-files -z` on a big repository) or a
  very long line (`git log -p` of a minified file); not measured. The fix, if it's ever wanted: a scan cursor, so a
  read scans only its new bytes. First deferred in the triage on the inference that file history had no `\n`; the
  review of the triage records measured otherwise, and the owner then accepted it.
- **N4** `a_slow_receiver_loses_nothing` and `a_slow_emitter_loses_nothing` (`crates/git-core/src/cli/runner.rs`)
  guard the bounded queue (nothing lost under backpressure, and Q1's margin); they would pass with the old unbounded
  queue too. The bound itself is covered by `a_full_queue_holds_the_pump`, `stop_ends_a_held_pump` and
  `cancel_ends_an_op_with_a_full_queue`.

**Squash map.** The plan, the walk record and the rows above cite the branch's pre-squash commits; the branch was
squashed into four on 2026-10-09 (tree identical, rehearsed in a throwaway worktree):
- `2b0107b` (v0.10.23's update walk) and `026c59e` (open-items §AI): kept as they were.
- `4e76d6c` (fix, the runner's exit paths and its bounded queue, code and tests) ← `76dd6e9`, the code parts of
  `62cde86` (the review's test and doc fixes) and `bcd0d05` (`DRAIN_CAP`'s doc).
- The plan and records commit ← `a7d92b1` (the plan), the plan parts of `62cde86` and `bcd0d05`, `b27c10c`, the walk,
  triage and records commits (`2e4ad7d`–`602c560`), and this map.
- The walks' build: `b27c10c`'s code is the shipped code (every later commit changed docs only).

## AK. Added 2026-10-13 — the commit-message rules: accepted, closed

Ruled by the owner in the triage of the commit-message rules commits (the parked plan
`docs/archive/plans/2026-10-13-rewrite-commit-messages-plan.md`). Accepted, with no reopen trigger; the ones with a
trigger are in `open-items.md` §AK.

- **The parked plan's status block wraps short of 120.** Lines 3–23 leave room for the next word on several lines. The
  owner ruled the parked plan's wrapping be left alone, and `docs/reflow.mjs` refuses the block (§AK's reflow row).

## AL. Added 2026-10-15 — checkout-remote-first-group: fixed and accepted, closed

Ruled by the owner in the change review and triage of
`docs/archive/plans/2026-10-15-checkout-remote-first-group-plan.md`. Fixed in the review loop: R1, the single Reset row
ran the remote's short name, now its full ref (`d350915`); the Fast-forward row's icon, Merge's at first, now a
fast-forward one (`7bb97e1`). Fixed from the BT walk (`docs/archive/walks/2026-10-15-bt-walk.md`): O1, older than this
branch, History kept blank "—" rows after a reload that dropped commits, because a restart keeps the old total and a
complete page could only grow it while the walk's own progress event was dropped on a small repository (`repoStore.ts`
`fetchPage`; now a complete page's total stands, `2035491`). Accepted, with no reopen trigger; the one with a trigger is
in `open-items.md` §Q.

Fixed in review loop 2 (after the squash): R2, *Checkout `origin/x`* and *Fast-forward* now refuse a remote ref moved
off the clicked commit since (plan Design 10, `8d62619`); the commit menu's late-answer flag, which duplicated the
`inHead === menu` check, is dropped (`6ff01ee`); tests for the second group's separators and the "Already in" greying
cases (`2e9fa72`). Deferred: the late `log://progress` row, `open-items.md` §AL.

- **The checkout dialog's spec carries `short`, a field the plan didn't list.** The title adds "as `<branch>`" when
  the branch isn't named like the remote branch, and that takes the remote branch's own name; testing the remote's
  suffix instead would misread remote branches with a `/` in their name.
- **The picker is titled "Checkout `origin/x`", with no "as".** Like the menu item that opens it; its list names
  each branch.
- **Only the picker's spec gained the commit's `oid`.** The plan said both dialog kinds; the single-branch dialog is
  handed its counts and never asks for them, so the field would go unused there. (Superseded by R2: both specs carry
  it now, for the guard on the remote ref.)
- **The picker lists branches in the snapshot's (ref) order.** The current branch isn't pinned first.
- **The "Already in `main`" greying can go stale.** It's asked once per menu open; if HEAD moves while the menu is
  open, the rows reflect the old HEAD until it's reopened. A stale enabled row only gets git's "Already up to date";
  a stale grey one can't be clicked until the reopen.
- **O2: a dialog's command preview is cut with an ellipsis at 1280 px** ("Runs git checkout -B div…"); the full
  command is in the DOM. Every dialog's preview line already behaves so.
- **O3: a current branch matched by short name only keeps Merge and Rebase onto.** With no upstream there are no
  snapshot counts, so no Fast-forward row (RB), and Merge / Rebase onto `origin/x` stay beside *Checkout `origin/x`*.
  As designed.
- **The checkout dialogs carry both `remote` and its full ref `target`** (review loop 2). `target` is always
  `refs/remotes/${remote}`, and the toast strips the prefix again; explicit, kept.
- **No command-level test of the R2 guard** (review loop 2). `refs::expect_ref_at` has a real-git test and the
  front-end tests show the clicked oid reaching `ipc.checkout` / `ipc.merge`, but nothing fails if the `checkout` or
  `merge` command skipped the check or ran it after git (`src-tauri/src/commands/ops.rs`). Same as `expect_branch_at`:
  the repo has no harness for a command's own ordering.
- **The R2 guard is not walked** (after the v0.10.24 release). BT and the O1 re-check ran on builds from before review
  loop 2; R2 is covered by `refs::expect_ref_at`'s real-git test and the front-end tests of the clicked oid reaching
  the backend. A walk would need a fetch from outside the app while a confirm dialog is open.
- **v0.10.24's in-app update walk: done.** 0.10.23 → 0.10.24 on the Windows VM, all three of smoke group AC's rows
  pass (`docs/archive/walks/2026-10-15-v0.10.24-update-walk.md`).
- **The recents can hold one repository under two drive-letter spellings** (that walk). Its hand-written seed
  `C:\tmp\t4\work` sat beside the app's own `c:\tmp\t4\work`, both listed. The app writes every repository path with
  a lowercase drive letter (`normalize_workdir_string`, `crates/git-core/src/repo.rs`) and the recents match exactly
  (`recentsStore.ts`), so only a hand-edited `recents.json` gets both; reasoned from the code.
- **No macOS walk of group BT** (after the v0.10.24 release). BT checks the menu's logic and the git commands it runs,
  which don't depend on the OS; Windows (WebView2) and Linux (WebKitGTK, the engine macOS uses too) were walked, and
  the repo has no scripted macOS harness. Group BQ, the same menu's earlier change, was walked on the same two.
- **git resolves the remote ref again after the R2 guard** (review loop 2). The check runs under the app's op lock,
  but a fetch from outside the app between it and git's own lookup still lands on the new tip; the same window as
  `expect_branch_at`. Passing the oid instead would change the preview RB set and, for `-B`, lose the CLI's upstream.

**Squash map.** The plan, the walk record and the rows above cite the branch's pre-squash commits. The branch was
squashed twice on 2026-10-15, each time rehearsed in a throwaway worktree with the code checked identical: first to
`7e255a6` / `0f3d67b` / `32c91e4` after the walks, then, after change review loop 2, into the three below (the code
identical to `403a05a`'s; the docs commit adds this map):
- `85e5c4e` (feat, the commit menu, code and tests) ← the code of `30cbe39`, `d350915` (R1), `7bb97e1` (the icon),
  and loop 2's `8d62619` (R2), `6ff01ee` (the late-answer flag), `2e9fa72` (tests) and `6727372` (`shortRef`'s
  comment). The first squash's `7e255a6` held the code before loop 2.
- `9223b96` (fix, History's blank rows) ← `2035491` (the first squash's `0f3d67b`).
- The docs commit ← the plan from `30cbe39`, `6d2ce1f` (smoke group BT), `b16246d` (the triage), `c3ac1a8` (the walk
  and its triage), the Linux re-check of O1, the docs of `8d62619` and `6727372`, `79e47ca`, `0a1aeea`, `403a05a`
  (loop 2's records and rewraps), and this map.
- The walks' builds: BT ran on `b16246d` and the O1 re-check on `c3ac1a8`, both before loop 2. Loop 2's code (R2's
  guard, the dropped flag) is covered by its unit and real-git tests, not by a walk.

## AM. Added 2026-10-16 — Dependabot #31 and #32 after v0.10.24, closed

- **#32 (the npm group) merged with the CLI pin moved to match.** It bumped `@tauri-apps/cli` to 2.12.2, which the
  `checks.yml` guard failed while `release.yml` still installed `tauri-cli` 2.12.1. The pin commit (`33e710a`, on #32's
  branch) moved it to 2.12.2. tauri-cli 2.12.2 locks tauri-bundler 2.10.2, whose Linux code is unchanged, so the four
  AppImage tool pins stayed. #32 was squash-merged as `1fa3430`.
  - Checks:
    - all 33 changed lock entries resolve to `registry.npmjs.org` with matching integrity;
    - local gates on #32 merged with `main`;
    - the PR's CI green on three OS;
    - a Windows walk of the front-end bumps, all 7 rows passed (`docs/archive/walks/2026-10-16-npm-group-32-walk.md`);
    - dry-run Release 38902302809, all green: tauri-cli 2.12.2 installed on all three legs, the four AppImage pins
      `OK`, `verify` OK ×3 with `version:0.10.24`, the draft made and removed with no tag left, and the AppImage runtime
      type2-runtime `dd6cebe`.
  - Plan: `docs/archive/plans/2026-10-15-npm-group-32-plan.md`.
- **The flaky macOS cancel test, fixed.** `cli::runner::tests::cancel_ends_an_op_with_a_full_queue` failed on #31's
  first run (38734513344) and on `main`'s CI for #32's merge (38893872747): "cancel took over 5 s". It was moved here
  from `open-items.md` §AM, where it shared a row with the watch test (now its own row in `open-items.md` §Q).
  - **Measured** (run 38908721633, 40 macOS runs): the kill worked every time. The time went into the test's own 5 ms
    sleeps, which ran to ~55 ms on the runner.
  - **Fixed** (`a9baac7`): the callback stops sleeping at cancel, and the test also bounds the lines after cancel at
    40 000.
  - **Verified** (run 38939939436): 60 runs on three OS, all passing, with the drain ≤ 0.21 s and at most 36 768 lines.
  - Plan: `docs/archive/plans/2026-10-16-flaky-cancel-test-plan.md`.
- **#31's and #35's updater changes, walked on two updates: closed 2026-11-14.** *From `open-items.md` §AM.* #31 moved
  `tauri-plugin-updater` 2.13.1 → 2.13.3 and its signature verifier `minisign-verify` 0.2.5 → 0.3.0; #35 moved the
  updater to 2.14.0 (D8 of `docs/archive/plans/2026-10-23-deps-35-34-plan.md`). The installed copy verifies and
  installs the update it downloads, so the row waited for two walks: the old verifier on a new package, then the new
  verifier and updater themselves.
  - **Before v0.10.25's tag** the owner asked (2026-10-17) for v0.10.24's three `.sig` files to be verified against
    the pubkey in `tauri.conf.json` with `minisign-verify` 0.3.0, in a throwaway test. No record says whether it ran;
    in the second walk an install has since gone through under the new verifier on Windows and on Linux. The owner
    ruled on 2026-11-14 to let it go; macOS, where no update from 0.10.25 was walked, stays reasoned (the same key
    and signature format, and the release's `verify` job passed all three files).
  - **The first walk,** v0.10.24 → v0.10.25, Windows VM, 2026-10-31: pass
    (`docs/archive/walks/2026-10-31-v0.10.25-update-walk.md`).
  - **The second walk,** v0.10.25 → v0.10.26, 2026-11-14 (`docs/archive/walks/2026-11-14-v0.10.26-update-walk.md`):
    - Windows VM, the installed 0.10.25: offered, installed and restarted into 0.10.26, `work` back 4.7 s after the
      click; the exe validly signed with the same certificate; 0 WARN, 0 ERROR.
    - Linux VM, the published 0.10.25 AppImage: all five rows pass. The image was replaced under a new inode, its
      content the published 0.10.26 asset by sha256; the app came back by itself with its tab, one mount left, no
      crash line.
  - **Not shown by the walks:** the signature check as such (the app log has no updater lines; it is reasoned from
    the install going through and from the code, where `install` verifies first). And five of 2.14.0's changes that
    a working update cannot reach: on Linux the refusal of a payload that is not an AppImage, the fallback to the
    next temp location when a location's directory cannot be created, and the retry after a rename that fails across
    mounts (it needs one device under two mounts; the walk's ext4 and tmpfs are two devices, which the updater
    already skipped in 2.13.1); on Windows the message when the installer fails to start; and `check()` answering
    "no update" for a release with no entry for the platform. All five stay read from the changelog and the source.
    The row closes on its own condition, both walk records; taken under the owner's 2026-10-21 rule and listed to the
    owner.
  - **The AppImage's install path is the same in 2.13.1 and 2.14.0** (read in both sources): `open-items.md` §AF's
    L1 was reworded from it and stays deferred, on the owner's ruling of 2026-11-14.
  - **The release it ran on:** v0.10.26, the tag on `64144a25`, published 2026-11-13 on the owner's request; CI run
    43496619621 and Release run 43498119204 green; 16 assets.

## AN. Added 2026-10-17 — the #32 walk's diff viewer rows: fixed, closed

Moved from `open-items.md` §AN (bullets 1, 2 and 4; bullet 3, the scroll position across a reload, followed on
2026-10-18, below). Plan: `docs/archive/plans/2026-10-17-diff-viewer-polish-plan.md`. Walk record:
`docs/archive/walks/2026-10-17-bu-walk.md` (smoke group BU; walked on the pre-squash `a0c64572`, rows 10, 11, 12 and 14
walked again on `6f1ca92b`).

- **The diff cursor at the top edge hid the hunk header.** Moving up the staging diff showed the changed line with its
  `@@` header scrolled off. **Fixed** (`f2d5089`, S1): ↑ brings the cursor's hunk header into view when it fits.
  Walked, BU 1–4.
- **A click in file content didn't move the blame cursor.** In History › Files with Blame on, the cursor moved by keys
  only. **Fixed** (`f6e156d`, S2): a click on a line's text sets the cursor, with the selection kept. Walked, BU 6–7.
- **The staging diff cut its hunk headers short.** The hidden hover buttons still took their width. **Fixed**
  (`a5aa370`, S6): the buttons lie over the header's end on hover or focus and take no width. Walked, BU 5 and 15.
- **A blame drill-down landed on the top of the commit it opened** (added in the plan's review, S2b). **Fixed**
  (`393919f`, the parser keeps git's original line number on each hunk; `2934668`, the drill-down lands on the clicked
  line in the commit it opens). Walked, BU 8–14.
- **Blame parent was dead on a commit's later hunks** (BU walk, sighting 1). It predates the branch: git prints
  `previous` and `filename` on a commit's first hunk only, and the parser read them per hunk. **Fixed** (`944bf0d`).
  Row 10 walked again; the rename case by a parser test, since the fixture has no later hunk to rename.
- **A drill-down's y wasn't clamped to the receiving view** (BU walk, sighting 2). The cursor line could sit off-screen
  in a shorter pane. **Fixed**, folded into `2934668`; rows 12 and 14 walked again.
- **Row 14's wording** (BU walk, sighting 4): the Stashes dialog's Blame toggle carries over the pane's on state.
  **Fixed** in the row text (`1471247`).
- **Accepted, closed, no reopen trigger** (owner, 2026-10-17):
  - **The Stashes dialog route leaves the focus on the dialog's opener** (T2). The line and the cursor land; the focus
    stays on "Manage stashes" (BU 14).
  - **A remount of the same commit's file lands on the drilled line again** (T3). By design: both mounted views must
    land.
  - **After a drill-down, a focus attempt that finds no row leaves the reclaim armed** (review F1). A later blame
    reload with the focus on `<body>` could then pull the focus in. Reasoned, not seen.
  - **A commit reached under two paths hands its first path's `previous` to the second's hunks** (review F1 of the
    parser fix, `944bf0d`). The app passes no copy or move detection; a code comment names the limit.

Bullet 3 followed on 2026-10-18. Plan: `docs/archive/plans/2026-10-17-diff-scroll-anchor-plan.md`. Walk records:
`docs/archive/walks/2026-10-18-bv-walk.md` (smoke group BV, walked on the pre-squash `c87ecc2c`) and
`docs/archive/walks/2026-10-18-bv-rewalk.md` (row 5 again and row 5c, on the pre-squash `38d55fab`).

- **The diff kept its scroll position in pixels across a reload.** The whitespace toggle on a long diff landed about 820
  lines off, and an edit above the view shifted the content. **Fixed** (`e38c24b7`): a reload of the same file keeps the
  line at the top on top (`scrollAnchor.ts`), by its hunk or else by its line number. Walked, BV 1–7.
- **Fixed in the branch's review and walks**, folded into the same fix commit unless named:
  - review pass 2: F1–F3, F5 and F6;
  - pass 4: P4-1, P4-3, P4-4, P4-7 and P4-8;
  - pass 5: N1;
  - **T8:** Space and Enter on a focused hunk button press it. On `main` before, the line keys took them;
  - **S4:** `cdp.mjs --key Space` (in the BV docs commit);
  - pass 7: P7-a, a key press on a hunk button ends the reload's hold; P7-b, Ctrl / Cmd+Enter on a hunk button
    stages the selected lines;
  - pass 8: Nit 7, AltGr isn't Ctrl;
  - pass 9: Nit 7, `ctrlOrCmd`, so Super / Win+Enter isn't Ctrl;
  - pass 10: L1, Ctrl / Cmd+Enter goes to the line keys only with lines selected; N1, a Mac Cmd+Enter test;
  - the rest: wording and test fixes.
- **Accepted, closed, no reopen trigger** (owner, 2026-10-18):
  - **S1's carry-over test now expects the anchor's scroll** (T3). Superseded by D1 / F1; the archived polish plan
    is left as it is.
  - **The S1 tests' mount leaves `scrollOffset` at −400** (T4). Never read.
  - **A mid-hunk no-newline marker that changes shifts the anchor by one row** (T6).
  - **With the diff window open, `hunkMap` runs 4× per reload** (T7). Walk row 3 saw no cost.
  - **A stale top within about one frame of a cursor scroll** (P4-2).
  - **An old-side anchor in a line-1 hunk that starts with adds lands on the line, not the header** (P4-5).
  - **The redundant `cursorRow >= 0` guard is kept** (P4-6).
  - **The first key's focus retry isn't cancelled on unmount** (N2).
  - **The wheel doesn't end the reload's hold** (N4).
  - **Space's keydown on a hunk button ends the hold even without a click** (pass 8, Info 1).
  - **The button guard's comment leaves out the busy case,** which can't be reached (pass 11, #4).
  - **One blank 10 ms sample on a file switch** (S2, the BV walk's sighting 2). A path change, not a reload.
  - **After Stage hunk, the "ring" on `line 670 changed` was 4c's selection outline** (S3). Settled in jsdom (`main`
    and the branch alike) and in the re-walk: the cursor and the focus are both on the deleted `line 670`. Not a bug.
- **Moved out** (owner, 2026-10-18): T1, T2, AltGr and the plan's L1, accepted with a reopen trigger → `open-items.md`
  §Q; S1 (the selection bar) and Escape, deferred → `open-items.md` §AR (fixed 2026-10-20, §AR below).
- **Rulings** (owner, 2026-10-18):
  - **Shift / Alt+Enter and Shift+Space on a hunk button are the button's** (L3, pass 8). P7-b reads as "Enter
    without Ctrl / Cmd".
  - **Whether a hunk button clicks on Ctrl+Enter depends on the platform,** and is reasoned. A CDP walk can't show
    it: `cdp.mjs` sends no character with Ctrl.
- **Plan drift** (the plan is archived as it is):
  - Design 5's `quiet` also ends on Space / Enter on a hunk button, and the first-key path skips a button's own
    Enter / Space (T8, P7-a, P7-b, L1).
  - *Overlap*'s "a staged hunk drops the focus to `<body>`" was out of date before this branch: since the
    hunk-button cursor move (`DiffViewer.tsx:197-200` on `main`), the click moves the focus to the hunk's first line.

## AO. Added 2026-10-20 — the diff viewer's deferred rows: fixed and accepted, closed

Moved from `open-items.md` §AO (AO3 and AO4; the other rows there stay open). Plan:
`docs/archive/plans/2026-10-18-diff-viewer-deferred-plan.md` (Plan A). Walk records:
`docs/archive/walks/2026-10-19-bx-walk.md` (smoke group BX, walked on the pre-squash `13d6b50f`) and
`docs/archive/walks/2026-10-20-bx-rewalk.md` (rows 4b and 5 on `eb447e70`).

- **A whitespace default changed in another window flipped this window's toggle without reloading its diff** (AO3).
  **Fixed** (`5669822f`): `settingsStore.load` calls `toggleWhitespace()` when the preference moved,
  as the same-window setter does, so the diff and blame reload. Walked, BX 3.
- **Switching split ↔ unified view jumped the diff to the top** (AO4). **Fixed** (`5669822f`):
  `DiffBody` is no longer keyed by the view, and `carryOffset` goes by line numbers across views, a split pair with a
  deleted left line by its old number. The horizontal scroll resets to 0. Walked, BX 1–2.
- **N1, a background tab's diff built with old settings: checked, not a bug.** Both diffs reload on a tab switch with
  the window's settings (plan review pass 1). Pinned by tests in `diffStore.test.ts` and `commitStore.test.ts`
  (owner, 2026-10-19).
- **One settings reload that sees both context and whitespace moved fetches the diff twice** (R4, plan review pass 7).
  The first reply is dropped by `diffSeq`. Accepted, closed (owner, 2026-10-19).
- **A split reload whose top deleted line left the diff lands one row lower than before Plan A** (change review pass 1,
  o6). The pair is anchored by its old-side line; when that line is gone, "gone → the first line after it" applies,
  where the new-side line would still have been there. Reasoned. Accepted, closed (owner, 2026-10-20).
- **A view switch with a hunk header cut at the top lands the header flush** (change review pass 2, o1). A header goes
  by its first line's number and lands on the header itself, which drops the offset within it: up to 23 px.
  Reasoned. Accepted, closed (owner, 2026-10-20).

## AP. Added 2026-10-17 — per-tab view: accepted, closed

Accepted by the owner in the change review's triage and the walk's triage of the per-tab view (plan
`docs/archive/plans/2026-10-17-per-tab-view-plan.md`, walk record `docs/archive/walks/2026-10-17-bw-walk.md`), with no
reopen trigger. The ones with a trigger are in `open-items.md` §Q and §AP.

- **No waiting toast behind an open in progress.** A dropped tab that only queues behind another tab's open still in
  progress, with no operation running, waits without a toast (`openWhenIdle`); the wait is that open's round trip.
  Two quick drops on an idle window open one after the other for the same reason, kept so: the window has one
  `repoStore` (owner, 2026-10-17).
  (Tabs taken back together from a window that never opened each get their own toast since the owner's fix.)
- **An operation's tail after `busy` clears.** The refreshes that run after `busy` clears are guarded by repository
  id, so they cannot act on the tab that came forward.
- **No waiting toast under a native confirm.** A tab dropped in while Discard's or Resolve's native `ask()` is up
  comes forward at once; the repository check after the confirm covers the harm.
- **A not-busy drop's synchronous throw escapes `openWhenIdle`.** No caller can throw, and nothing is queued then.
- **`commitStore.__resetForTests`' counters can go below zero** if a commit a test left running ever finished. They
  are only read as `> 0`, and the reset is test-only.
- **Focus returns to the opener after Settings.** After Settings closed (BW 12), focus went back to the *Fetch
  options* ▾ with a visible ring.
- **Ctrl+Q sent over CDP did not quit once in the re-walk.** It quit in the first walk; no trigger (owner,
  2026-10-17).
  - **Correction** (BU walk, sighting 5): it was a driver mistake, not an app issue. `cdp.mjs` takes `Ctrl+q`;
    `Control+q` sent a bare "q".

## AR. Added 2026-10-20 — the scroll anchor work's deferred rows: fixed and accepted, closed

Moved from `open-items.md` §AR, which is now only here. Plan:
`docs/archive/plans/2026-10-18-diff-viewer-deferred-plan.md` (Plan A). Walk records:
`docs/archive/walks/2026-10-19-bx-walk.md` and `docs/archive/walks/2026-10-20-bx-rewalk.md`.

- **The selection bar could cover the cursor line** (AR1, seen in BV 4c). **Fixed** (`5669822f`):
  when the bar appears with the focus in the diff, a cursor line it covers (any part in view before, its bottom now
  below the new edge) moves up above it, by the keyboard or the mouse; one already out of view below stays. A
  horizontal scrollbar comes off the old height. The bar effect also hands the virtualizer the new height, so its own
  cursor scroll aims past the bar (the walk's two-frame flash, W1). Walked, BX 4, 4b and 5; 4b and 5 again after W1's
  fix.
- **Escape didn't clear a line selection in the staging diff** (AR2, seen in the BV re-walk). **Fixed** (`5669822f`):
  Escape with lines selected clears them and stops there, so in the commit dialog the first Escape clears and the
  second closes; with nothing selected it passes through. Walked, BX 6, 6b and 7.
- **After a reload in a dialog with the cursor line virtualized away, Escape closes the dialog with lines still
  selected.** The focus is on `<body>` then, so the diff never sees the key. On `main` too; the result is today's
  behaviour. Accepted, closed (owner, 2026-10-19, plan review passes 2–3).
- **Escape clears the selection while a git action runs.** Enter and Delete do nothing while it runs; Escape still
  clears, as a click still selects. An action in flight already took its lines. Accepted, closed (owner, 2026-10-20;
  change review pass 1, o1).
- **At fractional display scaling the bar's check can be 1 px off.** `offsetHeight` and `clientHeight` are rounded, so a
  line with 1 px showing may stay under the bar; the height handed to the virtualizer can differ from its
  ResizeObserver's by 1 px for a frame. Reasoned. Accepted, closed (owner, 2026-10-20; change review pass 4, o3, and
  the fix batch's review).

## AS. Added 2026-10-22 — the tabs and grid deferred rows (Plan B): fixed and accepted, closed

Moved from `open-items.md` §AO (AO1, AO5, AO6, AO7) and §AP (AP2). Plan:
`docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md` (Plan B). Walk record:
`docs/archive/walks/2026-10-22-by-walk.md` (smoke group BY: Windows on `548925d1`, rows 5–6 again, with 5b–5d, on
`49482200`; Linux rows 3–4 on `548925d1`; both pre-squash). The limits with a reopen trigger are in `open-items.md` §Q.

- **After a commit the grid's selection stayed on the previous HEAD** (AP2). **Fixed:** a commit made with the
  working-tree row (when the commit took every change), nothing, or HEAD selected moves the selection to the new HEAD
  once the restarted walk has it; a pick made during the commit, another commit or a compare selected, or a text or
  path filter, keeps it where it is.
  Walked, BY 1–2.
- **A tab moved to another window lost its commit draft, selection and filter** (AO1). **Fixed:** the tear-off,
  *Move to new window* and the drops carry the draft, spec and filter, the selection, the view and the grid's top row
  to the target, which applies them only while the moved tab is still the active one; the hand-over moves the source's
  claim on the repository. Walked, BY 3–4 (Windows; Linux for *Move to new window* and the tear-off).
- **A History tab came back on its commit's first file, at the top** (AO5), and **a tab switch brought the Changes diff
  back at the top** (AO6). **Fixed:** a same-target reload keeps the file list, the file and the diff on screen, and
  each diff's scroll is noted per tab and put back on the switch. Under a path filter, a tab that moved off the row's
  file stays on it, and a file clicked during the reload wins (the change review's R3-1 and R4-1, beyond the plan).
  Walked, BY 5–6 and 5b–5d.
- **A keyboard move to a line below the bottom edge left it partly behind a horizontal scrollbar** (AO7). **Fixed:**
  the staging diff and the file content view size their virtualizer from the visible box. Walked, BY 7.
- **The old HEAD shows selected for about a refs round trip after a commit** (F10 (a)), plus a page round trip when
  the restart's first page comes back empty. Reasoned. Accepted, closed (owner, 2026-10-21).
- **`revealOid` of the commit already selected loses to the new-HEAD move** (P7-1 (b)): a sidebar branch, *Go to
  branch* or a blame drill-down onto it changes nothing a pick counts. Reasoned. Accepted, closed (owner, 2026-10-21).
- **A restored History diff shows for one round trip with the tab's old whitespace and context settings** (F1 (a)),
  before the reload brings the window's. Reasoned. Accepted, closed (owner, 2026-10-21).
- **A walk restart can show another commit at the old index** until the commit's own page lands, when the old row's
  page lands first without it (P22-1). Reasoned. Accepted, closed (owner, 2026-10-21).
- **A failed page fetch leaves the selection on the old index** until the next click or restart (P24-1 (b)). Reasoned.
  Accepted, closed (owner, 2026-10-22).
- **A reselect can join a page fetch sent before the walk reached the commit** (P25-O1 (a)); with the walk complete
  and the grid scrolled away, the selection waits for the next click or restart. Reasoned. Accepted, closed (owner,
  2026-10-22).
- **A moved tab's carried top row can be off by a few rows** when a ref moved between the source and the target
  (P27-1 (b)). Reasoned. Accepted, closed (owner, 2026-10-22).

## AT. Added 2026-10-30 — Dependabot #33–#35, closed

- **#33 (the `dtolnay/rust-toolchain` pin) merged** as `9abed801`, 2026-10-23.
- **#35 (the cargo group) and #34 (the npm group, with the CLI pin) merged together.** They had to go in as a pair:
  #34 moves `@tauri-apps/plugin-clipboard-manager` to 2.5.0 and #35 the crate to 2.5.0, and `tauri build` refuses an
  npm package and its crate that differ in major or minor (the plugin version check). Either alone leaves `main`
  unable to build. #34 also bumped `@tauri-apps/cli` to 2.12.3, so the `checks.yml` guard failed while `release.yml`
  still installed `tauri-cli` 2.12.2; the pin commit (`f5a75fb1`, on #34's branch) moved it to 2.12.3.
  - **One walked tree:** `deps-35-34` at `cccdd4c9` = `main` `9abed801` + #35's head `ec5dc48b` + #34's head with the
    pin. Squash-merged back to back with `--admin` and `--match-head-commit` on 2026-10-30: #35 as `24e537c4`, #34 as
    `267de797`. `git diff deps-35-34 origin/main` was empty, so the merged tree is the walked tree.
  - Checks:
    - local gates on `deps-35-34` (2026-10-24), including `tauri build --no-bundle` and no `VCRUNTIME140.dll`;
    - CI on the walk tree, run 39995758675, green on three OS; #34's own CI green after the pin push;
    - `main`'s CI for `267de797`, run 40004058190, green on three OS (the run for `24e537c4` alone was cancelled by
      the CI concurrency rule);
    - a Windows walk, rows a–o all passed, and a Linux check of the second launch and *Reveal in folder*
      (`docs/archive/walks/2026-10-30-deps-35-34-walk.md`);
    - dry-run Release 41004735897, all green: tauri-cli 2.12.3 installed on all three legs, the four AppImage pins
      `OK`, the Windows leg's two downloads `nsis-3.13.zip` and `nsis_tauri_utils.dll`, `verify` OK ×3 with
      `version:0.10.24`, the draft made and removed with no tag left;
    - the Windows reinstall: the dry run's setup over the installed 0.10.24, then the released 0.10.24 put back;
      every check matched, and the installed exe's hash equals the released setup's.
  - Neither known flaky test failed on any run.
  - Plan: `docs/archive/plans/2026-10-23-deps-35-34-plan.md`.
- **The start screen's cards wrap at 800×600.** The window a second launch opens (Linux, the single-instance hand-off)
  is 800×600, and there the START cards' text wraps over 2–3 lines ("Open repository…") and the Clone card's
  Ctrl+Shift+O chip pokes out on the right. Cosmetic; seen once, on Linux. **Reopen:** the next start-screen or window
  sizing work.
  **2026-12-11:** on the Mac at 700 px wide, the window's least width, the cards' texts wrap over their boxes and a
  horizontal scrollbar shows; the same on a build with Tauri 2.12.7
  (`docs/archive/walks/2026-12-07-tauri-2.13-walk.md`). Added by the owner's ruling of 2026-12-10, same trigger.
  - **Closed 2026-12-18:** fixed with §AW's row on the same window: the Start cards keep 320 px (§BM).

## AU. Added 2026-10-30 — the remaining tab rows (Plan C): fixed, closed and accepted

Moved from `open-items.md` §AO (AO2), §AP (AP1, AP3) and §AQ (AQ1). Plan:
`docs/archive/plans/2026-10-30-tabs-dock-deferred-plan.md` (Plan C). Walk record:
`docs/archive/walks/2026-10-30-bz-walk.md` (smoke group BZ: Windows on `612fc826`, the pre-squash tip; row 1 also on
the installed 0.10.24). Squashed into `17436b0a` (fix), `76f57a70` (feat) and `a818d2bd` (the BZ group). CI on the
branch: run 41032359500, green on three OS.

- **A failed tab open landed on a tab other than the one that was active** (AO2). **Fixed:** `fix: a failed open goes
  back to the tab that was active`. `closeTab` takes an optional `returnTo`, and `openTab`'s cleanup passes the tab
  that was active before the open; if the user switched tabs during the open, that tab stays; if the tab that was
  active closed, `closeTab`'s own pick stands. Tests in `tabsStore.test.ts`: a failed open appended and one at a drop's
  slot (both fail without the fix), plus the start screen, a switch during the open, and the remembered tab closed
  during the open. Walked, BZ 1. The row's
  claim that the path was unreachable was wrong: a corrupt `remoteTags:<id>` value in `recents.json` (a primitive, `1`)
  makes `repoStore.openRepo`'s `"remote" in cached` throw a TypeError, which rejects the open. Walked through that
  seed on the installed 0.10.24 (`work | third*`, the old pick) and on the fixed build (`work* | third`, Changes).
- **The output dock was per window, not per tab** (AP3). **Done as a feature** (Q2 (a), owner, 2026-10-30): `feat: the
  output dock shows the active tab's commands`. Each `OpRecord` carries its event's `repoId` (`null` for a clone); the
  dock shows the open repository's records plus the repo-less ones, and its collapsed bar names the tab's last
  command. The `open` flag and the caps stay per window. Tests in `opsStore.test.ts` and `OutputDock.test.tsx`
  (including an equal-count remount for `key={repoId ?? ""}`). Walked, BZ 2–3.
- **A background tab's grid came forward one row down once** (AP1). **Closed, not seen** in 10 launches of the BW
  walk's setup (title "T4 Git UI - other", scrollTop 0 and the selected HEAD at top 0, on arrival and 1.5 s later).
  Owner (a), 2026-10-30; no trigger.
- **The focus moved once from the staging diff's cursor row to the "Staged files" listbox** (AQ1). **Closed, not seen**
  in 10 launches of the BU walk's setup (the focus on the cursor row `20−` in both runs, 3 s apart). Owner (a),
  2026-10-30; no trigger.
- **`key={repoId ?? ""}` where the plan said `key={repoId}`** on the dock's output body. Harmless: the dock never
  renders without a repository. Accepted, closed under the owner's 2026-10-21 rule, 2026-10-30 (change review).
- **`src/README.md`'s `tabsStore.ts` table cell keeps a ragged line, and some TypeScript lines in the touched files
  pass 120 columns** (no width rule for code; the files already had many). Accepted, closed under the owner's
  2026-10-21 rule, 2026-10-30.
- **`src/README.md`'s `runOp` paragraph had a literal line break where `\r` was meant** (pre-existing). Fixed with the
  feat commit's README edits: it now reads "a `\r` progress segment".
- The deferred row for the `"remote" in cached` TypeError is in `open-items.md` §AT.

## AV. Added 2026-10-31 — Dependabot #36–#38, closed

- **#36 (the `Swatinem/rust-cache` bump to 2.9.3), #37 (the npm group, with the CLI pin) and #38 (the cargo group, with
  a fix and a hold) merged together,** 2026-10-31 (2026-10-30 UTC), squash, in that order: #36 as `161f79cf`, #37 as
  `4e9bc10a`, #38 as `575ab723`. #37 moves `@tauri-apps/cli` to 2.12.4, so the pin commit (`5faae9a1`, on #37's branch)
  moved `release.yml`'s `tauri-cli` to 2.12.4. #38 got a fix commit for `parking_lot` 0.13 (`b49f6d52`) and the `notify`
  hold (`7b738876`, D10; its row, closed on 2026-12-06, is the last of this section).
  - **One walked tree:** `deps-36-38` at `3a37b3c6`. Merged with `--admin` and `--match-head-commit`; `origin/main`
    equalled the walk tree, and the remote branch was deleted after a PR lookup showed it backed none.
  - Checks:
    - local gates on `deps-36-38` (2026-10-30), including `tauri build --no-bundle` and no `VCRUNTIME140.dll`;
    - CI on the walk tree, dispatch run 41096222085; #37's own PR run 41093601671 and #38's 41093589317;
    - `main`'s CI after the merges, run 41116920474, success (runs 41116760656 and 41116883146 were cancelled by the
      CI concurrency rule);
    - a Windows walk and a Linux check (`docs/archive/walks/2026-10-31-deps-36-38-walk.md`);
    - `main`'s CI after the fix commits, run 41165550935, success;
    - dry-run Release 41168581743, six jobs green (version, three builds, verify, publish), `checks` skipped by
      design (the legs ran 04:28:30Z–04:50:59Z), the draft made and removed with no `dry-run-41168581743` tag left.
  - Neither known flaky test (`ignored_dir_and_lock_files_are_silent`, `cancel_ends_an_op_with_a_full_queue`) failed
    on any run.
  - **The `dependabot.yml` change parsed:** it triggered four dynamic Dependabot runs at once on `575ab723` (cargo, npm
    and github_actions green; a zip security update failed because its fix, 9.0.5, cannot be reached), and the npm run
    opened #40. #39 came from a rustls security update run after #36's merge `161f79cf` (created 19:38:30Z, seven
    seconds before #38 merged). Those runs are the evidence the config parsed; the Insights › Dependency graph ›
    Dependabot page was not read.
  - **The two owner-accepted coverage gaps closed with it:** D5 (a), no Windows reinstall walk, and D8 (a), no macOS
    walk (owner, 2026-10-30).
  - Plan: `docs/archive/plans/2026-10-30-deps-36-37-38-plan.md`.
- **#39 (`rustls` 0.23.46) merged** as `e29d64ab`, 2026-10-31, on the owner's ruling, after #38. Its lock also
  re-links `tempfile` 3.27.0's `getrandom` 0.4.3 to 0.3.4 (valid: `tempfile` accepts both, and both stay in the lock);
  left as is. It closed the `rustls` Dependabot alerts 4–7. `main`'s CI after it, run 41120985017 (`e29d64ab`), was
  green.
- **The output dock showed a cancelled op as an exit code.** **Fixed:** `503d6b62`,
  `fix: the output dock shows a cancelled op as cancelled, not an exit code`. The record keeps the cancelled flag at
  exit, and the dock line reads "cancelled · <secs>" instead of "exit -1". Found in the walk record's Linux row 1,
  Cancel (dock "✗ exit -1 · 3.3s" beside the toast "Cancelled"). Not walked after the fix: unit tests and `main`'s CI
  run 41165550935. Walked 2026-10-31: pass (`docs/archive/walks/2026-10-31-triage-fixes-walk.md`, row 1). The cancel
  race is in `open-items.md` §Q.
- **An error toast did not say which repository it came from, and its actions ran on whichever tab was active.**
  **Fixed:** `445a898f`, `fix: an error toast names its repository and its actions stay on it`. The toast always names
  its repository; Retry and Pull act on that repository. Retry is refused (the toast stays) when another tab is active
  or the repository is busy; Pull is refused only when another tab is active. The toast runs the action before it
  closes. runOp's error toasts always name the repository; four background error toasts that stay until dismissed
  (refresh references in `actions.ts` and `statusStore.ts`, the remote-tags check in `repoStore.ts`,
  stage/unstage/discard in `commitStore.ts`) are named too. Found in the walk record's "On the way (Windows)". Not
  walked after the fix: unit tests and `main`'s CI run 41165550935. Walked 2026-10-31: pass
  (`docs/archive/walks/2026-10-31-triage-fixes-walk.md`, row 2). The full-stack eviction is in `open-items.md` §Q, the
  unnamed sites in §AV.
- **The diff header cut the file name at the narrowest width.** **Fixed:** `748b00c7`,
  `fix: the diff header keeps the file name readable at its narrowest width`. Under a 260 px panel the stats, the
  separator and the mode chip are hidden, and the name has a hover title. Found in the walk record's Windows row a and
  "On the way (Windows)". Not walked after the fix: unit tests and `main`'s CI run 41165550935. Walked 2026-10-31: pass
  (`docs/archive/walks/2026-10-31-triage-fixes-walk.md`, row 3). Accepted floor, recorded only: the name reads from
  about 220 px; with a mode change it is cut between 260 and about 365 px (exec-bit changes only). The container query
  is unverified on Ubuntu 22.04's WebKitGTK (2.40 is the floor; 24.04 and later measured at 2.52); without support the
  header falls back to the old one.
- **A Retry pressed during a fetch lost its toast.** **Fixed:** `6ddeb0d2`,
  `fix: a Retry while an operation runs keeps its toast instead of failing`. The user saw the "Index is locked" toast
  replaced by "Stage failed / another operation is running" with no Retry. Retry now refuses with "Operation in
  progress" / `Wait for “<git command>” to finish` and keeps the toast. Found in the triage-fixes walk's row 2b busy
  case, walked as row A (`docs/archive/walks/2026-10-31-triage-fixes-walk.md`). CI run 41183797920, green on three OS.
- **A first click during a fetch showed an error toast.** **Fixed:** `8d66df27`,
  `fix: a change started during a fetch says to wait instead of failing`. Stage, Unstage, Discard, Resolve and Commit
  refuse with the same info toast before calling the backend. A backend busy refusal that slips through shows "Another
  git operation is running" as an info toast, as the shared op runner does. Found in the Retry fix's change review
  (2026-10-31). Walked as row B (`docs/archive/walks/2026-10-31-triage-fixes-walk.md`). CI run 41183797920, green on
  three OS.
- **The cancelled clone had no walked coverage.** Closed: a `file://` clone of a 100 000-commit fixture, cancelled about
  1 s in, ran twice and passed (the dialog back to idle with no toast, no git process left, no partial directory; the
  dock lists the clones as cancelled). Row 1's addendum in `docs/archive/walks/2026-10-31-triage-fixes-walk.md`; CI run
  41183797920, green on three OS.
- **v0.10.25's in-app update walk: done.** 0.10.24 → 0.10.25 on the Windows VM, all three of smoke group AC's rows
  pass; the restart took 4.3 s to the new process (`docs/archive/walks/2026-10-31-v0.10.25-update-walk.md`).
- Plan commit: `8ade2bf4`.
- **Some error toasts still do not name their repository, and the Files tab header has no hover title.** The toast fix
  (`445a898f`) names the repository in runOp's error toasts and in four background ones; still unnamed are "Couldn't
  load branches" (`repoStore.ts`), the restore-conflict and merge-editor failures (`CommitPanel.tsx`), and the Files tab
  header (`FileContent.tsx`) has no hover title for a cut name. Read from the code in the change review; not seen going
  wrong. Deferred 2026-10-31 under the owner's 2026-10-21 rule. **Reopen:** a background error toast read against the
  wrong tab, or the Files tab name cut in a walk. *From `open-items.md` §AV.*
  - **Fixed 2026-11-11:** `c08374bf`, `fix: clearer repository error toasts; Files tab path shows on hover`
    (`docs/archive/plans/2026-11-11-toast-names-plan.md`). The plan's review found nine unnamed error toasts about a
    repository, not three, and the owner ruled all nine (T1): load branches, load history, restore the conflict, the
    merge editor, the diff tool, open or reveal a file (two menus), save a file, compare with a branch. "Couldn't load
    branches" takes its name when the load starts, so a tab switch during the open cannot misname it.
  - **Also in it, on the owner's ruling (T2):** a tab closed while its branches load no longer shows "Couldn't load
    branches"; the first load now skips the "not open" error as Refresh does. Read from the code, never seen.
  - The Files tab header's path has a hover title, as the diff header has.
  - Checks: unit tests only (tsc, vitest 84 files and 1291 tests, the build), each new test seen failing first; a
    change review of two passes. No walk: a string prefix, one condition and an attribute. CI run 42880064551 on the
    push, green on three OS.
  - Left as they are, taken under the owner's 2026-10-21 rule and listed to the owner:
    - "Couldn't close the repository" stays unnamed: it shows only when a window's last tab closes, so there is no
      other tab to read it against.
    - The two file menus name the repository that is active at the click, not one looked up by the menu's id; in
      every path read the two are the same.
    - `FileRowMenu`'s Reveal has no test of its own: it shares its line with the tested Open, and the commit panel's
      Reveal is tested.
    - The new toast tests in two files match by content, since those files do not clear the toast stack between
      tests; each title is unique to one test, so none can pass on a leftover.
    - Two new tests in `ChangedFileList.test.tsx` set a repository and clear it at their end; a test that fails midway
      skips the clearing. Setting it also makes the status store try a read the file does not mock; the store catches
      it. The same read fires in `repoStore.test.ts`'s new tab-switch test, as in an older test there.
    - An older test in `CommitPanel.test.tsx` rejects with an error kind the app does not define; it works, and it is
      not this change's.
- Plan commit for the toast names: `7d84c500` (with the `notify` 8.2.2 plan).
- *The row below moved here from `open-items.md` §AV on 2026-12-06, when the hold was lifted (§BG). It is as it stood
  while the hold was open.*
- **`notify` is held at 8.2.0** (D10, the owner, 2026-10-30; kept on 2026-11-11 with a measurement, N3 of
  `docs/archive/plans/2026-11-11-notify-8.2.2-plan.md`; kept again on 2026-12-04, to be lifted in its own plan, D1 of
  `docs/archive/plans/2026-12-04-deps-holds-plan.md`). 8.2.1 and 8.2.2 change the inotify removal path so that every
  deleted watched directory makes a pass over all watched paths, and on macOS they swap the FSEvents backend. Held in
  five places: the manifest pin `notify = "=8.2.0"` and the requirement `notify-debouncer-full = "0.7"` beside it in
  `crates/git-core/Cargo.toml`, the `notify` and `notify-debouncer-full` entries under `ignore` in
  `.github/dependabot.yml`, and `Cargo.lock`.
  - **8.2.2, read 2026-11-11** (published 2026-11-08): on Linux it is 8.2.1 but for one format string. On Windows it
    fixes a race that 8.2.0 has: a watch stopped as a repository closes can start a read on a handle it has already
    closed. Read from the code, never seen; the two instants that must coincide are microseconds wide, and the worst
    case is one stuck background thread until the app exits. **The hold keeps that race.** No macOS file differs from
    8.2.1.
  - **The `ignore` entry names `= 8.2.1` and `= 8.2.2`** (N1, `d79d458e`), so a Dependabot PR still tells of each later
    8.2.x, and each later 8.2.x that keeps the pass needs the same edit. **Since 2026-12-04 it also holds every 9.x, by
    update type** (`version-update:semver-major`), and a second entry holds `notify-debouncer-full` 0.8
    (`version-update:semver-minor`), which needs `notify` 9: no PR should tell of a 9.x any more. A security update
    skips a hold by update type and not one by listed version. Both are read in `dependabot-core`. The first was seen on
    2026-12-04: the cargo group Dependabot rebuilt after the push of the holds (#54) carries neither crate. The second
    is not tested.
  - **Measured 2026-11-11** on the Linux VM with a standalone program
    (`docs/archive/walks/2026-11-11-notify-8.2.2-measurement.md`): after a mass delete under a recursive watch, 8.2.2
    reported the next change after 3.7 s at 10 000 directories and 10.8 s at 30 000, against 1.3 s for 8.2.0 at both,
    its thread's CPU time almost equal to the wait, with about 2 800 Info lines in the log per delete. Every run
    overflowed the kernel's default event queue. Reasoned from the line count: the overflow capped 8.2.2's passes, so
    the numbers are a lower bound. The set with a raised queue was not run (N4, it needs `sudo` on the VM), and the cost
    of a delete that does not overflow is only extrapolated: about one minute for 30 000 directories, two at most. One
    VM, tmpfs, no app around the watcher, a root that holds only the tree (a repository has more watched paths); no
    macOS run.
  - **Upstream:** no issue on `notify-rs/notify` covers the pass (searched 2026-11-11), and upstream's main branch
    (2026-11-10, the 9.0 line) still makes it on every queued removal. On 2026-11-11 the newest pre-release was
    9.0.0-rc.8 (2026-11-09); 9.0 needs `notify-debouncer-full` 0.8, also a release candidate. A report was drafted
    for the owner (N5). **Parked by the owner, 2026-11-14:** not posted; it waits for the owner's word. The draft is
    not in the repository; the measurement report holds what it was written from.
    *Superseded 2026-12-04 in what it says of the 9.0 line: see the 9.0.0 bullet. The parked report is as it was.*
  - **9.0.0, read 2026-12-04** (published 2026-11-21, after nine release candidates; Dependabot's #49 offered it with
    `notify-debouncer-full` 0.8). Read, nothing built or measured:
    - its changelog says "stop scanning every watch when a watched path is removed, renamed, or unwatched; the cost now
      depends on the size of its subtree" (#1094), and `inotify.rs` keeps the watched paths in an ordered set for that
      and takes a removal's subtree from it. The message 8.2.2 logged at Info is at trace level when the kernel had
      already removed the watch. **So the hold's reason reads as fixed; it is not measured;**
    - `watch.rs:220` does not compile against it (#49's CI on three OS): `new_debouncer_opt` now takes a `Config`, the
      handler and the cache. The full extent of the port is unknown until it builds;
    - behaviour changes that reach the app, from its upgrade guide: event paths keep the form of the watched path, and
      `watch.rs` classifies events by path; a file created and removed inside the debounce window now reports a removal;
      the macOS FSEvents backend changes; the minimum Rust is 1.91;
    - its changelog lists a Windows fix for races at watch shutdown (#958). Whether that is the stop race the hold keeps
      is not checked;
    - **ruled by the owner, 2026-12-04:** the hold stays for now and is lifted in its own plan (D1), which comes after
      the pass over the rebuilt Dependabot groups and before the Tauri 2.13 plan (D5; §BA).
  - **Reopen:** the lifting plan itself (D1, D5); or a `notify` release whose removal of a watched directory no longer
    walks every watched path (9.0.0 reads as that release, unmeasured: the lifting plan's measurement settles it); or a
    Dependabot PR with a later 8.2.x (read its `inotify.rs` removal path before merging; if the pass is still there, add
    that version to the entry's `versions`); or the Windows race seen (a watcher thread that never ends after a
    repository closes; it shows only in a debugger or a thread count; the November plan has the detail); or 2027-01-15,
    if the lifting plan has not started by then (D8). *Fired and struck on 2026-12-04: "`notify` 9.0 stable", and "a
    Dependabot PR moving `notify` past 8.2.0" (#49; the hold on the major is there to keep such a PR from opening).*
    Before taking a version, measure it first: the report holds the program and the run's steps. Lifting the hold is its
    own plan: it measures first, ports `watch.rs`, and removes both `ignore` entries, the pin and the lock's hold
    together.

## AW. Added 2026-11-11 — Dependabot #41 and #42, closed

- **#41 (the npm group, 7 updates) and #42 (the cargo group, 3 updates, with a fix) merged back to back,** 2026-11-11
  (2026-11-10 UTC), squash, in that order: #41 as `4cbe6a0b`, #42 as `e147d30a`. #42 got a fix commit for
  `tauri-plugin-single-instance` 2.5.5 (`2f6740bb`; D1 and D8 of the plan): the AppImage relaunch releases the
  single-instance lock first, and a second start is opened through the main thread, and not at all while the app is
  exiting. The limit that leaves is in `open-items.md` §Q (a start in the instant after Quit), the deferred update
  walk in §AW there.
  - **One walked tree:** `deps-41-42` at `cb9d989e`. Merged with `--admin` and `--match-head-commit`; `origin/main`
    equalled the walk tree, and the remote branch was deleted after a PR lookup showed it backed none.
  - Checks:
    - local gates on `deps-41-42` (2026-11-10), including `tauri build --no-bundle` and no `VCRUNTIME140.dll`;
    - #41's own PR run 42027004188 and #42's 42848769508 (on the fix commit), green on three OS;
    - a Windows walk and a Linux walk (`docs/archive/walks/2026-11-11-deps-41-42-walk.md`): every row passed, with
      0 WARN and 0 ERROR on both;
    - `main`'s CI after the merges, run 42860265278, success (run 42860216617 was cancelled by the CI concurrency
      rule);
    - not run, by decision: CI on the walk tree (F) and a release dry run (B).
  - Neither known flaky test (`ignored_dir_and_lock_files_are_silent`, `cancel_ends_an_op_with_a_full_queue`) failed
    on any run; each completed run passed on its first attempt.
  - **The relaunch order was run before the merge (D5):** three throwaway builds on the Linux VM that take the
    relaunch branch by themselves and force the race with a sleep after the spawn. The tree as it is: one chain of
    51 lines, 51 pids, 50 relaunches, each copy seen owning the name. Without the `destroy` call: 10 chains, each
    stopped at one line (the app does not come back). Without `destroy` and the guard: both copies hung, 3 of 3
    chains. The race's natural rate is not measured.
  - **Touch (D2):** `virtual-core` 3.19.9's touch change was reachable on the Windows VM with raw
    `Input.dispatchTouchEvent` and passed (row h), so no accepted limit came of it.
  - **BH 10 re-walked** (row a), as its accepted-limit row asks on a `react-resizable-panels` upgrade
    (`open-items.md` §Q).
  - **The owner-accepted coverage gap closed with it:** D3 (a), no macOS walk (owner, 2026-11-10). It has three
    parts, all read and not walked: `rfd` 0.17's rewritten dialog plumbing, the single-instance socket, and the
    second-start callback's hand-over to the main thread.
  - Plan: `docs/archive/plans/2026-11-10-deps-41-42-plan.md`.
- **Dependabot alerts for `zip` 8 (critical), 9 (high) and 10 (medium) stay open.** `zip` 4.6.1 comes only from
  `tauri-plugin-updater` 2.14.0, and the fix needs `zip` ≥ 9.0.5, so nothing here can move it; Dependabot opened no PR.
  Read from the alerts page and `Cargo.lock`, 2026-10-31. **Reopen:** a `tauri-plugin-updater` release moving `zip` to
  ≥ 9.0.5, or a Dependabot PR for it. *From `open-items.md` §AV.*
  - **Closed 2026-11-11:** the trigger fired with #42, whose `tauri-plugin-updater` 2.14.1 moves `zip` to 9.3.0.
    GitHub marked all three fixed at 2026-11-10T16:59:40Z, with #42's merge, and no Dependabot alert is open. Read
    from the plugin's source, not run: `zip` is built on Windows only, and our updates never reach it (the update is
    the bare signed NSIS setup exe, and the plugin unpacks only a download that starts with the zip magic bytes).
    `zip` 9.5.0 waits for an updater release, a security update or a `cargo update` (decision C).
- **Dependabot #40 is open and not merged:** the npm group, `@tanstack/react-virtual` 3.14.23 and `lucide-react`
  1.62.0. Opened after #38's merge and read on 2026-10-31; it needs its own walk pass. **Reopen:** the next Dependabot
  pass; a virtualizer bump re-runs the walk rows b and c of 2026-10-31. *From `open-items.md` §AV.*
  - **Closed 2026-11-11:** Dependabot closed #40 on 2026-11-05 for #41, which carries both packages at newer
    versions (3.14.25 and 1.66.0) and merged here. The walk re-ran rows b and c: no blank frame, and c's numbers the
    same as on 2026-10-31.
- **Accepted with no reopen trigger, from the fix commit's change review** (2026-11-10). Taken under the owner's
  2026-10-21 rule and listed to the owner:
  - The result of the hand-over to the main thread is ignored (`let _ = app.run_on_main_thread(…)`, `lib.rs`). It
    fails only when the event loop's channel is closed, that is when the process is on its way out, where opening
    nothing is the intent. No log line.
  - Windows also opens nothing for a start between the exit request and the lock's release (the new `exiting`
    check). Under 2.5.4 that start reached a window build waiting on a stopped loop, so no window either. Reasoned,
    not walked on Windows; it is the §Q row's case.
  - On Linux and macOS a second copy is now answered before its window starts building; before, once `spawn` had
    returned, which was still before the window existed. So a walk row polls for the window and does not look once.
    Not measured.
  - `destroy` drops the lock while Tauri's resource-table lock is held, on Linux with a blocking `release_name` that
    has no timeout. The plugin's own cleanup does the same under the same lock, so nothing new is exposed; it hangs
    only if the bus daemon stops answering.
  - Not checked: whether tao on Linux delivers user events queued before the loop starts ahead of its ready event.
    It decides whether a very early second start cascades from `main` or is placed by the window system; either is
    no worse than before.
- **Seen in the walks, by design, recorded only:** the Changes view has no file-list separator on a clean tree
  (`ChangesView.tsx:58-71` shows the empty state beside the message column); Ctrl+O is the start screen's shortcut,
  and the repository view opens with Ctrl+T (`useShortcuts.ts:66-69`).
- Plan commit: `aa90b7f9`.

### Added 2026-11-12 — Dependabot #43 and #45, closed

- **#45 (`jsdom` 30.1.3 → 31.0.0, the tests' environment) and #43 (`softprops/action-gh-release` 3.0.3 → 3.0.4, the
  release workflow) merged back to back,** 2026-11-11, squash, in that order: #45 as `bf22c460`, #43 as `f9fdc04b`.
  Neither ships in the app. #44, the npm group that opened with them, waits for its own plan (`open-items.md` §AW).
  *From `open-items.md` §AW.*
  - **One gated tree:** a local branch with both heads merged onto `origin/main` `eda3b76e`. Merged with `--admin`
    and `--match-head-commit`; `origin/main` equalled the gated tree. #43's leftover remote branch was deleted after
    a PR lookup showed it backed no open PR.
  - Checks:
    - local gates on the gated tree, on Windows: `npm ci` (0 vulnerabilities), `jsdom` 31.0.0, Tauri CLI 2.12.4, tsc,
      the build, and `release.yml` parses;
    - the full test suite ten times, 84 files and 1291 tests each, 0 failures; then the five test files named
      below fifty times, 223 tests each, 0 failures;
    - each PR's own CI, green on three OS;
    - `main`'s CI after the merges, run 42964505689, success on three OS on its first attempt (run 42964479279 was
      cancelled by the CI concurrency rule);
    - `main`'s CI on the push of these records and the comment fix (`387291d3`), run 43086689472, success on three
      OS;
    - no VM walk, by the plan's decision B: nothing the app ships changed.
  - Neither known flaky Rust test (`ignored_dir_and_lock_files_are_silent`, `cancel_ends_an_op_with_a_full_queue`)
    failed on any CI run.
  - **What #43 changes (read):** the action's own source is the same; the libraries built into it moved. Three of
    them, the ones that expand `files: dist/*`, moved by a major (`glob` 13 → 14, `minimatch` 10 → 11, `path-scurry`
    2 → 3), and `undici` moved to 6.29.1. A partly wrong match would be silent on a tag, and a missing `latest.json`
    would break every installed copy's update check until a corrected release.
  - **The release dry run, right after the merges (the plan's D2, ruled by the owner):** run 42969587138, the
    owner's dispatch on `main` at `f9fdc04b`, the `signing` environment approved by API on the owner's word. Every job
    that runs passed on the first attempt. The new action uploaded 16 files to the draft, `latest.json` among them;
    the workflow's check of the draft's assets against `dist/` passed; no draft release and no `dry-run-<id>` tag
    were left. **Not covered:** the final publish call, which a draft skips, and release notes against a real tag.
    Both first run on the next tag, on source that did not change, over the new `undici`.
  - **What `jsdom` 31 changes for the tests,** read in both versions' sources and then measured with a throwaway
    test, three runs under each version. A focused button that gets disabled:
    - keeps the focus right after the change, in both versions;
    - on `blur()`: under 30.1.3 nothing happens (the focus stays, no `blur` event); under 31.0.0 the focus goes to
      `<body>` with one `blur` event, at once;
    - with no `blur()`: under 30.1.3 the focus never moves (300 ms waited); under 31.0.0 `jsdom` moves it to `<body>`
      on its own, 30 to 35 ms later (read with a 1 ms poll on a coarse timer), with one `blur` event.
  - **So five comments were wrong, and are corrected** (`8014433f`, `test: the focus comments say what jsdom 31
    does`; comments only, a change review of two passes). They said `jsdom` keeps the focus on the disabled control
    and that the tests' `blur()` gets it to `<body>`. Under 30 that `blur()` did nothing, and 9 of the 12 tests under
    those comments passed because they send the key press straight to `<body>`; under 31 they run with the focus
    really there. The files: `SettingsDialog.test.tsx`, `Dialog.test.tsx`, `StashesDialog.test.tsx`,
    `CommitPanel.test.tsx`, `dialogs.test.tsx`.
  - **What it leaves:** an accepted limit in `open-items.md` §Q (a focus test may fail now and then; 8 of the 12
    tests above and one more wait while a control is disabled), and a deferred row in its §AW (a timer left behind
    under fake timers).
  - **Left as they are,** taken under the owner's 2026-10-21 rule and listed to the owner:
    - in the two test helpers and the `StashesDialog.test.tsx` test, `jsdom` may move the focus before the test's
      `blur()` on a slow machine; the outcome is the same;
    - `CommitPanel.test.tsx:229-233` fires a blur by hand for what WebView2 does and makes no claim about `jsdom`;
    - `Dialog.test.tsx:168-169` says the submit button is disabled while busy, but in its test harness only Close
      is; older than this change and not about `jsdom`;
    - the dry-run step read the release list and the tag refs although the workflow checks both itself.
  - Plan: `docs/archive/plans/2026-11-11-deps-43-45-plan.md`, which also holds what was read of #44. Plan commit:
    `d1b62300`.

### Added 2026-11-13 — Dependabot #46, closed

- **#46 (the npm group, 7 updates) merged,** 2026-11-13, squash, as `a9416b22`: `react-resizable-panels` 4.16.1 →
  4.21.0, `@tanstack/react-virtual` 3.14.25 → 3.14.26 (`virtual-core` 3.19.11), `lucide-react` 1.66.0 → 1.70.0,
  `zustand` 5.0.16 → 5.1.0, `vite` 8.3.5 → 8.3.7 (`rolldown` 1.2.15 → 1.2.18), `@vitejs/plugin-react` 6.2.1 → 6.3.0
  and `vitest` 5.0.5 → 5.1.0. It replaced #44, which Dependabot closed at its run of 2026-11-12. *From
  `open-items.md` §AW.*
  - **What #44's row held:** #44 opened with #43 and #45 on six updates (`react-resizable-panels` 4.19.1 and `vite`
    8.3.6 among them) and was left for its own plan after that run (the owner, 2026-11-11; D1 of
    `docs/archive/plans/2026-11-11-deps-43-45-plan.md`). Its sources were read ahead, in that plan's appendix. The
    newer versions the row expected came, and `@vitejs/plugin-react` with them.
  - **One walked tree:** #46's own head, `0df2549c`, one commit on `387291d3`. No walk branch was pushed: the local
    gates ran in a worktree on that commit, and each VM fetched `pull/46/head` and checked out the hash. Merged with
    `--admin` and `--match-head-commit`; `origin/main` equalled the walked tree; GitHub removed Dependabot's branch on
    its own.
  - Checks:
    - the lock: 30 entries change version, none added or removed; all 30 verified against the registry, 0
      mismatched;
    - local gates on Windows: `npm ci` (0 vulnerabilities), Tauri CLI 2.12.4, tsc, the full test suite three times
      (84 files and 1291 tests each, 0 failures), the build, `cargo fmt`, clippy, `cargo test`, `tauri build
      --no-bundle`, one launch of the exe, and no `VCRUNTIME140.dll`;
    - the build compared with `main`'s, file by file (below);
    - the walks on the Windows VM and the Linux VM, with three comparisons against a build of `main`
      (`docs/archive/walks/2026-11-13-deps-npm-walk.md`);
    - the PR's own CI, run 43217795608, green on three OS;
    - `main`'s CI after the merge, run 43385685662, success on three OS on its first attempt;
    - no release dry run, by the plan's decision B.
  - **The build comparison:** the same 13 files in `dist/assets` by name; the CSS and the shared chunk the same size
    to the byte; the entry chunk 1292 bytes larger; `index.html` identical once the hashes are masked; all six
    grammars still loaded on demand. Two differences, recorded only: each grammar chunk is 5 to 15 bytes larger, and
    lists its two imports in the other order. Read in the `json` chunk: only the import statements' order and local
    names differ. Reasoned: nothing changes at run time. The walks then saw all six grammars colour a diff on both
    VMs.
  - **The walks:** every row passed on #46, on both VMs, but for two cases that are not taken as #46's: the diff
    cursor's far case, which an open row of 2026-10-30 describes (`open-items.md` §AT's sightings; it got a dated
    note; reasoned from that row's measurement on 0.10.24, not repeated on a build of `main`), and one press beside
    the sidebar's scrollbar on Linux, which misses the same way on a build of `main` (measured; below).
    - **BH 10 re-walked** (row a4), as its accepted-limit row asks on a `react-resizable-panels` upgrade: pass.
    - **150 % display scaling** (row a6; the plan's D1, ruled by the owner): every pixel-held panel stayed within
      0.011 px of its first reading across five window sizes, against a limit of 0.67 px, and the separators
      followed the pointer. **Its limits:** a regression check only, with no baseline of `main`; and WebView2
      reported the root's size only in whole CSS pixels, so the fractional sizes were applied but not read back.
    - **`rolldown` 1.2.18 taken as the lock has it** (D2, ruled by the owner): its Linux x64 binary crashes with an
      illegal instruction on CPUs without BMI2. The Linux VM's CPU has it (`grep -c bmi2 /proc/cpuinfo` = 8), and no
      step died. 1.2.19, which fixes it, is left for a later Dependabot PR (decision E).
    - **Compared with a build of `main`** (`387291d3`, 4.16.1): the Linux press, the same; a double-click on
      *Resize details*, 60 % in five states on both (a 69.125 seen in the walk was the dock's later resize); End on
      *Resize output*, the same. One reading differs: a nested separator pinned at min = max reads 50.824 on #46 and
      50.955 on `main`, with nothing different on screen (reasoned, not read in the library: 4.21.0 measures a
      162.4 px panel unrounded).
  - **Triage (the owner, 2026-11-13):**
    - the sidebar's resize bar beside a scrollbar on Linux: accepted, `open-items.md` §Q;
    - End on the dock's resize bar collapsing the dock and dropping the focus: fix it, in its own plan; fixed the
      same day (§AX);
    - taken under the owner's 2026-10-21 rule and listed to the owner: the far case's dated note, the double-click
      as no finding, and the pinned reading, the build's two differences and row a6's second limit as records only.
  - **Two misses of the plan,** both caught in the run: its build check stopped on "a grammar chunk imports the entry
    chunk", which holds on `main` too (the owner ruled to continue, and the check now reads "imports a chunk it did
    not before"); and row d expected the cursor back in view after any scroll, which the open row above already
    said a long scroll does not give.
  - **The walk helpers came into the repository** (D3, ruled by the owner; `f346a5ca`): the Windows VM's frame
    recorder as `docs/smoke/recorder.js`, and its `cdp.mjs` options (`--dragtest`, `--edgegrab`, `--wheel`,
    `--sclick`, `--fling`, `CDP_EXACT`, the Backspace key) in `docs/smoke/cdp.mjs`, both handed over as text and
    checked by SHA-256, with a section in `docs/smoke/smoke-cdp.md`. The Windows picker driver stays deferred
    (`open-items.md` §AW). *From `open-items.md` §AW's walk-helpers row.*
  - **Left as they are,** by the plan's decisions D and E: the two renamed icons stay imported under their old names
    (each `<svg>` carries the old and the new class); versions newer than the PR's (`lucide-react` 1.71.0, `vite`
    8.3.8, `rolldown` 1.2.19) wait for Dependabot.
  - Plan: `docs/archive/plans/2026-11-12-deps-npm-group-plan.md`. Plan commit: `c923d5b8`.
- **#42's exit and update changes ran from an installed copy** (walked 2026-11-17, the update from v0.10.26 to the
  published v0.10.27, on the Windows VM and as a Linux AppImage;
  `docs/archive/walks/2026-11-17-v0.10.27-update-walk.md`). *From `open-items.md` §AW, where they waited for the
  release after v0.10.26.* Every update row passed on both, with 0 WARN and 0 ERROR. The second start by hand, which
  is no row of smoke group AC, failed on Linux under the first harness (below).
  - **The AppImage relaunch releases the single-instance lock first** (`2f6740bb`, in #42's merge `e147d30a`):
    measured on the Linux VM on a session bus that outlives the old process. The old copy released the name, the new
    copy's runtime appeared 15 ms later, the old copy was gone 14 ms after that, and the new copy took the name
    0.3 s after the release. A second start then exited in about 0.2 s and the running copy opened a start-screen
    window: one process, one mount.
  - **`tauri-plugin-updater` 2.14.1 installed the update on both; the signature check is reasoned from the
    outcome:** the Windows exe in place is 0.10.27 and validly signed, the installer the app ran hashed equal to the
    published one, and the Linux file at the image's path is the published 0.10.27 asset. No log has an updater
    line, as in the walks before.
  - **The Windows update path ran clean; its early release of the lock was not watched:** the old app exited 130 ms
    after the installer started, there were never two app processes, one came back with its window and repository,
    and a second start afterwards was turned away by the running copy.
  - **Under `dbus-run-session` the relaunched copy holds no lock.** The app's private bus dies with the old process,
    the new copy cannot reach a bus, and a second start became a second copy with the same repository open.
    `src-tauri/src/lib.rs:147-151` describes that case (no session bus, no single instance). A desktop session's bus
    outlives the app (reasoned; none was walked). The Linux VM ran the update a second time on a standing bus, so
    that the new copy's lock and the second start could be measured. Smoke group BI's row 8 already says to walk
    this without `dbus-run-session`, for that reason; the brief repeated the harness of the 2026-11-14 walk instead.
  - **One miss of the brief:** it expected a second start to bring the existing window to the front. The running
    copy opens a new start-screen window instead, on both platforms, as `src-tauri/src/lib.rs:139-147` says it
    should.
  - **Not reached,** as before: a desktop session, a crash inside the write of the new AppImage, a failed installer
    start on Windows (`open-items.md` §Q), macOS.
  - **What it leaves:** two deferred rows in `open-items.md` §AW (the installer left in `%TEMP%` on Windows, the
    squeezed 800×600 start-screen window on Linux), and new readings in §AF's row L1 (the new AppImage sat
    incomplete under its real name for about 0.5 s, against 0.1 s on 2026-11-14).
- **On Linux a start-screen window opened at 800×600 is squeezed.** A second start of the app opens a start-screen
  window in the running copy; with the other window minimized it came up at 800×600, where the Start column's card
  titles wrap (*Open repository…* over two lines) and a horizontal scrollbar shows at the bottom. The size is from
  the Linux VM's report; the wrap and the scrollbar were seen once, in a half-size screenshot, and not measured.
  Read in the code, not walked: the new window takes its size from the window it cascades from, minimized windows
  are skipped (`src-tauri/src/commands/window.rs`, `cascade_from` and the size lookup in `spawn`), and with none
  left the builder's default size applies, so the same may happen on Windows. Deferred 2026-11-17 under the owner's
  2026-10-21 rule. **Reopen:** the next start-screen layout work, or a report. *From the same record.*
  - **Closed 2026-12-18:** fixed: at 800×600 the Start cards keep 320 px and nothing scrolls sideways (§BM). "The same
    record" is `docs/archive/walks/2026-11-17-v0.10.27-update-walk.md`.
- **The Windows picker driver lives only in the VM's scratchpad** (`WM_SETTEXT` + `BM_CLICK`; `smoke-cdp.md:5-6`
  still lists pickers as hand-walked). Deferred 2026-11-11 under the owner's 2026-10-21 rule, and again on 2026-11-13
  (D3 of `docs/archive/plans/2026-11-12-deps-npm-group-plan.md`), when the frame recorder and the `cdp.mjs` options
  that were deferred with it came into `docs/smoke/` (`open-items-done.md` §AW). **Reopen:** the next walk that needs
  a Windows picker: bring it into `docs/smoke/` then.
  **2026-12-23:** the trigger fired, and had fired once before unnoticed: the Windows VM used the folder picker in the
  walks of 2026-12-07 (`docs/archive/walks/2026-12-07-tauri-2.13-walk.md`, *The Windows VM*) and of 2026-12-22
  (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, CD 3, where the first try sent the path to the wrong control).
  The driver is still not in `docs/smoke/`. **To do** (the owner, 2026-12-23): bring it in, as its own task after this
  round.
  - **Closed 2026-12-25:** the driver is in the repository as `docs/smoke/fixtures/smoke-picker.ps1`, with
    `smoke-close.ps1` beside it for closing the app. It was written anew from a probe of the dialogs, not copied from
    the VM's scratch scripts (seven, from five walks; there was no one driver), and both scripts passed a trial on the
    Windows VM on 2026-12-24 (`docs/archive/walks/2026-12-24-windows-picker-driver-walk.md`). The "wrong control" of
    2026-12-22 named above was no control: that day's script wrote to id 1148, which a folder picker does not have.
    `docs/smoke/smoke-cdp.md`, *File dialogs*, says what it does and what was not tried; a Save dialog is confirmed
    under its default name only. Plan: `docs/archive/plans/2026-12-24-windows-picker-driver-plan.md`. *From
    `open-items.md` §AW.*
- **Three reasoned limits of the two scripts, accepted with no reopen trigger** (the owner, 2026-12-25, triage of the
  picker driver's change review). None was seen. `smoke-close.ps1` asks no window to close and exits 1 when the app runs
  in another Windows session; it prints a count of 0 when dot-sourced inside a function; and `smoke-picker.ps1` checks
  once, when the dialog is seen gone, whether the app is still there, so it does not see a crash after that, which the
  walk's next step over CDP would show. *From the reviews of `docs/smoke/fixtures/smoke-close.ps1` and
  `smoke-picker.ps1`.*

## AX. Added 2026-11-13 — the output dock's resize bar and the keyboard focus, closed

- **Closing the output dock from its resize bar keeps the keyboard focus** (`aa510c6b`, 2026-11-13). *From
  `open-items.md` §AW, where the #46 walk had left it.*
  - **What was wrong:** with the dock open and the focus on *Resize output*, End collapsed the dock, the bar turned
    disabled, and the focus fell to `<body>`. The collapse is the app's own rule (a gesture on the bar that ends at
    the header shuts the dock); only the focus was unhandled. Measured on `main` on both VMs: End on the bar, and
    Enter on *Collapse output*, each end on `<body>`.
  - **What changed:**
    - when the dock closes while the bar holds the focus (End, ↓ at the smallest height, Ctrl+` pressed on the
      bar), the header's toggle takes the focus, once its label reads *Expand output*;
    - the header is no longer rebuilt on every open and close, so the toggle is one element in both states and
      keeps the focus across Enter and Space (the plan's D2, ruled by the owner);
    - every control in the dock's header draws its focus ring inside, a 1 px accent line as rows, tabs and section
      headers have (decision F, "fix now", ruled by the owner after the first walk measured the default ring cut by
      1.5 px at the top and 2.5 px at the bottom in the collapsed header, on `main` too).
  - Checks:
    - five new unit tests. Shown by running them: the End and Ctrl+` cases fail without the `RepoWindow.tsx` change
      and against a variant that checks the focus too late; the toggle's case fails without the `OutputDock.tsx`
      change;
    - `tsc`, the full suite (84 files, 1296 tests), the build, and the Rust gates (429 tests);
    - a change review of four passes, the last clean, after a plan review of four;
    - the walk on the Windows VM and the Linux VM, the fix against a build of `main`: eleven of twelve rows as
      expected on each, with every box and border of the dock identical on the two builds; then a re-walk on both,
      eight rows, all passed: the ring in both themes, and End and Enter once more
      (`docs/archive/walks/2026-11-13-dock-end-key-focus-walk.md`; smoke group CA).
  - **Left alone (decision A, ruled by the owner after the walk):** a mouse drag that shuts the dock ends with the
    focus on `<body>`, as on `main`. The library takes the focus off a bar when a drag that moved it ends
    (`node_modules/react-resizable-panels/dist/react-resizable-panels.js:440-441`, 4.21.0), whether or not the dock
    closes: read there for every resize bar, measured on the dock's bar only.
  - **Two misses of the plan,** both caught before the fix reached `main`: its first two review passes read the library
    in 4.16.1, because the checkout's `node_modules` were still from before #46 (re-read in 4.21.0 in pass 4); and
    it expected the drag to hand the focus to the toggle, which the walk disproved on both platforms.
  - **Left as they are,** taken under the owner's 2026-10-21 rule and listed to the owner:
    - no `aria-expanded` on the toggle (decision E): its label already says the state;
    - Cancel's ring sits just inside the button's own grey border, as a second line;
    - after a click on the bar and Ctrl+`, Windows draws the toggle's ring (`:focus-visible`) and Linux does not:
      WebKitGTK does not make a focus set by script `:focus-visible` after a click (`kbdFocus.ts`), and the app's
      own `data-kbd` mark ignores Ctrl chords, on both;
    - the bar keeps a stale `data-kbd` after it loses the focus (seen on Windows); the ring's rule also needs
      `:focus`;
    - the drag's unit test moves no pointer: it takes the focus off the bar itself, as the library does when a drag
      ends.
  - **What it leaves:** one open row in `open-items.md` §AX (a control that goes away under the focus: the dock's
    prompt, Cancel, the details pane's bars).
  - Plan: `docs/archive/plans/2026-11-13-dock-end-key-focus-plan.md`. Plan commit: `20dbeef2`. The branch's three
    commits (`fa39e797`, `6ea40654`, `42359765`; the walk record cites the first and the last) are one on `main`.
- **The keyboard focus survives a control that goes away, in the dock, across a width and in the Changes view**
  (`0a1554f2`, 2026-11-17). *From `open-items.md` §AX, whose row named the dock's prompt, Cancel and the details
  pane's bars.*
  - **What was wrong:** when the focused control was removed, the focus fell to `<body>`, and arrows, letters, Space
    and Enter did nothing until the next Tab or click. Measured on both VMs on v0.10.26's code
    (`docs/archive/walks/2026-11-14-focus-loss-measurement.md`): Ctrl+` from the dock's prompt, which also threw away
    the text typed there; Cancel going away, by Enter on it or when its operation ended; and a window width crossing
    1340 or 800 px, which rebuilds the details pane and the commit panel under the file list, the diff and
    *Summary*. Maximizing or restoring a window usually crosses 1340 px (reasoned, not measured).
  - **What changed:**
    - in the dock, the header's toggle takes the focus when the dock closes under a focus inside it, and when
      Cancel goes away under the focus (D1, confirmed by the owner; it rewrites decision B of the 2026-11-13 plan);
    - the prompt keeps its typed text across a close and a reopen, and a field that appears with text opens its
      completion list only once its text is edited (D2);
    - across a rebuilt layout, the same control (by tag, role and name) takes the focus back, a text field with its
      selection, and a control on a file row hands it to its list (D3, the second half ruled by the owner);
    - the Changes view does the same when the tree turns dirty or clean, so *Summary* and *Body* keep the focus
      while a file changes on disk (ruled "fix now" by the owner at the triage, after the walk measured the loss).
  - Checks:
    - new unit tests for each rule, among them `useKeepFocus.test.tsx` (13 cases); the Changes view's case fails
      with the hook's key held fixed (shown by running it);
    - `tsc`, the full suite (85 files, 1321 tests) and the build; no Rust file changed;
    - a plan review of four passes and a change review of four, each ending clean;
    - the walk on both VMs at `3977b5b6`: every row with an expectation passed on both, but for two: Ctrl+` from
      the log applies on Windows only, and passed there; the tab switch away from Cancel could not be reached. Then
      the re-walk at `c28b77e7`, three rows with an expectation, all passed on both
      (`docs/archive/walks/2026-11-14-focus-loss-walk.md`; smoke group CB).
  - **Accepted by the owner, 2026-11-14 (`open-items.md` §Q):** a control with no counterpart in the new layout
    stays lost (D4), across a width and across the Changes view's swap.
  - **Two misses,** neither in the code:
    - the plan read that Cancel also goes away when a tab switch shows another repository's operations. The app
      refuses a tab switch while an operation runs, so the walk could not reach that on either VM. The code and
      its unit test for it stay;
    - the change review reasoned that on macOS a pointer close of the dock with the focus inside it now ends with
      the focus on the toggle, and the owner accepted that as a limit on 2026-11-14. The records review found the
      premise wrong by the app's own code comments, written from a macOS finding (`Menu.tsx:141-142` and `:392`:
      macOS WebKit drops the focus to `<body>` at the press of a click on a button), so nothing changes there. The
      owner ruled on 2026-11-17 to drop the limit. macOS is not walked.
  - **Left as they are,** taken under the owner's 2026-10-21 rule and listed to the owner:
    - the Changes view's test file sets `window.innerWidth` and never restores it, which is older than this change;
    - the app's own ring mark (`data-kbd`) on a control that took the focus back follows the last input that was
      not a Ctrl shortcut: a key sets it, a click does not. On Windows `:focus-visible` can still draw a ring after
      a click, on a text field and after Ctrl+`, as recorded above;
    - `data-kbd` stays on elements after they lose the focus (seen on Linux), as recorded for the dock's bar above.
  - **What it leaves:** the open row in `open-items.md` §AX (a switch of view, a dialog's replaced opener, a control
    that turns disabled under the focus, as *Stage all* and *Stash…* do, a toast's *Dismiss*, the toolbar and the
    sidebar across a width, the log across a tab switch, a menu over a rebuilt pane).
  - Plan: `docs/archive/plans/2026-11-14-focus-loss-plan.md`. Plan commit: `bbbe4881`. The branch's five commits
    (`5a10c2c7`, `92924531`, `3977b5b6`, `87bbe92d`, `c28b77e7`; the walk record cites the third and the last) are
    one on `main`.

## AY. Added 2026-11-30 — September leftovers found in a memory prune: fixed, accepted and closed

Items set aside in September walks and reviews and never given a row. They sat only in a Claude memory note until it was
pruned on 2026-11-30; the owner ruled on each that day. The first four rows are the two that were fixed and walked on
2026-12-01, and two items from their review that the owner closed on 2026-12-01; the fifth is the walk on macOS of
2026-12-02, and the sixth a trackpad's coast, fixed and walked that day; the seventh is the move of the walk tips, done
on 2026-12-03; the rows after them were read from the code, not walked. A squash map ends the section.

- **Settings took a git older than 2.24** — fixed 2026-12-01. Settings › Git › *Path* and *Locate git…* now refuse such
  a git with the reason (*Found git version 2.23.0, which is older than the required git 2.24.*) and save nothing, so
  the git in use stays. A launch whose saved git is that old goes on with `PATH`'s git; when `PATH` has none it can use,
  the git-missing screen shows the saved git's reason (the owner's ruling, 2026-11-30). Walked on both VMs: smoke group
  CC, rows 1–6. *Item 1 of the 2026-11-30 triage; plan
  `docs/archive/plans/2026-11-30-git-floor-and-select-pointer-plan.md`, walk record
  `docs/archive/walks/2026-12-01-git-floor-select-pointer-walk.md`.*
- **A resting pointer took over a list's typed match** — fixed 2026-12-01, where it reproduced. On Linux (WebKitGTK
  2.52.6) the engine follows a scroll with a mouse move of its own at the pointer's position, and the option under it
  took the highlight from the typed match, 3 of 3 with a real pointer; Windows (WebView2 158) sends no such move and
  never showed it. Now a key in an open `Select` holds the highlight until the pointer really moves or the wheel is used
  (since 2026-12-02: or a wheel scroll starts; the sixth row here). Walked on both VMs: smoke group CC, rows 7–12 (rows
  9 and 10 on Linux only). What the fix leaves is in `open-items.md` §Q (one move ignored after a key) and §AY (the
  wheel on Windows); macOS and the trackpad are the fifth and sixth rows here. *Item 7 of the 2026-11-30 triage; the
  same plan and walk record.*
- **No automated test covers the order inside `set_git_path`** (refuse, then store) — accepted and closed 2026-12-01,
  the owner. The repository has no harness for commands. Three independent reviewers of the fix found no defect in its
  code; none is recorded as checking the order alone. Smoke group CC's rows 1 and 2 show the order in the app: nothing
  is saved after a refusal. Not taken: splitting the command so a test can reach the order. *From the first independent
  review of the floor's fix (the plan's review record).*
- **The kept refusal also stands in for other `PATH` errors** — accepted as built 2026-12-01, the owner. At launch, a
  saved git refused for its age is remembered, and the git-missing screen shows that reason whenever `PATH`'s git cannot
  be used: none found, one too old (both tested), or one that fails in another way (read from the code, not tested). The
  reason names the git the user picked, and picking a newer one gets them in whatever `PATH` holds; `PATH`'s own error
  is in the log. *From the third independent review (the plan's review record).*
- **macOS: the git floor and the list's fix were not walked** — walked 2026-12-02 on the owner's Mac (macOS 26.7.1,
  WKWebView): smoke group CC, rows 1–12, pass, on a debug build of `1c2ccbfb` that carried a walk probe, the session
  there having no WebDriver for the app's webview. WKWebView sends the same move as WebKitGTK, about 100 ms after a
  scroll that a key or the wheel causes and none after a key opens a list, and the fix holds against it. Not walked: the
  fault before the fix, so that macOS had it is reasoned from that move. The trackpad's coast was measured after that
  walk, and there the typed match was lost; it is the next row. *Deferred 2026-12-01 in `open-items.md` §AY; walk record
  `docs/archive/walks/2026-12-02-group-cc-macos-walk.md`.*
- **A trackpad still coasting when a key is typed in a list** — fixed 2026-12-02 (the owner's ruling that day: fix it,
  in full). Measured on the owner's Mac on a build of `1c2ccbfb`: a letter typed while a swipe's wheel events were still
  arriving lost its typed match on 7 of 9 keydowns. Every wheel event released the hold a key sets (read from the code),
  and the engine's move at the resting pointer then took the highlight. Now a wheel event less than 200 ms after the one
  before continues a scroll and leaves the hold; a wheel event that starts a scroll hands the highlight back to the
  pointer, as before; and 200 ms after the last wheel event of a scroll that went on under a hold, the list scrolls the
  active option into view. The page cannot stop the scroll itself, so the list can show other options until then. Walked
  on `9b05314c`: by the owner's hand on the Mac's trackpad the match kept the highlight in 13 of 13 keydowns typed
  during a coast, 11 at an end of the list and 2 in its middle, and in 12 of them the list scrolled to the match once
  the wheel events had stopped, with the match in view after it (in the 13th it was in view already); scripted with a
  real wheel on both VMs, 3 of 3 on Windows and 6 of 6 on Linux; smoke group CC, rows 7–12 again on all three and the
  new rows 13–17. Not walked: Enter after a coast at an end of the list; the control and the new swipe after a pause
  more than once each by hand; a touchpad on Linux or Windows, a mouse that coasts, another Mac trackpad. What the fix
  leaves the owner accepted that day: three rows in `open-items.md` §Q. *Deferred 2026-12-01 in `open-items.md` §AY;
  plan `docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md`, walk record
  `docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`.*
- **Walk tips that only a memory note held** — done 2026-12-03. The note held 27 tips (the row said about 25). Each was
  checked first: run again, read in the source, or neither. 25 went into `docs/smoke/smoke-cdp.md` (*Selectors that
  hold*, *Proof outside the page*, *Shell traps on Windows*), nine of them marked *not re-tested* on the owner's ruling
  of that day; two did not move: one is about the app's own code and its tests, not about walking, and the other the app
  has since fixed. The note is deleted. What the triage of that work accepted is in §AZ. *Deferred 2026-11-30 in
  `open-items.md` §AY; plan `docs/archive/plans/2026-12-03-walk-tips-plan.md`.*
- **Reset is offered on an unborn branch** — accepted, by design. On a branch with no commit yet the commit menu
  still shows *Reset HEAD to here…* (`RevisionGrid.tsx`; the Reset item has no condition), and picking it points the
  branch at that commit, as `git reset` does on the command line. The label says "HEAD" because an unborn branch has
  no row in the local list to take the name from. Merge and rebase stay hidden there. *From
  `docs/archive/walks/2026-09-06-group-k-walk.md` ("left as is").*
- **The Reset branch dialog has no search box** — accepted, by design. Its list is every branch the move is open to
  (`ResetBranchDialog`; the filters are in `commitMenu.ts`), typing in the list finds one, no branch is picked by
  default, and the dialog shows the command before *Reset*. *From the 2026-09-20 review (its item 10); the review's
  own text is not in the repository, so this is the item as read from the code.*
- **The rebase dialog's disabled squash and fixup hint** — closed 2026-11-30, the owner. The action list in the
  interactive rebase dialog is the app's own `Select` now, which puts each option's `title` on the row it draws
  (`Input.tsx`), and a *squash* or *fixup* that is off carries *No commit above to squash into*
  (`RebaseInteractiveDialog.tsx`). Read from the code, not run. *From the September smoke history that a Claude memory
  note held until 2026-11-30; the history itself is pruned, so the item is as that note named it.*
- **A stored History row past the row count** — closed 2026-11-30, the owner. History scrolls to its stored row when it
  mounts (`RevisionGrid.tsx`), and the virtualizer clamps the index to the last row (`scrollToIndex` in
  `@tanstack/virtual-core` 3.19.11), so a row number past the end lands on the last row; with no rows nothing is
  scrolled. Read from the code, not run. *From the September smoke history that a Claude memory note held until
  2026-11-30; the history itself is pruned, so the item is as that note named it.*
- **"git 2.24–2.26 never walked"** — closed 2026-11-30, the owner. The check that refuses an ignored path is libgit2's
  and never calls git (`refuse_ignored` in `crates/git-core/src/stage.rs`), so the git version does not enter it; its
  comment gives the reasons, one of them `git check-ignore` misreporting a negated rule on git 2.24–2.26, and the test
  `a_negated_ignore_rule_stages` covers such a rule. Not walked on such a git. *From the September smoke history that a
  Claude memory note held until 2026-11-30; the history itself is pruned, so the item is as that note named it.*

**Squash map.** The plan, the walk record, smoke group CC and the rows in `open-items.md` cite the pre-squash commits of
the branch `git-floor-select-pointer`; the branch was squashed into four on 2026-12-02 (tree identical, rehearsed in a
throwaway worktree), and then deleted, on GitHub as well:
- `b569a84f` (the walk helpers and their docs) ← `f1357f96`, `fe8e4ca5` (its `smoke-linux.md` part).
- `61ac79a6` (the git floor, code and tests) ← `f47a6f94`.
- `9b274a77` (the list, code and tests) ← `1ba9da84`, `eb911d6a`, `efd5a84f` (its comments).
- `1c2ccbfb` (the plan, smoke group CC, the walk record and the rows) ← `29b69169`, `fe8e4ca5` (its plan part),
  `c2ca85ea`, `efd5a84f` (its plan part), `5152a158`.
- The walks' builds: `efd5a84f` has the squashed code as is, only docs changed after it. `fe8e4ca5` has the git floor's
  code as is, and the list's code from before `eb911d6a`; `main` has the list's code only in its final form.

**The trackpad fix's branch.** The walk record, smoke group CC, the trackpad row above and four rows in `open-items.md`
§Q cite `9b05314c`, the tip of the branch `select-trackpad-coast` as it was walked; that commit is not on the squashed
branch. The branch was squashed into two commits on 2026-12-02 (tree identical, rehearsed in a throwaway worktree):
`93fdef73`, the code and its tests, as it was; and one docs commit ← `9b05314c`, `2aa5e994` and the commit of the triage
rulings. `9b05314c` has the code of `93fdef73` as is; only a doc changed in it.

## AZ. Added 2026-12-03 — the walk tips' move into the smoke docs: accepted, closed

Two items from the move of the walk tips of September and October into `docs/smoke/smoke-cdp.md` (plan
`docs/archive/plans/2026-12-03-walk-tips-plan.md`), both accepted by the owner with no reopen trigger: the first on
2026-12-03, kept on 2026-12-04 with the corrected facts, and the second on 2026-12-04. The two other items of the triage
of 2026-12-03 were fixed in that work's commit.

- **A dated selector in `smoke-cdp.md`** — accepted 2026-12-03, the owner. The paragraph *Never select a toolbar button
  by position* says that `[role="toolbar"][aria-label="Repository"] > button:first-of-type` resolves to **Pull**. Most
  toolbar controls have since got a wrapper of their own (a `<span role="none">`, `DisabledHint.tsx`); the one button
  left as a direct child of the toolbar is the *Branch filter* of the History view (the app's own Select, `Toolbar.tsx`;
  not there at the narrowest toolbar tier). So that selector resolves to the Branch filter in the History view and to
  nothing elsewhere: read in the source, not run in the app. The paragraph is the account of a walk of 2026-09-11, the
  selector is its example of what not to do, and the rule it gives still stands. The owner ruled on a report that said
  the selector matched no button; the review found the Branch filter after the ruling, and the owner was told the same
  day. On 2026-12-04 the owner kept the acceptance with those facts. *Not one of the tips; the paragraph was in the doc
  before the move.*
- **The *Banners* bullet says "while an operation runs"** — accepted 2026-12-04, the owner. The bullet in `smoke-cdp.md`
  says every banner button but `Commit merge`, `Commit` and `Open commit panel` is disabled while an operation runs. The
  app also disables them while a native confirm box is open, before the operation starts (the one before a stash clear
  is such a box): read in the source by the reviewer, not run. A walk answers the box before it looks at a banner. *From
  pass 4 of the change review of the walk tips' move.*

## BA. Added 2026-12-04 — Dependabot #51 and #52, closed

Two single-file bumps, each checked for what it changes and where it comes from, and merged on the owner's word of
2026-12-04. Recorded by `docs/archive/plans/2026-12-04-deps-holds-plan.md`; what is still open of that Dependabot run
(the Tauri hold) is in `open-items.md` §BA, the `notify` hold being closed in §AV and §BG; the groups rebuilt from #49
and #53 are closed in §BF. What the rows state was checked on 2026-12-04: the merge commits' diffs, crates.io for a
manifest's range, upstream's repository and release notes for #52's pin, and the API for the alert and for the runs and
their jobs. What is only reasoned says so.

- **#51 (`cookie` 0.18.2 → 0.18.3) merged,** 2026-12-04, squash, as `31fae1dd`. `Cargo.lock` only, from crates.io. The
  lock also resolves `syn` for `cssparser-macros` to 2.0.119 where it was 3.0.4, which that crate's manifest allows
  (`>=2, <4`). It closed Dependabot alert 11 (GHSA-8wcq-xq25-7fhm, medium), which left no alert open. **No walk** (D3 of
  the plan, the owner, 2026-12-04). Reasoned, not run: the advisory needs private cookies, which the app does not use.
- **#52 (`softprops/action-gh-release` 3.0.4 → 3.0.5) merged,** 2026-12-04, squash, as `c212395f`. The pin
  `88b783939ccdbabad21b9a37510aed7fad5f2e60` is on upstream's default branch, at tag `v3.0.5`. Read in its notes at the
  time: with `generate_release_notes: true` a re-run replaces the notes. Our workflow gives `body` on every run. **Read
  on 2026-12-14,** in upstream's changelog and source between the two pins (the built `dist/`, which is what runs, was
  not read): four more changes. An existing release is now found through GitHub's GraphQL API, with the REST listing as
  a fallback. An update that would change nothing is skipped, but only when notes are not generated, and our step always
  generates them. An update leaves the target commit out unless it changes, and one that GitHub refuses fails the step
  before any upload. A file matched by two patterns is uploaded once, and our step gives one pattern. A first run for a
  tag creates the release as before and updates nothing, and a dry run takes a new tag each time, so the dry run below
  exercised the new lookup and the create path only. A re-run on a tag that already has a release has not run here with
  3.0.5; by the source its body for our inputs is the same, and how it treats the empty target our step passes on a tag
  was not read. Reasoned, not run.
- **The checks after the two merges.** `main`'s CI on `c212395f`: run 47270005352, success on three OS (the run on
  `31fae1dd` was cancelled by the second merge, as the workflow's concurrency rule does). **The Release dry run** that
  #52 called for, as a change to the publish step: run 47272588955 on `c212395f`, success in every job but `checks`,
  which a dispatch skips. The `signing` gate was approved through the API on the owner's word; the publish job ran the
  new pin; no draft release and no `dry-run-…` tag was left behind. It also built and signed with `cookie` 0.18.3 on
  three OS.
- **Accepted at the triage of this work's change review,** 2026-12-04, the owner, each with no reopen trigger:
  - the plan cites the release skill's alerts step at `:82-88`; after the insert of the holds' check that step is at
    `:90-96`. The plan is a dated record. The same for its `crates/git-core/Cargo.toml:22-23`, now `:23-24` since the
    comment above the pin grew by a line (found after the triage; taken as the same ruling, for the owner to overturn);
  - `tauri*` in the cargo `ignore` also matches `tauri-winres` (0.3.6 in `Cargo.lock`), which no manifest names.
    Dependabot's version updates cover the dependencies a manifest names (GitHub's options reference, read 2026-12-04);
  - the skill's `grep -n -A2` shows two lines after each entry's name. An entry has at most two more fields, `versions`
    and `update-types`;
  - the Tauri row's dated trigger, 2027-01-15, may fire before its plan is due, since that plan comes third (D5). The
    cost is one early look;
  - from the plan's own review: the first body line of the records commit is general; "Not in this plan" does not repeat
    D5's order; "`notify` 9 is the smaller job" (D5) is reasoned, not measured. And the reader of the two dated triggers
    is a note in the assistant's project memory, which the repository cannot show: ruled with D8, its limit stated
    there.
- **Fixed at that triage:** the comment above the pin in `crates/git-core/Cargo.toml` names both `ignore` entries, where
  it named one; the release skill says an entry "is covered by" a row, where it said each "has" one (four entries, two
  rows); the comment in `dependabot.yml` calls only the WebKit bindings' move a major one (`gtk` goes 0.18 to 0.19).
- **The holds are pushed,** 2026-12-04, on the owner's go: `c212395f..0be786e6`, six commits. Asked for the push, the
  owner had the eight local commits squashed first; they became six, with the tree unchanged but for one line of the
  plan (a local hash the squash removed), and the six messages were reviewed in two passes. CI run 47296342298 on
  `0be786e6`: success on the three systems. What Dependabot opened after it, #54 and #55, is in §BF.

## BB. Added 2026-12-05 — two rulings kept only in a memory note: accepted, closed

Two rulings that no file in this repository recorded. Their only source was a Claude memory note, a private file kept
outside this repository, which gave each in one line, quoted below; a grep of `docs/` on 2026-12-05 found neither
elsewhere. Moved here in a sweep of the memory notes on 2026-12-05 and kept as closed accepted items, on the owner's
word that day. Nothing here was run in the app. No reopen trigger on either.

- **Renaming a tag.** The note: "Tag rename: declined by the owner (not git-native)." It gave no date for the ruling.
  The app offers no tag rename: a grep of `src/`, `src-tauri/` and `crates/` on 2026-12-05 found none.
- **Type-ahead in a `Select`.** The note: "Type-ahead in the Select: Space-as-text and whole-buffer-first were dropped
  as by-design (2026-09-20 review)." It stood in the note's list of rulings that this file did not record, and the note
  said neither who dropped the two points nor what they were. The full codebase review of that date is §N above; its
  findings file (`docs/archive/plans/2026-09-20-codebase-review-findings.md`) does not mention them. The owner accepted
  the row with that gap on 2026-12-05.

## BC. Added 2026-12-05 — the status-and-history sweep: accepted, closed

From the sweep of 2026-12-05, which moved journal lines out of the main docs into `README-history.md`,
`open-items-history.md` and `docs/smoke/HISTORY.md`. What the sweep left in place, each ruled by the owner that day
unless the row says otherwise. No reopen trigger on any.

- **The two smoke checklists keep their dated walk notes and ship lines.** `smoke-test.md` and `smoke-test-post-v1.md`
  count as steps plus run log: a tick and its note are one entry. Counted in `smoke-test-post-v1.md` that day: 39 ship
  lines under group headings and about 219 notes on rows. Only three stale clauses in the two intros moved.
- **Source stamps in `smoke-cdp.md` and `smoke-linux.md` stay.** A note such as `(group BO 4, 2026-10-05)` behind a
  harness fact is its observed date and the pointer to its evidence, and an incident that is a rule's only reason stays
  as written. The same ruling keeps the clause on the output dock's double-click in `smoke-cdp.md`, and the *Walked
  2026-10-06 on Search commits* stamp in `smoke-linux.md` (left on the sweep's recommendation, shown to the owner before
  the go).
- **The README's *Shipped since v1* line stays.** It is the only place the Features list names cherry-pick / revert,
  interactive rebase, blame, file history, submodules and worktrees. A reframing waits for a rewrite of that section.
  *(2026-12-05: the rewrite ran, `docs/archive/plans/2026-12-05-readme-features-plan.md`; the line is in
  `README-history.md`.)*
- **`open-items.md`'s preamble keeps the sentence on the close-out plan.** The sentence after it says "that plan's" and
  needs it.
- **`smoke-cdp.md` › *Inside Windows Sandbox* opens with "It needs …".** The sentence before it moved to the history
  file; the heading above gives "It" its meaning.
- **Section intros in `open-items.md` that say where closed rows went stay where the section still has open rows** (§AV,
  §AW, §AX, §AY). Left on the sweep's recommendation, shown to the owner with the ruling on the six sections that had no
  open row.
- **The sweep's coverage.** `docs/design/style-guide.md`, `src/README.md` and parts of `smoke-cdp.md`, `smoke-linux.md`
  and `smoke-test.md` were scanned for dates, version numbers and tense words, with each hit read in context; they were
  not read line by line. `open-items.md` §Q was matched for closed stubs by one phrase only. A journal line with none of
  those marks may remain.
- **Passages the sweep deleted and did not move.** Found by the review of 2026-12-14; the sweep's commit says the
  history files hold the moved text as written. The second paragraph of `open-items.md`'s preamble, with its list of the
  letters that had nothing open left and its sentence on §V's two remaining rows: in `open-items-history.md` since
  2026-12-14, as written. In this file, the sentence "The open-items §J heading is gone (nothing open is left there);
  this section now holds the whole history." in §J, and the same sentence in §L. In `docs/design/style-guide.md`, ",
  where the Commit button was" in the `ViewSwitch` row. In `src/README.md`, "where the Commit button was" after the
  ViewSwitch and "(its `label` alone no longer hints)" after the IconButton's `title`. Each was journal data, and the
  text that remains is true (read on 2026-12-14). Accepted as deletions, the owner, 2026-12-14, on the recommendation.

## BD. Added 2026-12-05 — the README's Features rewrite: accepted, closed

From `docs/archive/plans/2026-12-05-readme-features-plan.md`, which added ten bullets for shipped features to
`README.md` › *Features*. Ruled by the owner that day. No reopen trigger.

- **The new bullets were checked by reading, not in the running app.** Each claim was read in the source or in the
  feature's smoke group (N, P, Q, R, U, Z, AK, AL, AM, AO and AP in `smoke-test-post-v1.md`, each walked when its
  feature shipped). No walk ran for the rewrite, so a regression since those walks, or a difference on Linux or macOS,
  would not have shown.

## BF. Added 2026-12-06 — Dependabot #54 and #55, closed

The two groups Dependabot rebuilt after the holds of 2026-12-04, each with one commit of ours, walked on one tree and
merged back to back on the owner's word of 2026-12-06. Plan: `docs/archive/plans/2026-12-04-deps-54-55-plan.md`. Walk
record: `docs/archive/walks/2026-12-05-deps-54-55-walk.md`. What stays open is in `open-items.md` §BF.

- **#54 (the cargo group, 5 updates) merged,** 2026-12-06, squash, as `6181e827`: `windows-sys` 0.61.2 → 0.101.0,
  `tauri` 2.12.5 → 2.12.7, `tauri-plugin-opener` 2.7.2 → 2.7.3, `tauri-plugin-store` 2.5.0 → 2.5.1 and `tauri-build`
  2.7.4 → 2.7.6. With it our fix (`10bfa99b` on its branch): `"Win32_Security"` added to `windows-sys`'s feature list in
  `crates/git-core/Cargo.toml`. `CreateJobObjectW` sits behind that feature in both versions (read in the crate). On
  0.61.2 four other crates turned it on for the shared copy; only three crates use 0.101.0 and none asks for it
  (`cargo metadata`), which is why #54 was red on Windows (CI run 47296628928, E0432 at Clippy). With the fix the
  Windows gates pass (measured).
- **#55 (the npm group, 14 updates) merged,** 2026-12-06, squash, as `de0d81e4`: among them `react-resizable-panels`
  4.21.0 → 4.27.0, `@tanstack/react-virtual` 3.14.26 → 3.14.31 (`virtual-core` 3.19.11 → 3.19.16), `lucide-react` 1.70.0
  → 1.85.0, `vite` 8.3.7 → 8.4.0 (`rolldown` 1.2.18 → 1.3.4), `@tauri-apps/api` 2.12.4 → 2.12.5,
  `@tauri-apps/plugin-store` 2.5.0 → 2.5.1 and `@tauri-apps/cli` 2.12.4 → 2.12.6. With it our pin (`da4f5be6` on its
  branch): `release.yml` installs `tauri-cli` 2.12.6, to match the npm CLI, which `checks.yml` enforces and which is why
  #55 was red on Linux (CI run 47296705518).
  - **What `open-items.md` §BA's row on the rebuilt groups held,** before it moved here: #49 (cargo) and #53 (npm) could
    not merge as they stood. Within three minutes of the push of the holds (`0be786e6`) Dependabot closed both and
    opened #54 and #55, without `notify` 9, `notify-debouncer-full` 0.8 and the Tauri 2.13 line. Both were left for a
    plan of their own, which this is.
- **The owner's rulings on the plan, 2026-12-04, (a) in each of D1 to D6:** `windows-sys` 0.101.0 taken, with the
  feature fix; the macOS restart as a deferred row (`open-items.md` §BF); a short hand walk on the Mac; the dry run read
  from its log and artifacts, with no install; `vite` 8.4.0 taken with its new native Windows package,
  `napi-windows-process-start-time` 0.1.0, whose binaries were not inspected (the same maintainer and publishing route
  as `vite`); row a6, the panels at a 150 % display scale, re-run.
- **One walked tree:** the branch `deps-54-55` at `90981f07`, which is `origin/main` `0be786e6` with both heads and the
  two commits merged in. Every gate and walk ran on it. Merged with `--admin` and `--match-head-commit`, each on the
  first try; `git diff --quiet deps-54-55 origin/main` exited 0 afterwards.
- Checks:
  - the plan's readings of the published crates and packages, and its review: five passes, the last with no findings;
  - local gates on Windows: `npm ci` (0 vulnerabilities), Tauri CLI 2.12.6, the pin check by hand, tsc, the full test
    suite three times (85 files and 1350 tests each, 0 failures), the build, `cargo fmt`, clippy, `cargo test`,
    `tauri build --no-bundle`, one launch of the exe, and no `VCRUNTIME140.dll`;
  - the build compared with `main`'s, file by file (below);
  - the change review of the two commits: one pass, nothing to change;
  - each pull request's own CI with our commit, green on three systems: runs 47325466521 (#54) and 47325470165 (#55);
  - CI on the walk tree, dispatched by the owner: run 47547869646, green on three systems;
  - the walks on the Windows VM, on the Linux VM and by the owner's hand on the Mac, with three follow-ups that compared
    readings against a build of `main` (the walk record);
  - the two squash messages reviewed before the merges: one pass, nothing to change;
  - `main`'s CI after the merges: run 47605354405 on `de0d81e4`, success on three systems on its first attempt (the run
    on `6181e827` was cancelled by the second merge).
- **The build comparison:** the same 13 files in `dist/assets` by name; `index.html` identical once the hashes are
  masked; all six grammars still loaded on demand; the CSS 14 bytes larger. **One stop condition fired: the entry chunk
  grew by 11792 bytes** (711404 → 723196), over the plan's 10 kB. Measured from source maps: `react-resizable-panels`
  +7837, `@tanstack/virtual-core` +4042, `lucide-react` +189, `@lezer/common` +78, `@tauri-apps/api` +46, `react-dom`
  −504, 104 bytes not attributed, and no package new to the entry. Put to the owner at once, who ruled to continue
  (2026-12-04).
- **The walks:**
  - **The Windows VM: every row passed by its count, but for the plan's two wrong expectations (below),** among them the
    two that reach `windows-sys` 0.101.0 (a cancelled fetch's process tree was gone 0.23 s after the cancel: the job
    object; tabs dragged out of and into windows) and BH 10 (row a4), as its accepted-limit row asks on a
    `react-resizable-panels` upgrade.
  - **150 % display scaling** (row a6): across five window sizes and back to the first, every pixel-held panel stayed
    within 0.01 px of its first reading, and a build of `main` read the same within 0.01 px. The numbers follow the
    window size the app starts from; 2026-11-13's were reproduced by neither procedure on either build.
  - **The Linux VM: the rows passed, and the web process died once,** deferred (`open-items.md` §BF).
  - **The Mac: the file list, the diff, a separator and the recent repositories across a restart pass;** blank History
    rows in very fast coasts, the same on `main`, deferred (§BF).
  - **Compared with a build of `main`** (`0be786e6`), the same on both: the diff cursor's far case (0 px now, where #46
    read 40; a dated note on `open-items.md` §AT's row); a tab dropped level on a window beside it (deferred, §BF); row
    a6; the focus after End on the dock's resize bar (the fix of §AX); the `.html` highlight counts; no loss of the web
    process in 20 runs each. **One reading differs:** the details pane's side column after the window was narrow
    (deferred, §BF).
- **Triage (the owner, 2026-12-05):** four deferred rows, in `open-items.md` §BF beside D2's: the Linux web process,
  with a soak before the next release; the Mac's blank rows, with a measurement; the tab drop; the side column. And one
  accepted:
  - **Accepted, closed, with no reopen trigger: on the Mac the owner had to click twice to put the focus on a commit,**
    and Home and End did nothing until a row had it. Reasoned by the Mac's session, not verified with the app in front:
    the terminal was in front, and the first click on a macOS window that is not active only activates it.
  - Taken on the recommendation, without a question, and listed to the owner: the new-tab button's "(Ctrl+T)" tooltip on
    macOS is covered by `open-items.md`'s row on the shortcut hints; the far case's dated note; the follow-ups to the
    VMs, sent without asking, as the repeat on `main` that the plan asks of row g, extended to the other readings that
    differed; and what the walk record holds as seen on the way and as limits of its method.
- **Two misses of the plan,** both found by the walks: row j expected highlight spans inside an `.html` file's `<style>`
  and `<script>` blocks, which the app's bare HTML parser never gives (`src/lib/highlight.ts:46`; the same on `main`,
  measured); and row d expected the far case to scroll 40 px, which neither build does any more.
- **Left as they are,** by the plan's decisions C, E and F: the versions newer than the pull requests' wait for
  Dependabot; `open-items.md` §AT's `observeVisibleRect` row is not reopened; the row on a release run building ssign
  and the Tauri CLI from source stays deferred.
- **The Release dry run** that the pin calls for: run 47609076207 on `de0d81e4`, dispatched by the owner on 2026-12-06,
  its `signing` gate approved through the API on the owner's word. Success in every job but `checks`, which a dispatch
  skips. Read in its log and artifacts (D4 of the plan: no install):
  - `tauri-cli v2.12.6` installed on all three legs;
  - *Pin the AppImage tools*: four `OK`, and the Linux bundle step's own check for a `Downloading` line passed; the
    AppImage's runtime reads type2-runtime `dd6cebe` (`--appimage-version` on the artifact under WSL), as before;
  - the Windows leg made exactly two downloads, `nsis-3.13.zip` and `nsis_tauri_utils.dll` v0.5.3, as in run
    41168581743; the exe unpacked from the installer lists no `VCRUNTIME140.dll` (`dumpbin /dependents`);
  - the `.rpm` staged as `T4-Git-UI_0.10.27_x86_64.rpm`, the asset name v0.10.27 has (the bundler's own name for it:
    `T4 Git UI-0.10.27-1.x86_64.rpm`);
  - the signature checks green: the Windows check printed `Valid` and timestamped for its three files, the macOS
    signature is valid on disk, and `verify` printed OK for the three updater packages, each with `version:0.10.27`;
  - the draft created and deleted; no draft release and no `dry-run-…` tag is left;
  - build times: `cargo install tauri-cli` 7 m 21 s on Windows, 6 m 22 s on macOS and 4 m 43 s on Linux; ssign 2 m 26 s;
    the legs 19 m 38 s, 23 m 49 s and 12 m 38 s. Noted on `open-items.md`'s row on a release run building both from
    source, and on §Q's row on what the Release build still fetches unpinned.
- **The branches:** GitHub removed #55's branch on its own. `deps-54-55` and #54's branch were deleted on 2026-12-06 on
  the owner's word, each after a lookup showed no open pull request behind it. The local walk worktree and its three
  branches are removed.
- **A tab dragged straight across to a window beside it is not adopted.** On Windows, with two windows side by side at
  the same height, a tab dragged level from one strip onto the other window does not move there: the release counts as a
  reorder within its own strip, and nothing happens. With the target window moved down 300 px the same drop was adopted.
  Read, not run under a debugger: the strip test at `useTabDrag.tsx:183`, which decides while the pointer moves whether
  the drag is a reorder or a tear-off, checks the vertical band only, with no horizontal bound. Measured on the Windows
  VM on the walk tree and on a build of `main` at `0be786e6`: the same, so it is not from #54 or #55. Deferred
  2026-12-05 by the owner. **Reopen:** the next tab-drag work, or a report.
  - **Closed 2026-12-18:** fixed: the tab comes out 24 px past the window's side, and the window beside it takes it
    (§BM).

## BG. Added 2026-12-06 — the `notify` hold lifted, closed

The file watcher moved from `notify` 8.2.0 with `notify-debouncer-full` 0.7.0 to 9.0.0 with 0.8.0, and the hold of
2026-10-30 is gone from the five places that kept it. Plan: `docs/archive/plans/2026-12-06-notify-9-plan.md`.
Measurement: `docs/archive/walks/2026-12-06-notify-9-measurement.md`. Walk record:
`docs/archive/walks/2026-12-06-notify-9-walk.md`. The hold's own row, as it stood, is in §AV. What stays open is in
`open-items.md` §BG and §Q.

- **The port, `1ee49651`:** `crates/git-core/Cargo.toml` asks for `notify = "9"` and `notify-debouncer-full = "0.8"`,
  the pin and its comment gone; `watch.rs` sets the debouncer up through its own `Config` (the import, the constructor
  call, a clause in one comment); `Cargo.lock` moves six entries (`notify` 9.0.0, `notify-debouncer-full` 0.8.0 and
  `notify-types` 2.3.1 in; `fsevent-sys` out; `objc2-core-services` 0.3.2 and `xxhash-rust` 0.8.21 new);
  `.github/dependabot.yml` loses the two `ignore` entries and their comment. Later `notify` versions come through
  Dependabot's cargo group like any other crate.
- **The owner's rulings on the plan, 2026-12-06,** the proposal in each of D1 to D4: the measurement's pass mark (the
  watcher thread's CPU time at most twice 8.2.0's, in both set-ups of 9.0.0, at both tree sizes, in both ways of
  deleting); the macOS limit of 21 watched repositories accepted with a §Q row, if the walk confirmed it; no Release dry
  run, and a check of the Intel build on the Mac in its place; the four changes in behaviour that come with the upgrade
  taken (a refresh for a file created and removed inside the debounce window; full refreshes on Windows when a burst
  overflows the read buffer; a warning and a full refresh on a watcher error, with a watcher on Linux where a directory
  cannot be read; a refresh when a repository's folder goes away).
- **The measurement, on the Linux VM, before any code changed:** 62 runs of a standalone program. The mark was met in
  all eight cells. The watcher thread's median CPU time, 8.2.0 against 9.0.0 set up as the app sets it up: 527 against
  106 ms and 672 against 340 ms for 10 000 and 30 000 directories deleted at once; 724 against 140 ms and 2239 against
  444 ms for the same trees deleted slowly. The control, 8.2.2 on the slow delete of 30 000 directories: 114 951 ms, 51
  times 8.2.0's.
- Checks:
  - the plan's readings of the published crates, and its review: six passes, and a seventh on the edits after the go,
    each loop closed by a pass with nothing to change;
  - the measurement record's review against the raw rows: four passes, the last with no findings;
  - local gates on Windows: `cargo fmt --all --check`, clippy with `-D warnings` and `cargo test --workspace --locked`
    (430 passed, 0 failed);
  - the change review of the port: one pass, nothing to change;
  - CI on the branch `notify-9`, pushed on the owner's word and dispatched by the owner: run 47648939271, green on three
    systems;
  - the walks on the Linux VM, on the Windows VM and on the owner's Mac, on release builds of the port and of its
    parent, with one follow-up on Linux;
  - the Intel build of the new macOS backend, checked on the Mac in place of a Release dry run (D3):
    `cargo check -p git-core --target x86_64-apple-darwin`, exit 0, no warning;
  - the walk record's review against the raw reports: ten passes, the last with no must-fix and no should-fix;
  - CI on `main`, pushed on the owner's word on 2026-12-06: run 47680240658, green on three systems. The branch
    `notify-9` was deleted after it, on the owner's word, with no pull request behind it.
- **What the walks found** (the walk record has the rows): every row met its pass line but two on the Mac, the limit
  row, which did not reach the limit, and the open-and-close row, which cannot be settled. After a delete of 10 000
  directories the next edit showed as fast as with 8.2.0 on Linux and on Windows, and on Linux the app used 0.13 s of
  CPU where 8.2.0 used 0.57 s. The only `watch error` lines were the ones the unreadable directories of the Linux walk
  are meant to cause.
- **The triage, 2026-12-06, the owner:**
  - **The macOS limit: accepted and closed, with no §Q row.** The walk did not reach it: 25 repositories open, 25
    watchers. Measured on the Mac: the system raises the process's soft limit of open files from 256 to 2560 at the
    first FSEvents stream. Read from `notify` 9.0.0 (`fsevent.rs:592`, `:981`), not measured: the limit is then 213
    watched roots, one for an ordinary repository and three for a linked worktree. The plan's D2 was ruled for 21.
  - **Some bursts of changes reload twice: accepted, with a reopen trigger** (`open-items.md` §Q).
  - **Windows, the full refreshes after a burst: accepted and closed as read, not seen.** 50 000 files from one writer,
    about 2 400 to 3 200 a second, brought no rescan on either build. The burst took 20.8 s to write with 9.0.0 and 15.5
    s with 8.2.0, one run each, not looked into.
  - **The Mac's two open readings: accepted and closed.** The thread count after 30 rounds of open and close ended 4
    higher on both builds, and no later reading was taken; `lsof` lists 124 lines against 67 with the same five tabs
    open, flat over the rounds, not explained.
  - **Machine and session names in older records: the live smoke checklist is scrubbed in a chore of its own**
    (`open-items.md` §BG); the 36 archived plans and walks that hold such names stay as written.
  - **The reviewers' untaken notes and two small readings: left as recorded.** The notes are wording in the plan, the
    measurement record and the walk record. The readings: one Linux timing that showed a fetched commit before the stamp
    taken for its fetch, not repeated in 16 runs; and the rename row, which Windows did not run on 8.2.0 (Linux and the
    Mac did, and found no difference).
- **Not seen, of the four changes taken:** the full refreshes after a burst on Windows (above), and the refresh when a
  repository's folder goes away. On Windows and on the Mac the tab kept its content on both builds, which is
  `open-items.md` §AJ's row; a dated note there says so.
- **Taken without a question and told to the owner:** one program file for the measurement's four builds, switched by
  cargo features; the slow delete paced by the watcher thread's idleness; a slow run counted when no rescan came during
  the delete; the port's commit type, `build:`; the port's parent as the walks' baseline; the delete of 10 000
  directories asked of all three systems; one follow-up to the Linux VM.
- **The Windows stop race** the hold kept (a watch stopped as a repository closes could start a read on a handle it had
  closed; read in 8.2.0, never seen): 9.0.0's stop path reads as fixed, and 30 rounds of open and close on Windows left
  no hang and no `watch error`.
- **The smoke checklist's note** on a worktree locked and unlocked inside a second (`docs/smoke/smoke-test-post-v1.md`,
  the *Force that still fails* row) now says the pair causes one reload: seen on all three systems with 9.0.0.
- **The live smoke checklist names a session: closed 2026-12-06.** The row was in `open-items.md` §BG, deferred at the
  triage above. The session's name is out of the four walk notes of `docs/smoke/smoke-test-post-v1.md` that held it;
  each now says "Windows VM" and no more. The owner saw the four changes and said to make them. The file's lines were
  not rewrapped. The archived plans and walks keep such names, as ruled.

## BH. Added 2026-12-06 — Dependabot #56 and #57, closed

Two updates that Dependabot opened on 2026-12-06, a minute after the push that took the `notify` entries out of its
config: read, and merged the same day on the owner's word. Plan: `docs/archive/plans/2026-12-06-deps-56-57-plan.md`,
which has the readings in full. Nothing of them stays open; two open rows in `open-items.md` (§AT's `observeVisibleRect`
row and §BF's row on blank History rows on macOS) got a dated note each. What is only reasoned says so.

- **#56 (the npm group, four updates) merged,** 2026-12-06, squash, as `7f926724`: `vite` 8.4.0 → 8.4.1,
  `@vitejs/plugin-react` 6.3.0 → 6.3.1, `@tanstack/react-virtual` 3.14.31 → 3.14.32 and `lucide-react` 1.85.0 → 1.87.0,
  and with them in the lock `@tanstack/virtual-core` 3.19.17 and `@rolldown/pluginutils` 1.1.1. All six come from the
  npm registry with a provenance attestation, and each `integrity` value in the lock equals the registry's (6 checked, 0
  differ).
  - **What ships, measured:** the front end built on `main` and with #56 (`npm ci`, `npm run build -- --manifest`, on
    Windows). `index.html`, the CSS, the fonts and the grammar chunks are the same. The entry bundle differs in the
    seven path strings of four icons (`Cherry`, `Cloud`, `Link`, `Undo2`), one line of the icon component,
    `virtual-core`'s changes, and the dependency ranges it carries. Nothing of `vite` or its plugin shows in it.
  - **Read, not seen:** the four icons draw the same (the path data is rewritten, not redrawn); the icon component's
    change needs an icon with children, and the app has none; `virtual-core`'s changed lines sit behind a call the app's
    five lists never make.
- **#57 (`actions/setup-node` 7.1.0 → 7.2.0) merged,** 2026-12-06, squash, as `89447ec5`. The pin
  `8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce` is the commit upstream's tag `v7.2.0` points to. Read in the action's
  source: a new input that is off by default, aliases we do not use, a second place to read the list of Node versions
  from when the GitHub API fails, and a token change that needs a mirror, which we do not set. Not read: the action's
  bundled `dist/`, which is what a runner executes.
- **The owner's rulings, 2026-12-06,** the recommendation in each:
  - **No walk** (D1 (a)). The earlier moves of `virtual-core` (#37, #41, #46, #55) were each walked; this is the first
    merged on a reading. Accepted with it: a wrong reading of the icons or of the list code would first show in use.
  - **No Release dry run** (D2 (a)). The Node step is none of the steps the release skill asks a dry run for, and CI
    runs the same action with the same inputs on the same three runner images. Accepted with it: a failure of the step
    only in a release would leave that release's tag pushed and nothing published.
  - **The reviewers' seven untaken notes on the plan: left as recorded.** The plan's review record lists them.
- Checks:
  - each pull request's CI: runs 47680389716 (#56) and 47680444261 (#57), success on three systems;
  - the plan's review: six passes, then two on the edit that recorded the rulings, each loop closed by a pass with no
    must-fix and no should-fix;
  - the heads checked before each merge, and after the merges `origin/main`'s `package.json` and lock equal to #56's
    head's and its two workflow files to #57's (`git diff --quiet`, exit 0 each);
  - `main`'s CI on `89447ec5`: run 47689496931, success on three systems (the run on `7f926724` was cancelled by the
    second merge). In its log on each system: the action at `8fccf151`, Node 24.22.3 taken from the runner's own tool
    cache, the npm cache not found and saved at the job's end.
- **What no run has exercised:** the action's changed code that lists and downloads Node versions. The runners carry
  Node 24, so neither #57's CI nor `main`'s reached it; it runs only on a runner without one. The save of the npm cache,
  which #57's own CI did not reach either (its cache was a hit), ran on `main`'s CI.
- **Taken without a question and listed to the owner:** the order (#56, then #57) and the squash under Dependabot's
  titles, #56 with a two-line body naming the four packages; no local test run beyond the build comparison, each pull
  request's CI being the gate; the two together first tested by `main`'s CI; the two dated notes.
- **Not read:** `vite` 8.4.1's fallback lexer in plain JavaScript (a new file, 67 KB minified, loaded only on a runtime
  without WebAssembly SIMD). Its WebAssembly lexer is the same as 8.4.0's, character for character (compared).
- **After the merges:** GitHub removed both Dependabot branches, and Dependabot opened no new pull request.

## BI. Added 2026-12-11 — the Tauri hold lifted, closed

Tauri moved from 2.12.7 to 2.13.0 in one change, and the hold of 2026-12-04 is gone from `.github/dependabot.yml`. Plan:
`docs/archive/plans/2026-12-07-tauri-2.13-plan.md`, which has the readings of the source in full. Walk record:
`docs/archive/walks/2026-12-07-tauri-2.13-walk.md`, which has every walk and the triages. What stays open is in
`open-items.md` §BI, §Q, §AT and §AA. What is only reasoned says so.

- **The update, `bba73655`:** `Cargo.lock` (`tauri` 2.13.0, `wry` 0.58.2, `tao` 0.38.0, `muda` 0.22.2, `rfd` 0.18.0,
  `tauri-plugin-dialog` 2.9.0; on Linux `webkit2gtk` 3.1.0 and `gtk` 0.19.0); `package-lock.json` (`@tauri-apps/api` and
  `@tauri-apps/cli` 2.13.0, `@tauri-apps/plugin-dialog` 2.9.0) and the dialog's floor `^2.9.0` in `package.json`;
  `release.yml` (the CLI pin 2.13.0, which brings `tauri-bundler` 2.11.0; the step *Pin the AppImage tools* rewritten
  for the bundler's new cache folders, with the GStreamer plugin as its fifth file; a check on Windows that fails when
  `makensis` is on `PATH` or `NSIS_PATH` is not empty); the release skill's count of pinned names; and
  `.github/dependabot.yml` without the two `ignore` entries and their comments. Later Tauri versions come through
  Dependabot's groups like any other package.
- **The owner's rulings on the plan, 2026-12-07,** the recommendation in each of D1 to D5: the GStreamer plugin ships in
  the `.deb` and the `.rpm`, where the `.rpm` owns a folder `/usr/lib/T4 Git UI`; the two Windows downloads accepted
  again, with the check above (`open-items.md` §Q has the row); a walk of 13 rows on three systems, smoke group CD; the
  five commands that `core:default` gains left granted, the capability file unchanged; the plan's list of unread source
  accepted.
- **A fix that came out of the walks, `63d1ca6b`:** a theme set in one window now reaches every open window, and a
  Settings dialog open in another window shows the new choice. Before, on 2.12 as on 2.13, the other window kept the old
  theme until it was reloaded. Smoke group CE is its check, walked on the three systems on 2026-12-11.
- **The owner's rulings at the three triages, 2026-12-10 to 2026-12-12.** The walk record lists each; in short:
  - deferred, rows in `open-items.md` §BI: the Linux window that comes back maximized, and the Wayland window that grows
    at every relaunch;
  - accepted with a reopen trigger, rows in §Q: the GStreamer plugin is never loaded, and an install of the `.rpm` has
    never been tested;
  - added to §AT's row on the start screen's cards: the Mac's reading at 700 px;
  - accepted and closed, with no trigger: the Mac's beep at Cmd+.; the app quitting when its last window closes on
    macOS; the Windows text drag that showed no difference from 2.12; what was read on one system or one build only; the
    Mac's full screen, the same on both builds from one start size; and the limits of the theme check (*Follow system*
    seen against a light system only on Linux, no window manager there, part of the Mac's walk by script, no console
    reading on the Mac); and from the dry run, the AppImage's six small differences from v0.10.27's, the CLI's faster
    install on macOS, the dry run's AppImage read by eye, and the lines an AppImage writes to its terminal on 2.12 as on
    2.13 (a WebKit error when a blank window is closed, an accessibility warning, four sound-module messages).
- **The accepted limit *Linux: BO 3's maximize is unreachable under Xvfb (#38)* is closed,** its trigger met (the owner,
  2026-12-10): the restore of a maximized window was walked on Linux under a window manager and on the desktop. The row
  as it stood in `open-items.md` §Q: "No window manager on the Linux VM's harness; BO 3's maximized case walked on
  Windows only. Accepted 2026-10-05 (the Tauri 2.12 triage). **Reopen:** a window manager in the Linux harness, or a
  Linux maximize report."
- Checks:
  - the plan's review and the change's review, each loop closed by a pass with no must-fix and no should-fix;
  - CI on the branch at `bba73655`: run 47785783853, success on three systems;
  - the walks: group CD's 13 rows and group CE's 3 rows ticked, on release builds on a Windows VM, a Linux VM and a Mac,
    with a build of `origin/main` at `89447ec5` as the control;
  - `main`'s CI on `fe2f4e39`: run 48864882102, success on three systems;
  - the Release dry run on `main`: run 48867496491, success. In its log: the five tool pins `OK`; `tauri-cli v2.13.0`
    installed on each system; two bundler downloads in all, on Windows, `nsis-3.13.zip` and `nsis_tauri_utils.zip`
    v0.6.1; the `libwayland-client` check, the Windows and macOS signature checks and the three updater signatures
    green; the draft made and deleted;
  - the dry run's packages against v0.10.27's: the `.deb` and the `.rpm` gain `libgsttauriasset.so` (194 696 bytes, mode
    0755, where the walk's local `.deb` has 0644) with its folders, and lose nothing; the AppImage has the same 532
    paths and no plugin, with six files of another size (the binary and five system libraries, by 24 to 88 bytes) and
    one documentation file's mode changed;
  - the dry run's AppImage on the Linux VM's desktop (a VMware guest, a Wayland session), four launches by the owner's
    hand. A first one with no variable set gave a blank window for 13 minutes, the app running behind it; the request
    had left out `WEBKIT_DISABLE_DMABUF_RENDERER=1`. With the variable the AppImage paints, opens a repository, shows a
    commit's files and diff and reads 0.10.27. The published v0.10.27 AppImage, built with Tauri 2.12.5, is blank
    without the variable and paints with it. So the blank window is the accepted limit of `open-items.md` §Q
    (*AppImage always under XWayland*) and not new;
  - the `.rpm`'s header against v0.10.27's: the same requirements and provides, no scriptlet, and in its file list the
    plugin and the two folders it now owns.
- **What `open-items.md` §BA's row on the hold held,** before it moved here: Tauri was held at 2.12 by two `ignore`
  entries in `.github/dependabot.yml`, each for `version-update:semver-minor` (`tauri*` on the cargo side,
  `@tauri-apps/*` on the npm side), by the owner's ruling of 2026-12-04 (D2 of
  `docs/archive/plans/2026-12-04-deps-holds-plan.md`): #53 had moved the npm packages to 2.13.0 with the Rust crate at
  2.12.5, and the Tauri CLI refuses such a build. Its reopen triggers were its own plan, a security update that needs
  2.13, or 2027-01-15.
- **Not read or not run:** why the five libraries and the one mode differ in the AppImage; which runner the earlier dry
  runs had on macOS, where the CLI now installs in under 3 minutes against 6 to 7 before (this run's log shows no cache
  and a full build from source); the self-update from a copy built with 2.12, which the first release after this proves
  at its gate.
  **2026-12-15:** that self-update has run: 0.10.27, built with Tauri 2.12.5, updated itself to 0.10.28 on Windows and
  as the AppImage on Linux (`docs/archive/walks/2026-12-15-v0.10.28-update-walk.md`). The Mac was not walked.
- **Taken without a question and listed to the owner:** the versions (the newest of each); the landing by a branch with
  no pull request; the dialog's floor; the row on building ssign and the CLI from source kept deferred, with its times
  (§AA).
- **After the push to `main`:** Dependabot opened #61 (the cargo group, two updates) and #62 (the npm group, four
  updates). They are read, not merged, and brought to the owner; they are not part of this section.

## BJ. Added 2026-12-14 — Dependabot #58, #61 and #62, closed

Three updates that Dependabot opened on 2026-12-10 (#58) and 2026-12-11 (#61 and #62): read, walked on three machines on
2026-12-12, and merged on 2026-12-14 on the owner's word. Plan: `docs/archive/plans/2026-12-12-deps-58-61-62-plan.md`,
which has the readings in full; walks: `docs/archive/walks/2026-12-12-deps-58-61-62-walk.md`. One accepted limit is new
in `open-items.md` (§Q, a second watcher test), and three open rows there got a dated note each (§Q's watcher-test row
and its `react-resizable-panels` row, and §BI's first row). What is only reasoned says so.

- **#58 (`dtolnay/rust-toolchain`, the pin `683b588c` → `d915a31d`) merged,** 2026-12-14, squash, as `2fc361f7`: one
  line in `checks.yml` and one in `release.yml`. Upstream's tag `v1` points at the new commit. Between the two pins
  upstream changed its own CI workflow and one script; `action.yml` is not among the changed files (read from the file
  list, not from the files).
- **#61 (the cargo group, two updates) merged,** 2026-12-14, squash, as `938a9283`: `serde_json` 1.0.154 → 1.0.157 and
  `tauri-plugin-window-state` 2.5.0 → 2.5.1, in `Cargo.lock` only. With them 14 crates build against `windows-sys`
  0.61.2 (13 of them) or 0.101.0 (`dirs-sys`) in place of 0.60.2. No crate version is added or removed by that; why the
  resolver moved them was not established.
  - **The plugin, read in both crates' source:** for a window saved maximized, the check that its position is on a
    connected monitor now uses the position from before it was maximized; on macOS the size saved is the outer size less
    the title bar's height. The app registers the plugin for the window labelled `main` only.
  - **Walked** (rows R1 to R3 of the walk record): two windows, one maximized, came back as they were on Windows, Linux
    and macOS, and a single window kept its place and size over three readings with a quit and a start between them. On
    Linux the deferred fault of §BI shows the same with 2.5.0 and 2.5.1.
- **#62 (the npm group, four updates) merged,** 2026-12-14, squash, as `bcd719e9`: `vite` 8.4.1 → 8.4.2 (with `rolldown`
  1.3.4 → 1.4.0), `react-resizable-panels` 4.27.0 → 4.27.2, `lucide-react` 1.87.0 → 1.89.0 and `@lezer/python` 1.1.20 →
  1.1.21.
  - **What ships, measured:** the front end built on `main` and on the merged tree (`npx vite build --manifest`, on
    Windows). The same 15 files; the page, the stylesheet and the fonts are the same; two script files differ, the entry
    script (724347 → 724697 bytes) and the Python grammar's chunk (37939 → 37283 bytes).
  - **Walked** (rows a4, a1, a5 and h of the walk record, on the Windows VM): BH 10 passes, the separators follow the
    pointer but for one that stops at its limit, as it does on a build of `main`, and the dock and the panels that
    unmount come back as before. The dock in a small window reads 231 where the record of 2026-12-05 has 199, the same
    on a build of `main`.
- **The watcher test `ignored_dir_and_lock_files_are_silent`** failed in #62's first macOS run and passed in the re-run.
  Counted over the CI runs since 2026-09-01: about one failure in a hundred macOS attempts. A print-only run on a Mac
  did not fail in 160 runs; the cause is not proven. The test's failure message now prints the report it received, a
  test-only change.
- **The owner's rulings, 2026-12-12,** the recommendation in each:
  - **The watcher test: accepted again, and its message prints what arrived** (D1 (b)).
  - **Restore rows on three systems** (D2 (b)), the third Linux row narrowed to the "comes back maximized" fault, by
    script.
  - **BH 10 and three more panel rows on the Windows VM** (D3 (b)).
  - **No Release dry run** (D4 (a)). Accepted with it: a failure of the Rust step only in a release would leave that
    release's tag pushed and nothing published.
  - **The second watcher test: accepted, with a row** (D5 (a)).
  - **The walks' triage,** 2026-12-12 and 2026-12-14: 17 items, 16 accepted and closed with no reopen trigger and one a
    dated note; the walk record lists them. Two stay unexplained: on the Mac the saved size equals the whole frame, and
    on Windows one nested group is 6.4 px larger on the walk tree than on `main`.
- Checks:
  - each pull request's CI: runs 48545063734 (#58), 48865074756 (#61) and 48865156577 (#62, on its second attempt),
    success on three systems;
  - local gates on the merged tree, on Windows: `npx tsc --noEmit` exit 0, `npx vitest run` 85 files and 1354 tests
    passed, `npm run build` exit 0, `cargo test --workspace --locked` exit 0;
  - the plan's review: 17 passes, the last with no findings; the walk record's: three passes, the last with no findings;
  - the heads checked before the merges, and after them `origin/main`'s files equal to each head's (`git diff --quiet`,
    exit 0 each);
  - `main`'s CI on `bcd719e9`: run 49248641132, success on three systems (the runs on the two earlier merges were
    cancelled by the next);
  - the test change: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and
    `cargo test -p git-core --locked`, exit 0 each; one review pass, no findings.
- **What no run has exercised:** a start of the plugin's 2.5.1 on a file saved by 2.5.0; the panel rows on macOS and
  Linux; the new pin in the Release workflow, which the next release is the first to run.
- **After the merges:** no new pull request from Dependabot (read 2026-12-14). #61's leftover branch was deleted on the
  owner's word, after a lookup showed it backed #61 alone.
- **Taken without a question and listed to the owner:** the order of the merges and the squash under Dependabot's
  titles, #61 and #62 with a short body naming what moved; the last five items of the walks' triage, on the owner's word
  for the rest.
- **Three more watcher tests fail without saying what they received** — accepted and closed 2026-12-14, the owner.
  `suppressed_drops_events_and_stop_is_clean` has no message on its first check (`crates/git-core/src/watch.rs:460`),
  and the two tests on a write made during an operation (`:511` and `:528`) say only "our own write must not come back
  as a change". None is failing. One of the two is the accepted limit in `open-items.md` §Q, which reopens if it fails
  in CI. Not taken: making all three print the report they received, as `ignored_dir_and_lock_files_are_silent` now
  does. *From the change review of that test's new message, and a reading of the file on 2026-12-14.*

## BK. Added 2026-12-14 — the review sweep before the release, closed

Before the next release the owner asked whether every change since `v0.10.27` had been through a review loop. A search
of the plans, the walk records, `open-items.md` and this file for a written review record, on each of the 70 commits,
found 32 without a closed one: two Dependabot merges, five edits to instruction text, 15 bookkeeping and record commits,
eight whose record showed no closing pass or no review of their own, and two that had been reviewed with nothing written
down. Seven read-only reviewers then read the other 30, each commit's diff against its sources. Nothing of it stays
open. What is only reasoned says so.

- **The first pass:** no must-fix, 16 should-fix and 36 notes; 12 of the 30 commits had no finding. No finding was in
  code that ships: every should-fix was in a record, in `open-items.md` or this file, in a doc or in instruction text.
- **#51 and #52 (§BA), merged on 2026-12-04 with no review, are read.** #51: between `cookie` 0.18.2 and 0.18.3 one
  source file changes, the random source for a private cookie's nonce; the app's Rust has no private or signed cookie
  jar (searched `src-tauri` and `crates`). #52: five behaviour changes where §BA named one; its bullet there now has
  them, with what has run and what has not.
- **Fixed, each checked against its source first:**
  - the v0.10.27 update walk: "about 3.3 s" from the old app's exit to the restored title is about 2.0 s by its own
    timeline, and its clock times are UTC now, where they were in the VM's zone;
  - the Tauri 2.13 walk record: its opening no longer says everything ran on one build, and its triage says where the
    rows were written; the plan's line on the dry run names the two readings that stayed unexplained;
  - in this file: §BA's #52 bullet; §AY's row on the order inside `set_git_path`, which claimed a check no review
    recorded; §BC, which now names the passages the sweep deleted and did not move, one of them added to
    `open-items-history.md` as written;
  - in `open-items.md`: §Q's row on double reloads says "can be" where it stated a reading as the behaviour; §AJ's row
    has the judgment on its trigger, which had fired on 2026-12-06 with none recorded.
- **Accepted and closed, no reopen trigger** (the owner, 2026-12-14, on the recommendation in each):
  - **§BI keeps its short list of the closed rulings** of the Tauri 2.13 triage, with the walk record as their home, as
    approved on 2026-12-12.
  - **Three sentences of instruction text stay as written,** each found open to two readings: `CLAUDE.md`'s "Records …
    skip steps 2 and 3. Every other step applies", which does not say whether a request for a record is itself the go;
    its step 7's "Don't offer a push or ask for one" beside the release exception, which asks once; and the smoke-walk
    skill's "Commit the ticks and the walk record locally, as `CLAUDE.md` step 4 says", where step 4 also says to ask
    first.
  - **The 36 notes, left as recorded.** Those that state a limit: the release action's built `dist/` was not read, and a
    re-run on a tag that has a release has not run with 3.0.5; the release skill's one go does not name its step 1's
    merge of a Dependabot pull request, or what happens when commits land after the ask; the smoke note on v0.10.27's
    update says "pass" where its walk record says "pass, with a gap"; §BH gives Node 24.22.3 for `main`'s CI where its
    plan has it for #57's own run, and speaks of seven untaken notes where the plan's review record lists six; §BG gives
    one of the three criteria of its plan's D1, all three met; §Q's row on double reloads leaves out that the Windows
    reading was with `core.fsmonitor` on; in the 2.13 walk record the Linux line of row 4 does not name the key it
    tested, and two notes say the `.deb` files are still in the VM's scratch folder where a later section says they are
    gone; the intros of smoke groups CD and CE name the branch `tauri-2.13`, since deleted; a reading that an empty
    `NSIS_PATH` sends the bundler to the working folder was in no record. The rest are pointers in archived records that
    later moves made stale, wordings true of their day, and a few details not measured: a build time that may include
    `npm ci`, a pause left out of the dry-run section, and two dates that may be local ones.
- **Two reviews that ran and were not on record** (from the session's notes, not from a file in this repository): the
  theme fix, `63d1ca6b`, had three change-review passes on its code before its commits were squashed (0 must-fix, 2
  should-fix and 6 notes; then 0, 1 and 5; then 0, 0 and 4), closed on 2026-12-11, and one pass on its two
  `src/README.md` entries (0, 0 and 2); the records of #58, #61 and #62, `d0b393f9`, had two passes, the last with no
  findings.
- Checks:
  - a second pass read every fix: one should-fix, in a sentence that a first-pass finding had asked for and the code did
    not bear out (the sentence was taken back and the finding withdrawn, which leaves 15), and two notes on wording,
    taken;
  - a third pass read those three and this section: one should-fix, a change the #52 bullet had left out, and six notes
    on this section's wording, all taken;
  - a fourth pass, on the #52 bullet and this section, found nothing.
- **What the sweep could not check:** the reviewers had no git and no network, so hashes, CI run numbers and the
  advisory's text were checked for consistency only; no raw report is left for the v0.10.27 update walk.
- **Taken without a question and listed to the owner:** the first pass's four fixes in work records (the 2.0 s, the 2.13
  walk record's opening and its triage intro, the plan's line on the dry run); what the second and third passes found;
  and, on the owner's word of 2026-12-14 to take the recommendation on what was left, every fix and ruling above but the
  UTC times and §BA's #52 bullet, which the owner ruled on one at a time.

## BL. Added 2026-12-15 — the main window's place on a Windows update, closed

- **After an in-app update on Windows the main window came back at the place and size of the last normal quit.** Found
  by the walk of 0.10.27 to 0.10.28 (`docs/archive/walks/2026-12-15-v0.10.28-update-walk.md`): window-state writes its
  file on `RunEvent::Exit`, and on Windows the updater ends the process without it. Fixed: on Windows the update now
  writes that file just before the install, on the main thread and waiting two seconds at most (`save_main_frame`,
  `src-tauri/src/commands/window.rs`). The plan: `docs/archive/plans/2026-12-15-update-window-state-plan.md`.
- **Walked on Windows with a build of the fix** (`docs/archive/walks/2026-12-15-update-window-state-walk.md`): moved,
  maximized, dragged during the update, and with two windows, all pass.
- **Who gets it:** the copy that is replaced does the saving, so it first helps on the update from the release that
  carries the fix to the one after it. An update from 0.10.28 or older still loses the place.
- **Not walked:** a drag of the window's edge, a save that fails or runs into the two seconds, a second monitor, another
  scaling, a minimized window. The freeze that the main thread avoids is reasoned from window-state's source and was
  never produced.

## BM. Added 2026-12-18 — three small fixes from the open rows, closed

- **The start screen fits a small window.** Its recents column was fixed at 560 px, so at 800 px of window the Start
  column had 152 px and at 700 px 42 px: the cards' texts wrapped, the shortcuts stood outside the cards and the page
  scrolled sideways. Now the recents give way and the cards keep 320 px, and a long name in Recent is cut with an
  ellipsis (`src/screens/StartScreen/StartScreen.module.css`). From 968 px of window on nothing changes.
- **A tab dragged sideways out of its window comes out.** Level with the strip the drag stayed a reorder however far to
  the side it went, so a window beside this one, at the same height, could not take the tab. Now the tab comes out 24 px
  past the window's side (`src/screens/RepoWindow/useTabDrag.tsx`). The owner ruled on 2026-12-16 (D1 (a) of the plan)
  that a release there over empty desktop opens a window of its own, on every system, as a release below the strip does.
- **Cancel on Windows ends git itself when its job cannot be ended.** `ProcessTree::kill` returned after
  `TerminateJobObject` whatever its result; now a refusal is logged and git is killed directly
  (`crates/git-core/src/cli/runner.rs`). Never seen in use; a test with a job that cannot be ended covers it.
- **Plan and walk:** `docs/archive/plans/2026-12-16-three-small-fixes-plan.md`;
  `docs/archive/walks/2026-12-18-three-small-fixes-walk.md`, on the Windows VM and the Linux VM, every row a pass; smoke
  group CF.
- **Accepted and closed, the owner, 2026-12-18,** from the walks: the Windows VM ran on its real store folder, backed up
  and restored identical; at 700 x 500 the start screen scrolls 13 to 22 px vertically, with its top in reach, and on
  Linux the hint under the list wraps; the start screen drew dark on a new web view profile though the store held the
  light theme, as the theme lives in the web view's own storage (reasoned); the Windows VM read its tauri-cli as 2.12.6
  against the lock file's 2.13.0, not looked into; the Linux VM deleted by mistake the logs and screenshots it had kept
  of the update walk of 2026-12-15, whose record stands. Not walked: macOS, a drag past the left side by a real pointer
  (the unit test covers it), a window with exactly two tabs on Windows.
- **From the change review, on the owner's word of 2026-12-18:** the comments that describe where a tab's drag stops
  being a reorder now name the window's sides (`useTabDrag.tsx`, `TabStrip.tsx`, `src/README.md`).
- **The four rows this closes** moved from `open-items.md` to this file's §Q, §AT, §AW and §BF, as they stood, each with
  its closing note.

## BN. Added 2026-12-19 — Dependabot #63, #66 and #67, closed

Three updates, #66 and #67 opened on 2026-12-19 in place of #64 and #65: read, walked on a Windows VM, a Linux VM and a
Mac on 2026-12-22, and merged the same day on the owner's word. Plan:
`docs/archive/plans/2026-12-18-deps-63-64-65-plan.md`, which has the readings in full; walks:
`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`. New in `open-items.md`: two accepted limits in §Q and two rows in
§BO; several open rows there got a dated note. What is only reasoned says so.

- **#63 (`softprops/action-gh-release` 3.0.5 → 3.0.6) merged,** 2026-12-22, squash, as `463be9ce`.
- **#66 (the cargo group, 6 updates, `Cargo.lock` only) merged,** 2026-12-22, squash, as `6a02b51a`: among its changes
  `tauri` 2.13.0 → 2.13.1 and `tauri-runtime-wry` 2.13.0 → 2.14.0.
- **#67 (the npm group, 11 updates) merged,** 2026-12-22, squash, as `a7293940`, with a commit of ours that moves the
  release workflow's CLI pin to 2.13.1 and stops fetching the GStreamer plugin.
- **Read and measured** (details in the walk record):
  - local gates on the walk tree, on Windows: `tsc` exit 0, `vitest` three times with 85 files and 1355 tests each,
    `npm run build`, `cargo fmt`, `clippy` and `cargo test` (431 passed) exit 0, and a release build
    (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *Before the walks*);
  - the walks: no row failed on any machine, and nothing seen was shown to come from the three pull requests (*The
    Windows VM*, *The Linux VM*, *The Mac*, *After the walks*);
  - CI: #67's run 50971335228 and the walk branch's run 50971333649 (second attempt, after the watcher test failed on
    macOS) success on three systems; `main`'s run 51128763843 on `a7293940`, success on three systems (*Before the
    walks*, *The merges and the dry run*);
  - the Release dry run 51130926333 on `a7293940`: success (*The merges and the dry run*).
- **The owner's rulings on the plan:**
  - **D1 (a), 2026-12-19:** v0.10.29 first, as it stood, then this round.
  - **D2 (b), 2026-12-22:** the watcher test that failed on #64's run is accepted, and prints the report it received.
    Ruled again the same day, after the walk branch's CI failed in its sibling: the helper is fixed and the print is
    kept.
  - **D3 (b):** the Mac is walked too.
  - **D4 (a):** a Release dry run after the merges.
  - **D5 (a):** the workflow no longer fetches the GStreamer plugin; the bundler carries it.
  - **D6 (a):** the update's unbounded wait on Windows is accepted if the update rows pass; they passed.
- **The clipboard WARN at exit on Linux** — accepted and closed 2026-12-22, the owner. One WARN in the app log, the same
  on both builds; expected under the virtual display.
- **The published setup offered the old folder after an uninstall** — accepted and closed 2026-12-22, the owner. By
  reading the installer scripts, not by a walk: bundler 2.11.0 reads the folder from the product's own registry key,
  which an uninstall deletes only with "Delete the application data" ticked; 2.11.1 reads it from the uninstall entry,
  which an uninstall always removes. So from the next release a fresh install after an uninstall offers the default
  folder.
- **The Start menu shortcut was not read after every install** — accepted and closed 2026-12-22, the owner. The gap was
  ruled on as read after 5 of 8 installs; on 2026-12-23 the Windows VM corrected the count to 6 of 9, with the same
  three installs unread. By reading, bundler 2.11.1's installer skips the shortcut's removal in update mode; two of the
  three unread installs ran in that mode, and the third replaced the files in a folder whose shortcut had been read
  after an earlier install (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The new installer* and *Triage*,
  item 10).
- **Six things not read in the walks** — accepted as limits of this walk and closed 2026-12-22, the owner: *Open* and
  *Reveal* on Linux; whether a page reloaded on the Mac's theme toggle; the console hook in the Windows update and
  installer runs; CD 6 and row f on the Windows control; the app's default WebView2 profile on the Windows VM, not
  backed up or put back; the Linux measurement's hard run, weaker than meant.
- **Taken as obvious and listed to the owner to overturn:** the high npm advisory on `main` (`parse5`, tests only) is
  fixed by #67's merge; the "Ctrl+" labels on macOS are already a deferred row, seen again on both builds, no change;
  the walks' harness slips are in the walk record, with no row.
- **#63 (`softprops/action-gh-release` 3.0.6), #64 (the cargo group, 4 updates) and #65 (the npm group, 10 updates) wait
  for their plan.** Opened 2026-12-17 and read on 2026-12-18 (`docs/plans/2026-12-18-deps-63-64-65-plan.md`). #64 brings
  Tauri 2.13.1, with which an in-app update on Windows waits for the main thread once more, without a limit. #65 brings
  the Tauri CLI 2.13.1, whose bundler has a changed installer script, and needs the release workflow's CLI pin moved.
  #63 changes the step that publishes a release. #64's CI is red on macOS (a watcher test) and #65's on Linux (the pin
  check). Deferred 2026-12-19 by the owner, past v0.10.29, which ships without them (D1 (a) of the plan). **Reopen:**
  the plan's go. **2026-12-22:** Dependabot closed #64 and #65 on 2026-12-19, minutes after v0.10.29's push, and opened
  #66 (the cargo group, now 6 updates) and #67 (the npm group, now 11 updates) in their place; #63 is unchanged. #66's
  CI is green on three systems; #67's is red on Linux at the pin check, as #65's was. The plan covers #63, #66 and #67,
  and its decisions are ruled. Same reopen trigger.
  - **Closed 2026-12-22:** the plan's go came that day, and #63, #66 and #67 merged (above).

## BQ. Added 2026-12-25 — the Linux walk of the diff viewer (BV and BX), closed

- **What the Linux walk of BV and BX left as it is, accepted with no reopen trigger** (the owner, 2026-12-25, triage of
  the walk's change review; `docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`). The Shift+Tab probe read a pane height
  of 611 where the walk read 643, not explained. Crash files of other programs on the Linux VM were not opened. The
  Windows note under BV 1 keeps its sum as written, "24 + 7 × 20", above the Linux note's "24 + 8 × 20". Four wordings a
  reader weighed and did not count stay: BV 7 passes on the parts of 5c that ran; BX 8 gives the recorder for rows 1–7
  as a total, with figures per row for six of them; the real click of the Shift+Tab row (`open-items.md` §BQ) was on a
  line's text only; and "the walk read none", in the deferred rows' note of §Q, can be read two ways. Seven unclear
  points in the VM's own report are in the record as written. The observation with no box, Unified ↔ Split at 15 000,
  was not walked on Linux. The walk's and the probe's files stay on the Linux VM, with the builds kept since 2026-12-22.
  *From the triage of the Linux walk; what stays open is in `open-items.md` §BQ and §Q.*
