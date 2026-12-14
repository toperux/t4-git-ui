# History of `open-items.md` and `open-items-done.md`

## From `open-items.md`, the preamble, moved 2026-12-05

_Written 2026-09-02, the day after v1 was accepted. This is the one list of what is still open; it folds together the v1
plan's "Known gaps", the 2026-09-01 codebase review's deferred rows and the README's "Next" line (review item H4). The
rows that were open on 2026-09-26, except §C's roadmap, were scheduled in `2026-09-26-close-out-plan.md`. Rows added
after that plan's phases 0–5 ran (the last on 2026-10-04) are not scheduled: each waits on its reopen trigger or names
its to-do. §Q's accepted limits wait on their reopen triggers (the one that was also in a close-out phase, the
`status.rs` row, closed in Phase 3 on 2026-10-03)._

Accepted limits with a reopen trigger are open, in §Q (since 2026-09-28); those with none are closed, in the done file.

## From `open-items.md`, sections with no open row, moved 2026-12-05

### R. Added 2026-09-29 — close-out Phase 2a's change review, deferred

- **macOS: an Option-typed character never reaches a select's type-ahead:** fixed 2026-10-04 (close-out Phase 5, M4),
  moved to `open-items-done.md` §R.

### AM. Added 2026-10-15 — Dependabot #27–#32 after v0.10.24

Ruled by the owner after each PR's diff and sources were checked (`.claude/skills/release`, step 1). #27–#30 (CI
action pins) and #31 (the Cargo group) merged; #31's macOS job passed on a re-run. #32 (the npm group) merged through
its own plan on 2026-10-16 (`open-items-done.md` §AM).

- **#31's updater changes and their two update walks:** both walks done, the second on 2026-11-14 (v0.10.25 → v0.10.26,
  Windows and the Linux AppImage); moved to `open-items-done.md` §AM. #42's updater 2.14.1 first runs on the update from
  v0.10.26: walked on 2026-11-17 (`open-items-done.md` §AW).

### AN. Added 2026-10-17 — seen in the #32 walk, deferred

Seen on the way in `docs/archive/walks/2026-10-16-npm-group-32-walk.md` (Windows, a build of #32 merged into `main`),
and none compared with 0.10.24. By reading the code, all predate #32. Deferred on the owner's word in the triage.

All four rows were fixed and moved to `open-items-done.md` §AN: the hunk header at the top edge, the content view's
click and the cut hunk headers on 2026-10-17, the scroll position across a reload on 2026-10-18.

### AO. Added 2026-10-17 — sightings while planning the diff-viewer and per-tab view work, deferred

Found by reading the code while drafting or reviewing `docs/archive/plans/2026-10-17-diff-viewer-polish-plan.md`,
`docs/archive/plans/2026-10-17-diff-scroll-anchor-plan.md` and `docs/archive/plans/2026-10-17-per-tab-view-plan.md`.
None of those was reproduced. Deferred on the owner's word. Later rows came from planning, walking and reviewing
`docs/archive/plans/2026-10-18-diff-viewer-deferred-plan.md` (Plan A), each deferred on the owner's word too. Plan B
(`docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md`) took AP2 and AO1 (owner, 2026-10-18), and AO5–AO7, added
since as candidates.

The whitespace default that didn't reload the diff (AO3) and the view switch's jump to the top (AO4) were fixed and
walked in that plan, and moved to `open-items-done.md` §AO on 2026-10-20. AO1 and AO5–AO7 were fixed and walked in
Plan B, and moved to `open-items-done.md` §AS on 2026-10-22.

AO2 was fixed and walked in Plan C (`docs/archive/plans/2026-10-30-tabs-dock-deferred-plan.md`), and moved to
`open-items-done.md` §AU on 2026-10-30.

### AP. Added 2026-10-17 — seen in the BW walk, deferred

Seen on the way in `docs/archive/walks/2026-10-17-bw-walk.md` (Windows, the per-tab view's walk), and deferred on the
owner's word in the triage, each with a reopen trigger. AP2 was fixed and walked in Plan B, and moved to
`open-items-done.md` §AS on 2026-10-22.

AP1 (closed, not seen in 10 launches) and AP3 (done as a feature, the dock per tab) were taken in Plan C and moved to
`open-items-done.md` §AU on 2026-10-30.

### AQ. Added 2026-10-17 — the BU walk's sightings, deferred

Seen in `docs/archive/walks/2026-10-17-bu-walk.md` (Windows, the diff viewer polish's walk), and deferred on the
owner's word in the triage. The walk's other sightings were fixed or are in `open-items-done.md` §AN.

AQ1 was closed in Plan C (not seen in 10 launches) and moved to `open-items-done.md` §AU on 2026-10-30.

## From `open-items.md`, closed stub rows, moved 2026-12-05

From §B:

- **Windows code signing:** done 2026-10-01 (close-out Phase 1b), moved to `open-items-done.md` §B.
- **GitHub moves `ubuntu-latest` to Ubuntu 26 from 2026-10-19:** the three jobs on that label ran on `ubuntu-26.04`
  and passed in a dry run and in v0.10.26's release; closed 2026-11-14, moved to `open-items-done.md` §B.

From §Q:

- **F7 / Linux residual risk (the 2026-09-20 review), a malformed `DBUS_SESSION_BUS_ADDRESS` panicking at startup:**
  fixed upstream (`tauri-plugin-single-instance` stopped unwrapping at 2.5.4), closed 2026-11-11 and moved to
  `open-items-done.md` §Q.
- **N6's Windows update-path persist:** done 2026-10-07 (the v0.10.21 gate), moved to `open-items-done.md` §Q.

From §AV:

- **Dependabot alerts 8, 9 and 10 for `zip`:** closed 2026-11-11 by #42 (`zip` 9.3.0), moved to `open-items-done.md`
  §AW.
- **The unnamed error toasts and the Files tab header's hover title:** fixed 2026-11-11 (`c08374bf`), moved to
  `open-items-done.md` §AV.
- **Dependabot #40:** superseded by #41 (Dependabot closed it 2026-11-05), which merged 2026-11-11; moved to
  `open-items-done.md` §AW.

From §AW:

- **#42's exit and update changes, untested until an update walk:** walked 2026-11-17 on the update from v0.10.26
  to v0.10.27, on the Windows VM and as a Linux AppImage; moved to `open-items-done.md` §AW.
- **Dependabot #44, the npm group:** replaced by #46 at Dependabot's run of 2026-11-12; #46 merged 2026-11-13
  (`a9416b22`); moved to `open-items-done.md` §AW.
- **End on the dock's resize bar collapsing the dock and dropping the keyboard focus:** fixed 2026-11-13
  (`aa510c6b`), moved to `open-items-done.md` §AX.

## From `open-items-done.md`, the preamble, moved 2026-12-05

_Split out of `open-items.md` on 2026-09-24 so that file holds only what is still to do. Everything
here is shipped, fixed, walked, answered, or closed as will-not-fix / accepted. Section letters match
`open-items.md`, so an older reference to "open-items §N" finds its row in one of the two files.
Text is moved as written; hashes and line numbers are those of the day. Open accepted limits — those with a
reopen trigger — are in `open-items.md` §Q (since 2026-09-28); a row moved there leaves a pointer here._

## From `open-items-done.md`, *Context (from the original list)*, moved 2026-12-05

- v1 is accepted on Windows (`docs/smoke/smoke-test.md` walked end to end on 2026-09-01), CI green on
  three OSes, everything the walkthrough and the review found is fixed.
- Since acceptance (2026-09-02): commit context-menu checkout/reset, graph column sized to the
  rows in view, remote branch folders, `merged` badges, branch names set apart in the commit menu,
  light/dark toggle, custom git command with completions, tree view for the commit lists, and the
  full-window commit dialog. All shipped; none of them opened a new gap. Later the same day: merge /
  rebase from the commit context menu, and folded folder chains + guide lines in the file trees (the
  two UX follow-ups this list used to carry). Then the six deferred features that each needed a
  backend command: hunk / line Discard, the Settings dialog, the file-row context menu with Open /
  Reveal, per-file Ours / Theirs, "Push after create" for tags, and mode changes in hunk / line
  patches (§A of the first version of this list — all shipped 2026-09-02).
- Shipped 2026-09-07: cherry-pick / revert of one commit from its row (dialogs, in-progress banner
  with Abort + Commit, the commit panel prefilled from `MERGE_MSG`) — dropped from §C below. Then
  the open path: the watcher's file-id cache dropped (§A P4, gone from the list — the seed walk cost
  2.7 s on a 61k-file tree), labels off a history-free ref snapshot on their own `Repository`, the
  spinner waiting for the grid instead of the sidebar, and INFO timing lines on the five phases.
  Also 2026-09-07: interactive rebase (`docs/archive/plans/2026-09-07-interactive-rebase.md`) — git
  generates the todo, a dialog edits it, messages go through `exec git commit --amend -F`;
  dropped from §C below.
- Shipped 2026-09-08 → 09-10, after this list was last accurate: **v0.1.4** carried the interactive
  rebase work and twelve review fixes. Then **in-app updates** (`954830a`, released as **0.5.0**) —
  `tauri-plugin-updater` behind two app commands, a `latest.json` manifest the `publish` job writes
  from the per-platform `.sig` files, an Update badge on the start screen and toolbar, and an Updates
  section in Settings; walked as group AC in `docs/smoke/smoke-test-post-v1.md`. Alongside it: a security
  policy (`SECURITY.md`), third-party actions pinned to commits, and `release.yml` defaulted to
  read-only with `publish` the only job granted write. Five releases are published (v0.1.0, v0.1.2,
  v0.1.3, v0.1.4, v0.5.0) and the procedure now lives in `.claude/skills/release/SKILL.md`, so §B's
  "never run" caveats and round 2's are both spent.
- Shipped 2026-09-13 as **v0.7.0** (`05917c9`, seven releases now): a **Files tab** listing the
  whole revision with a content view and row menu, **blame** as a mode of that view, **file
  history** as a path filter on the grid (`git log --follow`), the recents submenu (#3), the
  sidebar-folder collapse setting (#2), issue forms (#1) and the toast focus return; review
  pass 3 over the new code (18 fixes, 4 residuals). Record:
  `docs/archive/plans/2026-09-12-files-blame-history.md`; blame and file history leave §C.
- Shipped 2026-09-13, after v0.7.0 (`647d7f1..`, plan `docs/archive/plans/2026-09-13-linked-checkouts.md`):
  **worktrees and submodules** as two sidebar sections — list / Open-in-this-window / Add / Remove
  with a force re-offer / Prune / Lock / Unlock, "Create worktree here…" on a branch row; Open /
  Update for submodules, and status no longer excludes them, so a moved pointer is a change (Discard
  is disabled for it). Walked 2026-09-13 as groups AO / AP against
  `docs/smoke/fixtures/linked-fixture.sh`, all rows passed (one Discard-beside-a-file row left for a
  hand walk); four review passes over the batch closed thirty-seven findings (`7bdda90`, `b4245c0`,
  `ffb59d8`, `418e313` — the last a scoped pass over the third), re-walked, plus the `.gitmodules`
  watcher gap (`81ee1f1`); Linux gates green under WSL. Known limits: an app-side rewrite of
  `.gitmodules` (discarding it) leaves the Submodules list until the next refs event (`watch.rs`
  ponytail note); a conflicted gitlink's diff pane reports *a submodule pointer has no file to
  compare* rather than the two pointers (its ours / theirs items still resolve it); the other
  dialogs closing on `runOp`'s busy short-circuit is an accepted limit, moved to `open-items.md` §Q (*A ref or
  remote dialog closes, and its input is lost, when its op is refused*), 2026-09-28. Both leave §C.
- Shipped 2026-09-14, after v0.8.0 (`4f01248..37ce413`, plan
  `docs/archive/plans/2026-09-13-tabs-bisect-gpg.md`): **repository tabs and windows** (one tab per
  open repository, snapshot / restore on switch, stale dot, Move to new window, pointer-capture drag
  to reorder / tear off / drop on another window — the cross-window hit test is `WindowFromPoint`,
  Windows only — `layout.json` restored window by window, Quit), **bisect** (row marks, banner loop,
  `refs/bisect/*` chips), **signing** (a Settings section over the global signing keys, a
  per-commit override, a `signed` chip, annotated tags through the CLI), **stash preview and
  browser**, sticky sidebar section headers (stashes collapsed by default) and folder rows drawn as
  folders. Smoke groups AQ–AT: AQ, AS and AT walked 2026-09-14 over CDP (AS's two real-pointer rows
  are still open; AR and AT complete — AR writes the walker's own `~/.gitconfig`, and a `HOME`
  override does not redirect libgit2 on Windows, so it ran with a backup and a byte-exact restore). The toolbar's repository name is the drag handle
  for a window's only tab (`46707b2`, the strip stays hidden with one tab); adoption is Windows only. All three leave §C.
- Sources this list replaces: `docs/archive/plans/2026-08-31-git-ui-v1-plan.md` › Known gaps (kept there as the v1
  record, not updated further), `docs/archive/reviews/2026-09-01-codebase-review.md` › Triage rows marked
  defer/later, README › Status / roadmap.

## From `open-items.md`, the preamble's second paragraph, removed 2026-12-05, added here 2026-12-14

The sweep of 2026-12-05 rewrote this paragraph in place and kept a shortened form of one sentence of it in the first
section above. The paragraph as it stood:

_Done, fixed, walked and closed rows live in `open-items-done.md` (split 2026-09-24), under the same section letters — a
letter with nothing open left (§A, §D, §F, §G, §H, §I, §J, §K, §L, §M, §N, §O, §P, §T, §U, §W, §AB, §AC, §AD, §AG, §AI,
§AR, §AS, §AU, §AZ) is only there. When a row here is done, move it there. Accepted limits with a reopen trigger are
open, in §Q (since 2026-09-28); those with none are closed, in the done file; of §V's deferred rows, only the CRLF test
flake and the GIO-modules row remain after the 2026-10-06 fix batch._
