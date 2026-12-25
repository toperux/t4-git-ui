# Smoke test — features shipped after v1 acceptance

Companion to `docs/smoke/smoke-test.md` (the v1 walkthrough, accepted 2026-09-01). Every check below is a feature that
landed afterwards. The ticks are the record, as in the main doc: ticked = walked and passed in its last walk, unticked =
never walked here or changed since and needs a retest, `[n/a]` = closed without a walk (the box says why). Each group
names the section of the main walkthrough it belongs to, so it can be run on its own or slotted in (B, C and H check out
/ merge / rebase, which the fixture's dirty tree refuses: start them with `git stash -u`, or walk E/F/G first and
discard).

Same setup as the main doc: the `docs/smoke/fixtures/smoke-fixtures.ps1` repos under `C:\tmp\t4` (§0 there), a
dev run or the installed release. Rebuild the fixture with `-Force` if yours predates 2026-09-03:
the script now also makes the `conflict` branch (H), `topic/nested` and `origin/topic/on-origin`
(A), the `nested folders` commit with `examples/exclude/schema/` and `src/` (E), and leaves the
working tree with `src/a.txt` + `src/lib/b.txt` edited, `deep/one/two/z.txt` untracked, `gone.txt`
deleted and a CRLF hunk in `crlf-hunks.txt` (E, F, G). Tick as you go; note anything surprising
with the group letter and bullet number. `docs/smoke/smoke-cdp.md` is how the walks were scripted.
On Linux, `smoke-fixtures.sh` builds the same repos under `/tmp/t4`, the group `.sh` fixtures follow
`T4_ROOT=/tmp/t4`, and `docs/smoke/smoke-linux.md` is how to drive the app there.
`big-repo` and `c:/tmp/t4/big-repo-clone` stand for any large real repository and a local clone of it.
Groups AO and AP use their own repository, `C:\tmp\t4\linked`, built by
`docs/smoke/fixtures/linked-fixture.sh` (worktrees beside it under `linked-wt\`, two submodules).

This file's history is in `docs/smoke/HISTORY.md`.

---

## A. Sidebar — merged badges, remote folders (main §2)
_Shipped 2026-09-02: `bf7b29b`, `21289fb`, review fix `ae61c75`._

- [x] A branch whose tip is already inside another branch is muted with a `merged` badge whose
      tooltip names the container: `feature` (merged into `main`), `twin-a` / `twin-b` (each other);
      `main`, `reset-me`, `topic`-style tips and `origin/reset-me` (only inside its own local
      `reset-me`) carry none. Check out `feature` → `origin/twin-remote`'s badge (merged into
      `twin-a`) stays, `feature`'s goes (the current branch never counts as merged into anything;
      nor does a protected `main` / `master` / remote-default branch, which nothing offers to delete)
- [x] Branches with `/` in the name nest in folders — under Local and under each remote alike:
      `topic/nested` sits in a `topic` folder under Local, `origin/topic/on-origin` in one under
      origin (`origin/feature-upstream` stays flat); collapsing one folder leaves the other open
- [x] Sidebar: the checked-out branch never shows a `merged` badge, even with a branch ahead of it

## B. Commit context menu — checkout, reset, merge, rebase (main §2 and §5)
_Shipped 2026-09-02: `4bdd00e`, `7c6aadc`; ellipsis fix `ae61c75`. The checkout / reset bullets
sit in §5 next to "Checkout a commit (detached)"; the merge / rebase and ellipsis ones in §2._

- [x] Right-click the `feature edit` row → **Checkout feature** (one branch, no picker) → checks it out
- [x] Right-click `solo (remote only)` → **Checkout origin/solo** → a local `solo` tracking
      `origin/solo` is created and checked out (one chip with a remote segment on the row)
- [x] Right-click `twins (three branches here)` → **Checkout branch…** → picker lists `twin-a`,
      `twin-b`, `origin/twin-remote`; pick `origin/twin-remote` → the help line says it creates
      `twin-remote`, preview reads `git checkout --track -b twin-remote --end-of-options origin/twin-remote` → Checkout →
      `twin-remote` is the current branch
- [x] Check out `reset-me` (sidebar double-click), right-click the `reset fixture 1` row → **Reset
      reset-me to here…** → dialog defaults to Mixed, preview reads `git reset --mixed --end-of-options <sha>` → Reset →
      the `reset-me` chip moves down one row while `origin/reset-me` stays on `reset fixture 2`, and
      `reset.txt` shows up as an **unstaged** change
- [x] Right-click `reset fixture 2` → **Reset reset-me to origin/reset-me…** → same dialog (it is the
      current branch), preview reads `git reset --mixed --end-of-options origin/reset-me`; pick **Hard** → the button
      turns danger and the text warns about uncommitted changes → Reset → `reset.txt` is clean again
      and the two chips are one row again
- [x] Reset `reset-me` to `reset fixture 1` once more, this time **Hard** (no leftover change), then
      double-click `main` in the sidebar and right-click `reset fixture 2` → **Reset reset-me to
      origin/reset-me…** → a plain confirm dialog, preview reads `git branch -f --end-of-options reset-me origin/reset-me`
      (not `git reset`: the branch is not checked out) → Reset → the chip is back on the tip and the
      working tree was never touched
- [x] **Before** the Pull check on `feature` above (it needs `feature` behind its upstream — Cancel
      these dialogs): right-click `upstream branch commit` (`origin/feature-upstream`) → **Reset
      feature to origin/feature-upstream…** — the local branch is matched by **upstream**; right-click
      `decoy branch commit` (`origin/feature`) → **Reset feature to origin/feature…** — matched by
      **name**. After the Pull only the second one is still offered: `feature` then sits on
      `origin/feature-upstream`
- [x] Right-click a row where the only branch is the current one (its HEAD row) → no Checkout
      `<branch>` item and no Reset-to-remote item, just the fixed entries
- [x] On `main`, right-click `feature`'s tip → Merge `feature` into `main`… opens the Merge dialog
      with `feature` selected; Rebase `main` onto `feature`… opens the Rebase dialog with `feature`
      selected. A plain commit (no branch) → Merge commit `<sha7>` into `main`… (the dialog lists the
      7-char sha as an extra option, message `Merge commit '<sha7>'`) and Rebase `main` onto here…
      (Rebase dialog onto the sha). The HEAD row shows neither item; both are disabled while an op runs
- [x] Check out a long-named branch, right-click a row → the Reset item keeps `to here…` visible and
      ellipsizes the branch name instead; the full text is in its tooltip; same for
      "Reset `<local>` to `<remote>`…" — the long name ellipsizes, `to origin/x…` stays visible

## C. Run git command, dock prompt (main §5, after the cancel checks)
_Shipped 2026-09-02: `9e756fb`; behaviour fixes `ae61c75`._

- [x] Repository menu → **Run git command…** (`Ctrl+Shift+R`): type `sta` → the list offers `status` /
      `stash` with hints; `Tab` completes `status `; type `-` → its flags; **Run** → the dock expands
      on its own with the output and `exit 0`; no toast
- [x] Same dialog: type `checkout ` → the list shows local branches, `origin/…`, tags, `stash@{0}` and
      remote names; pick `feature` → checked out, sidebar and grid follow
- [x] `add -i` → inline "-i needs a terminal…" help, Run disabled; so does `add -ip`, while
      `commit -m -p` is allowed (`-p` is the message); `commit` with no `-m` runs and fails at once
      with "Aborting commit due to empty commit message" (no editor, no hang); `commit -m "two words"` → the
      preview reads `git commit -m 'two words'` and the dock line `git commit -m "two words"`
      (quoting survives the round trip)
- [x] Expanded dock (`` Ctrl+` ``) has a `$ git` prompt at the bottom: `status` + `Enter` runs and
      clears the line; `↑` recalls it, `↑` again the one before, `↓` returns to what was typed;
      the completion list opens **upward**; `F5` / `Ctrl+B` typed there do nothing
- [x] While an op runs the prompt stays focused and shows "Running…", Enter does nothing until it
      ends; `` Ctrl+` `` collapses the dock from inside the prompt; restart the app and open another
      repository → the history is still there (it is global)
- [x] From the prompt, `fetch slow` → elapsed timer + **Cancel** in the dock header kills it; the
      "Cancelled" toast appears; `fetch nowhere` → **no** toast; the dock's exit line shows the non-zero code
      (a typed `push` that is rejected still toasts, with its Pull action)

## D. Theme toggle (main §6, before "No theme flash")
_Shipped 2026-09-02; kv mirror `ae61c75`._

- [x] Toggle to light, quit, relaunch on a dark-mode OS → the window is light from its first frame
      (the preference is mirrored into the kv store). The toolbar toggle only flips light ↔ dark —
      Settings › Theme › **Follow system** puts it back on the OS, checked in J

## E. Commit panel — tree view, full-window commit dialog (main §4)
_Shipped 2026-09-02: `a86a494`, `82978bc`, `7f37902`. Tree bullets go after "Multi-select in the
lists"; the commit window after "Amend a commit"._

- [x] **Show as tree** (the folder button beside the Unstaged title; it turns into a list icon once in tree mode) → both lists nest by folder with
      folders first; clicking a folder collapses it and `↑` `↓` / `Shift+click` skip its files; the
      hover `+` / `−`, `Enter` and double-click still act on file rows; the choice survives a restart
- [x] Tree view look: the untracked `deep/one/two/z.txt` is one row `deep / one / two` with the
      full path in its tooltip, `src` holds `a.txt` and a `lib` folder; collapsing `deep / one / two`
      hides `z.txt`; every nested row shows a thin guide line under each ancestor's chevron, and the
      lines stay visible on hover and when selected; select the `nested folders` commit → the details
      pane's tree shows `examples / exclude / schema` as one row and does the same
- [x] Tree view keys: `Enter` / `Space` / `←` / `→` on a clicked folder row toggle it and stage nothing;
      select a file, collapse its folder → it stays selected, `Ctrl+A` then `Enter` stages the hidden
      one too; `↓` from the hidden file lands on the first file after the folder; stage a file in
      tree mode → the selection moves to the row below it (not the status-order neighbour)
- [x] **Open commit window** (the expand button in the Commit message header, a double-click on the
      working-tree row, or Repository menu › Commit…) → a full-window dialog: Unstaged / Staged / Message stacked on the left, the diff on
      the right, all three splitters drag; staging there is mirrored in the panel behind; `Esc`
      closes it, and a successful Commit closes it by itself; `Esc` with the Message history menu
      open closes only the menu; the tree toggle in the dialog flips the panel behind it too;
      Commit & Push from the dialog → after closing Push, focus is back where the dialog was opened;
      right-click (or Shift+F10) a row in the dialog → the same row menu as the panel's, drawn
      over the dialog, `Esc` closes only the menu and focus stays in the dialog; Keep <side>'s
      version from it → the native confirm, then the conflict is gone; a failed action in the
      dialog (plant `.git/index.lock`, Stage all) → its toast shows on top of the dialog and Retry
      works once the lock is gone _(walked 2026-09-12, `b1c3377`)_

## F. Discard hunks and lines (main §4, after "Hover a hunk header → Stage hunk")
_Shipped 2026-09-02: `78f8f02`._

- [x] Hover a hunk header → **Discard hunk** beside it → confirm → the hunk is gone from the working
      tree and the other hunks of `hunks.txt` are untouched; select two lines → **Discard 2 lines**
      (or `Delete`) → confirm → only those lines revert; `crlf-hunks.txt` (one CRLF hunk) discards
      the same way and `git diff` is then empty — no CRs lost; the staged side and an untracked file
      offer no Discard, and a conflicted file's row menu shows it **disabled** (K5 covers a mixed
      selection)

## G. File-row context menu, mode changes (main §4, after the `Delete` check)
_Shipped 2026-09-02: `2600ae6`, `a03c727`. The mode check needs a Unix box or WSL. §4's `Delete`
check runs on `hunks.txt` alone, so `gone.txt` is still deleted and `crlf-hunks.txt` still modified
when this group starts._

- [x] Right-click an unstaged row (or `Shift+F10`) → Stage / Discard… / Copy path / Open / Reveal in
      folder; a staged row offers Unstage instead and no Discard; right-click a row outside the
      selection → only that row is selected; with three rows selected the items read "3 files" and
      Open / Reveal are gone; **Open** launches the file's default app, **Reveal in folder** opens
      Explorer with the file selected, **Copy path** toasts the repo-relative path; `gone.txt`
      (deleted) keeps Copy path but Open / Reveal are disabled
- [x] `chmod +x` a tracked file and edit a line (WSL / Linux / macOS only) → the diff header shows
      `100644 → 100755`; **Stage hunk** → the staged entry carries the new mode (`git diff --cached`
      shows `old mode` / `new mode`) and the unstaged side is clean

## H. Keep ours / theirs per conflicted file (main §5, before "Resolve the conflict")
_Shipped 2026-09-02: `9c4bc35`._

- [x] On `main`, Branch menu › Merge… `conflict` → `conflict.txt` conflicts; **Keep main's version** /
      **Keep conflict's version** sit before "Resolve in editor" (labels are the branch names, `main`
      first — git's *ours*); the same two items are in the file row's right-click menu → pick the
      second → confirm → the file reads `the conflict branch's line`, has no markers, and is already
      staged — no **Restore conflict** here: it is only offered for a file staged *with* its markers,
      which main §5 covers. Abort the merge afterwards
- [x] Merge `conflict` again and pick **Keep main's version** → `git status` is empty, yet the
      **Working tree · merge to commit** row stays, toolbar Commit is enabled ("Merge to commit") and
      the banner's **Commit merge** opens the commit panel with the prefilled `Merge branch 'conflict'`
      message, the author line reading "will record the merge" and Commit enabled with nothing
      staged → commit → a merge commit with two parents, the banner is gone and the row disappears.
      `git reset --hard HEAD~1` afterwards
- [x] Check out `conflict`, Rebase… onto `main` → the same file conflicts, and the labels are
      **Keep main's version** (git's *ours* = the branch rebased onto) and **Keep conflict's version**;
      pick the first → the file reads `main's line`, pick the second → `the conflict branch's line`
      — each keeps what its label says, not the other way round. Abort the rebase afterwards

## I. Create tag with push (main §5, after "Create an annotated and a lightweight tag")
_Shipped 2026-09-02: `21c2158`._

- [x] Create tag with **Push to remote after creating** ticked → the preview ends in
      `&& git push --progress origin --end-of-options refs/tags/<name>`, two ops run back to back, the tag is on the bare remote
      (`git -C <bare> tag`); a name that already exists is refused inline and Create stays disabled;
      in a repo without remotes the checkbox is absent
- [x] Same dialog, same tick, but pick the `nowhere` remote (the fixture's path that does not exist)
      → the tag is created locally and its create toast shows, then the push fails with its own
      error toast; the tag stays local (it is in the sidebar, not in `git -C <bare> tag`)

## J. Settings (main §6)
_Shipped 2026-09-02: `8b8102a`._
_These controls sit on tabs since 2026-09-17 (group AX): the git path under **Git**, the theme under
**General**, the context lines and the whitespace default under **Diff & merge**._

- [x] **Settings** (toolbar gear, also on the start screen): a bogus git path + Apply → the error shows
      inline, the old path stays and the app keeps working; the real path → `git version …` shows and
      the statusbar version follows; **Theme → Follow system** → the window tracks the OS again after
      the toolbar toggle had pinned it; **Context lines** 1 → the open diff reloads with one line of
      context (the commit panel's diff reloads too) and **Stage hunk** still stages the right hunk;
      **Ignore whitespace by default** → the details-pane diff opens with the toggle on; quit and
      relaunch → every value survives

## K. Review fixes of 2026-09-06 (main §2, §4, §5, §6)
_Shipped 2026-09-06: `a5a0a6b` (`docs/archive/reviews/2026-09-06-codebase-review.md`). K5, K9 and K10 need
a merge in progress: run them right after H1's merge, before its abort. K3 to K8 start from the
dirty fixture tree. K13 last: it leaves the fixture needing a `-Force` rebuild; K14 is order-free. `git config
core.commentChar` is set and unset inside K10 alone._

- [x] **Tag and branch with one name** (§2): `git branch same HEAD~1 && git tag same` in `work` →
      Sidebar › Tags › `same` › **Checkout (detached)** → the statusbar shows a detached HEAD **at
      `main`'s commit** (`git rev-parse HEAD` = `git rev-parse main`, and `git symbolic-ref HEAD`
      fails); without `--detach` git would have checked out the *branch* `same` at `HEAD~1`. The
      commit row's own **Checkout (detached)** takes the oid and never had the problem. `git checkout
      main && git branch -D same && git tag -d same` afterwards
- [x] **Failed clone keeps its fields** (§1): Clone… with URL `C:\tmp\t4\nowhere` → Clone → the error
      shows inline and the focus is back in the **URL** field (not on the title bar's ✕); `Enter`
      retries the clone rather than closing the dialog, the URL, folder and name are still there;
      `Esc` closes it. A relative **Parent folder** (`clones`) disables Clone with the hint "Use a
      full path…"; an absolute one enables it again
- [x] **A background save does not steal the focus** (§4): click a row in Unstaged, then click the
      **Unstaged** header text so nothing has the focus → `echo x >> src\a.txt` from a terminal → the
      list refreshes, **no focus ring** appears anywhere and `Delete` / `Enter` do nothing; the same
      with the focus on a diff line, then a click on the diff's path header, then the save. Then the
      case that must still work: click a row's own **+** button and press `Enter` → the row is staged
      and the focus is back in the list (ring on the list, `↑`/`↓` move)
- [x] **Emptying a list hands the focus over** (§4): click into Unstaged, `Ctrl+A`, `Enter` → every
      file is staged, the ring is on the **Staged** list and `↑`/`↓` move there; then `Tab` into the
      empty Unstaged list ("No unstaged changes") and save a file from a terminal → the focus stays on
      the empty list, it does not jump to Staged
- [x] **Discard skips conflicted files, like Stage** (§5, mid-merge): with `conflict.txt` conflicted
      and `hunks.txt` modified, `Ctrl`-click both → right-click → **Discard 2 files…** is enabled and
      its tooltip says "(1 skipped)" → confirm → `hunks.txt` reverts, `conflict.txt` still has its
      markers; `Delete` on the same selection does the same; `conflict.txt` alone → **Discard…** is
      present but disabled, its tooltip has no "skipped" count, and `Delete` does nothing
- [x] **`Shift+↓` across a hunk edge** (§4): in `hunks.txt`, `Tab` into the diff, `Shift+↓` once
      ("2 lines selected", both in the first hunk), plain `↓` until the ring is in the second hunk,
      `Shift+↓` → "2 lines selected" again, both in the **second** hunk (the old selection is
      replaced, not collapsed to one line); **Stage 2 lines** stages exactly those two
- [x] **Same file in both lists** (§4): stage one hunk of `hunks.txt` so it sits in both lists →
      select it in Unstaged, `Tab` into the diff, `↓` to the last line → click `hunks.txt` in
      **Staged**, `Tab` into its diff → the ring is on the **first** line, and nothing is selected
      (the two diffs share a path but not their content)
- [x] **Commit with a search filter active** (§2): type `hunks` in **Search commits** → the grid is a
      flat list with no working-tree row → toolbar **Commit** → the search field empties, the graph
      is back, the working-tree row is selected and the panel is open; mid-merge (after H1), the
      same via the banner's **Commit merge**
- [x] **Only a stopped operation prefills the message** (§5, mid-merge for the second half): Run git
      command… `cherry-pick <sha>` with the `many files (300)` commit's SHA (Copy SHA on its row; it
      is already in `main`, so the pick stops empty) → the banner reads "Cherry-pick in progress —
      resolve conflicts, then commit to finish" with **Abort** and **Commit**, and the editor holds
      the picked commit's message (since group U a cherry-pick / revert prefills like a merge; before
      that the editor stayed empty and the banner pointed at a terminal); **Abort** takes the
      prefill back. Then in H1's merge, open the panel, pick an entry from **Message history** (the clock icon),
      **Abort** the merge → the picked message is still in the editor (only the merge's own prefill
      is taken back)
- [x] **`core.commentChar`** (§5): `git config core.commentChar ";"` in `work`, start H1's merge →
      the prefilled message is `Merge branch 'conflict'` with **no** `; Conflicts:` / `; conflict.txt`
      lines below it; `git config --unset core.commentChar` afterwards
- [x] **Completions at the minimum window height** (§5): shrink the window to its minimum height,
      `Ctrl+Shift+R`, type `che` → the completions list opens on the side that has room and never
      covers the input; when capped it scrolls
- [x] **POSIX `file://` remote** (Linux / WSL only): clone from `file:///home/<you>/bare.git` → the
      statusbar reads `origin · /home/<you>/bare` (leading slash kept; a Windows `file:///C:/…` clone
      still reads `C:/…`)
- [x] **Unborn HEAD offers no merge** (§2, last): `git checkout --orphan wip` in `work` → the grid
      still shows `main`'s history under All branches; right-click any commit → no **Merge commit …
      into HEAD…** item and no Rebase item; **Checkout (detached)**, **Create branch here…**,
      **Copy SHA** are still there. `git checkout -f main && git branch -D wip` afterwards, then
      rebuild the fixture with `-Force` (the orphan staged everything and `-f` drops the edits)

- [x] **Dock height survives a collapse** (§6): open the output dock (any op), drag its top edge up
      to about 300 px, collapse it with the header's chevron, expand it again → it comes back at the
      dragged height, not at the 160 px minimum; the first open of a session is still 200 px
- [x] **Stage N lines by mouse keeps the focus** (§4): in `hunks.txt`, `Tab` into the diff,
      `Shift+↓` → click the bar's **Stage 2 lines** with the mouse → the lines are staged and the
      ring is back on a diff line (`↓` moves it), not lost to the window

## L. Intra-line highlight (main §4)
_Shipped 2026-09-06; walked the same day over CDP (this commit). The working tree is always in
staging mode, so the split-view half needs a commit; the fixture's commits rewrite their lines
whole, so a real word pair comes from this repo's own history._

- [x] **Changed words only, on paired lines only** (§4): open the commit panel, click `hunks.txt` in
      **Unstaged** → in the first hunk the `line 02 edited` add tints ` edited` and nothing else, its
      `line 02` delete tints nothing at all; the unpaired `line 02b` add and the lone `line 28`
      delete tint nothing; no context line has a tint anywhere in the file; the third hunk's
      `    line 15` add tints its four leading spaces. Every line still reads exactly as before —
      select the `line 02 edited` row and `Ctrl+C`: the pasted text has no gaps or duplicates
- [x] **Both views, and a rewritten line** (§4): still in the commit panel, click the `line 02`
      delete and `Shift+↓` → the ring, the selection and the **Stage N lines** bar behave as they
      did, and the tints stay put under the selection highlight. Select the `main side of the
      conflict` commit → `conflict.txt`: `base` → `main's line` is a rewrite, so neither line tints
      a word, in **Unified** and in **Split view**. Then a commit with a word pair (this repo's
      `Walk group K…` commit → `smoke-test.md`, in the recents) in **Split view** → each `- [ ]` →
      `- [x]` pair tints the ` ` on the left side and the `x` on the right, nothing else
- [x] **Themes, syntax colours and CRLF** (§4): the fixture has no code files, so open a repo with a
      changed `.ts` / `.rs` file (this repo's own working tree, in the recents, will do) → the words
      inside a tint drop to the row's own foreground instead of their syntax colour, and the rest of
      the line keeps its colours; toggle the theme → the tint follows it in both light and dark and
      the text stays readable. Back in `work`, open `crlf-hunks.txt` → the `crlf 05 edited` add tints
      ` edited` and the trailing `␍` glyph is never inside the tint

## M. Folder stage / unstage in tree view (main §4)
_Shipped 2026-09-06; walked the same day over CDP (this commit)._

- [x] **A folder's own `+` / `−`** (§4): in the commit panel switch to tree view and hover `src` in
      **Unstaged** → a `+` appears at the row's end, in the same column as a file row's → click it →
      `a.txt` and `lib/b.txt` both move to **Staged** under `src`, and the focus is still in a list
      (`↓` moves a row; nothing lands on `<body>`). Hover `src` in **Staged** → `−` → both back
- [x] **A compacted chain, and the keys** (§4): the `deep / one / two` row's `+` stages exactly its
      files (`z.txt` and nothing else); `Enter` / `Space` on a clicked folder row still only toggle
      it, staging nothing
- [x] **The folder's context menu** (§4): right-click `src` in **Unstaged** → its two files are
      selected and the menu reads **Stage 2 files** / **Discard 2 files…** / **Copy path** (no Open
      or Reveal, as for any multi-file selection); `Esc` closes it. (The conflict skip is
      unit-tested: the fixture's conflicted file sits at the root, with no folder above it)

## N. Compare two commits (main §3)
_Shipped 2026-09-06; walked the same day over CDP, re-walked after the direction change (this commit)._

- [x] **The pair and what it shows** (§3): in `work` click `nested folders`, then Ctrl+click `main
      side of the conflict` → both rows are tinted, the details column reads **Compare** with
      **From** `nested folders` (the selected commit) and **To** `main side of the conflict` (the
      Ctrl+clicked one), and the file list is the five files whose content differs between the two
      trees — `crlf-hunks.txt`, `examples/exclude/schema/tables.txt`, `gone.txt`, `src/a.txt`,
      `src/lib/b.txt` — not every file the commits in between touched (a file changed and changed
      back would not be here). The diffs read backwards here (all five are deletions):
      the direction is the clicks', not the log's. The first file's diff renders, and `↑` `↓` in
      the list follow
- [x] **Direction by click, and a third commit** (§3): Ctrl+click either row to leave, then click
      `main side of the conflict` first and Ctrl+click `nested folders` → the pair flips: **From**
      `main side of the conflict`, **To** `nested folders`, the same five files with their diffs
      now reading forward. Ctrl+click `conflict base` → it replaces the second commit against the
      same anchor: **From** `main side of the conflict`, **To** `conflict base`, and the list is
      `conflict.txt` alone
- [x] **Leaving the compare** (§3): Ctrl+click either tinted row → one row selected and the details
      header reads **Commit** again; the same for `↓` (any keyboard move) and a plain click. The
      working-tree row never compares — Ctrl+click it, or
      Ctrl+click a commit while it is selected, and it is a plain select. A right-click selects the
      row for its single-commit menu, so it drops the compare too (known limitation)

## O. Delete branches and tags from a commit row (main §2)
_Shipped 2026-09-06; walked the same day over CDP; protected branches added and walked (this commit)._

- [x] **The group and a local branch** (§2): in `work` right-click the `twins` row → a red group
      last: **Delete twin-a…**, **Delete twin-b…**, **Delete origin/twin-remote on remote…**; pick
      **Delete twin-b…** → the Delete branch dialog, preview `git branch -d twin-b` → Delete → git
      refuses (`twin-b` is not merged into `main`) and the same dialog re-shows with **Force
      delete** and `git branch -D twin-b` → Force delete → the chip is gone.
      Restore: `git -C C:\tmp\t4\work branch twin-b twin-a`
- [x] **The current branch, and a tag** (§2): the HEAD row (`odd files`) offers no **Delete main…**;
      right-click the `v0.1.0` tag's row (`main edit`) → **Delete tag v0.1.0…** → the dialog with
      "also on remote" unchecked, preview `git tag -d v0.1.0` → Delete → the tag chip is gone.
      Restore: `git -C C:\tmp\t4\work tag v0.1.0 9f87c5f`
- [x] **A remote branch, and while an op runs** (§2): right-click `solo (remote only)` → **Delete
      origin/solo on remote…** → the dialog's preview reads `git push origin --delete --end-of-options refs/heads/solo` →
      Cancel (the push path itself is walked from the sidebar in the main doc). While an op runs
      (`fetch slow` from the Run git command dialog) every Delete item is greyed, Copy SHA is not
- [x] **Protected branches** (§2): right-click `nested folders` (`origin/main`) → no **Delete
      origin/main on remote…**; in the sidebar right-click `main` and `origin/main` → no Delete item
      and no trailing separator, `feature` → **Delete…** is there. Then
      `git -C C:\tmp\t4\work symbolic-ref refs/remotes/origin/HEAD refs/remotes/origin/feature-upstream`
      and F5 → the `upstream branch commit` row (`origin/feature-upstream`) offers no Delete.
      Restore: `git -C C:\tmp\t4\work symbolic-ref refs/remotes/origin/HEAD refs/remotes/origin/main`

## P. Remote management (main §2 and §5)
_Shipped 2026-09-06 (this commit); walked the same day over CDP._

- [x] **Add a remote** (§5): on `work`, Repository menu → **Add remote…** → name `mirror`, URL
      `C:/tmp/t4/bare.git`, **Fetch now** checked, preview
      `git remote add mirror C:/tmp/t4/bare.git && git fetch --progress --prune --end-of-options mirror` → Add → toast
      `Added mirror`, the fetch runs in the dock, the sidebar gains a `mirror` folder with `main`
      under it; the Remotes count grows by its branches
- [x] **The remote's menu** (§2): right-click `mirror` → **Fetch mirror**, **Rename…**, **Change
      URL…**, **Copy URL**, **Remove…**. Rename… → `mirror2` → the folder and its branches follow.
      Change URL… → prefilled, set `C:/tmp/t4/does-not-exist` → the folder's tooltip shows it;
      **Fetch mirror2** → fails at once (toast, dock exit line). Copy URL → clipboard has it
- [x] **Remove it again** (§2): **Remove…** → the confirm names the remote, preview
      `git remote remove mirror2` → Remove → folder and count gone; `git -C C:\tmp\t4\work remote`
      no longer lists it
- [x] **A repository without remotes** (§2): open one (`git init C:\tmp\t4\noremote`, or any recent
      one whose `git remote` prints nothing) → Remotes shows **No remotes** with **Add remote…**;
      the button opens the dialog with `origin` prefilled; Cancel. Remove the throwaway folder
      afterwards

## Q. Diff window (main §3)
_Shipped 2026-09-06 (this commit); walked the same day over CDP._

- [x] **Open it** (§3): on `work`, select `nested folders` → the diff header's **Open diff window**
      (Maximize2, left of Unified / Split) → a full-window `Diff — 9099161 nested folders` dialog:
      the changed-file list left, the diff right, the splitter drags; pick another file → the diff
      follows and the pane behind shows the same selection; Split view works there; Esc closes and
      focus is back on the button
- [x] **A compare** (§3): Ctrl+click `odd files` with `nested folders` selected → the button opens
      `Diff — 9099161…00d78d3` with the compare's file list; close
- [x] **Where it isn't** (§3): select the working-tree row → the commit panel's diff header has no
      expand button, and the Commit dialog's diff has none either (only the details pane's diff
      opens a diff window; the no-target case is unit-tested, the grid always selects a row on load)

## R. External diff and merge tools (main §5, §6)
_Shipped 2026-09-06 (this commit); walked the same day over CDP (Locate… is the native picker — the path was typed instead; KDiff3 is not installed here, so its merge entry pointed at BComp.exe). The Linux sentence in the first step was walked on a WebKitGTK build under WSLg the same day (`docs/archive/walks/2026-09-05-full-rewalk.md` has the setup): a Custom tool whose command is `cat "$LOCAL" "$REMOTE" > /tmp/out && echo done >> /tmp/out` ran through sh, the temp dir carried the uid, no zombie was left, and a missing program toasted `t4-nope not found`._

- [x] **Pick a diff tool** (§6): Settings (toolbar gear) → **Diff tool** → the Select offers None,
      the ten templates and Custom; pick **Beyond Compare** → the path fills with
      `…/Beyond Compare 5/BComp.exe` (forward slashes, as GitExtensions writes them; "Found on
      this machine.") and Command reads `"…/BComp.exe" "$LOCAL" "$REMOTE"` → **Apply** → toast `Diff tool: Beyond Compare`;
      `git config --global diff.guitool` = `bc`, `diff.tool` = `bc` and `difftool.bc.cmd` is that line.
      On Linux/macOS the Select omits WinMerge and TortoiseGitMerge (Windows-only), and the Command
      help says the variables are in the environment — the line runs through `sh`, as `git difftool` runs it
- [x] **A tool that isn't installed, and Locate…** (§6): **Merge tool** → **KDiff3** → the Path help
      says "Not found — Locate it"; **Suggest** repeats the lookup; **Locate…** → pick any exe → the
      path fills and Command re-derives with the merge arguments
      (`"$BASE" "$LOCAL" "$REMOTE" -o "$MERGED"`) → **Apply** → `merge.guitool` = `kdiff3`
- [x] **Custom, and None** (§6): **Diff tool → Custom** → Apply with an empty Name → "Enter a name";
      `my tool` → "No spaces"; `my-tool` with an empty Command → "Enter a command"; with a
      command → Apply writes `difftool.my-tool.cmd`. A command typed here does not stick to the
      next pick: **Beyond Compare** again derives its own. Then
      **None** → Apply → toast `Diff tool cleared`, `git config --global --get-regexp 'diff\.(gui)?tool'`
      prints nothing while `difftool.bc.*` and `difftool.my-tool.*` are still there. Put Beyond
      Compare back for the rest of the group
- [x] **A commit's file** (§3): on `work` select `nested folders` → the diff header's **Open in diff
      tool** (ExternalLink, right of **Open diff window**) → BC opens with the parent's version left
      and the commit's right; toast `Opened <file> in BComp`. Ctrl+click a second row → the same
      button on the compare shows the two commits' versions
- [x] **The working tree** (§4): select the working-tree row, click an unstaged file → **Open in diff
      tool** → the right pane is the **real working file**: edit and save it in BC → the app's diff
      follows on its own. A staged file opens HEAD against the index; a deleted file (`gone.txt`)
      opens against an empty right side, not a path that is gone. A conflicted row and an
      untracked row have no such button
- [x] **Resolve in editor with a merge tool** (§5): with the main doc's conflict fixture and KDiff3
      (or any installed tool) set as the merge tool → the conflicted file's **Resolve in editor**
      button now reads `Resolve in KDiff3` in its tooltip (the label is unchanged) → click → the tool
      opens with the three sides; save → the file leaves conflict exactly as before
- [x] **Without a tool** (§6): Settings → Diff tool → **None** → Apply → the diff header's button is
      greyed with the tooltip `No diff tool set — Settings › Diff tool`; Merge tool → None → **Resolve
      in editor** falls back to VS Code / VSCodium as it always did (and to the same error toast
      naming `code` and `codium` with neither on PATH)
- [x] **It survives a restart** (§6): quit and relaunch → Settings shows both tools as stored, since
      they live in `~/.gitconfig`, not the app's kv store. Restore the machine's own values
      afterwards (`merge.tool BeyondCompare4`, `merge.guitool BeyondCompare5`,
      `diff.guitool beyondcompare4` — dump `git config --global --get-regexp 'tool|difftool|mergetool'`
      before starting)

## S. App name and window title (main §1, §6)
_Shipped 2026-09-06 (this commit); walked the same day over CDP on the installed build, the title bar read through `Get-Process t4-git-ui | Select MainWindowTitle` after each step; the Git-missing step by launching with git off `PATH`. The name was `T4 Git` then; it became `T4 Git UI` on 2026-09-20 (unit tests hold the strings, BC 1 reads the title bar)._

- [x] **The name** (§1): launch with no repository open → the start screen header reads `T4 Git UI`
      with the version beside it, and the window's title bar reads `T4 Git UI`
- [x] **It follows the repository** (§1): open `work` → the title bar reads `T4 Git UI - work`;
      **Repository › Close repository** → back to `T4 Git UI`; switch to another recent → its name
- [x] **Git missing** (§6): launch with git off `PATH` (or point Settings › Git executable at a
      file that is not git) → the Git-missing screen's hint starts `T4 Git UI needs git 2.24 or newer`

## T. Local-only tag badge (main §2)
_Shipped 2026-09-06 (this commit); walked the same day over CDP on the installed build in `work` (origin = `bare.git`) and a throwaway repository with no remote. Git keeps no local record of a remote's tags, so the badge comes from `git ls-remote --tags` run quietly after a fetch / push / pull / delete on remote, and the answer is cached per repository in the kv store — nothing hits the network on open._

- [x] **Nothing until the remote has been asked**: open `work` in a fresh install (no cache) → the
      Tags section shows `v0.1.0` with no badge, no toast
- [x] **Fetch marks the local-only ones**: **Fetch** → `v0.1.0` (never pushed) carries a `local`
      badge, tooltip `Not on origin (as of the last fetch or push)`; `git tag t1` in a terminal
      (the watcher or F5 picks it up) → `t1` carries `local` too
- [x] **Push clears it, delete on remote brings it back**: right-click `v0.1.0` › **Push…** →
      `Pushed tag v0.1.0 → origin`, the badge is gone (`git ls-remote --tags origin` lists it);
      **Delete on remote…** → `Deleted tag v0.1.0 on origin`, the badge is back
- [x] **Cached across opens**: **Repository › Close repository**, reopen `work` → the badges are
      there at once, without a fetch (`recents.json` holds `remoteTags:<repo>`)
- [x] **No remote, no badge**: a repository with a tag and no remote → the tag is plain, no toast

## U. Cherry-pick and revert (main §2, §5)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build in `work` (`main` at `odd files`, its six unstaged edits left alone), `git log` / `git status` read from a shell after each step, the fixture put back afterwards (`reset --mixed` to `odd files`, `conflict.txt` checked out, the picked files removed). Git's own rules the UI leans on: a `-n` pick that applies cleanly leaves the change staged with `MERGE_MSG` written and no `CHERRY_PICK_HEAD`; a `-n` pick that conflicts leaves no `CHERRY_PICK_HEAD` either (so no in-progress banner — the conflicts banner and the prefilled editor are what you get, git 2.55), while a `-n` revert that conflicts does keep `REVERT_HEAD` (banner with Abort, editor prefilled); a plain commit from the panel clears `CHERRY_PICK_HEAD` / `REVERT_HEAD`._

- [x] **The row menu** (§2): right-click `topic/nested (folder branch)` → after Rebase: `Cherry-pick
      0aa57e5…`, `Revert 0aa57e5…`; on HEAD's own row only `Revert …` (picking HEAD onto itself
      records nothing)
- [x] **A clean pick** (§2): **Cherry-pick 0aa57e5…** → dialog `Cherry-pick 0aa57e5` with the
      summary, **Commit right away** (on), **Record the source commit (-x)** (off), preview
      `Runs git cherry-pick --end-of-options 0aa57e5…` → **Cherry-pick** → toast `Cherry-picked 0aa57e5`, the commit
      sits on `main` under the working-tree row, no banner
- [x] **Commit right away off** (§5): pick `twins (three branches here)` with the box unticked →
      preview `git cherry-pick -n --end-of-options …` → toast `Cherry-picked e6cbe9a — staged, commit to finish`,
      the working tree gains the staged file and the commit editor's Summary reads `twins (three
      branches here)` (from `MERGE_MSG`; the state stays clean). Undo from a shell: `git restore
      --staged twins.txt` and delete the file
- [x] **A conflicting pick, aborted** (§5): pick `conflict branch side` → toast `1 conflict — resolve
      in the commit panel`; banners `Cherry-pick in progress — resolve conflicts, then commit to
      finish` (**Abort**, **Commit**) and `1 file has conflicts — resolve, then stage it`; the status
      bar says `Cherry-pick in progress`; the editor's Summary reads `conflict branch side` →
      **Abort** → toast `Cherry-pick aborted`, both banners gone, the Summary empty again (the
      prefill was taken back)
- [x] **A conflicting pick, finished** (§5): the same pick again → resolve `conflict.txt` and stage
      it (from a shell or the panel) → the banner's **Commit** opens the panel with the message in
      place → the panel's **Commit** → the commit lands as `conflict branch side` on `main`,
      `CHERRY_PICK_HEAD` is gone, banners gone, status bar `Clean`
- [x] **Revert HEAD** (§2): right-click the new HEAD row → `Revert 9217e5e…` → dialog `Revert
      9217e5e` (summary, **Commit right away**, no `-x` box), preview `Runs git revert --no-edit
      --end-of-options 9217e5e…` → **Revert** → toast `Reverted 9217e5e`, HEAD is `Revert "conflict branch side"`
- [x] **A merge commit asks for its mainline** (§2): right-click `merge feature` → **Revert
      1574561…** → the dialog adds **Mainline parent** (`1 — 9f87c5f`, with the help line) and the
      preview reads `git revert --no-edit -m 1 --end-of-options …`; **Cancel**
- [x] **An empty pick** (§5): **Cherry-pick 9099161…** on `nested folders` (already in `main`) →
      toast `Operation failed — The previous cherry-pick is now empty, possibly due to conflict
      resolution. If you wish to commit it anyway, use:`, the in-progress banner with **Abort** /
      **Commit** and nothing staged → **Abort** → clean, no banner
- [x] **Commit right away off and a conflict** (§5): pick `conflict branch side` with the box
      unticked → toast `1 conflict — resolve in the commit panel`, only the conflicts banner (no
      `CHERRY_PICK_HEAD`, the status bar still says `Clean`), and the editor's Summary reads
      `conflict branch side`; resolve, stage and commit from the panel, or from a shell `git reset
      -- conflict.txt && git checkout -- conflict.txt` to drop it *(2026-10-08, §AG T19: since group BR's fix
      the status bar here shows the counts with `1 conflicted` and no `Clean` — `Clean` now shows only beside a
      clean tree. The tick stands for the rest of the row.)*
- [x] **Commit right away off and a conflicting revert** (§5): from a shell, commit a further edit to
      `conflict.txt` on `main`, then **Revert 837a5a9…** (`main side of the conflict`) with the box
      unticked → preview `git revert --no-edit -n --end-of-options …` → the `Revert in progress` banner (**Abort**,
      **Commit**) and the conflicts banner both show (a `-n` revert keeps `REVERT_HEAD`, unlike a
      `-n` pick), the status bar says `Revert in progress`, the Summary reads `Revert "main side of
      the conflict"` → **Abort** → toast `Revert aborted`, `Clean`, the Summary empty; `git reset
      --mixed 00d78d3` drops the throwaway commit

## V. Open timing (main §1)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build (overlay gone at 46 ms on `t4-git-ui`, `watcher started` 1.3 ms, `Loading branches…` caught by a 10 ms poll, `work` renamed with `git mv` from a shell and put back). The watcher no longer seeds a file-id cache (that walk stat'd every file under the workdir, 2.7 s on a 61k-file tree), `start_log`'s labels come from a history-free ref snapshot on their own `Repository` instead of the shared mutex, and the spinner waits for the grid — the sidebar fills a moment later. Five INFO lines say where the time went; the log is at `%LOCALAPPDATA%\dev.topher.t4gitui\logs\`._

- [x] **Open is quick**: from the start screen, open `t4-git-ui` itself (46k files under `target/`)
      → the `Opening t4-git-ui…` overlay is gone as soon as the grid has rows; in the log the gap
      from `opened repo` to `walk complete` is tens of ms, not seconds
- [x] **The timing lines are there**: the same open writes `opened repo`, `watcher started`,
      `labels computed`, `refs read` and `walk complete`, each with an `elapsed`; `watcher started`
      is a millisecond or two now (was the seconds-long seed walk)
- [x] **The sidebar says so**: on a slow open the sidebar shows a muted `Loading branches…` line
      (no empty Local / Remotes / Tags / Stashes sections), then fills with the refs
- [x] **Nothing else moved** (§2): in `work`, the labels on the graph rows, the `merged` badges and
      the ahead/behind counts in the sidebar are what they were before — the light snapshot is for
      labels only, `get_refs` still does the full one
- [x] **A rename still refreshes**: with `work` open, `git mv a.txt b.txt` in a shell → the working
      tree and the file list pick it up within a second (no file-id cache: git sees remove + create)
- [x] **`slow status` only when it is slow**: edit a few files in `work` → no `slow status` line in
      the log (the scan is well under 250 ms); the line appears only on a big tree

## W. Remote tag check (main §1)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build in `work` (origin re-pointed at a missing path from a shell for the failure step and restored) and a throwaway remote-less repository. The `local` badge was only as fresh as the last fetch / push / pull / delete-on-remote from this app, and an `ls-remote` that failed (offline, auth without a terminal to prompt in) was swallowed. Now the cached answer carries the time it was given, the badge's tooltip says how old it is, `Refresh remote tags` on any tag row re-asks and reports, and a failed check toasts instead of leaving badges that quietly disagree with git._

- [x] **The tooltip dates the answer**: open `work`, **Fetch**, hover the `local` badge on a tag the
      remote does not have → `Not on origin (as of just now)`; leave it a few minutes and reopen the
      Tags section → `5m ago`. A badge from a cache written before this change reads `(as of the
      last fetch or push)` until the next check
- [x] **Re-ask from the row**: right-click any tag → after **Push…**, **Refresh remote tags** →
      toast `Checked origin: N tags` with the number `git ls-remote --tags origin | wc -l` gives
      (`1 tag`, not `1 tags`), and the badges / tooltip age update
- [x] **A failing check says so**: `git remote set-url origin c:/nowhere` in a shell →
      **Refresh remote tags** → error toast `Couldn't check origin for tags` with git's first
      stderr line, the badges unchanged (the old answer is kept, tooltip age unchanged); restore
      with `git remote set-url origin <the bare repo>` → the next check succeeds
- [x] **No remote**: in a repository with no remote, **Refresh remote tags** → info toast `No remote
      to check`, no badges
- [x] **Automatic checks stay quiet** (§5): **Fetch** in `work` → no `Checked origin…` toast, only
      the fetch's own; the tooltip age resets to `just now`

## X. Tags tree and per-remote tags (main §2)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build in `work` (`mirror` = a second bare remote with `nested/one` and `releases/qas/v1.1.1`, `origin` with the latter only, `nowhere` a missing path; the `slow` fixture removed for the walk because its 60 s upload-pack holds the summary toast, and put back) and on `acme-portal`, the repository this replaces the single-remote check for (`Checked vendor: 1 tag, origin: 7 tags`; only `backujp`, `fg`, `perf-hotfix-backup` badged). The single-remote check asked the branch's tracking remote — on a repository whose checked-out branch tracks a personal mirror that is the wrong remote, and ten of eleven real tags were badged `local`. Now every remote is asked and shown._

- [x] **Local tags fold**: in `work`, tag something `releases/qas/v1.1.1` and `backup/old` from a
      shell → the Tags section shows `releases` and `backup` folders that expand and collapse like
      the branch folders, the leaf label being the last segment and the row's tooltip the full name;
      the section count is still the number of local tags (folders and remote folders don't count)
- [x] **A folder per remote**: with `origin` and `mirror` both pushed to, **Fetch** (or **Refresh
      remote tags** on any tag row) → below the local tags, a cloud-icon `origin` row and a
      `mirror` row, each expanding to that remote's tags (nested by `/` too); a tag on both remotes
      and locally appears three times, like a branch does
- [x] **The folder row is dated**: hover `origin` in the Tags section → `Checked just now`, and a
      few minutes later `5m ago`
- [x] **`local` means on no remote**: a tag pushed to `mirror` only carries **no** badge; one pushed
      nowhere is badged `local` with the tooltip `Not on origin or mirror (as of <the older of the
      two answers>)`; with nothing cached (a fresh open of a repository never checked) there are no
      badges and no remote folders at all
- [x] **A remote that is gone takes its folder with it**: `git remote remove mirror` in a shell →
      after the refresh the `mirror` folder and its share of the badge tooltip are gone, without a
      restart
- [x] **The remote tag row reveals**: click a tag under `origin` → the grid scrolls to its commit;
      click one whose commit the current walk hasn't got (filter the log to something else first, or
      a tag never fetched) → info toast `Not in the current history`, nothing else happens
- [x] **The remote tag menu**: right-click a tag under `origin` → **Copy name**, **Refresh remote
      tags**, then **Delete on remote…** (no Checkout / Create branch here — the object may not
      exist locally); the delete dialog opens with `origin` already selected, and deleting it drops
      the row from `origin`'s folder after the re-check
- [x] **One remote's failure doesn't poison the rest** (§5): `git remote set-url mirror c:/nowhere`
      in a shell → **Fetch** on `origin` alone → no toast about `mirror` at all (only the remote
      the op talked to is re-asked); **Refresh remote tags** → error toast `Couldn't check mirror
      for tags`, `origin`'s folder still updated, `mirror`'s folder unchanged; restore the URL
- [x] **The counts toast lists every remote**: **Refresh remote tags** with both remotes reachable →
      one info toast `Checked origin: N tags, mirror: 1 tag` (singular `1 tag`), matching
      `git ls-remote --tags <remote> --refs | wc -l` for each
- [x] **A real mirror**: open a repository whose current branch tracks a secondary remote (the case
      this replaces) → the tags that live on the main remote are **not** badged `local`, and only
      the genuinely unpushed ones are

## Y. Status scan off the lock, stat cache written back (main §1, §5)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build in `c:/tmp/t4/acme-clone` (all 3004 tracked files touched first: `refs read` 68 ms, `slow status` 2.5 s once, the sidebar filled at ~0.8 s, an untracked file added from a shell rescanned without a second slow line, `git status` 59 ms afterwards, Stage all / Unstage all round-tripped; re-walked after the review moved the scan back under the lock: `refs read` 68 ms on a private `Repository` while the first scan ran, Stage all the moment the list appeared at 2.7 s and it landed). A tracked file whose mtime moved but not its content was rehashed on every scan, because libgit2 only writes the refreshed stat cache back when asked — after a formatter or a branch switch in another tool touched every file, `acme-portal` paid 2.4 s (17 s cold) per watcher event until `git status` ran in a terminal, and refs, details and diffs all waited behind the scan on the shared repo lock. Now the scan writes the stat cache back like `git status` (still under the shared lock: libgit2 writes the index without checking whether it changed on disk meanwhile, so the app's own staging must not interleave), and the refs snapshot reads on its own `Repository` so the sidebar never waits for a scan._

- [x] **One slow scan, not one per event**: in a clone of a big repository (`c:/tmp/t4/acme-clone`, 3000
      files), touch every tracked file's mtime from a shell (Python `os.utime` over `git ls-files`),
      open it → one `slow status` line in the log (seconds), then edit a file → no further
      `slow status` line; `git status` in a shell afterwards is instant and reports nothing
- [x] **Refs don't wait**: on that same open, `refs read` ends within ~100 ms of `opened repo`, not
      together with `slow status`; the sidebar fills while the scan still runs
- [x] **Staging cannot interleave with the scan**: libgit2 writes the index at the end of a scan without
      checking whether it changed meanwhile, so the scan holds the shared lock and a stage queues
      behind it (the Commit panel can only list a file once the first scan has landed anyway) —
      right after opening the touched clone, **Stage all** the moment the list appears → staged,
      `git status` shows `A`, and the index the scan wrote is the one the stage read
- [x] **Staging still works after the scan wrote the index**: stage and unstage a file from the
      Commit panel right after the slow scan → both land, `git status` from a shell agrees

## Z. Interactive rebase (main §2, §5)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build in a fixture made for it (`c:/tmp/t4/irebase`: `base — add a — add b — [side: add s1] merged — fixup! add b — add d (branch `mid`) — add e`, a branch `other` off `add a` whose `other d` conflicts with `add d`, `a.txt` edited and `dirty.txt` staged). Git generates the todo (autosquash, `--rebase-merges`, `--update-refs`) and the dialog edits it; messages go through `exec git commit --amend -F`. Two findings fixed during the walk: git writes a blank line after every `update-ref` line and the dialog took it for a barrier between two adjacent picks; git's progress ends in `\r`, so the "Stopped at …" toast showed the last line instead._

- [x] **Dirty tree, list, merge notice**: right-click `add a` → **Rebase main interactively from
      here…** → "Uncommitted changes will be stashed…" with **Stash and continue** / Cancel; after
      it the rows `add a`, `add b`, `fixup! add b` already marked `fixup`, `add s1`, a read-only
      `merge` row, `add d`, `add e`; "1 merge commit in this range" with Keep merges / Flatten; the
      `--update-refs` checkbox (git ≥ 2.38); preview `git rebase -i --autostash --rebase-merges --end-of-options <parent oid>`
- [x] **Move barriers**: Move up / down greyed against the merge row and the section boundaries;
      `add d` ↔ `add e` swap (Alt+↑ / ↓ too, the moved row keeps focus)
- [x] **Reword + `--update-refs`**: `add e` → `reword`, the textarea prefilled with its message,
      edit it, tick Update branches, **Rebase** → `Rebased main`; the fixup folded into `add b`
      (`b.txt` has the fix, no `fixup!` commit), the merge kept, `mid` and `side` on their rewritten
      commits, the reworded message with both lines, the dirty tree back, `git stash list` empty
- [x] **Flatten + reorder + drop**: from `add a` again → **Flatten** re-reads without the merge
      row; move `add e` above `add d` (Alt+↑, focus stays on the moved row), `add d` → `drop`,
      **Rebase** → linear history without `add d` or the merge
- [x] **Squash**: from `add a` once more: move `add e` above `add s1`, `add s1` → `squash` — the
      textarea shows both messages joined by a blank line — edit it, `add b` → `drop`, **Rebase** →
      one commit `e and s1 together` with the edited body on top of `add a`, `b.txt` gone
- [x] **Edit stop**: right-click HEAD's own commit (the plain rebase item is gone there, the
      interactive one stays) → one row → `edit` → **Rebase** → info toast "Stopped at <sha>… <subject>"
      with "Continue or abort from the banner", the banner "Rebase paused — amend or add commits in
      the commit panel, then Continue" with **Abort · Skip · Continue**, the status bar "Rebase in
      progress"; **Continue** → `Rebase continued`, banner gone, dirty tree back
- [x] **Abort**: the same edit stop → **Abort** → back where it was
- [x] **Branch path with a conflict, Skip**: checkout `other`, right-click `main`'s tip → **Rebase
      other onto main…** → tick **Interactive** (preview `git rebase -i --end-of-options main`) → **Rebase** → the
      interactive dialog titled `Rebase other onto main` with the one pick → **Rebase** → `1 conflict`
      toast, both banners (rebase + conflicts) with **Skip** → `Commit skipped`, `other` on `main`
- [x] **Nothing to rebase**: Branch › Rebase… onto `main` with Interactive on → "Nothing to rebase",
      Rebase disabled
- [x] **No `--root`**: the root commit's menu has no interactive item; a non-clean state hides both
      rebase items
- [x] **Autostash decided at open** (re-walked after the review fix): dirty tree → **Stash and
      continue** → reword → **Rebase** runs with `--autostash`, `Rebased main`, the dirty tree back,
      no stash left; opened on a clean tree and dirtied from a shell while the dialog is up, the list
      stays put and **Rebase** fails with git's own line (`Please commit or stash them.`), HEAD unmoved
- [x] **From here on another branch** (review fix): All branches, right-click `add d` on `other` →
      **Rebase main interactively from here…** → Stash and continue → the dialog reads `9ade8e9 is not in
      HEAD's history`, Rebase disabled — the base would have moved `main` onto `other`'s history
- [x] **Ops while paused** (review fix): the edit stop above, then `git stash push -u` from a shell →
      Stashes › **Pop** → `Popped stash@{0}` (used to come back as a Paused failure, since every
      conflict-checked op consulted the rebase state) → **Abort** → `Rebase aborted`, the dirty tree back
- [x] **`amend!` keeps its message** (review fix): `git commit -am "amend! <HEAD's subject>" -m "<new message>"`
      from a shell → from `add a` → the row arrives as `fixup` under its target → **Rebase** → HEAD's
      message is the new one (the todo written back reads `fixup -C <oid>`), the dirty tree back
- [x] **Sidebar Merge / Rebase off a branch** (review fix): Checkout (detached) from a row → the `main`
      and `origin/main` rows' **Merge into current…** / **Rebase current onto…** greyed, title "No
      branch is checked out"; double-click `main` → enabled again, "Merge into main…"
- [x] **Typed `rebase --continue`** (review fix): two rows `edit` → **Rebase** → paused at the first;
      Repository › Run git command… `rebase --continue` → info toast "Stopped at <second>…", still paused
      (was an exit-0 "failure" with no toast, since only conflict-checked ops could report a pause) →
      **Abort**
- [x] **Re-walk: Move barriers** (`cb7c994`) — **walked 2026-09-11, passes.** The box above used to
      pass for a reason that no longer exists: `Input.tsx` bailed out of the Select's key handler on
      *every* Alt chord, app-wide, so Alt+↑/↓ reached the list by default. The list claims the chord
      in the capture phase now, and **only when the move is legal**.
      **The greyed buttons, from `add a` with Keep merges:** `add a` Move up disabled (first row);
      `fixup! add b` Move down disabled and `add d` Move up disabled (the merge row is a barrier on
      both sides); `add s1` **both** disabled, alone in its section; `add e` Move down disabled
      (last). Tick **Flatten** and the merge row goes, the six rows become one run, and only the two
      ends stay disabled — which is the cleanest proof the barrier is the merge line itself. A
      single-row dialog (`other d`, rebasing a branch) has both disabled.
      **The Alt half** is covered in full by AF's Alt+Arrow box: a refused Alt+↓ falls through and
      opens the Select's dropdown, a refused Alt+↑ commits the active option, and a **legal** Alt+↑
      moves the row — with focus staying on the moved row's own combobox, which is this box's
      original "the moved row keeps focus" assertion still holding under the new mechanism
- [x] **Re-walk: Branch path with a conflict** (`cb7c994`) — **walked 2026-09-11, passes, with the
      caveat below.** The banner-freshness fix: at the instant the conflict lands the rebase banner
      must never read "Rebase paused — amend or add commits…" and then correct itself.
      **Do not read this with a single query after the fact** — the flash is a stale status being
      replaced, so it can last one frame, and a late read sees only the settled state. (I lost the
      `Rebased main` toast in exactly that way earlier in this group.) Arm a `MutationObserver` on
      `document.body` *before* firing, logging every distinct `[class*="banner"]` / `[role="alert"]`
      text with a `performance.now()` stamp, then drain it afterwards.
      Walked on `other` (checked out from the sidebar), right-click `main`'s tip → **Rebase other
      onto main…** → tick **Interactive** (preview flips to `git rebase -i --rebase-merges --end-of-options main`) →
      **Rebase** → **Stash and continue** (the app adds `--autostash` at that step, so a dirty tree
      is fine) → the single pick `other d` → **Rebase**. The log held exactly **two** entries: the
      empty baseline at `t=0`, then both conflict banners together — "Rebase in progress — resolve
      conflicts and stage them, then continue" with Abort · Skip · Continue, and "1 file has
      conflicts — resolve, then stage it". **No intermediate state, no amend wording.** Git agreed:
      `AA d.txt`, `rebase-merge/`, `REBASE_HEAD`, detached HEAD.
      **The caveat, unchanged from when this box was written:** the stale window is one status scan,
      and `irebase` is tiny, so the scan is far too fast to leave much of a window. A failure here
      would have been strong evidence; this pass is weak evidence. The fix's real proof is the unit
      test and the ordering argument in `status.rs`, not this box
      (the checkbox's real `<input>` is visually hidden — click the wrapping `<label>`, not the input,
      or the click times out on "element is not visible")

## AA. Working tree linked to HEAD (main §2)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build in `c:/tmp/t4/irebase`. While the tree is dirty (or a merge waits to be committed) the walk opens a lane column expecting HEAD before the first commit (`LogFilter.workingTree`), so HEAD's lineage takes lane 0 and the working-tree row's line runs down into it; a clean tree walks without the seed and gets the old layout back._

- [x] **HEAD on top**: dirty tree on `main` (its tip is the newest commit) → the dashed ring at lane 0
      with a line straight into `main`'s node; the rest of the graph as before
- [x] **HEAD below other tips**: checkout `other` (older than `main`'s tip) → after the re-walk the
      ring's line runs past `main`'s row into `other`'s node, both in HEAD's colour; `main` moved
      to lane 1; for the one page fetch in between, the old rows stay and the ring stands alone
- [x] **Clean**: `git stash` from a shell → the row goes, the line goes, `main` is back in lane 0
      (today's layout); `git stash pop` → row, line and lane 1 back
- [x] **Text filter**: type a filter → flat list, no row; clear it → the row and its line are back
- [x] **Back to `main`**: checkout `main` from its row → the line again ends at the top commit.
      (Walk finding, fixed: a checkout between two branches the walk already had used to relabel
      only — same commits — and left the seed column pointing at the old HEAD; a seeded walk now
      restarts when HEAD itself moves)

## AB. Rename from the commit row (main §2)
_Shipped 2026-09-07 (this commit); walked the same day over CDP on the installed build in `c:/tmp/t4/irebase`. The sidebar's Rename… reachable from a commit row: one `Rename <branch>…` per local branch at the row, in a group of its own between Copy SHA and the delete group; the checked-out branch and protected names included (only delete is guarded)._

- [x] **Rename from the row**: right-click `main`'s tip → **Rename main…** in its own group after
      Copy SHA, above the red delete items → the `Rename branch` dialog prefilled → `trunk` → `Renamed main → trunk`, the chip,
      the sidebar and the title's branch follow; a row without a local branch has no rename item;
      rename back

## AC. In-app updates (main §1, §6)
_Shipped 2026-09-10: `954830a`. `tauri-plugin-updater` behind two app commands, so
`capabilities/default.json` is untouched and every window can ask. The manifest is `latest.json`,
written by the `publish` job from the per-platform `.sig` files and read from GitHub's "latest
release" URL. Walked 2026-09-10 against the published v0.5.0, from a throwaway 0.4.9 NSIS build
upgrading itself twice. The last three boxes need a network that can be pulled and a Linux package;
they stay clear._

- [x] **Offered on launch**: with a build older than the published release installed (bump down, build
      NSIS locally with the signing env vars set, install), launch → an **Update** badge appears
      beside the Settings gear on the start screen and, after opening a repository, in the toolbar →
      clicking either opens **Settings → Updates**
- [x] **What's new**: with an update found, **What's new** appears beside the two buttons and opens
      that release's page in the browser — on Windows and macOS too, not just where the install is
      handed off
- [x] **The install**: status reads `Version <v> is available` → **Update to <v>…** is enabled →
      press it → `Downloading… N%` climbs and the bar **fills to match it** (it sweeps only while the
      total size is unknown), Esc does not close the dialog and Close is disabled → the app installs
      and restarts on the new version → the badge is gone
- [x] **The window comes back in place**: move and resize the main window, then press **Update to <v>…** → after the
      restart the window stands where it was, at the same size; maximized, it comes back maximized
      Walked 2026-12-15 on Windows with a build of the fix that called itself 0.10.27, updating to the published
      0.10.28: pass, dragged during the update and with two windows too
      (`docs/archive/walks/2026-12-15-update-window-state-walk.md`).
      Walked 2026-12-22 on the Windows VM with a build of `a74d120c` that called itself 0.10.28, updating to the
      published 0.10.29: pass, moved and resized, maximized, dragged during the update and with two windows
      (`docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The update's exit (Tauri 2.13.1)*).
- [x] **Up to date**: on the current build, open Settings → the status line names this build **without**
      claiming anything (`T4 Git UI <v>`, no verdict) → **Check now** → `Checking…` → `T4 Git UI <v> is up
      to date`, and **Update to…** stays disabled reading `Up to date`
      Offered on launch, The install and Up to date re-walked 2026-10-08 on Windows, the installed 0.10.21 updating to
      the published 0.10.22 (rustls 0.23.45): all pass (`docs/archive/walks/2026-10-08-v0.10.22-update-walk.md`).
      Re-walked 2026-10-09, 0.10.22 to 0.10.23: all pass (`docs/archive/walks/2026-10-09-v0.10.23-update-walk.md`).
      Re-walked 2026-10-15 (0.10.23 to 0.10.24), 2026-10-31 (0.10.24 to 0.10.25) and 2026-11-14 (0.10.25 to 0.10.26):
      all pass (`docs/archive/walks/2026-10-15-v0.10.24-update-walk.md`,
      `docs/archive/walks/2026-10-31-v0.10.25-update-walk.md`,
      `docs/archive/walks/2026-11-14-v0.10.26-update-walk.md`). The last also updated the published 0.10.25 AppImage
      on Linux.
      Re-walked 2026-11-17, 0.10.26 to 0.10.27, on Windows and as the published AppImage on Linux: Offered on
      launch, The install and Up to date pass. The record also holds a process watch around the restart and a second
      start by hand, which handed over on Windows and, on Linux, only on a bus that outlives the app
      (`docs/archive/walks/2026-11-17-v0.10.27-update-walk.md`).
      Re-walked 2026-12-15, 0.10.27 to 0.10.28, on Windows and as the published AppImage on Linux: Offered on launch,
      The install and Up to date pass. On Windows the main window came back at an older place and size, the step *The
      window comes back in place* (`docs/archive/walks/2026-12-15-v0.10.28-update-walk.md`).
- [x] **The toggle governs the launch check only**: switch *Check for updates on launch* off, close
      and reopen the app → no badge, nothing asked → open Settings → **Check now** still answers;
      the setting survives a restart
- [x] **A failed check is honest**: pull the network → **Check now** → the failure shows in the
      Updates section (not as a toast), the dialog stays usable, and the status line does **not**
      fall back to `is up to date`
- [x] **A failed install unsticks**: interrupt the download (kill the network mid-transfer) → the
      message lands beside the buttons, the progress bar goes, and **Update to <v>…** can be pressed
      again
      Walked 2026-09-24 on the installed 0.10.10 updating to the published 0.10.11, through `docs/smoke/fixtures/throttle-proxy.mjs` (`docs/archive/walks/2026-09-24-update-walk.md`). The network was the proxy: stopped for the check, cut at 11 % for the install.
- [x] **deb / rpm**: on a `.deb` install the button reads **Download…** and opens the releases page
      instead of installing; on the AppImage it installs in place like Windows
      Walked 2026-09-26 on Ubuntu 26.04.1, published 0.10.11 → 0.10.12
      (`docs/archive/walks/2026-09-26-group-ac-linux-walk.md`):
      - `.deb`: passes.
      - AppImage: installs in place, but only with a workaround. As shipped it opens a blank window (EGL abort
        from its bundled `libwayland-client`, `open-items-done.md` §P). On a VMware guest's desktop it also needs
        `WEBKIT_DISABLE_DMABUF_RENDERER=1` (the README note).
      - `.rpm`: not walked; ruled covered by the `.deb` walk (2026-09-27): without `APPIMAGE` both take
        the Download… path (`update.rs:45-50`).
      - AppImage restart, walked 2026-10-01 on the installed 0.10.14 updating to the published 0.10.15
        (`docs/archive/walks/2026-10-01-v0.10.15-release-gate-linux.md`): installs in place and restarts by itself,
        and the old image unmounts. Launched with `WEBKIT_DISABLE_DMABUF_RENDERER=1` (VMware desktop).
      Ticked 2026-10-01: the AppImage fix passed its release walks (`open-items-done.md` §P).

## AD. Stage / unstage the selection from the header (main §4)
_Shipped 2026-09-11 (this commit). The two header buttons read **Stage selected** / **Unstage selected**
and act on that list's selection alone once it owns two or more rows; at one row or none they stay
**Stage all** / **Unstage all** and take the whole list. One selection is shared between the lists
(`commitStore.list` records which owns it), so only one header is ever in "selected" mode. Two rows
rather than one because `syncWithStatus` re-seeds a single row after every refresh — flipping on one
would hide the whole-list action for good. Walked 2026-09-11 over CDP on the installed build in
`c:/tmp/t4/work`; every staging assertion was taken from `git`, not from the panel. One finding (the
header jog, last bullet) and one check that this fixture cannot reach (second-to-last)._

- [x] **The flip, and what it stages** (§4): in Unstaged click a file, `Ctrl+click` a second → the
      button reads **Stage selected** → click it → exactly those two move to Staged, the rest of the
      list is untouched (`git diff --cached --name-only` named only them; the three unselected rows
      stayed ` M`)
- [x] **Only the owning list flips** (§4): while that selection is alive in Unstaged the Staged header
      still reads **Unstage all**; now `Ctrl`-select two staged rows → Staged reads **Unstage
      selected** and Unstaged is back to **Stage all**. A *single* staged Ctrl+click moves ownership
      but keeps **Unstage all** — the threshold is two, and one row is the resting state
- [x] **Back to the whole list** (§4): click any single row → the label returns to **Stage all**.
      There is no clear-selection gesture, so mid-selection this is the only way back. A finished
      "… selected" action needs no click: it re-seeds one row itself, so the label comes back even
      when the conflicted files it skipped are still there (they used to keep the header on a dead
      **Stage selected** with the whole-list action out of reach).
- [x] **The commit dialog is the same** (§4): open the full-window commit dialog and repeat the first
      two checks — it mounts these very same headers. Both surfaces are mounted at once, so scope
      every query to the dialog: an unscoped `[aria-label="Unstaged files"]` finds the *panel* first
- [x] **A folder right-click flips it too** (tree view, cf. group M): right-click a folder holding two
      or more files → its subtree becomes the selection and the header reads **Stage selected**; the
      menu's own "Stage 2 files" agrees on the count. Dismissing the menu keeps the selection
- [x] **Conflicted files are skipped, not the whole action** (§5, mid-merge): `Ctrl`-select a modified
      file and a conflicted one → **Stage selected** is enabled, its tooltip says "(1 skipped)", and
      clicking it stages only the modified one. Check the index, not the tooltip: "(1 skipped)" reads
      the same whether counted over the selection or the whole list, so keep a third unselected file
      in the list and prove *it* was not staged. `git ls-files -u conflict.txt` must still print 3
      stages — `git diff --cached` lists a conflicted path whether or not it was staged, so it is not
      evidence on its own
- [x] **A selection with nothing to stage is refused** (§4, mid-merge): needs two or more files that
      are *all* conflicted. `git merge conflict` yields exactly one (`conflict.txt`) — confirm with
      `git merge-tree --write-tree HEAD conflict` before trying — so the stock fixture cannot reach
      it. Rather than reshape the fixture's history, build two throwaway branches off `main` that
      change the **same two files** differently and merge them: **`docs/smoke/fixtures/ad7-setup.sh`** does it
      (`tc-a`, `tc-b` → `hunks.txt` + `nonl.txt` both `UU`), and **`docs/smoke/fixtures/ad7-teardown.sh`** puts
      `work` back to `A decoy.txt` on `reset-me`. Both guard before they act — the setup refuses
      unless `work` is at its resting state, the teardown is safe to run twice and from a
      half-finished setup. (They were written in a session scratchpad on 2026-09-11 and committed on
      2026-09-12, for the reason `docs/smoke/fixtures/irebase-fixture.sh` exists: a fixture recipe that lives only
      in a scratchpad is gone by the next walk.) Walked 2026-09-11:
      selecting only the two conflicted rows flipped the header to **Stage selected**,
      `disabled: true`, titled "Every file here is conflicted — a conflict is staged on its own, once
      resolved" — its own message, **not** a "(2 skipped)" partial.
      **The quoted tooltip is the pre-`e57945d` wording and this tick is stale in that one respect.**
      `e57945d` (2026-09-12) split the message by mode, because "here" was false of exactly this
      case: the selection is refused while the list around it still holds stageable files. This
      scenario now reads "Every file **you selected** is conflicted — …", and "here" survives only
      for a whole list with nothing stageable in it — which has no cover at all, unit or smoke (see
      R5 in `docs/archive/plans/2026-09-12-review-findings.md`). Everything else this box asserts — the
      refusal, the `(2 skipped)` re-enable, the untracked control — is unaffected by that commit and
      still stands. Re-walk the tooltip half on the next build that reaches this fixture. Then adding `crlf.txt` to the selection re-enabled it with the
      "(2 skipped)" title, and clicking it staged `crlf.txt` **only**: `git diff --cached --stat`
      showed `crlf.txt | 1 +`, `ls-files -u` still showed 3 stages each for the two conflicts, and
      the unselected `decoy.txt` stayed `??`. That untracked control is the whole point — the
      "(2 skipped)" tooltip reads the same whether counted over the selection or the list, so only
      an unselected stageable file proves the action respected the selection
- [x] **The header jog is bounded** (§4, §6; was "does not jog" — see the 2026-09-12 note at the end) — **was a FINDING, 2026-09-11: it jogged.** Measured over CDP:
      at rest `Stage all` is `left: 514, width: 63`; flipped, `Stage selected` is `left: 481,
      width: 96`. The right edge stays pinned at 577, so nothing downstream moves — but the button's
      left edge **and the count badge both slide 33px left** (badge `left` 491 → 458). Cause is as
      predicted: `.headerBtn` (`CommitPanel.module.css:24-27`) sets only `height` and `font-size`.
      **Fixed the same day** with `min-width: 112px` on `.headerBtn`: the `all`→`selected` swap costs
      the same +33px on both buttons (identical prefix, identical suffix), so `Unstage selected` is
      the widest of the four at 110px and one floor covers both headers.
      **Re-walked 2026-09-11 on the rebuilt installer — it holds still.** `Stage all` at rest:
      `left 465, w 112`; flipped to `Stage selected`: `left 465, w 112`. The count badge sat at
      `left 442` in both states. Movement is **0px** either side, against 33px before. `Unstage all`
      measures `left 465, w 112` too, so the shared floor lines both headers up rather than just
      padding one. No test can stand in for this: jsdom has no layout, so the suite cannot see a
      `min-width` — it has to be measured in a real build.
      **The floor has since been found to have two costs this measurement could not see** (2026-09-12
      review, R2 and R3 in `docs/archive/plans/2026-09-12-review-findings.md`). It is paid entirely by the
      panel title, which is the only flexible item in the header, and it is paid *most* in the resting
      `Stage all` state — 112px against a 63px label — so the title ellipsizes first at a narrow
      panel. And while the button is disabled-and-titled it is wrapped by `DisabledHint`, whose
      `.wrap` carries `min-width: 0` and none of the control's own sizing, so the floor stops
      governing the slot in precisely the conflicted case this feature is about. Both were measured
      with the panel unconstrained, which is why neither showed up here; settling them needs
      `getBoundingClientRect()` at a 220px panel.
      **Measured 2026-09-12 at the files column's 220px minimum (installed build, panel forced by
      style):** with the floor, the resting `Stage all` header shows `Unstaged` at **15px of 56**
      (ellipsised); without it, 56 of 56. `Staged` fits either way (no tree toggle beside it).
      `Stage selected` clips the title in both cases (15 vs 31 of 56). Rule decided at triage:
      the floor truncates the resting title and no-floor doesn't → **the floor is gone** and the
      33px jog during a multi-selection is accepted. This box now asserts the *jog* — button and
      badge slide left while "…selected" shows and return on a single click — not its absence.

## AE. Tooltips on disabled controls (main §2, §4, §5, §6)
_Shipped 2026-09-11 (this commit). Chromium gives a disabled control no pointer events, so its
`title` never fires — and on a disabled control the `title` is almost always the explanation for
**why** it is dead ("No changes", "No URL configured", "The file is not in the working tree"). About
twenty of those were unreadable. `components/ui/DisabledHint` wraps such a control in a `<span
role="none" title=…>`, which is not itself disabled and so does take the hover. **Four** components
go through it — `Button`, `IconButton`, `MenuItem` and `ToolbarButton`. The fourth was missed on the
first pass and the walk caught it (see the toolbar bullet): the fix was driven by grepping for
`disabled`+`title` *call sites* and wiring up the three components those pointed at, when the
question that mattered was which components render a raw `<button>`. Everything else with a raw
button is genuinely unaffected: `ActionCard` renders its `title` as visible text, `Input`'s trigger
carries no title, and `Input`'s option rows use `aria-disabled`, which still takes a hover.
It wraps **only** when `disabled && title` are both true, so every enabled control renders exactly
the DOM it always did — which is what bounds this group: only disabled-with-a-reason controls can
have moved._

**What CDP can and cannot prove here.** A native `title` tooltip is drawn by the browser as an OS
widget, **not** in the DOM, and a page screenshot does not capture it. So the walk proves the hover
target exists (a `[role="none"]` wrapper carrying the title, wrapping the disabled control) and that
nothing shifted; whether the tooltip actually paints needs a human hover, held ~1s. Tick the DOM
half from CDP, and the visual half only once someone has really seen one.

- [x] **A disabled toolbar button** (§5) — **FINDING, then fixed and re-walked the same day; passes.**
      Fetching from the `slow` remote holds every toolbar control disabled for ~60s, and in that
      window the page had **9 disabled buttons but only 3 wrappers** — the three being
      `IconButton`s. The cause is in source, not inference: `ToolbarButton`
      (`components/ui/ToolbarButton/ToolbarButton.tsx:12`) renders its **own** `<button>` and never
      touched `DisabledHint`, so Fetch / Fetch options / Pull / Push / Branch / Stash / Commit &
      Push all kept an unreadable "Operation in progress". That is the most-seen dead-control
      message in the app. **Wired up the same day** and covered by a unit test; **re-walk on a fresh
      build.** The lesson generalises: the first pass grepped for `disabled`+`title` *call sites* and
      fixed the three components they pointed at, without asking which components render a raw
      `<button>`. The full set is four — `Button`, `IconButton`, `MenuItem`, `ToolbarButton`;
      `ActionCard` renders `title` as visible text, `Input`'s trigger has no title, and `Input`'s
      option rows use `aria-disabled` (which still takes a hover), so those three are unaffected.
      **Re-walked on the rebuilt binary: 9 disabled, 9 titled, 9 wrapped, `unwrappedDisabledTitled`
      empty** — covering all three families at once (`ToolbarButton` ×6, `IconButton` ×2, `Button` ×1
      for Commit & Push). Every one reported `boxesMatch: true`, i.e. the wrapper's box equals the
      button's, which settles the "has the toolbar row reflowed?" half without a separate
      measurement. If re-walking again, the race-free alternative is a **clean** repo
      (`c:/tmp/t4/other` or `big-repo-clone`; `work` never qualifies, `decoy.txt` is permanently staged),
      where the commit button sits disabled at "No changes" (`Toolbar.tsx:259`) indefinitely
- [x] **A disabled item in a dropdown menu** (§2) — **walked 2026-09-11 on the rebuilt binary,
      passes**, after two failed attempts described below. With a `slow` fetch in flight the
      Repository menu had **18 items, 17 of them disabled and titled "Operation in progress", and
      all 17 wrapped** — every one 212px, identical to the single enabled item
      (`disabledWidths` == `enabledWidths` == `[212]`, `widthsMatch: true`), each `wrapDisplay:
      flex` with `boxesMatch: true`. This is the **block-layout** `.menu` (`display: block`,
      `width: 220px`), the harder of the two menu types and the exact case `.itemWrap` exists for:
      left inline, all 17 rows would have shrunk to their own text and lost their hover background.
      Direct child roles stayed `menuitem` / `none` / `separator`, so ARIA holds up at 17 wrappers.
      The disabled items must be **full width**: this is the regression the wrapper nearly caused
      (`.menu` is a block and `.item` fills it with `width: 100%`, so an inline wrapper would shrink
      the row and cut its hover background — hence `.itemWrap`). Two dead ends worth knowing:
      the **Stash** dropdown has persistently disabled items (`Pop latest`, `Apply latest`,
      `No stashes` with 0 stashes) but they carry **no `title`**, so `DisabledHint` correctly does
      not wrap them — all 212px, but that is the pre-existing baseline and proves nothing about the
      wrapper. The only dropdown items that are disabled **and** titled are the Repository menu's
      (`Toolbar.tsx:118-138`, `disabled={running}` + `title={BUSY}`), which needs an operation in
      flight. `git fetch slow` buys ~60s (`remote.slow.uploadpack` runs `slow-upload-pack.sh`, which
      sleeps 60) — but the window closed before the menu was opened, and all 18 items came back
      enabled. **Open the Repository menu first and measure immediately**, or re-trigger the fetch
      and go straight there. The equivalent check already passed in a *context* menu (see below),
      which shares the same `.item` rule and the same `.itemWrap`, so this is a gap in coverage
      rather than a suspected bug
- [x] **Keyboard still works in that menu** (§2, §6) — **walked 2026-09-11, passes.** Walked on the
      `ghost` remote-group menu (5 items, `Copy URL` disabled at index 1). From `Fetch ghost`
      (index 0), `↓` landed on `Rename…` — **index 2** — skipping the wrapped disabled row; `↑` went
      straight back to index 0, so the skip holds **upward as well**, which matters because the
      wrapper sits between the menu and the item. `Escape` closed it (`[role="menu"]` count 0) and
      returned focus to the `ghost` treeitem. `Menu.tsx` finds items with
      `[role="menuitem"]:not(:disabled)`, a descendant query the wrapper does not disturb — but that
      reasoning was written here **before** any walk, and this box was briefly reported as passing on
      the strength of it. It is now actually measured
- [x] **A disabled item in a context menu** (§4) — **walked 2026-09-11, passes.** Right-clicking the
      deleted row gave a menu of 5 items, 3 enabled and 2 disabled (`Open`, `Reveal in folder`), both
      titled "The file is not in the working tree" on the item **and** on the wrapper. Every item
      measured **212px** — `disabledWidths` and `enabledWidths` both `[212]` — so the wrapped rows
      are exactly as wide as the rest, which is the regression this bullet exists to catch. Each
      wrapper's box equalled its item's box exactly (`428/836/212/26`, `428/862/212/26`), so the
      wrapper costs no layout at all, and its computed `display` was `flex` (the `.itemWrap`
      override doing its job). The menu itself stayed 220px. The menu's direct children were 3
      `menuitem` + 1 `separator` + 2 `role="none"` spans, so `role="menu"` still owns only menuitems
- [x] **Keyboard still works in that menu** (§2, §6) — **walked, passes.** With 3 enabled and 2
      disabled items, four `ArrowDown` presses discriminate cleanly: skipping correctly lands on
      `Discard…`, while treating disabled items as reachable would land on `Reveal in folder`. Focus
      landed on **`Discard…`**, and no disabled item ever held focus. `Escape` then closed the menu
      and focus returned to the panel's listbox. So the `role="none"` wrapper does not disturb
      `[role="menuitem"]:not(:disabled)` — confirmed, not assumed
  **Setup for those two:** they need a **deleted** file, and `work` has none —
      nothing is deleted there and `gone.txt` does not exist (checked, 2026-09-11). Make one:
      `rm C:/tmp/t4/work/crlf-hunks.txt` → the row appears as ` D` → right-click it → **Open** and
      **Reveal** are disabled and carry "The file is not in the working tree"
      (`FileContextMenu.tsx:117,122`). Restore with
      `git -C C:/tmp/t4/work checkout -- crlf-hunks.txt`. Pick a file the AD 7 fixture does not
      touch — `ad7-setup.sh` conflicts `hunks.txt` and `nonl.txt` and dirties `crlf.txt`, and a
      conflicted file is not a deleted one.
      The context menu sizes to `width: max-content`, so check the menu itself did not grow or
      shrink, and that the disabled rows are as wide as the enabled ones
- [x] **A disabled icon button** (§3) — **walked 2026-09-11, passes**, though on a different control
      than this bullet first named: the output dock's **Expand output** arrives disabled, so it
      serves with no setup at all. It carried a wrapper titled "Expand output" — an `IconButton`
      falls back to its `label`, so a disabled icon button gets a tooltip even when none was passed
      — and the wrapper's box was identical to the button's (`left 1898, top 1110, 24×24`), i.e. no
      layout cost. `DiffViewer`'s `Split view` ("unavailable while staging") is the same code path
      if a second witness is ever wanted
- [x] **A disabled item in the sidebar** — **walked 2026-09-11, passes. The earlier "unreachable"
      finding recorded here was wrong.** `Sidebar.tsx:518` disables **Copy URL** with "No URL
      configured" when `!r.url`. The first attempt unset `remote.nowhere.url`; the remote vanished
      from the sidebar, and that was written up as "the branch cannot be reached by a user" — a bad
      generalisation from the one fixture that could not show it (`nowhere` had never been fetched,
      so it had no refs to fall back on). `refs.rs` builds a `Remote` with `url: None` on two
      **reachable** paths: `:704-709` and `:719-724` (`or_insert_with`) create a group from
      `refs/remotes/<name>/…` **refs** when the remote is absent from config, and `:673-676`
      `.filter(|u| !u.is_empty())` maps an **empty** configured url to `None`. A removed remote that
      left stale tracking refs — an ordinary state — lands on the first. Reproduced instantly with
      `git -C C:/tmp/t4/work update-ref refs/remotes/ghost/main $(git -C … rev-parse main)` and no
      `remote.ghost.url`: `ghost` drew in the sidebar as a `treeitem` (y 308), and its menu's **Copy
      URL** came back `disabled: true`, titled "No URL configured" on the item **and** on the
      wrapper, `wrapped: true`, wrapper width **212px** — identical to the item and to all four
      enabled rows — inside the 220px `display: block` menu. Ref deleted afterwards.
      **Do not delete that guard**: removing it would make Copy URL copy an empty string in a state
      users reach by deleting a remote
- [x] **Nothing changed where it should not** (§6) — **walked, passes, in both directions.** The
      commit panel held **0** `[role="none"]` wrappers while `Stage all` was enabled, **1** the
      moment the selection made it disabled, and **0** again once a stageable file rejoined the
      selection. In the context menu the three enabled items were `wrapped: false` and only the two
      disabled ones were wrapped. That 0→1→0 is what bounds the blast radius: an enabled control
      renders exactly the DOM it always did, so nothing outside "disabled **and** titled" can have
      moved
- [x] **This bullet was wrong — corrected and closed 2026-09-11.** It claimed
      `RebaseInteractiveDialog.tsx:191` puts a title on a **native** `<option>` that "still shows
      nothing". Measured over CDP in the rebase dialog: there is no native `<select>` and **zero
      `<option>` elements in the DOM**. The `<option>` JSX is consumed as data by `Input.tsx`'s
      `Select` (`:61-64` reads `value` / `disabled` / `title` off the children), which renders
      `div[role="option"]` rows with `aria-disabled="true"` (`:228`) and `title={o.title}` (`:229`).
      An `aria-disabled` div is not pointer-dead, so the title is on a hoverable element — which is
      what `smoke-cdp.md:41` said all along and what this group's own preamble (`:791`) says too.
      So the premise for "left alone deliberately" does not hold. **Hover confirmed in a real window
      2026-09-11**, so this is a behaviour claim now, not only a documentation fix: with the tree
      clean the toolbar's **Commit** button is `disabled` and wrapped
      (`<span role="none" title="No changes">`), and parking the **real** cursor on it painted a
      native **No changes** tooltip, absent from the control grab taken with the cursor parked away.
      A page screenshot **cannot** see this — the tooltip is an OS-drawn layer outside the page — so
      it needs the real cursor (`SetCursorPos`) and a screen grab (`Graphics.CopyFromScreen`).
      Two traps, each of which yielded a confident **wrong** result before a right one.
      (1) Gate the capture on the app genuinely being **foreground**, asserted immediately before
      *and* after every grab: `SetForegroundWindow` from a background process is downgraded to a
      taskbar flash, and a grab of whatever window is really on top is indistinguishable from
      "no tooltip appeared". Twice the capture was of another window entirely — once of the browser,
      once of a window that stole focus *mid-run*, after the opening check had already passed.
      (2) Confirm the button is still **disabled at capture time**. A stray `.playwright-mcp/`
      snapshot file dirtied the working tree, which re-enabled **Commit** and produced a perfectly
      real tooltip — of the *enabled* button's own `title` (`1 change`), which proves nothing about
      the wrapper

## AF. Squash past a drop, Alt+Arrow, banner freshness (main §2, §5)
_Shipped 2026-09-11 (`cb7c994`); **walked the same day over CDP on a build made for it** — all five
boxes pass, and the two group Z re-walks above with them. Three changes, one of which reaches the
whole app. (1) `canSquash` no longer refuses a member whose group head is `drop` — git accepts it, and with
`pick A / drop B / fixup C` it removes B and folds C into A. `groupOf` returns a contiguous span so
the drop travels with the group. (2) `Input.tsx` used to bail out of the Select's key handler on
**every** Alt chord, app-wide, purely so the rebase list could move a row while a Select had the
focus; the list claims the chord in the capture phase now, and only when the move is legal, so the
combobox has Alt+↓ opens / Alt+↑ commits back. (3) The rebase banner chose its wording from
`status.conflicted === 0`, which a status scanned **before** the rebase began also satisfies;
`WorkdirStatus` now carries the `RepoState` it was scanned in and the banner takes the pause wording
only when that agrees with the refs._

_**Fixture first.** These want `c:/tmp/t4/irebase` in the shape group Z's preamble describes
(`base — add a — add b — [side: add s1] merged — fixup! add b — add d — add e`). A walk **rewrites**
it — that is the point of it — so it is drifted more often than not: the 2026-09-07 walk left
`add e (reworded)` and `e and s1 together (rewalk reword)` behind, and this one consumed it twice
more. `smoke-fixtures.ps1` builds `work` only and never touched this one, so 2026-09-11 added
**`docs/smoke/fixtures/irebase-fixture.sh`**: it wipes and rebuilds the whole shape, including `mid` / `side` /
`other` and the resting dirty state (` M a.txt`, `A dirty.txt`), with a repo-local identity so
`~/.gitconfig` is never involved. Run it before the group and again between boxes that rewrite
history. It opens with `rm -rf`, so **point the app at another repository first** — a wipe under an
open repo can fail on a locked file and leave the fixture half-built._

- [x] **Squash past a drop** (§2) — **walked 2026-09-11, passes.** From `add a`, **tick Flatten
      first**: with Keep merges the merge row sits between `add s1` and `add d`, and `pickAbove`
      stops there (a merge line is not a pick), so `add e` would be refused for that reason and the
      box would read as a failure it isn't. Proof it is the barrier and not the fix: under Keep
      merges `add d`'s own squash/fixup were disabled and titled "No commit above to squash into";
      flattening enabled them. Flattened, set `add d` → `drop` and `add e` → `fixup`. **Control
      first** — with `add d` still `pick`, every option on `add e` is enabled; after the drop they
      are *still* enabled, unchanged, which is the assertion (before this commit the drop above
      disabled them). Todo read `pick / pick / fixup / pick / drop / fixup`, Rebase enabled, no
      validation line and **no textarea** (fixups carry no message, and no squash was present).
      **Rebase** → `base — add a — add b — add s1`: `add d` gone and `d.txt` gone from the tree, no
      merge commit, and `add s1` (`4e2a113`) carries **both `s1.txt` and `e.txt`** — folded into the
      pick *above* the drop. `b.txt` held `b` + `b fixed`, so the autosquash fixup folded too; the
      dirty tree came back (` M a.txt`, `A dirty.txt`) with `stash list` empty; `mid` and `side`
      stayed on their old oids, `--update-refs` being unticked. All of it read from `git`, none from
      the dialog. **Not** evidenced: the `Rebased main` toast — it was read too late and had already
      gone, so only the git outcome is on the record
- [x] **A run of drops is still no ladder** (§2) — **walked 2026-09-11, passes.** This is the half of
      the change that must **not** have moved. Over the three rows `add a` / `add b` / `add s1`: set
      `add s1` → `squash`, then `drop` **both** rows above it. `add s1`'s squash and fixup came back
      `aria-disabled="true"` titled "No commit above to squash into", the **Rebase button was
      disabled**, and the textarea was gone (a lone squash forms no group, so `needsMessage` is
      false). `pickAbove` walked past both drops and fell off the top, which is the refusal. Two
      free witnesses on the way: `add a`, the first row, has the same two options disabled with no
      drops involved at all; and under Keep merges the row just below the merge line does too,
      because a merge is not a pick (see the box above).
      **Probe correctly.** Read `aria-disabled`, **not** `disabled` — the action list is not a
      native select (see the AE correction below) but `Input.tsx`'s own listbox of
      `div[role="option"]` rows with a live `title`. And the validation line is **not** in a `<p>`:
      it is `span._problem_` inside the dialog, reading `4e2a113 has no commit above it to squash
      into`. A probe that scans paragraphs finds nothing and reads as a pass
- [x] **A dropped row inside a group keeps the message box** (§2) — **walked 2026-09-11, passes.**
      Build `pick` / `drop` / `squash` over three adjacent rows. The textarea must stay up and the
      drop must resolve to the group it sits *inside*, not to a group of its own.
      **It re-keys, which is more than "stays up".** With `add a` pick / `add b` pick / `add s1`
      squash the box was labelled `Message for afb6e0d` (`add b`, the head at that moment) holding
      `add b\n\nadd s1`. Setting `add b` → `drop` re-keyed it to **`Message for 95ad317`** (`add a`,
      the new head past the drop) and recomposed the default to `add a\n\nadd s1` — the head walk
      stepping over the dropped row, visible in the UI.
      **The edit survives a round trip**: typed `EDITED-KEYED-BY-HEAD`, clicked away to another row,
      clicked back **onto the dropped row** — box still up, still labelled `Message for 95ad317`,
      still holding the edit, with the drop itself the active row. That is `validate` and the dialog
      agreeing to key by the group's head rather than the drop's own oid.
      **And it lands.** On a re-seeded fixture, flattened, `add d` → `drop` and `add e` → `squash`:
      the box came up `Message for 47c1fe0` (`add s1`, again the head past the drop) defaulting to
      `add s1\n\nadd e`; typed `BOX3-MESSAGE-LANDED` → **Rebase** → toast `Rebased main`, and
      `git log` gave `base — add a — add b — BOX3-MESSAGE-LANDED`, that commit carrying `e.txt` and
      `s1.txt` together, `add d` and `d.txt` gone, `b.txt` holding the folded fixup, the dirty tree
      back and `stash list` empty.
      Selection is a **class** (`_rowActive_`), not `aria-selected` — assert on that
- [x] **Alt+Arrow in every dropdown** (§2, §6) — **the app-wide one. Walked 2026-09-11, passes in all
      four cases.** No test can stand in for it: jsdom has neither the capture-phase handoff against a
      real listbox nor a native combobox's feel.
      **Away from the rebase list** — the toolbar's **Branch filter** serves with no setup (the Push
      remote picker or Create branch would do as well). Alt+↓ opened it (`aria-expanded` true, focus
      kept on the button); ArrowDown moved the active option to `HEAD` while the value still read
      `All branches`; Alt+↑ then **set the value to `HEAD` and closed** — and the commit grid
      re-filtered to 12 rows, so the change reached the store, not just the label.
      **In the rebase action Select**, the case the capture handler exists for, all three:
      on the **last** row (move down refused) Alt+↓ **fell through and opened its own dropdown**,
      leaving the row order untouched; on the **first** row (move up refused) Alt+↑ **committed the
      active option** — value went `drop` → `edit`, list closed, order unchanged; and on a row whose
      move **was** legal, Alt+↑ **moved the row** (`add s1` swapped above `add b`) and did *not*
      commit the highlighted option. That contrast is the whole design.
      **Two things a re-walk must get right, both of which made my first attempt inconclusive.**
      (1) The highlight **parks on disabled options** — ArrowUp from `drop` stopped on `fixup`, which
      carries `aria-disabled` (correct ARIA: `aria-disabled` rows stay navigable, unlike `disabled`).
      Alt+↑ over a disabled option closes **without committing**, which reads exactly like a no-op.
      So measure `aria-activedescendant` *before* pressing Alt+↑ and pick an **enabled** option that
      differs from the current value, or the test proves nothing. (2) Pick the row by which move is
      **refused**, not by position: the last row still moves *up* happily, so Alt+↑ there exercises
      the list, not the Select.
      **Every other Alt chord is left alone — measured 2026-09-11.** On the Branch filter, closed:
      Alt+Home, Alt+End and Alt+Enter each left the value (`All branches`), `aria-expanded` and the
      button's own focus untouched. Open: Alt+End neither closed the list nor moved
      `aria-activedescendant` off `All branches`. State it precisely, though — the one Alt chord that
      **is** handled is **Alt+↓**, which opens the listbox. That is the standard ARIA combobox chord
      and is deliberate, not a leak from the rebase list
- [x] **No phantom conflicts after an abort** (§5) — **walked 2026-09-11, passes.** Continues
      straight on from the conflicted rebase in the Z re-walk above, with the same
      `MutationObserver` still armed. **Abort** → the log's next and final entry took **both**
      banners to empty in a *single* transition: no intermediate state in which the conflicts banner
      outlived the rebase banner, which is exactly the stale non-zero count this had to rule out.
      `computeBanners` resolves the status once and both banners share the freshness rule, and that
      is what the single transition shows. Git confirmed the restore: back on `other` at `other d`,
      the dirty tree returned from the autostash (` M a.txt`, `A dirty.txt`), no `rebase-merge/` or
      `REBASE_HEAD`, no unmerged paths, `stash list` empty.
      Wait on the rebase banner's text **disappearing** rather than sleeping a fixed time — the wait
      is itself the assertion, and it fails loudly if the banner never clears

## AG. One freshness rule for every status consumer (main §1, §2, §5)
_Shipped 2026-09-11 (`2c1b498`), **not yet walked**. `WorkdirStatus` already carried the `RepoState`
its scan ran in, but only `computeBanners` consulted it; four other consumers paired a status against
the refs with no such check. `src/lib/freshStatus.ts` is now the single rule — a scan from another
state predates the change and reads as "not known yet", never as "clean" — and the banners,
`walkSeedWanted()` / `useShowWorkingTree()`, `dropWorkingTreeIfClean()` and the rebase dialog's
autostash all route through it._

_**What "not known yet" resolves to differs per consumer, on one principle: whichever answer neither
destroys user state nor churns the walk.** The row is kept, the selection is not dropped, and the
rebase dialog counts an unknown tree as dirty (`--autostash` is a no-op on a clean tree, while
omitting it on a dirty one makes git refuse the whole rebase)._

_**Why this needs a walk at all.** The unit tests already cover the rule (`lib/freshStatus.test.ts`),
the no-drop / no-re-walk / row-stays case (`statusStore.test.ts`) and the stale autostash
(`dialogs.test.tsx`). What they cannot cover is the thing that made this worth holding back from the
review fixes: the two `statusStore` callers decide **when the walk restarts** and **when a selection
is dropped**, in a real app, against a real status arriving late. Fixture: `docs/smoke/fixtures/irebase-fixture.sh`
for the conflicting-rebase path — it opens with `rm -rf`, so point the app at another repository
first._

_**The trap that governs every box here: these are all transients.** A state change and its status
refresh are milliseconds apart, so reading after the fact shows the settled state and reads as a
pass whatever happened in between. Arm a `MutationObserver` **before** the action, exactly as group
AF's banner boxes do, and let the observer's log be the evidence._

- [n/a] **Closed 2026-09-26 as a record: no achievable recipe.** **A late status does not take you out of the working-tree row** (§2) — **recipe falsified
      2026-09-11; not walkable as written.** It wants a dirty tree, the working-tree pseudo-row
      selected, and then a conflicting rebase — but git refuses to start a non-interactive rebase
      over a dirty tree (*"error: Please commit or stash them."*, surfaced as an **Operation failed**
      toast; no `rebase-merge/` is created and the reflog does not move), so the precondition and the
      transition cannot both hold. Autostash does not rescue it: it cleans the tree on purpose, so
      the row then leaves for a real reason. Same class of error as AF box 1 — written from the code
      rather than from a repo. What it was reaching for is covered by the "blink out and back" box
      below and by the direct evidence under **What the AG walk showed**. (For whoever rewrites it:
      the selection class is `_selected_`, checked 2026-09-11; group Z's note above names
      `_rowActive_`, which this grid does not use.)
- [n/a] **Closed 2026-09-26 as a record: what it observes cannot decide it.** **No spurious re-walk as the state changes** (§1, §2) — **walked 2026-09-11, partial: this
      observable cannot decide it.** A re-walk was seen (rows 10 → 11, "Loading commits… 9"), but
      HEAD had genuinely moved — the rebase detached it at `c172c6d` — so that re-walk is correct
      behaviour, not churn. A jump proves nothing when the commit set legitimately changed underneath
      it. Deciding it needs a state change that does *not* move HEAD, or an instrumented
      `syncWalkSeed`. The code-level argument is unaffected (`rowShown` returns `filter.workingTree`
      when not fresh, so `show !== filter.workingTree` cannot fire); it is just not what this box
      measures
- [x] **The pseudo-row does not blink out and back** (§2) — walked 2026-09-11 on `c:/tmp/t4/irebase`,
      observer armed before each action. On the rebase the row went `null → present` **once**; on the
      abort, `present → absent` **once**. No bouncing in either direction
- [x] **The counts keep the last known number** (§2, §4) — walked 2026-09-11. Across the rebase the
      toolbar read `Commit [disabled]` → `Commit 1`: never `Commit 0`, and the row never read
      **0 changes**. `Toolbar.tsx:46`'s gate was never seen enabled over a genuinely clean tree
- [x] **Rebase dialog: autostash still follows the tree** (§5) — dirty half walked 2026-09-11: the
      interactive dialog read *"Uncommitted changes will be stashed before the rebase and restored
      after it."*, previewed `git rebase -i --autostash --rebase-merges --end-of-options mid`, and its button read
      *Stash and continue*. **The stale-status half was not walked** — unknown ⇒ dirty needs the
      dialog opened inside the refresh window, which is not hand-reachable; `dialogs.test.tsx` covers
      it. Ticked for the half a walk can reach, and this note is the other half
- [x] **Banners unchanged** (§5) — re-walked 2026-09-11. At the conflict the rebase banner's first
      and only text was *"Rebase in progress — resolve conflicts and stage them, then continue"*; the
      amend wording never appeared, not for a single frame. On Abort both banners went **2 → 0 in one
      transition**, not one at a time

**What the AG walk showed** (2026-09-11, `c:/tmp/t4/irebase`, release build over CDP). The rule was
caught working in both directions, which is better evidence than any of the boxes above. Going in:
at rebase log entry 4 the status scan reported `1 conflicted` while the bar still read `Clean`, with
`wt: null` and `banners: []` — the stale window, treated as *not known yet* rather than as clean.
Coming out: at abort log entry 4 the refs were already on `other`/`Clean` while the status still said
`1 conflicted`; both banners stayed empty and the working-tree row **held** through entries 4–5,
removed once at entry 6. Neither direction flashed a wrong answer.

## AH. Recents: five inline, the rest in a submenu (main §1)
_Shipped 2026-09-13 (`a4856f0`). The Repository menu lists the first five recent repos inline (store
order: pinned first, then most recently opened) and puts the rest under **More recent ▸**, a real
submenu — the kit's first. Walked 2026-09-13 over CDP on a release build with 14 recents._

- [x] **Five plus the chevron** (§1): open the Repository menu → exactly five recent rows, then
      **More recent** with a right chevron, `aria-haspopup="menu"`; the row is absent altogether
      with five or fewer recents
- [x] **Keyboard** (§1): focus **More recent**, `→` opens the panel with its first row focused
      (`aria-expanded="true"`), `↓` moves inside it, `←` closes it and puts the focus back on **More
      recent**, `Enter` opens it again, `Escape` closes only the panel, a second `Escape` the menu
- [x] **Where it sits** (§1): the panel opens beside the parent menu, level with the row (parent's
      right edge = panel's left, same top as the row), as a DOM sibling of the parent menu — never
      inside it, or its rows would join the parent's ↑/↓ cycle
- [x] **Mouse** (§1): hover **More recent** → the panel opens after a beat; move onto another row →
      it closes; click a repo in the panel → it opens and both menus close

## AI. Sidebar folders: always expanded / always collapsed / past N refs (main §2)
_Shipped 2026-09-13 (`d112ab6`, issue #2). Settings → **Sidebar folders** seeds every branch and
tag folder's collapse state on repo open and whenever the setting changes; a manual toggle then wins
for the session. Top-level groups and the per-remote roots are not folders and never collapse.
Walked 2026-09-13 over CDP in `c:/tmp/t4/work` (two `topic/` folders holding one ref each). The manual-toggle
row walked 2026-09-26 over CDP (close-out Phase 1), and again 2026-09-27 on Linux; the group is complete._

- [x] **Always collapsed** (§2): pick it → both `topic` folders read `aria-expanded="false"`; the
      remote roots (`origin`, `mirror`, `nowhere`) and the tag group stay open
- [x] **Collapsed when more than N** (§2): pick it, N = 1 → `topic` (1 ref) re-expands; N = 0 is
      refused (1..999) and the field is disabled under the other two modes
- [x] **Always expanded** (§2): pick it → everything open again; the app store keeps the choice
      (`sidebarFolders`, `sidebarFoldersMax` in `recents.json`) across a restart
- [x] **A manual toggle survives a refresh** (§2, manual): under *Always collapsed* expand `topic`,
      then Fetch → it stays open; a folder that first appears mid-session (create `x/y`) arrives
      collapsed *(Walked 2026-09-26 over CDP on the installed 0.10.12, Fetch of `origin` only;
      `docs/archive/walks/2026-09-26-phase-1-walk.md`. Walked again 2026-09-27 on a Linux debug build of
      `1f5fb67` under WebDriver (Xvfb): the local `topic` stayed `aria-expanded="true"` through Fetch, the
      remote `topic` stayed `"false"`, and `x` arrived `"false"` from the watcher about 0.7 s after
      `git branch x/y`; `docs/archive/walks/2026-09-27-group-ai-aj-linux-walk.md`.)*

## AJ. Toast Retry / Dismiss return the focus (main §3)
_Shipped 2026-09-13 (`2eb883b`). A failed action's toast remembers the control it started from;
Retry re-runs from it and Dismiss puts the focus back on it (or on the open dialog's first field
when that control is gone). Auto-dismiss never moves the focus. Walked 2026-09-13 over CDP in
`c:/tmp/t4/work` with `.git/index.lock` planted. The first walk found the origin detached: every
`DisabledHint`-wrapped button was remounted when an operation disabled it, so nothing was left to
focus — fixed in this commit by keeping the wrapper in the DOM (`display: contents` while idle).
Since 2026-09-15 a click anywhere on the toast dismisses it as well, so the same focus rule covers
the body click; its buttons and a text selection in the detail are excluded. The **Remove from list** half
walked 2026-09-26 over CDP (close-out Phase 1), and again 2026-09-27 on Linux; the group is complete._

- [x] **Dismiss** (§3): plant `index.lock`, click **Unstage all** → *Unstage failed · Index is
      locked* with **Retry**; click × → the focus is on **Unstage all** again, not `<body>`
- [x] **Retry, still locked** (§3): click **Retry** → the toast reappears (one toast, not two), the
      same origin still held
- [x] **Retry, unlocked** (§3): remove the lock, click **Retry** → the files unstage, the toast goes,
      and the focus lands on **Unstage all** — now disabled (nothing left to unstage), so the browser
      drops it to `<body>`; that is the control's own state, not a lost origin
- [x] **In the commit dialog** (§3): repeat Dismiss with the full-window commit dialog open → the
      focus returns inside the dialog, never to the panel behind the scrim
- [x] **A click on the body** (§3): plant `index.lock`, click **Unstage all** → click the toast
      title, then (on a fresh one) its icon, then the padding at its edge → each closes it, and the
      focus is back on **Unstage all**, exactly as × leaves it. The cursor is a pointer over the
      toast and a text caret over the detail
- [x] **The detail stays selectable** (§3): drag across the detail text → the toast stays put and the
      selection is copyable; double-click a word in it → the word selects and the toast is still
      there; click the title, the icon or the padding → it closes
- [x] **The buttons still own their clicks** (§3): **Retry** runs once and closes once, not twice;
      the same for **Pull** on a rejected push and **Remove from list** on a dead recent
      *(2026-09-16: Retry and Pull walked and pass. 2026-09-26: Remove from list walked over CDP on the
      installed 0.10.12, the dead recent seeded into `recents.json` with the app closed (store backed up
      and restored) — one click, one removal, one toast closed, none added;
      `docs/archive/walks/2026-09-26-phase-1-walk.md`. 2026-09-27: walked again on a Linux debug build of
      `1f5fb67` under WebDriver, the dead recent seeded into the harness's own store: the action ran once
      (a counter on its `onClick`), the toast closed, and the store lost exactly that entry.)*

## AK. Files tab: a commit's whole tree, its files' content, a row menu (main §2, §3)
_Shipped 2026-09-13 (three commits, `feat: Read a revision's whole file list…` onward). The file
list's header grows a **Changes | Files** tab strip; Files lists every file of the selected commit
(the *to* commit of a compare), folders collapsed by default, a filter row that flattens to
matches, and shows the selected file's content on the right in a sibling of the diff viewer. Both
tabs get a row menu. Walked 2026-09-13 over CDP in `c:/tmp/t4/work` (315 files at HEAD) on a release
build, pane and diff window. **Not walked: the working-tree side.** The working-tree row renders the
commit panel, not this list, so the index listing the backend serves has no surface yet — where the
tab lives on that row is an open decision (plan §1 status)._

- [x] **The strip and the tree** (§2): select HEAD → **Changes** is selected, **Files** beside it;
      click **Files** → `315 files`, tree mode with every folder collapsed (`deep/one/two`,
      `examples/exclude/schema`, `many`, `src`) and the root files under them with a size each
      (`big.txt 264 kB`), no status letter
- [x] **Content** (§2): click `hunks.txt` → the right side reads `hunks.txt · 30 lines` with one
      line-number column and no sign column; `blob.bin` → *Binary file*; `big.txt` → the first
      `max_lines` lines and the *File truncated at N lines* banner
- [x] **Folders and keyboard** (§2): click `deep/one/two` → `z.txt` appears and selecting it shows
      its content; the folder stays open after a filter round-trip. `↓` moves the selection, `Shift+F10`
      opens the row menu under it, `Escape` returns the focus to the list. `←`/`→` on the tab strip
      switch tabs and move the focus with the selection; each tab keeps its own selected file
- [x] **Filter** (§2): type `MANY/00` → the list flattens (`listbox`, 9 rows, no folders) and the
      tree toggle is disabled with a title saying why; `zzzz` → *No matching files*; clear → the tree
      is back
- [x] **Row menu, commit** (§3): right-click `a.txt` → **Copy path · Open · Save as…** (no Reveal:
      a commit's file has no working-tree path); `twins.txt`, the file HEAD changed, adds **Show in
      Changes** → the Changes tab opens with `twins.txt` selected and its diff up
- [x] **Open** (§3): **Open** on `a.txt` → a temp copy `%TEMP%\t4-git-ui-diff\<blob oid>\a.txt`
      opens in the `.txt` handler (Notepad here); the copy holds the blob
- [x] **Save as…** (§3): the native save dialog titled `Save a.txt` → name a path → the file lands
      there with the blob's bytes. The Win32 helper (`WM_SETTEXT` on the dialog's `Edit`, `BM_CLICK`
      on `&Save`) drives it; `SendKeys` and UI Automation both failed to reach the dialog
      *(2026-12-24: a probe of this dialog on the installed v0.10.29 found the opposite for the name. After
      `WM_SETTEXT` on its name box (four tries) or on that box's combo box (one), the dialog still saved under its
      default name, into the folder it had opened in, in 5 of 5 confirms that followed a write, and no file of the
      name asked for (`docs/archive/walks/2026-12-24-windows-picker-driver-walk.md`, *The Save dialog*). No record
      says on which machine or control this row was driven on 2026-09-13, or how its result was checked, so the two
      are not reconciled; the tick stays. `smoke-picker.ps1` confirms this dialog under its default name only.)*
- [x] **Diff window** (§2): open it → the same strip, Files list, filter and content view inside the
      dialog; switching tabs and picking `b.txt` there is the same store, so closing the dialog leaves
      the pane on Files with `b.txt` selected

## AL. Blame (main §2, §3)
_Shipped 2026-09-13 (two commits, `feat: Blame a file's lines through git blame --porcelain` and
`feat: Show blame in the Files tab's content view`). A **Blame** toggle in the content view's header
adds a per-hunk gutter (short SHA, author, age, age tint) fed by `git blame --porcelain` parsed off
the runner's event stream. Clicking a hunk selects its commit in the grid and the Files tab follows;
the hunk menu has Select in graph, Blame parent (porcelain's `previous`) and Copy SHA. Walked
2026-09-13 over CDP in `c:/tmp/t4/work` (`hunks.txt`: hunks by `958f0c7` and `3e6b9e1`) on a
release build. One finding (last bullet), fixed in `f3587d6`. **Not walked:** uncommitted lines —
the working tree has no Files tab (plan §1's open decision), so the panel's Blame goes to HEAD._

- [x] **The gutter agrees with git** (§2): HEAD → Files → `hunks.txt` → **Blame** → six labels at
      lines 1, 2, 4, 16, 17, 29, exactly `git blame --porcelain HEAD -- hunks.txt`'s hunk starts;
      the rest of each hunk shows the tint bar only; hover reads `<summary> / <author> · <date>`;
      the age steps are 1 (oldest) and 5 (newest)
- [x] **Not an operation** (§2): while blame loads the toolbar's Fetch / Pull / Push stay enabled
      and nothing is `aria-busy` — it is registered for the kill handle only, no op lock
- [x] **Drill-down** (§2): click line 2's gutter (`3e6b9e1`) → the grid selects `zxc`, the Files tab
      keeps `hunks.txt`, blame stays on and reloads at that commit
- [x] **Hunk menu** (§3): right-click line 2 → **Select in graph · Blame parent · Copy SHA**; **Blame
      parent** → the grid moves to `hunks fixture` (`958f0c7`, the `previous` of that hunk) with one
      hunk; on a hunk whose commit is where the file begins the item is disabled with *This commit is
      where the file begins*
- [x] **Keyboard** (§2): Tab into the content → the cursor row (line 1) takes the focus; `↓` moves it;
      `Shift+F10` opens the hunk menu under it; `Escape` closes it
- [x] **Entry points** (§3): Changes tab → right-click `twins.txt` → **Blame** → Files tab, `twins.txt`,
      blame on, HEAD selected. Commit panel → right-click a modified tracked file (`a.txt`) →
      **Blame** → HEAD's `a.txt` with its two hunks; on a staged add (`decoy.txt`) the item is
      disabled with *The file has never been committed*
- [x] **A hunk's commit outside the view** (§2): search `zxc` (one row), blame `hunks.txt` there,
      click a `958f0c7` gutter → *Not in the current view — clear the filter*, selection unchanged.
      **First walk: no toast and the selection vanished** — a shrunken walk kept its stale row tail
      and the reveal found the old row. Fixed in `f3587d6` (rows truncated on a complete page)

## AM. File history: the grid filtered to one path (main §2, §3)
_Shipped 2026-09-13 (two commits, `feat: List one file's history through git log --follow` and
`feat: Filter the grid to one file's history`). **History** on a file row sets a path filter on the
revision grid, shown as a chip beside the search field ("History: <basename> ×", full path in the
title). The walker lists `git log --follow --format=%H --name-status -z` instead of a revwalk and
builds rows from those oids, each carrying the path the file had at that commit, which the details
pane preselects on both tabs. Walked 2026-09-13 over CDP in `c:/tmp/t4/work` and read-only in
`c:/tmp/t4/big-repo-clone` (a real rename) on a release build. One finding (last bullet), fixed in
`5e99ca8`. **Not walked:** the working-tree row under a history filter — it is hidden like under
a text filter even when the file is modified (plan §3's edge case, not kept in this round)._

- [x] **Entry from the Files tab** (§3): HEAD → Files → right-click `hunks.txt` → **Copy path ·
      Open · Save as… · Blame · History** → **History** → two rows (`zxc`, `hunks fixture`), the
      first selected, chip `History: hunks.txt` with the path as its title, the Files tab still on
      `hunks.txt`
- [x] **Preselect on both tabs** (§3): click `hunks fixture` → Files keeps `hunks.txt`; switch to
      Changes → `hunks.txt` is the selected changed file, not the commit's first
- [x] **Composes with the search** (§2): type `fixture` → one row, chip stays; a search that matches
      nothing under the chip → *No matching commits* (the search's own empty state; *No history
      yet* is only for a path with no commits at all — it showed here on the first walk, corrected in
      `d56be8c`); clear the text → the two rows are back
- [x] **Hunk menu** (§3): Blame on, right-click a gutter → **Select in graph · Blame parent ·
      History of this file · Copy SHA**
- [x] **Chip × keeps the selection** (§3): with `zxc` selected, × → the full walk (24 rows), `zxc`
      still selected, no chip
- [x] **Rename follow** (§3, `big-repo-clone`): Files → filter `html-css` → `reviews/old/html-css.md` →
      **History** → four rows across the rename; the oldest (`d153469`) preselects
      `reviews/html-css.md` on both tabs; back to HEAD → `reviews/old/html-css.md`; × → the full
      walk, HEAD still selected
- [x] **Entry from the commit panel** (§3) — walked before Direction B, when the commit panel sat inside the History layout; from the Changes view of today the same click is group BD row 17: append a line to `a.txt`, select the working-tree row →
      right-click the unstaged `a.txt` → **History** → two rows (`feature edit`, `first`), row 0
      selected, chip `History: a.txt`, the details pane preselects `a.txt`; **Commit** clears the
      chip *and* the search and returns to the working-tree row. **First walk: nothing was
      selected** — the working-tree selection kept a stale commit index under the flat walk.
      Fixed in `5e99ca8` (the selection is dropped when a filter flattens the walk)

## AN. Review pass 3 fixes (main §2, §3)
_Walked 2026-09-13 over CDP in `c:/tmp/t4/work` on a release build of `5b024f9`, after the pass-3
fixes (`docs/archive/plans/2026-09-12-consolidated-findings.md`, F1–F18). The store and backend rows are
covered by their tests; these are the ones only a window shows._

- [x] **Blame toggle on a truncated file** (F8): blame on → `big diff` → Files → `big.txt` (note
      *first 20 000 lines*, banner) → the toggle is still enabled and pressed; click → off, and only
      now disabled with *Blame needs the whole file*
- [x] **Shift+Tab leaves the content view** (F9): blame on `hunks.txt` → Tab from **Blame** → the
      cursor row (line 1); `↓` → line 2; Shift+Tab → the region, again → **Open diff window**, again →
      **Blame**. Same code in the diff viewer
- [x] **Submenu inside the window** (F10): Repository → hover **More recent** at a 977px window →
      level with the item; at a 380px window → slid up so its bottom sits 4px above the edge, scrolls
- [x] **List header at the panel minimum** (F11): drag the file list to its minimum → 200px, the
      header's four controls all inside the pane (at the old 180px the Tree toggle was 19px past it)
- [x] **Blamed rows are a listbox** (F13): with blame on the content body is `listbox` "Blame" and
      the mounted rows are `option`s, the cursor row `aria-selected`
- [x] **Re-walk after the fixes**: AL *Drill-down* and *A hunk's commit outside the view*, AM
      *Preselect on both tabs* and *Chip × keeps the selection* pass on `5b024f9`; F16 in a window
      (path + a search that matches nothing → *No matching commits*); the diff viewer's region
      Shift+Tabs out to **Ignore whitespace**; the diff dialog's file list stops at 200px, header inside

## AO. Worktrees (main §2)
_Fixture: `docs/smoke/fixtures/linked-fixture.sh` → open `C:\tmp\t4\linked`. It has four linked
worktrees under `C:\tmp\t4\linked-wt\`: `feature` (dirty), `newbr`, `locked` (on `topic`, reason
"keep for the walk") and `gone` (on `spare`, directory deleted). The sidebar shows the section
only when a repository has more than one worktree, so `work` never shows it.
Walked 2026-09-13 over CDP on a `--no-bundle` release build of `027cb59`; every row below passed,
four were reworded to what the app does (marked ※). The review fixes (`7bdda90`) changed the rows
marked † — re-walked 2026-09-13 on a release build of `7bdda90`; all pass. A second review pass
(`b4245c0`) added the rows marked ‡, walked 2026-09-13 on a release build of `81ee1f1`._

- [x] **The section**: sidebar › **Worktrees (5)** after Stashes; rows `linked` with `main` and
      `current` badges (selected), then `feature`, `gone` (`spare`, `prunable` — the branch comes from its admin HEAD, the directory is gone †), `locked` (`topic`, `locked` — hover
      the badge for the reason), `newbr`; each row's meta is its branch; hover a row → the full path
- [x] **Row click** on `feature` → the grid reveals `feature`'s tip; click on `linked` → nothing
- [x] **Open**: right-click `newbr` → **Open** → the window switches to `C:\tmp\t4\linked-wt\newbr`
      (title `T4 Git UI - newbr`), the section now marks `newbr` as `current`, `linked` keeps `main`;
      Repository › the recents list has `newbr`; **Open** on the current row and on `gone` is disabled
      with the reason in the tooltip. Open `linked` again from the row (or recents) before going on
- [x] **Create worktree here…** on branch row `feature` → disabled, *Already checked out in a
      worktree*; after Prune (below) drops `gone`: right-click `spare` → **Create worktree here…** →
      the Add dialog opens with Branch `spare` preselected, Folder name `linked-spare`, preview
      `git worktree add --end-of-options c:\tmp\t4\linked-spare spare`; Cancel
- [x] **Add worktree (new branch)** †: Repository › **Add worktree…** → Parent folder is
      `c:\tmp\t4`, Branch is empty — every branch is out somewhere (`spare` in the gone `gone`
      included) — with *Every branch is already checked out somewhere — create a new one*, so the
      dialog opens on **Create a new branch**; clear Parent folder → it turns invalid and **Add**
      greys; restore it; New branch `fix`, Start point `HEAD`, Folder name follows: `linked-fix`,
      help *Adds c:\tmp\t4\linked-fix*; preview
      `git worktree add -b fix --end-of-options c:\tmp\t4\linked-fix HEAD`; **Add** → toast
      *Worktree added*, row `linked-fix` on `fix` appears without a refresh
      **Create a new branch** → New branch `fix`, Start point `HEAD`, Folder name follows:
      `linked-fix`, help *Adds C:\tmp\t4\linked-fix*; preview
      `git worktree add -b fix --end-of-options C:\tmp\t4\linked-fix HEAD`; **Add** → toast
      *Worktree added*, row `linked-fix` on `fix` appears without a refresh
- [x] **Add without checkout**: same dialog, untick **Check out the files** → preview gains
      `--no-checkout` right after `add`; Cancel
- [x] **Remove refused, then forced**: right-click `feature` → **Remove…** → text names the path
      and says the branch stays; **Remove** → the dialog comes back with git's reason (`contains
      modified or untracked files`) and the button reads **Force remove**, preview
      `git worktree remove --force …`; **Force remove** → toast, the row is gone, branch `feature`
      still in the Branches section
- [x] **Remove disabled** † on `linked` (*The main working tree stays*), on the current row, and on
      `locked` (*Unlock it first*) — Unlock sits one item above
- [x] **Lock / Unlock**: right-click `newbr` → **Lock…** → Reason `on a USB stick` → preview
      `git worktree lock --reason 'on a USB stick' --end-of-options …` → **Lock** → row gains
      `locked`, tooltip shows the reason, its **Remove…** is now disabled †; right-click → **Unlock**
      → badge gone. `locked` → **Unlock** → gone; **Lock…** with an empty reason → preview without
      `--reason`
- [x] **Prune**: right-click the **Worktrees** header (or Shift+F10 on it) → **Prune** → output
      dock shows `Removing worktrees/gone: gitdir file points to non-existent location`, toast
      *Worktrees pruned*, the `gone` row disappears
- [x] **Branch checked out elsewhere**: Branches › right-click `topic` (out in `locked`) → **Delete…**
      → error toast *Deleting topic failed — Cannot delete branch 'refs/heads/topic' as it is the
      current HEAD of a linked repository*, the branch stays. (The Delete dialog stays open behind the
      toast on a non-`refused` failure — pre-existing, not this batch.)
- [x] **From a linked worktree** ※: **Open** on `newbr` → title `T4 Git UI - newbr`, the section
      still lists `linked` (`main`, no longer `current`) and every sibling, `newbr` is `current`;
      Submodules shows both as `not initialized` (a fresh worktree has the gitlinks, no checkouts);
      status bar `Clean`; **Open** on the `linked` row brings the window back
- [x] **Terminal add**: with `linked` open, add a worktree from a terminal
      (`git -C C:/tmp/t4/linked worktree add -b tmp C:/tmp/t4/linked-wt/tmp`) → the row appears
      within a second (the watcher sees `.git/worktrees`); remove it the same way → the row goes
- [x] **Detached and prunable** ‡: write `spare`'s oid into `.git\worktrees\gone\HEAD` (no `ref:`
      line) → the `gone` row reads `detached` + `prunable`; clicking it (or the branch form of the
      row) still selects the commit in the graph — the branch is resolved through the shared refdb
- [x] **Force that still fails** ‡: **Remove…** on `feature` → refused → before **Force remove**,
      lock it from a terminal (`git worktree lock …/feature`) → **Force remove** → the dialog closes,
      error toast *Removing the worktree failed — fatal: cannot remove a locked working tree, lock
      reason: …*, the row now shows `locked`. (A lock + unlock inside one second from a terminal
      causes one reload and leaves nothing to show.)
- [x] **Broken `.gitmodules`** ‡: make it unparsable (`[submodule "sub"` without the `]`) → on
      the next refs event the Worktrees section is unchanged, the Submodules section is gone, no
      toast (one `WARN` in the log); status still runs. Restore the file → the section is back
      within a second (`81ee1f1`: a `.gitmodules` edit counts as a refs change)

## AP. Submodules (main §2, §4)
_Same fixture. `sub` is checked out one commit behind the recorded pointer with `dirty.txt`
untracked inside it; `sub2` is registered in `.gitmodules` but its checkout was removed
(`git submodule deinit`), its module directory kept — on git ≥ 2.38.1 a **file-path** submodule
that was never cloned cannot be cloned by Update at all (`transport 'file' not allowed`; the clone
runs in a child that reads no config), which is a git default, not an app limit. Real ones use
https / ssh. Walked 2026-09-13 with AO._

- [x] **The section**: sidebar › **Submodules (2)** after Worktrees; `sub` with its recorded
      pointer (`f5fb488`-style short oid) and `sub2` with the same plus a `not initialized` badge;
      hover a row → the source url
- [x] **In the change list**: `sub` sits in Unstaged as **modified**; select it → the diff is one
      hunk, `-Subproject commit <recorded>` / `+Subproject commit <checkout>-dirty`; the Files tab
      shows `sub` as a submodule row (mode `160000`, one-line content)
- [x] **Stage / unstage the pointer** ※: stage `sub` → it appears in Staged (diff: the same two
      lines without `-dirty`) **and stays in Unstaged**, because the checkout is still dirty — git's
      *modified content*; unstage → Staged empties. `dirty.txt` inside `sub` never appears in
      `linked`'s list — it is `sub`'s own change
- [x] **No Discard on it** †: right-click `sub` in Unstaged → **Discard…** is disabled, tooltip
      *A conflict is resolved by keeping a side and a submodule by updating it, not discarded* — the
      same treatment a conflicted row gets; the Delete key does nothing either (no prompt); the diff
      shows no Stage / Discard hunk or line buttons on the `Subproject commit` hunk
- [x] **Discard beside a file** ※: select `sub` together with an edited `a.txt` → right-click →
      **Discard 2 files…** with the tooltip *… not discarded (1 skipped)* — the label counts the
      selection, the tooltip what is skipped, the same as a conflicted row in the group; the native
      *Delete files* prompt → **Discard** → `a.txt` reverts, `sub` stays modified. **Stage 2 files**
      beside it carries *Content changed inside the submodule … (1 skipped)* when `sub` is
      dirty-only
- [x] **Dirty only** † (reached through Update below, which puts the pointer back while
      `dirty.txt` stays): `sub` still shows **modified** with a `content` tag, diff
      `-Subproject commit <same>` / `+Subproject commit <same>-dirty`; right-click → **Stage** is
      disabled, *Content changed inside the submodule — commit there, or Update it*; Enter and
      **Stage all** walk past it — git's *modified content*, which `git add` cannot stage either
- [x] **Update one** ※: right-click `sub` → **Update** → toast *Updated sub*, output dock
      `git submodule update --init --recursive --progress -- sub` / *checked out '6104eaf…'*; the
      pointer is back on the recorded commit — `sub` stays listed only because `dirty.txt` is
      untouched (its diff is now the dirty-only one above)
- [x] **Update all**: right-click the **Submodules** header → **Update all** → toast *Submodules
      updated*, `sub2` is checked out from its kept module directory and its `not initialized`
      badge goes
- [x] **Open**: right-click `sub` → **Open** → title `T4 Git UI - sub`, a detached-HEAD banner at
      `6104eaf` with *Checkout main*, `origin` under Remotes, no Worktrees / Submodules sections;
      Repository › `linked` brings the window back. (**Open** disabled on a `not initialized` row —
      *update it first* — is by the same `disabled`/`title` pair as the worktree rows; not clicked)
- [x] **Pointer staged, checkout dirty** ‡: stage the moved `sub` → Staged has `sub` (the pointer
      move, `+1 −1`, no `content` tag, its **−** live); Unstaged still has `sub` with `content` and
      its own **+** disabled with the dirty-only tooltip; neither row's diff header offers **Open in
      diff tool** (a gitlink is a directory)
- [x] **Mixed skip wording** ‡: with a conflicted `c.txt` (a merge in progress) beside it, **Stage
      all** reads *Conflicted files are staged one by one, once resolved (1 skipped)* while `sub`'s
      pointer is stageable, *Conflicted files and submodules with unmoved pointers are skipped (2
      skipped)* once the pointer is staged, and *Every file here is either conflicted or a
      submodule with an unmoved pointer* (disabled) when those two are all that is left
- [x] **Nested path** ‡: a `vendor/lib` submodule → row `vendor/lib`; **Open** → title
      `T4 Git UI - lib`, recents holds `c:\tmp\t4\linked\vendor\lib` (the repo's separator, not the
      `.gitmodules` slash); Repository › `linked` brings the window back
- [x] **Junction discard** ‡ (main §4): `mklink /J link C:\tmp\t4\linked-src` inside `linked` → one
      untracked row `link` (not its contents); Delete → prompt → **Delete** → the link is gone and
      `linked-src` untouched (`remove_dir` on the reparse point)
- [x] **Ordinary repositories unchanged**: `t4-git-ui` itself at launch → Local / Remotes / Tags /
      Stashes only, no Worktrees or Submodules section; its change list as before. E/F/G core
      re-walked on `work` 2026-09-13 (`81ee1f1`): tree toggle + folder collapse, folder / row
      **+** and **−**, the unstaged and staged row menus, **Discard hunk** and a two-line **Delete**
      through the native prompt (the CRLF file keeps every CR), staged side offers only
      **Unstage hunk** — all as before
- [x] **Big submodule** ‡: a 15k-file initialized submodule with a moved pointer and a dirty file
      (`c:\tmp\t4\perf`) → status ≈30 ms warm, the linked read ≈6 ms; nothing near the 250 ms
      `slow status` line
- [x] **Nested Update** ‡: right-click `vendor/lib` → **Update** → toast *Updated vendor/lib*, dock
      `git submodule update --init --recursive --progress -- vendor/lib`
- [x] **UNC and long paths** ‡ (AO Add): Parent folder `\\localhost\c$\tmp\t4` → preview and
      **Add** work, the row's tooltip is `//localhost/c$/tmp/t4/linked-clash`, **Open** on it lands
      there with the row `current` (the id normalizes the share too), **Remove…** from `linked`
      drops it; a 306-character parent → git's own *fatal: could not create leading directories*
      as a toast, the dialog closes, nothing added
- [x] **`--separate-git-dir` main** ‡: open the linked worktree of a repo whose `.git` is a
      `gitdir:` file → no Worktrees section (the main cannot be derived from the common dir, so it
      is skipped and the list is one row), no toast
- [x] **Stale recent** ‡: Repository › a removed worktree still in More recent → toast *Couldn't
      open repository — not a git repository: …*, the window stays where it was
- [x] **Linux gates** ‡: the whole batch under WSL Ubuntu — fmt, clippy `-D warnings`, cargo
      (154 in git-core, the unix-only stage tests included), tsc, vitest 753 — all green; the
      WebKitGTK build links. Not walked in the Linux app: the WSLg window sat behind the live
      desktop and the driver sends input to whatever is focused (see `smoke-cdp.md`)

## AQ. Bisect (main §2, §5)
_Fixture: `c:/tmp/t4/irebase` (`docs/smoke/fixtures/irebase-fixture.sh`) — `main` at `add e`, with
`base — add a — add b — merge side — fixup! add b — add d (branch mid) — add e` behind it. Walked
2026-09-14 over CDP on a release build of `653e90b`; all rows pass (the terminal mark landed as the
final `bad`, so the chip moved to HEAD and the banner followed)._

- [x] **Mark bad from a row starts it**: right-click `add e` → **Bisect: mark bad** → the banner
      reads *Bisecting — mark a good commit to begin* with only **Reset**; `add e`'s row carries a
      `bad` chip (Bug icon)
- [x] **Mark good moves HEAD**: right-click `add a` → **Bisect: mark good** → `add a` carries a
      `good` chip, HEAD moves to git's own midpoint and the banner reads *Bisecting — testing
      `<oid7>` · 1 good · 1 bad* with **Good** / **Bad** / **Skip** / **Reset**
- [x] **Banner buttons act on HEAD**: click **Good** (or **Bad**, or **Skip**) on the banner → the
      commit HEAD was sitting on gets the matching chip, HEAD moves again, the banner's counts and
      testing oid follow
- [x] **Detached banner is suppressed**: throughout the bisect, no *Detached HEAD at …* banner shows
      even though HEAD is detached at each step
- [x] **Reset returns to the branch**: click **Reset** on the banner → the banner is gone, HEAD is
      back on `main`, every `good` / `bad` / `skip` chip is gone
- [x] **Good-first ordering**: start again by right-clicking `add a` → **Bisect: mark good** first →
      the banner reads *Bisecting — mark a bad commit to begin* with only **Reset**
- [x] **A terminal mark is picked up**: with a bisect running, `git bisect good` (or `bad`) from a
      shell in `irebase` → the watcher (or F5) shows the new chip and the banner's counts without
      restarting the app

## AR. GPG signing (main §1, §3, §6)
_Walk with `gpg.format=ssh` on `c:/tmp/t4/irebase` (or any repo). The walker's own `~/.gitconfig`
must be restored afterwards — dump it first if it exists. A `HOME` override does not isolate it:
libgit2 resolves the Windows profile folder itself, so the app writes the real file (learned
2026-09-14). Walked 2026-09-14 over CDP on `653e90b` with the user's OK to back up and restore the
real file (restored byte-exact afterwards); all rows pass. The commits carried a `gpgsig` header, the
tag a `BEGIN SSH SIGNATURE` block. Row 8 was walked by moving the file aside: the Settings section
kept showing the values it had loaded, and the save created a file holding only the new key._

- [x] **Settings shows the current global values**: Settings (toolbar gear) → **Signing** → Format
      reads whatever `git config --global gpg.format` is (`OpenPGP (gpg)` when unset), Signing key
      and Program are empty unless already set, **Sign commits** / **Sign annotated tags** reflect
      `commit.gpgsign` / `tag.gpgsign`
- [x] **Set format, key, gpgsign**: Format → **SSH** → the Program field's label switches to
      `gpg.ssh.program`; Signing key → a path to an SSH public key → blur or Enter saves it;
      **Sign commits** ticked → all three land in `git config --global --get gpg.format` /
      `user.signingkey` / `commit.gpgsign`
- [x] **Commit signed, "as configured"**: in `irebase`, commit a change with the Commit panel's
      **Sign: as configured** Select left as is → the details pane's `signed` chip shows, tooltip
      *This commit carries a signature (not verified)*
- [x] **Don't sign this commit**: Select → **Don't sign this commit** → Commit → no `signed` chip;
      the output dock's commit line ends in `--no-gpg-sign`
- [x] **Sign this commit with gpgsign off**: Settings → untick **Sign commits** → back in the panel,
      Select → **Sign this commit** → Commit → the dock line carries `-S`
- [x] **Annotated tag while gpgsign is on**: with **Sign annotated tags** ticked, create an annotated
      tag → the dock line reads `git tag -a -F <message file> --end-of-options <name> <target>`
- [x] **Clearing a field unsets it**: Settings → clear Signing key → blur → `git config --global
      --get user.signingkey` fails (the key is gone), the field shows the `Not set` placeholder
- [x] **A missing `~/.gitconfig` is created**: with no `~/.gitconfig` on disk, set any signing value
      from Settings → the file exists afterwards with that value in it

## AS. Repository tabs, windows, drag and drop (main §1, §6)
_Any two or three repositories from recents (`big-repo`, `c:/tmp/t4/linked`, `c:/tmp/t4/irebase`).
The layout lives in `%APPDATA%\dev.topher.t4gitui\layout.json`. Walked 2026-09-14 over CDP on a
release build of `37ce413`; the two rows marked ⌂ need a real pointer and an uncovered second window
(a maximized browser over the app makes the hit test answer "not ours", which is correct) — walked
2026-09-14 on `653e90b` with a user32 `SetCursorPos` / `mouse_event` drag (`drag.ps1` in the session
scratchpad), the second window moved beside the first with `SetWindowPos`; both pass. The second
review pass (`e2a4247`) was re-checked in the app 2026-09-14: Ctrl+W and Ctrl+Shift+N refused while
a commit runs (a `pre-commit` hook that sleeps), a `tab-spawn-failed` event reopens its tabs one
after another and toasts the one that is not a repository, a whitespace preference flipped in one
window's Settings reaches the other window's diff, marking a commit bad while a cherry-pick is in
progress starts the bisect, and a stash preview survives a branch added from a shell (the walk
restarts, the preview stays)._

- [x] **A second open is a tab**: Repository › a recent → a tab strip appears above the toolbar with
      both names, the new one active, title `T4 Git UI - <new>`; with one tab the strip is hidden
- [x] **Switching restores the state**: select a commit, type a commit message, switch tabs and back →
      selection and draft are as left; Ctrl+Tab / Ctrl+Shift+Tab cycle, Ctrl+1..9 jump
- [x] **Stale dot**: touch a file in the background tab's repository from a shell → a dot
      (`Changed`) on its tab; activate it → the dot goes and the change list shows the file
- [x] **Move to new window**: tab menu › **Move to new window** (Ctrl+Shift+N) → a second window
      with that tab alone and its own title; the source loses the tab
- [x] **Already open elsewhere**: open the moved repository from the first window's recents → the
      other window comes forward, no tab is added, no toast
- [x] **Last tab closes a secondary window**: Ctrl+W on the second window's only tab → the window
      closes; on the main window it goes back to the start screen
- [x] **Reorder by drag**: with two tabs, press a tab and drag it sideways along the strip → the
      order follows the pointer, the dragged tab fades; release → the order stays, the active tab
      is unchanged
- [x] **Tear off**: drag a tab down out of the strip → the tab's slot empties and a ghost chip with
      its name follows the cursor; release anywhere that is not another T4 Git UI window → a new window
      opens at the cursor with that tab; a window's only tab cannot be torn off (nothing happens)
- [x] **Drop on another window** ⌂: drag a tab from one window onto the strip of another → a caret in
      the target strip marks the slot (the strip appears there even with one tab); release → the
      target adopts the tab at the caret, comes forward, and the source loses it — no re-open, the
      repository was never closed
- [x] **Escape cancels** ⌂: mid-drag press Escape → the ghost goes, the tab returns to where it was,
      the other window's caret goes
- [x] **The repository name is a drag handle** ⌂: with one tab (strip hidden) press the toolbar's
      repository button and drag → once the cursor leaves the button (24 px of slack) a ghost
      follows it, the menu does not open; release on another window → it adopts the tab and this
      window goes to the start screen (a secondary window closes); release anywhere else → nothing,
      the only tab is never torn off, and Enter on the still-focused button opens the menu; a plain
      click or a slip of a few pixels still opens the menu. Walked 2026-09-14 on `46707b2`, re-walked
      on `e2a4247` (slip, drop on nothing + Enter, adoption) with the real-pointer script
- [x] **Quit keeps every window**: two windows → Repository › **Quit** (Ctrl+Q) → both close;
      `layout.json` lists both with their tabs; relaunch → both come back, tabs and active tab as
      left. Closing windows one at a time keeps each in the file for four seconds — see group AZ
- [x] **Layout on every change**: after each open / close / move, `layout.json` matches what is open
      — a closed window stays listed for four seconds first (group AZ 3)

## AT. Stash preview and browser, sidebar headers, folder rows (main §2, §4)
_`c:/tmp/t4/irebase` or any repo with stashes — `git stash` a dirty tree first if it has none. Walked
2026-09-14 over CDP on `653e90b` (irebase for the stash rows, big-repo for the sidebar rows); the
native confirms were answered with a SendKeys Enter on the `#32770` dialog. All rows pass. Observed:
with the last stash gone the browser's file list and diff show the grid's selected commit rather than
going blank — harmless, noted._

- [x] **Click a stash row → preview**: Sidebar › **Stashes** → click a stash row → the commit panel
      is replaced by the stash's `StashDetails`: Apply · Pop · Drop… · **Open browser**, Kv rows
      **On** (the branch it was made on) / **Date**, and the file list is the stash's changes with
      an untracked file shown "included, listed as added"
- [x] **Diff and Untracked wording**: click a file in the list → its diff renders; hover or read the
      Untracked row's text — it reads the "included, listed as added" wording, not a plain modified
- [x] **Apply / Pop / Drop from the preview**: **Apply** → the stash's changes land in the working
      tree, the stash list is unchanged; **Pop** on another stash → changes land and the row is gone
      from the list; **Drop…** → confirm → the row is gone, no changes applied
- [x] **Open browser**: **Open browser** on the preview (or the sidebar's **Manage stashes** icon
      button in the Stashes header, or Toolbar › **Manage stashes…**, or `Ctrl+Shift+S`) → the
      `StashesDialog` lists every stash, an inline push form at the top, and Apply / Pop / Drop on
      each row
- [x] **Clear all**: in the browser, **Clear all** → the confirm text names the stash count → confirm
      → every stash is gone, `git stash list` is empty
- [x] **Sections default state**: on a fresh launch (or a repo opened for the first time), **Stashes**
      is collapsed while **Worktrees** and **Submodules** are open
- [x] **Sticky headers**: with enough branches to scroll the sidebar, scroll the **Local** /
      **Remotes** section → its header stays pinned at the top of the panel while the branch rows
      scroll under it
- [x] **Folder rows look like folders**: in the sidebar (a branch with `/` in its name) and in the
      commit panel's tree view / Files tab (a nested path) alike, the folder row shows the folder
      icon, bold text and the `--folder-fg` colour, distinct from a leaf row

## AU. Direction B: views, rail, adaptive toolbar, palette (spec docs/archive/plans/2026-09-14-direction-b-spec.md)

Fixture: `c:/tmp/t4/irebase` with a dirty tree (touch two files, stage one), window 1280 × 800.

Walked 2026-09-14 over CDP on a local release build of `1cc7691` — see
`docs/archive/walks/2026-09-14-group-au-walk.md`. Its two findings (3: the row's double-click; 9: the
toolbar overflows with the badge) were fixed and 3 + 9 re-walked the same day.

1. - [x] The toolbar shows `History | Changes 2` where Commit was; History is pressed. Click Changes → `Changes on <branch> · 1 unstaged · 1 staged` over the commit panel; the search box and branch filter are gone from the toolbar; the sidebar is unchanged; `Stash…` sits beside the counts and the × at the bar's right returns to History.
2. - [x] Click a branch in the sidebar while in Changes → still Changes. Alt+1 → History with that branch's commit selected and scrolled into view.
3. - [x] The working-tree row reads `Working tree · 2 changes … Open changes →` (hint muted, lit when selected; no hover needed). Click the row → Changes (after the double-click interval). Alt+1, click the (still selected) row again → Changes. Alt+1, ArrowUp / Home onto the row → still History (details: `No commit selected`); Enter → Changes. Double-click it → the commit dialog over History; Esc → still History, focus back on the grid.
4. - [x] `git stash` in a terminal → Changes shows `Working tree clean` beside the message column; Stash… is disabled with `Nothing to stash`; Amend still works.
5. - [x] Resize to 1000 wide: Fetch / Pull / Push / Branch / Stash are icons with their counts, the repo name stays; the sidebar is a 36px rail with counts; the details pane is details-over-files | diff. Click the Local rail button → flyout with the tree; double-click a branch → checkout, the flyout stays; Esc → closed. *(The rail is `< 1000`: at exactly 1000 the sidebar is still full; walked at 990.)*
6. - [x] Resize to 720 wide: the switch is icons only; search is an icon → popover with the box and the
      filter (type → the grid filters; Esc closes); `⋯` holds Branch ▸, Stash…, Refresh, Switch to …
      theme, Settings, Command palette; the details pane is files | diff with `> <subject> <sha>` on
      top — click it → details expand over the list; Changes is files-over-message | diff. At 700 × 500
      nothing wraps or clips. *(The 700 × 500 floor itself is a drag check — `MoveWindow` bypasses it.)*
      *(Close-out Phase 4 Stage B, row 24: Changes at 720 × 540 now folds the commit options behind "⋯"
      — walked separately as BM 11, not covered by this tick.)*
7. - [x] Ctrl+Shift+` at 1280 → rail; again → full. The toolbar's leftmost button does the same and never moves — pressed while the sidebar shows, unpressed on the rail; it is the only collapse/expand control (none in the sidebar, none in the rail). Resize past 1000 either way → the override holds; a new window starts from the width again.
8. - [x] Ctrl+K from the grid, from the commit summary field, from the dock prompt → the palette. `st` → Stash rows first; ↓ ↵ → the dialog opens, the palette closes; Ctrl+K again → that command under Recent; Ctrl+K again → closed. `origin/` → Go to branch rows; ↵ while in Changes → still Changes, Alt+1 → the row is selected and visible. Start a fetch (Ctrl+F5) → Ctrl+K → Push… greyed with `Operation in progress`. Click outside → closed.
9. - [x] Update badge present (Settings › Updates against a newer release, or fake it): at 1280 the repo name does not wrap; the search box narrows instead. *(Walked with a same-size stand-in element: search 240 → 192, Settings stays inside the window.)*
10. - [x] Dark theme: switch, rail, flyout, palette, changes bar, search popover, collapsed details header all use the tokens — no light patches.

## AV. Changes bar close, sidebar echoes the selected commit, stash surfaces show the working tree (0.10.x fixes)

Fixture: `c:/tmp/t4/irebase` in its resting state (`a.txt` edited, `dirty.txt` staged) plus an
untracked `new.txt`; `origin` added for the `origin/main` row; window 1280 × 800.

Walked 2026-09-15 over CDP on a local release build — see
`docs/archive/walks/2026-09-15-group-av-walk.md`. Its one finding (5: popping the last stash left
nothing selected) was fixed and re-walked the same day.

1. - [x] Changes view: the bar reads `Changes on <branch> · 1 unstaged · 1 staged`, `Stash…` right beside the counts, and the × alone at the bar's right edge (tooltip `Close (Alt+1)`) — no History button. Click × → History with the grid visible. At 700 wide both are still in the bar, the × at the edge; a long branch name truncates with an ellipsis before the buttons move.
2. - [x] Click `main`'s commit in the grid → the sidebar tints the `main` row and the `origin/main` row (unfocused tint while the grid holds focus; the check on `main` is unchanged, and it is the only mark of the checkout). Click another commit → both cleared; click the working-tree row → cleared. Click the tinted `main` row itself → the tint turns to the focused colour.
3. - [x] Create `feature/x` on the selected commit (Ctrl+B), set Settings › Sidebar to always collapsed → with that commit selected the `feature` folder row is tinted; open the folder → the folder loses it and `feature/x` carries it. Tag the commit → the tag row is tinted too. Delete the branch and the tag afterwards.
4. - [x] Repository › Stash changes… → under the checkboxes a `Files to stash` list: `M a.txt`, `dirty.txt` with its staged glyph, `U new.txt`; the button reads `Stash 3 files`. Untick `Include untracked files` → `new.txt` gone, `Stash 2 files`; tick it back. Stash → the sidebar shows the new stash. Pop it (sidebar row menu) to restore the fixture. On a clean tree the dialog says `Nothing to stash` and the button is `Stash`, disabled.
5. - [x] Ctrl+Shift+S with the changes present → the browser opens on `Working tree · 3 changes` (first row, italic); above the list the push form with the mono preview and a full-width `Stash 3 files`; the middle panel is the Changes view's Unstaged / Staged lists with `a.txt` / `new.txt` and `dirty.txt`, the diff of the focused file at the right with its hunk actions. Stage `a.txt` from here → the status bar count follows. Click a stash → Apply / Pop / Drop… / Clear all… and that stash's files; ArrowUp on the list → back on the working tree. Stash from the form → the new stash is selected and the working-tree row reads `No changes`. Reopen on the clean tree → it opens on stash@{0}; click the Working tree row → `Stash` disabled with `No changes`, empty lists. Pop the stash and unstage `a.txt` afterwards. *(Walked with the push landing on the new entry and its Pop landing back on the working tree; the clean-tree open is a unit test.)*
6. - [x] Dark theme: the ×, the sidebar tints, the files-to-stash list border and muted line, the working-tree row all read the tokens.

## AW. The viewport keeps its place across a tab switch, a view switch and a pull (0.10.x fixes)

Fixture: a repository with **more than 500 commits** — the walk used `c:/tmp/t4/big-repo-clone`
(10 956) — plus a second tab on any other repository, one of them dirty. Window 1280 x 800, so the
grid scroller is about 13 rows of 26px. New commits arrive from a terminal, not from the app:
`git -C <repo> commit --allow-empty -m probe`, undone with `git reset --hard HEAD~1`.

Read the scroll position and the top row together — the position alone cannot tell a viewport that
was restored from one that never moved.

Walked 2026-09-16 over CDP on a local release build — see
`docs/archive/walks/2026-09-16-viewport-anchor-walk.md`, which also records the first version's
defect (anchoring in one pass never fires, because a restarted walk's first page comes back short).

1. - [x] Scroll to row 100 → switch to the other tab → back: the same `scrollTop` and the same commit on top. The tab left behind keeps its own position too, however far apart the two are.
2. - [x] Sitting at row 100, commit from a terminal → the viewport moves down exactly one row (`scrollTop` + one row height) and the **same commit** stays on top. `git reset --hard HEAD~1` → it moves back up by one, same commit.
3. - [x] Sitting at the very top (`scrollTop` 0) when a commit arrives → the view stays at 0 and the new commit comes into view; the selected commit is still the one that was selected, one row lower.
4. - [x] Scroll past the **first page** — row 600 or beyond, which no loaded page covers after a restart — and commit from a terminal: the same one-row move, the same commit on top. (This is the path that goes to `find_log_row` on the backend rather than to the loaded rows.)
5. - [x] Scroll deep, switch to the other tab, commit in the **background** tab's repository, switch back: the tab comes back on the commit it was on, not on the row number it was on.
6. - [x] Scroll deep → **Changes** (the grid unmounts) → **History**: back on the same row. Alt+1 / the bar's × take the same path.
7. - [x] On a dirty repository sitting on the working-tree row, switch tabs and back: the row is in view again, not scrolled one row past it.
8. - [x] Refresh (F5) with nothing changed, from any scroll position: nothing moves.
9. - [n/a] **Closed 2026-09-26 as a record: not drivable, unit-tested.** A reader who scrolls **during** the restart keeps their own scroll: not drivable here (the window between the walk restarting and completing is ~90 ms, and the watcher's own delay jitters more than that). Covered by `repoStore.test.ts` "does not scroll under a reader who moved while the restarted walk's first page loaded". What the walk did see: a scroll landing just *before* the restart re-anchors on the row the reader moved to, which is the same rule.

## AX. Settings in three tabs (main §6; group J's controls moved)

Fixture: any repository — the walk used `c:/tmp/t4/irebase`. `Diff & merge › Diff tool` needs a tool
configured for its Command field to exist, which bullet 5 types into. Most of this is read out of
the DOM rather than eyeballed: for a tab strip the questions are which panel is visible, which
controls are reachable and what the computed tokens are.

Walked 2026-09-17 over CDP on a local release build — see
`docs/archive/walks/2026-09-17-settings-tabs-walk.md`. Two of its findings were fixed *after* that
build, so bullets 6 and 7 are the ones its binary could not show.

Bullets 6 and 7 were walked on 2026-09-17 against a later build — see
`docs/archive/walks/2026-09-17-autoclose-walk.md`, which also re-read bullet 1's heading list
(`Theme · Sidebar · Changes · Updates`). Bullet 4's focusable counts were edited after the first walk
and are still **not** re-measured; group AY bullet 10 is what exercises the new `Changes` section.

1. - [x] The gear opens on **General** — Theme · Sidebar · Changes · Updates — with `aria-selected` on General alone, only it a tab stop, and the other two panels carrying `hidden`. The row sits under the title, **outside** the body that scrolls, pad `6px 16px` over a 1px `--border` hairline.
2. - [x] **Git** holds Git executable · Signing; **Diff & merge** holds Diff · Diff tool · Merge tool. Exactly one panel is visible at a time. Signing still fills in — its read happens once, when the dialog opens, not when its tab is first shown.
3. - [x] ←/→ move the selection **and** the focus, wrapping both ways: General → Git → Diff & merge → General, and ArrowLeft back again.
4. - [x] Tab from the last control of the open panel wraps to the title bar's Close and never lands on a control inside a hidden panel. (34 controls match the dialog's focusable selector; 11 are reachable on General, 14 on Git, 19 on Diff & merge — the counts were 33 / 10 before the Changes checkbox, whose input is `opacity: 0` rather than `hidden` and so is focusable.)
5. - [x] Type into `Diff & merge › Diff tool › Command` without pressing Apply, switch to General and back: the draft is still there. The inactive panels are hidden, not unmounted, so the field stays in the DOM inside `[hidden]` — which is what makes losing the draft impossible.
6. - [x] Start a real update download: the whole tab row goes disabled along with Close, and the progress bar stays on screen with them. Also covered by `SettingsDialog.test.tsx` "a running download locks the tab row" and `updateStore.test.ts` "a progress subscription that never attaches unsticks the UI too". Walked 2026-09-25 on a local build versioned 0.10.10, with the published 0.10.11 downloading through `throttle-proxy.mjs` at 100 KB/s:
   - At *Downloading… 1%* all three tabs and both Close buttons (the title bar's and the footer's) were disabled, with the progress bar showing.
   - The proxy was then killed: *the download was interrupted — try again (…)*, the tabs and Close enabled again, and the bar gone.
7. - [x] Hover the **selected** tab: it keeps its `--bg-active` tint instead of dropping to the weaker `--bg-hover` one, and a disabled tab does not light up at all. Same check on the Changes | Files pair and on an open `SidebarRail` section — all three share the idiom. (Measured as computed `background-color` under a real `mouseMoved`: the
   selected tab holds `--bg-active` at .09 while hovered, an unselected one drops to `--bg-hover` at .05,
   and an unhovered one is transparent — at each of the three places. No tab goes disabled without a
   running download, so that half was read with `disabled` forced on: transparent, muted, opacity .45.)
8. - [x] Light and dark: the selected pill, the unselected labels and the hairline all read their tokens. Light gives the pill `--bg-active` at 9% under near-black text on the elevated dialog, about 8:1. Switch themes through Settings' own Appearance select — flipping `data-theme` by hand does not re-resolve the tokens the pill reads.
9. - [x] The dialog **grows with the tab** (546 → 608 → 812 px at a 929px-tall window) and Diff & merge scrolls on its own. Intended, not a defect: the tabs group related settings, they do not promise one height.
10. - [x] `Ctrl+,` opens Settings from the start screen and from the repo window — from a text field too (a commit message, the dock prompt), since the chord types nothing. Pressed again with Settings already open it does nothing rather than stacking a second one. On macOS the same key is ⌘+,.

## AY. The Changes view closes itself after a commit that empties the tree

Walked 2026-09-17 over CDP on a local release build — see
`docs/archive/walks/2026-09-17-autoclose-walk.md`. Bullets 8 and 9 were **corrected by the walk**; the
rest passed as written.

Fixture: any repository — the walk used `c:/tmp/t4/irebase`. The setting is
Settings › General › Changes ("Close the Changes view after a commit that leaves nothing to
commit"), on by default. The assertion in every bullet is which view the window is on
afterwards: the toolbar `ViewSwitch` says so, and so does whether `ChangesBar` is on screen.

1. - [x] Dirty two tracked files. Alt+2, stage both, commit → the view goes back to **History** by itself, with the commit at the top of the grid and no working-tree row.
2. - [x] Dirty two, stage **one**, commit → **stays** in Changes, the other file still listed. Partly done is not done.
3. - [x] One **untracked** file only: stage it, commit → closes. Untracked files count as something left to commit, so emptying them is emptying the tree.
4. - [x] From the Changes **empty state** on an already-clean tree, amend the last commit → **stays**. Nothing was emptied, and that empty state is the surface the amend was started from.
5. - [x] Commit from the **commit dialog** (the commit panel's *Open commit window*, or `Commit…` in the repository menu and the palette — there is no toolbar button) with Changes open behind it → the dialog closes and the view behind it is History. From **History**, the same commit moves nothing.
6. - [x] **Commit & Push** from the inline panel with the last change staged → the view closes, the Push dialog still opens over History, and closing Push leaves the focus somewhere sane rather than throwing a console error (the panel that owned the button is gone by then). Walked: focus lands on `<body>`, with nothing on the console — the same place the bar's × and Alt+1 already leave it.
7. - [x] Mid-merge with every conflict resolved and staged, commit the merge → closes. The merge is concluded by then, so the state is clean when the answer is read; the state banner sits above the view switch, so nothing is hidden either way.
8. - [x] A **paused interactive rebase** whose stop leaves the tree empty: commit from the panel its banner points at ("amend or add commits in the commit panel, then Continue") → **stays**. An unfinished operation still owes a commit, so the pane it is made from must not close under the user. A cherry-pick or revert stopped on a conflict is **not** the same: resolving and committing *finishes*
   it (git clears `CHERRY_PICK_HEAD`, and `Repository::state()` reads clean from that moment), so nothing
   is owed and the view closes like the merge in bullet 7 — walked, and correct. What keeps the pane open
   is an operation still unfinished after the commit, which is what a rebase `edit` stop is.
9. - [x] **Discard** the last change instead of committing it, and `git stash` the last change from a terminal → **stays** open both times. The trigger is a commit, not "the tree went clean". Discard's confirmation is a native `ask()` modal, invisible to the DOM and to CDP — see `smoke-cdp.md` for how to answer one, and note that a walk which leaves it unanswered looks exactly like a Discard that does nothing.
10. - [x] Uncheck the setting, commit the last change → stays in Changes on the empty state. Restart the app → still unchecked. Re-check it, and leave it checked.
11. - [x] On `c:/tmp/t4/big-repo-clone` (3004 files, a slow status scan) commit the last change and note whether it closes. A status fetch overtaken by the watcher's own refresh is dropped by `fetchStatus`'s seq guard, and the answer then reads the pre-commit tree and keeps the view open — accepted, and this is the one place it could show. Walked: it **closed**, so the race did not show here.

## AZ. Review fixes after 0.10.1: staging, the index lock, window restore, the grid's row, clipped menu names

Fixtures: 1, 4 — any repository; 2 — one with ~1800 modified files; 3 — two or three windows with a tab each; 5 — a few
hundred commits; 6 — a branch name longer than the row menu's 280 px; 7 — a tracked `gen.log` under `*.log`, conflicted
by a merge, twice; 8 — an untracked file, listed. The layout lives in `%APPDATA%\dev.topher.t4gitui\layout.json`
(Linux `~/.local/share/dev.topher.t4gitui/`, macOS `~/Library/Application Support/dev.topher.t4gitui/`); the stage
timing is the `stage_paths` line in the log. A local build shares that folder with the installed app: close the
installed one and copy the folder's files aside first, copy them back after (`smoke-cdp.md` › A local build).

_Walked 2026-09-19 over CDP on a local release build (`tauri build --no-bundle`) with the installed app closed:
windows closed with a real `WM_CLOSE`, `layout.json` seeded per row, 3b / 3h / 3i relaunched to see what comes back.
Fixture `c:/tmp/t4/az` — 200-odd commits, a branch name past 280 px, the `.gitignore` of 1. All rows pass. One
finding, in 6, fixed and re-walked the same day: a two-half item wrapped its name inside its own half, six lines
tall; focused from the keyboard the label now flows as one sentence. Not walked: a grid mount whose stored row is
past the row count (5) — not reachable by hand. 3l and the Unstage half of 4 came out of a review of these
commits the same day; they and the whole of 3 were walked again on the build that has them. 3m, 7, 8 and the
bottom-edge / light-theme half of 6 were added and walked after that, 3m with a CDP drag of the repo-name handle, 7's
native confirm answered with an Enter on the `#32770` dialog; the bottom edge was a second finding — the wrapped
**Delete** row lost its last line below the window — fixed (the menu re-fits when its size changes) and re-walked.
Nothing is open as of 2026-10-06: 11's Linux line was re-walked and ticked 2026-10-06
(`docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`); its macOS line was walked 2026-10-04
(`docs/archive/walks/2026-10-04-phase-5-macos-walk.md`); 10 was walked 2026-09-24, and 9 is `[n/a]` (unit-tested
only). The record is `docs/archive/walks/2026-09-19-group-az-walk.md`._

1. - [x] **A negated ignore rule stages**: `.gitignore` with `*.log` and `!keep.log`; create `keep.log` and `debug.log` → only `keep.log` is listed, and staging it works. The check is libgit2's, so this holds on git 2.24–2.26 too.
2. - [x] **Stage all is no slower**: stage ~1800 modified files → the `stage_paths` log line is no higher than on 0.10.7. One `git` spawn per stage now, none for the ignore check. Measured on a scratch repo, three runs each: 1800 modified files 0.57 s (0.10.7: 0.60 s); 1861 untracked files under 61 nested `.gitignore` 0.62 s (0.10.7: 0.48 s) — libgit2 reads the ignore files per path, the price of 1.
3. **A closed window keeps its place for four seconds.** The rule: `layout.json` is the open windows that
   have a tab, plus the windows closed in the last four seconds — a chain, where the four seconds is the
   gap allowed between two closes, not the time a close-all may take. The chain only runs out while some
   open window has a tab, and a window that closes with no tab left is no part of it. A, B, C are windows with a tab each; tick a row when both columns hold. The
   table is shared with the sibling app (`docs/plans/session-review-fixes.md`, Task 3), rows 3e–3g
   being where the two designs were compared.

   | | Sequence | `layout.json` | Next launch |
   |---|---|---|---|
   | 3a [x] | Close B, leave the app alone | A + B at once; A only after 4 s, with no click in between | A |
   | 3b [x] | Close B, then A under 4 s later (a quit by hand) | A + B | A + B |
   | 3c [x] | Close C, B, A, each under 4 s after the one before — more than 4 s in all | A + B + C | all three |
   | 3d [x] | Close B, wait past 4 s, close A | A | A |
   | 3e [x] | Close B, change a tab in A under 4 s later | A (new tabs) + B until the 4 s are up, then A | — |
   | 3f [x] | Close B, close a tab in A, close A, all inside 4 s | A (without that tab) + B | A without that tab, + B |
   | 3g [x] | Close B, open a new window C under 4 s later | A + C + B until the 4 s are up, then A + C | — |
   | 3h [x] | Wait until `layout.restoring` is gone, close B, then kill the process inside the 4 s | A + B | A + B |
   | 3i [x] | Main on the start screen (no tab), B with a tab: close B, wait past 4 s, close main | B, however long the wait | B's tabs, in main |
   | 3j [x] | As 3i, but open a repository in main after the 4 s | main only | main |
   | 3k [x] | Quit (Ctrl+Q) with A and B open | A + B | A + B, as before |
   | 3l [x] | Close B, then under 4 s later close C's last tab, so C closes itself with no tab | A + B until B's own 4 s are up, then A — C's close does not restart the clock | — |
   | 3m [x] | Drag B's only tab (its repo-name handle) onto A's tab strip | A with that tab, the repository listed once — at once and after the 4 s; B is gone | — |

   **Re-walked 2026-10-06** on `cc6d58f`: Linux (openbox) and Windows re-walked 3a, 3b, 3c, 3d, 3f, 3h, 3i, 3k — all
   pass. `docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`.

4. - [x] **A lock that cannot be made is not a Retry**: make `.git` read-only (or deny write), stage a file → the toast shows git's own message (`Permission denied`), not "index is locked" with a Retry. A held `index.lock` (`touch .git/index.lock`) still offers Retry. The same two for **Unstage**, which writes through libgit2: its own `failed to create locked file … Access is denied` (`Permission denied` off Windows), no Retry; the held lock a Retry.
5. - [x] **History comes back where it was**: scroll the grid to about row 50, Alt+2, Alt+1 → the same rows; do it again with a fetch that brings commits in between → the viewport stays on the same commits. Also with the commit arriving as History mounts (Alt+1 and a `git commit` from a terminal in the same moment).
6. - [x] **A clipped menu name is readable from the keyboard**: a branch name longer than the row menu's 280 px; open the row menu with Shift+F10 and arrow onto it → the row wraps and shows the whole name, the rows that fit do not change; with the mouse the row stays one line and the hover `title` still has the full name. Check a two-half item (`Merge X into Y`) reads right when wrapped: one sentence at the row's width. After arrow keys in the grid a right-click menu opens with no highlight — its first item is focused but not marked `data-kbd`, one line tall, no accent background, no focus ring — as a native menu opened by the pointer; Shift+F10 or the Menu key opens it with the first item highlighted (Phase 2b row 4). At the window's bottom edge (a short window, the menu opened on the last visible row, **End** for the Delete row) the menu moves up as the row wraps, so the row being read is never cut. The light theme reads the same. The sidebar's branch menu has no names in its rows; a submenu's rows (Repository › More recent) are ordinary rows and wrap alike if one ever clips. *(Re-walked 2026-09-27 on Windows over CDP on a local build of `639856e`, after the shared `data-kbd` fix: passes, light and dark; `docs/archive/walks/2026-09-27-t19-windows-walk.md`.)*
7. - [x] **A conflict under an ignore rule still stages**: a tracked `gen.log` under `*.log` (`git add -f`), changed on two branches, merged → conflicted. Resolve it by hand and **Stage** → staged, no "is ignored" refusal (the index's stages 1–3 count as tracked). On a second such file **Keep `<branch>`'s version** → staged with that side; it runs no ignore check at all.
8. - [x] **A file that became ignored is still refused**: with an untracked `new.txt` listed and selected, append `new.txt` to `.gitignore` from a terminal and press **Stage** before the list refreshes → "Stage failed — new.txt is ignored", nothing in the index.
9. - [n/a] **Closed 2026-09-26 as a record: no hand recipe, unit-tested.** **A skipped path says so**: when `git update-index` skips a path of a batch, the toast reads `git skipped <path>; any other paths were staged` and the lists refresh. No hand recipe known — unit-tested (`check_staged`).
10. - [x] **An update's restart keeps every window**: with two windows open, install an update from the in-app prompt → the relaunch restores both (the restart takes the Quit path, 3k). Needs a published update newer than the build — walk it with group AC. Walked 2026-09-24 on the installed 0.10.10 updating to the published 0.10.11, through `docs/smoke/fixtures/throttle-proxy.mjs` (`docs/archive/walks/2026-09-24-update-walk.md`). Two windows (`work`, `dogfood`) came back within 5 s on 0.10.11.
11. **Other platforms** — nothing here is OS-specific code, but only Windows was walked. Repeat 3a, 3b, 3d, 3i (close windows, `cat` the file) and 6:
    - [x] Linux (WebKitGTK) — walked 2026-09-26 on a debug build of `1e795ad`: 3a, 3b, 3d, 3i pass; 6 **fails** (WebKitGTK gives
      script-focused menu items no `:focus-visible`: no highlight, no wrap), and a restored second window sometimes
      never starts. `docs/archive/walks/2026-09-26-group-az-linux-walk.md`. Re-walked 2026-10-06 on a debug build of
      `cc6d58f` (row 3 under Xvfb + openbox): 3a, 3b, 3d, 3i (with 3c, 3f, 3h, 3k) and 6 pass, light and dark; the
      second window that never started was ruled the harness's (Xvfb with no window manager).
      `docs/archive/walks/2026-10-06-restore-hang-and-az-rewalk.md`.
    - [x] macOS — walked 2026-10-04 on the owner's Mac (macOS 26.7.1) on a debug build of `a6a7a76`: 3a, 3b, 3d, 3i
      and 6 pass, light and dark. `docs/archive/walks/2026-10-04-phase-5-macos-walk.md`.

## BA. Reset another branch to the right-clicked commit (commit menu)

Fixture: `docs/smoke/fixtures/ba-fixture.sh` builds `c:/tmp/t4/ba` — four commits, HEAD on `feature` with `main`,
`reset-me` and `x` at the tip, `topic` one commit back, `origin/x` two back (5), and `wt-branch` checked out in the
linked worktree `c:/tmp/t4/ba-wt` (4), tracking `origin/wt-branch` beside `origin/x` (9). Every move here is `git branch -f`, so the reflog
(`git reflog show <branch>`) is what says where the branch was.

Walked 2026-09-20 over CDP on a local `tauri build --no-bundle`, bullets 1–7 green, plus **Reset `x` to `origin/x`…**
through the same dialog as a regression check.

1. - [x] **A branch moves from the menu**: right-click the tip's row — `topic` is the only branch that can move there → **Reset `topic` to here…** → the dialog has no picker, says it isn't checked out and your files don't change → **Reset** → the chip moves in the grid, the working tree is untouched, and `git reflog show topic` records the move.
2. - [x] **Several candidates hand the pick to the dialog**: a row where more than one local branch can move → **Reset branch to here…** opens with **Pick a branch** showing and nothing chosen: **Reset** is greyed, the preview line is empty, and **Enter** opens the branch list rather than running anything. Pick one → the command preview and the warning appear, naming it; **Reset** runs it.
3. - [x] **`main` is movable**: nothing protects it here — the dialog is the confirmation. Moved back two commits and forward again.
4. - [x] **Never offered**: HEAD's own branch (that is **Reset `<current>` to here…**, the item above), a branch already sitting at the clicked commit, and a branch checked out in another worktree — `wt-branch` from the start, and `reset-me` once a terminal `git worktree add` takes it and the refresh lands.
5. - [x] **No duplicate of the reset-to-remote item**: right-click the row carrying `origin/x` while the local `x` sits elsewhere → **Reset `x` to `origin/x`…** names it, and the picker lists `main`, `reset-me`, `topic` without `x`: moving it there lands on the same commit.
6. - [x] **Greyed while an op runs**: `git config remote.origin.uploadpack "sleep 12; git-upload-pack"`, toolbar **Fetch**, right-click a row → both reset items are disabled with the `Operation in progress` title, like their neighbours. Unset the config afterwards. (An error toast can sit over the first rows and swallow the right-click — dismiss it first.)
7. - [x] **Refusal reads as git's own**: open the picker and leave it open, `git worktree add <dir> reset-me` from a terminal, then pick `reset-me` → **Reset** fails in the output dock and a toast with git's message (`fatal: cannot force update the branch 'reset-me' used by worktree at …`), exit 128, and the branch has not moved.
8. - [x] **The picker finds a branch as you type** (any `Select` does): `git branch tango HEAD` first — with it, `to` lands on `topic` only if the two keys made one buffer (an `o` on its own finds `tango`). Open **Reset branch to here…** on the oldest row, type `t` → the list opens with `tango` active, `o` → `topic`, and nothing is chosen yet (**Pick a branch** still showing, Reset still greyed); **Enter** picks it. With the list open: `m` jumps to `main`; after a pause `t`, `t`, `t` walks `tango` → `topic` → `tango`; Ctrl+X moves nothing; none of it changes the picked value. A pick ends the word: `to`, **Enter**, then `m` straight away reopens the list on `main` (not a search for `tom`). A space inside a word is text, not a pick: Settings › **Sidebar folders**, focus it, type `always c` → the active row goes `Always expanded` → `Always collapsed` and the setting keeps its old value until **Enter**. Walked on a rebuild the same day.
9. - [x] **The worktree rule covers reset-to-remote too**: right-click the row carrying `origin/x` and `origin/wt-branch` → **Reset `x` to `origin/x`…** is there and no **Reset `wt-branch` to `origin/wt-branch`…**: it is the same `git branch -f`, and `wt-branch` is checked out in `ba-wt`. Walked on a rebuild the same day, like 10.
10. - [x] **No branch moves under a rebase or a bisect**: `GIT_SEQUENCE_EDITOR="sed -i 1s/pick/edit/" git rebase -i HEAD~2` stops with HEAD detached — the branch being rebased is nobody's current branch, and git refuses to move exactly that one. Right-click any row → only **Reset HEAD to here…** is left: no **Reset branch to here…**, no **Reset `x` to `origin/x`…**. `git rebase --abort` brings them back. The same under `git bisect start` / `bad` / `good HEAD~3` until `git bisect reset`. Mid-merge (a conflicting `git merge`) they all stay: `git branch -f` does not mind a merge.

## BB. A running commit shows it (commit panel)

Any repo with a change to commit; group BA's `c:/tmp/t4/ba` was used. A commit is over before the eye catches it, so
slow it down with a hook: `printf '#!/bin/sh\nsleep 6\n' > .git/hooks/pre-commit` (`chmod +x` it on Linux / macOS).
Delete the hook afterwards.

Walked 2026-09-20 over CDP on a local `tauri build --no-bundle`, in the dark and the light theme.

1. - [x] **Commit**: stage a change, write a summary, press **Commit** → for the length of the hook the button reads **Committing…** with a spinner in the button's text colour, disabled but not dimmed; **Commit & Push** beside it is dimmed and keeps its name; a thin bar runs over both file lists (a screen reader hears `Committing`, not `Applying changes`). When the hook ends the bar goes — with the Changes view, if the commit took the last change and auto-close is on.
2. - [x] **Commit & Push**: the same with the other button → the spinner and **Committing…** are on **Commit & Push** — the one that was pressed — while **Commit** is dimmed and still reads **Commit**; when the hook ends the Push dialog opens.
3. - [x] **Legible in both themes**: the spinner's arc is the button's own text colour — white on the filled **Commit**, the text colour on the plain **Commit & Push** — so it shows on either button, dark or light (toolbar **Switch to light theme**).

## BC. The rename to T4 Git UI takes the old `t4-git-ui` install with it (Windows installer)

Needs a machine with 0.10.8 or older installed (Start menu entry `t4-git-ui`, in `%LOCALAPPDATA%\t4-git-ui`) and a
local `tauri build --bundles nsis` — the signing key's two variables exported, or the bundler aborts. Copy
`%APPDATA%\dev.topher.t4gitui` aside first. Close the app.

Walked 2026-09-20 on Windows 11, twice: over the installed 0.10.8, then over the published 0.10.8 setup put back for
the second run. A desktop shortcut appears even where there was none — a passive install always makes one.

1. - [x] **An update moves the install**: run the setup the way the updater does, `"T4 Git UI_<ver>_x64-setup.exe" /P /R /UPDATE` → the app comes back up titled `T4 Git UI`, recents and settings as they were. The Start menu and **Installed apps** each hold one **T4 Git UI** and no `t4-git-ui`; `%LOCALAPPDATA%\t4-git-ui` is gone and `%LOCALAPPDATA%\T4 Git UI\t4-git-ui.exe` is there; `reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\t4-git-ui` and `reg query HKCU\Software\topher\t4-git-ui` both find nothing.
2. - [x] **The next update is a plain one**: close the app, run the same command again → it comes back up, still one entry in each place.

## BD. The 2026-09-20 review fixes (staging edges, push target, op ownership, one instance)

Fixture: a scratch repo with `pages/[id].txt` and `pages/i.txt` committed, a second remote-tracking
setup where local `dev` tracks `origin/develop`, and a `post-commit` hook `sleep 60 &`.
`docs/smoke/fixtures/bd-fixture.sh` builds it.

- [x] 1. Modify `pages/[id].txt` and `pages/i.txt`; Discard `[id].txt` → `i.txt` keeps its edit. Stage both, Unstage `[id].txt` → `i.txt` stays staged.
- [x] 2. A file committed without a final newline, then a line appended: staging only the appended line is refused with the "missing final newline" reason; staging the hunk works and the index ends in a newline.
- [x] 3. A Latin-1 file with one changed line: no hunk buttons or line selection, a header note reads "Not UTF-8 — stage whole file"; staging the whole file works and `git diff --cached` shows the original bytes.
- [x] 4. With a diff open, rewrite the file from a terminal so its hunks shift, and press Stage hunk inside the same beat (before the panel reloads): refused with "changed since this diff was shown", index untouched. Again with a same-shape edit (one changed line's text replaced, nothing added or removed): refused too. Over CDP the beat is reachable by calling the store action right after the write; by hand it may not be — then tick it as unit-only and say so.
- [x] 5. Push `dev` (tracks `origin/develop`): preview reads `dev:develop`, `origin/develop` moves, no `origin/dev` appears, the toast names `origin/develop`.
- [x] 6. Two windows, a repo each: a failing push in window A leaves window B's dock closed and empty. Two clones at once, Cancel in one: the other finishes.
- [x] 7. Commit with the `sleep 60 &` hook installed: the Commit button stops spinning within a second and a second commit right after is not `Busy`.
- [x] 8. Start the exe twice: one process, a second window on the start screen, in front. Opening in it the repository the first window holds brings the first forward instead; closing its last tab closes it; closed while still empty, it is not restored on the next launch.
- [x] 9. Merge dialog: "Always create a merge commit" greys Squash out and unticks it; with another strategy Squash still merges.
- [x] 10. With a long fetch running in one window, Install in another is refused with the running-operation reason. (Needs a published update — walk with group AC.) Walked 2026-09-24 on the installed 0.10.10 updating to the published 0.10.11, through `docs/smoke/fixtures/throttle-proxy.mjs` (`docs/archive/walks/2026-09-24-update-walk.md`). A 60 s fetch from `slow` in `work`; Install in `dogfood` read *"a git operation is still running — let it finish or cancel it, then install"*.

Rows 11–16 use a second fixture, `docs/smoke/fixtures/bd2-fixture.sh` → `c:/tmp/t4/be`: the two page files
conflicting between `main` and `side`, submodules `subs/[ab]` and `subs/a` one commit behind, a second
remote `other`, `dev` tracking `origin/develop`, a `pre-push` hook `sleep 12`.

- [x] 11. `git merge side` on `main`: **Keep side's version** on `pages/[id].txt` → it holds side's text and is staged, `pages/i.txt` is still conflicted. Stage both with the markers in them, select `[id].txt`, **Restore conflict** → `UU pages/[id].txt`, `i.txt` still staged. **Keep main's version** → `[id].txt` is main's, `i.txt` untouched.
- [x] 12. **History** on the `pages/[id].txt` row: the grid lists the commits that touched it (`pages`, `id only`, `main pages`, `side pages`) and not `i only`.
- [x] 13. Sidebar › Submodules › `subs/[ab]` › **Update**: `subs/[ab]` moves to the recorded commit, `subs/a` stays where it was.
- [x] 14. Two staged hunks: **Unstage hunk** on one leaves the other staged. With the staged diff open, `git add` a new version from a terminal and press **Unstage hunk** in the same beat: refused with "changed since this diff was shown". Unstaged: **Discard hunk** and **Discard N lines** each work, and each is refused the same way when the file is rewritten between the button and the confirm's **Discard** (`write-then-click`: the write and the `BM_CLICK` from one process).
- [x] 15. On `dev`, Push with Remote = `other`: preview `git push … other … dev` (no `:develop`), `other` gains `dev`. With **Set upstream** and `origin`: preview `git push … -u origin … dev:develop`, `origin/develop` moves, no `origin/dev`, `dev` still tracks `origin/develop`.
- [x] 16. While the 12 s push runs: **Move to new window** and **Close tab** are disabled. Close the window itself mid-push: the push lands on the remote, the other window's dock and toasts stay empty, and the repository reopened afterwards fetches (the op lock was released).
- [x] 17. Changes › right-click an unstaged file › **History** → the History view, chip `History: <name>`, row 0 selected; the chip's × restores the full walk. **Blame** from the same menu → the History view, Files tab, the file blamed. **Commit…** (repository menu) with a summary typed › a row › **History** → the dialog closes onto the filtered grid; **Commit…** again → the summary is still there; **Blame** from that dialog closes it the same way. A commit's diff window (the expand button) › a file row › **Blame** → the window stays and shows the blame; **History** there closes it onto the filtered grid.
- [x] 18. Stage a file, type a summary, and from one driver process press **Commit**, wait for the button to stop reading `Committing…`, and write a new file at once: within a few seconds the Changes badge counts it, no Refresh. (On a build before the fix the file is on disk and the list does not have it.)

Row 6 also carries two things no test reaches: a window-targeted listener hears `emit_to(label)`, and it
still hears the plain `emit` of the no-holder fallback. The first is what the row shows; the second needs
a window closed mid-op — if that op's output then shows nowhere, note it and move on: nothing that worked
before breaks.

Walked 2026-09-21 over CDP on a build of `7cc503b` — `docs/archive/walks/2026-09-21-group-bd-walk.md`. Row 4
went through the real button, the write and the click a few milliseconds apart. Row 8's **in front** is the one
clause a scripted second start cannot show (Windows' foreground lock): walked by hand the same day, the
exe double-clicked while the app ran — the new window came up on top. Row 6's no-holder fallback was not walked.

Rows 11–16 walked the same day — `docs/archive/walks/2026-09-21-group-bd-second-walk.md`. Row 13 failed on
the build of `7cc503b` (`git submodule update` ignores `--literal-pathspecs`), was fixed, and passed on a rebuild.
The no-holder fallback turned out not to be reachable from the UI: a window closed mid-op (row 16) gets
`emit_to` a label nobody has, which is silent. A diff cut at the line cap offers no hunk or line action, so
the `linesShown` half of the print is unit-only.

Rows 17 and 18 walked the same day on a build of `53d7ac7`, each seen failing first on the build of `1adbeff` —
the third section of the second walk's record.

## BE. Dogfooding against the real GitHub remote (main §5)

Fetch, pull, push and tag push through Git Credential Manager against a real remote are covered by daily
use on a work repository hosted on **Azure DevOps** (reported 2026-09-24). What that never hit is the two
rows below: a rejected push and a cancelled fetch. They go to `toperux/t4-git-ui` over https, not to the
work repo. Needs the network.

`docs/smoke/fixtures/dogfood-fixture.sh` clones the repo twice into `c:/tmp/t4/dogfood` (open this one)
and `c:/tmp/t4/dogfood-other`, puts a scratch branch `dogfood/test` with one commit on the first clone,
and adds a remote `big` (git/git's `master`, no tags) to it. It refuses to start while a previous run's
`dogfood*` refs are still on GitHub. The `git ls-remote` checks below run in `c:/tmp/t4/dogfood`.

On GitHub, touch only `dogfood/*` branches and `dogfood-*` tags. **Don't push `main`**: the ruleset bypass
lets it straight through. **Don't name a tag `v…`**: `release.yml` runs on `v*` and publishes a release.

Setup, not a row: **Push** `dogfood/test`, Remote `origin`, **Set upstream** ticked (the default for a
branch with no upstream) → `origin/dogfood/test` in the sidebar.

- [x] 1. **A rejected push**: run `sh docs/smoke/fixtures/dogfood-fixture.sh diverge` (it appends to
      `dogfood.txt` on the remote). In the app, commit a new file `mine.txt` on `dogfood/test` — not an
      edit to `dogfood.txt`, or the pull below conflicts — and **Push** without fetching first → the dock
      expands on its own with git's `[rejected] … (fetch first)` line, an error toast shows, and the
      buttons re-enable. Then **Pull** (Integrate with: Merge) → a merge commit; **Push** again → it goes
      through.
- [x] 2. **Cancel a fetch**: Fetch ▾ (the dialog — with two remotes it defaults to *All remotes*), Remote
      `big`, expand the dock (`` Ctrl+` ``) → elapsed timer + **Cancel**. Cancel within a few seconds → a
      toast, the buttons re-enable, and the dock does not pop open on its own. The toolbar **Fetch** (the
      default remote, `origin`) right after → it works (no lock left behind).

Cleanup: right-click the `origin/dogfood/test` row › **Delete origin/dogfood/test on remote…** → **Delete on
remote**; `git ls-remote origin 'dogfood*'` finds nothing. If anything is left:
`sh docs/smoke/fixtures/dogfood-fixture.sh cleanup`.

Walked 2026-09-24 over CDP on the installed 0.10.10 (isolated WebView2 profile, store folder backed up and
restored) — `docs/archive/walks/2026-09-24-group-be-walk.md`. Both rows pass. Row 2's "does not pop open"
clause cannot be seen in this order — the row expands the dock to reach Cancel — and is the main doc's §5
check, walked there.

## BF. A clean Windows 11: install, first launch, uninstall (Windows installer)

A machine with no dev tools, no git and no WebView2. Windows Sandbox is one: the image it ran on 2026-09-24
(Windows 11 24H2, 26100) had the Edge browser but **no WebView2 runtime**. The recipe, over `wsb.exe` with CDP
through a port proxy, is `docs/smoke/smoke-cdp.md` › *Inside Windows Sandbox*, with the scripts in
`docs/smoke/fixtures/sandbox/`. Use the published `T4-Git-UI_<ver>_x64-setup.exe`, checked against its `.sha256`.

- [x] 1. **Before**: no WebView2 in the registry or under `Program Files (x86)\Microsoft\EdgeWebView`, no git,
      no `%LOCALAPPDATA%\T4 Git UI`.
- [x] 2. **Install** (`/S`, as the logged-on user, no admin prompt) → exit 0. WebView2 is there afterwards
      (the installer fetched it); `t4-git-ui.exe` + `uninstall.exe` in `%LOCALAPPDATA%\T4 Git UI`; a Start menu
      entry **T4 Git UI**; an uninstall entry **T4 Git UI** with version `<ver>`.
- [x] 3. **The installer's own pages and SmartScreen**, by hand (a silent install shows neither): download the
      setup **inside** the Sandbox with Edge, from the release page, so it carries the downloaded-file mark. A copied-in
      file skips SmartScreen. Walked by the user 2026-09-24: **Edge warns on the download**; running it brought **no
      SmartScreen prompt**; per-user only, with no all-users option; it installs WebView2; **Run T4 Git UI** is
      ticked at the end; the first launch shows *Git not found*. The interactive uninstall offers **Delete the
      application data**.
- [x] 4. **First launch, no git** → **Git not found**, *"T4 Git UI needs git 2.24 or newer…"*, with **Retry** and
      **Locate git…**.
- [x] 5. **Install git with the app open** → Retry keeps reporting *git executable not found*: the process
      still has the PATH it started with. So the screen says *"Install it from git-scm.com, then restart T4 Git
      UI"* (0.10.10 said "… and retry"; reworded 2026-09-24). **Restart** → the start screen, with
      `git 2.55.0.windows.5` in its footer.
- [x] 6. **Clone** `https://github.com/toperux/t4-git-ui.git` from the Clone dialog (a public repo, no
      credentials) → the window opens on it: the grid, the status bar `main · origin · Clean`. A commit's `.rs`
      diff has syntax colours and intra-line highlights; the Files tab lists the whole tree with sizes.
- [x] 7. **Settings › Updates** → *"T4 Git UI <ver> is up to date"*, from the check on launch and from **Check now**.
- [x] 8. **Uninstall** (close the app, `uninstall.exe /S`) → no `%LOCALAPPDATA%\T4 Git UI`, no Start menu entry,
      no uninstall entry, nothing running. No desktop shortcut either way (a silent install makes none).
      `%APPDATA%\dev.topher.t4gitui` (layout, recents, window state) and `%LOCALAPPDATA%\dev.topher.t4gitui` (the
      WebView2 profile) stay, as a silent uninstall leaves the app data.

Walked 2026-09-24 over `wsb` + CDP on the published 0.10.10 — `docs/archive/walks/2026-09-24-group-bf-walk.md`.

## BG. Staged-diff reload, update wording, rejection toast, update broadcast, Install's draft confirm

The five fixes of `docs/archive/plans/2026-09-25-update-and-staging-fixes.md`. Rows 2, 4 and 5 need a published release newer
than the build. Build the local build as the previous version, so the latest release is offered:
`npm run tauri -- build --no-bundle --config "{\"version\":\"<previous>\"}"`.

For rows 2 and 5, launch it behind `docs/smoke/fixtures/throttle-proxy.mjs`:
`smoke-launch.ps1 -Proxy http://127.0.0.1:8888`.
- With the proxy stopped, the app is offline.
- Run it at `200000` B/s and kill it within the first few percent of a download. A late kill lets the setup install
  the release over the installed app.

- [x] 1. **Re-staged behind the app** — stage a file whole and show it in the Staged list. Then, outside the app:
      - rewrite it and `git add` it in one shell line → the body shows the new content without reselecting the row;
      - rewrite it, wait for the row to show the working-tree change, then `git add` → the body shows the new content
        at both steps.
- [x] 2. **Offline words** — with the proxy stopped, the launch check (or **Check now**) reads *couldn't reach GitHub —
      check the connection (error sending request for url (…))*. A download cut mid-way reads *the download was
      interrupted — try again (error decoding response body)*.
- [x] 3. **The rejection toast retires** — a push the remote rejects shows *Rejected: remote has new commits — Pull
      first*.
      - A **Fetch** leaves it.
      - A successful **Pull** from the toolbar removes it.
      - So does a successful **Push**, after the branch was pulled outside the app.

      (The toast's own **Pull** action closes it on the click, as before.)
- [x] 4. **Every window learns the answer** — relaunch with two windows restored and the launch check on → both show
      the update badge.
      - **Ctrl+Shift+N** moves a tab into a new window → that window shows it too, from the kept answer.
      - **Check now** in one window of a session whose launch check failed → the other window's badge appears at once.
- [x] 5. **Install asks about a typed message** — type a summary in a tab, switch that window to another tab, then
      press **Update to …** in another window → a warning box: *"Installing restarts T4 Git UI. The commit message
      typed in <repo> will be lost."*, with **Install** and **Cancel**.
      - **Cancel** → nothing downloads; the offer stays.
      - Clear the summary and press it again → no box, the download starts. Cut it with the proxy.

Walked 2026-09-25 over CDP on a local build of the fixes (`8c75071`), versioned as 0.10.10 —
`docs/archive/walks/2026-09-25-group-bg-walk.md`.

## BH. Close-out Phase 2a: the crash-loop breaker, Esc after a self-disabling control, non-UTF-8 hunks, the
`.gitmodules` refresh, banner gating, per-view sidebar (Windows over CDP, local `tauri build --no-bundle`)

Before anything: with the installed app closed (`smoke-cdp.md` › *Inside Windows Sandbox* has the general recipe),
back up `%APPDATA%\dev.topher.t4gitui\` — the local build shares it with the installed app. After the walk: restore
it, delete `layout.crashed.json` and `layout.restoring` if left, and `cmp` against the backup — a stale mark would
trip the installed app's next launch.

- [x] 0. Back up the store folder as above.
- [x] 1. **Breaker:** seed `layout.json` with two windows, launch, kill within ~1 s; if `layout.restoring` exists,
      the relaunch shows the start screen and the error toast (with the file sentence), `layout.crashed.json` holds
      the session, `lastOpen` is cleared (the `lastOpen` key in the store folder's `recents.json`), and the mark is
      gone once `main` is up (if the mark was already gone, repeat with a slow-to-restore second window: a clone
      with ~150 000 tags keeps the mark ~4 s). A second relaunch opens
      nothing and shows no toast. Every kill in this row and row 3 that should not trip waits until
      `layout.restoring` is gone (the report goes out when `startLog` resolves, after the title shows), as row 3h
      of group AZ does.
- [x] 2. **Breaker, no kill:** hand-create `layout.restoring` next to a seeded layout; the launch trips the same
      way.
- [x] 3. **No false trip:**
      - after a full restore: kill → restores; Quit → restores; closing windows one by one → restores;
      - Quit while the second window is still restoring → the relaunch restores, no toast (the `Exit` clear);
      - close the second window mid-restore, then kill `main` after it's up → no toast (the `window_closed` settle).
- [x] 4. **Esc after Check now:** Settings from the gear, log `focusout` via `Runtime.evaluate`, Check now, wait
      for it to disable then finish; record `document.activeElement` (the engine's answer: `<body>` on WebView2) →
      Esc closes and focus is on the gear; again with Tab first → the Theme select.
- [x] 5. **Esc after Stage all** in the Commit dialog.
- [x] 6. **Toast text:** the empty cherry-pick row's toast shows the joined sentence.
- [x] 7. **Non-UTF-8:** BD 3 reworded (`latin1.txt`, bd fixture): no hunk buttons, the note, whole-file stage works.
- [x] 8. **Submodules:** bd2 fixture: add a section to `.gitmodules` by hand → the list follows; Discard it → the
      list reverts with no Refresh. (Removing a section by hand doesn't change the list, even after Refresh:
      libgit2 also lists gitlinks from the index.)
- [x] 9. **Banner:** detached HEAD + a long op: **Create branch…** and **Checkout `<default>`** disabled with the
      *Operation in progress* title; enabled after.
- [x] 10. **Per-view sidebar** at 1280 wide: toggle in History, switch to Changes (full sidebar), toggle there,
      back to History (still toggled); a new window follows the width. A sidebar width dragged in one view comes
      back at that width after a switch that hid it. *(Walked again 2026-11-11 on the Windows VM, a release build of
      `cb9d989e` with `react-resizable-panels` 4.16.1: pass; the new window opened at the default 260, as on
      2026-09-29. `docs/archive/walks/2026-11-11-deps-41-42-walk.md`, row a.)* *(Walked again 2026-11-13 on the
      Windows VM, a release build of `0df2549c` with `react-resizable-panels` 4.21.0: pass; a width dragged to 320
      in Changes came back after Alt+1 and Alt+2, and the new window opened at the default 260.
      `docs/archive/walks/2026-11-13-deps-npm-walk.md`, row a4.)* *(Walked again 2026-12-05 on the Windows VM, a release
      build of `90981f07` with `react-resizable-panels` 4.27.0: pass; a width dragged to 320 in Changes came back after
      Alt+1 and Alt+2, and a new window opened at the default 260. `docs/archive/walks/2026-12-05-deps-54-55-walk.md`,
      row a4.)* *(Walked again 2026-12-12 on the Windows VM, a release build of `c96e8b8a` with #58, #61 and #62 merged
      in and `react-resizable-panels` 4.27.2: pass; a width dragged to 320 in Changes came back after Alt+1 and Alt+2,
      and a new window opened at the default 260. `docs/archive/walks/2026-12-12-deps-58-61-62-walk.md`, row a4.)*
      *(Walked again 2026-12-22 on the Windows VM, a release build of `a74d120c` with #63, #66 and #67 merged in and
      `react-resizable-panels` 4.27.4: pass; a width dragged to 320 in Changes came back after Alt+1 and Alt+2, and a
      new window opened at the default 260. `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, row a4.)*
- [x] 11. **T8 proxy check** (triage T8): launch with `smoke-launch.ps1 -Proxy http://127.0.0.1:8888` and
      `throttle-proxy.mjs` running; `CONNECT github.com` in the proxy's log.
- [x] 12. **Update badge in a new window** (optional regression): with an update available, Ctrl+Shift+N shows the
      badge. Scheduled at 2b's release gate, on the installed 2a app before Install (close-out plan). *(Walked
      2026-10-01 by the owner on the installed 0.10.14 at the v0.10.15 release gate: the new window showed the badge
      too; `docs/archive/walks/2026-10-01-v0.10.15-release-gate.md`.)*

Walked 2026-09-29 over CDP on a local release build of `e5d8eb5` (`tauri build --no-bundle`), store folder backed
up and restored byte-exact (`cmp`) — `docs/archive/walks/2026-09-29-group-bh-walk.md`. Rows 1 and 3 needed a
slow-to-restore repository: on the small fixtures the mark lives ~200 ms, less than `taskkill` takes; a clone with
150 000 tags stretched it to ~4.4 s. Row 10 was re-walked on a release build of `713da2d` (the review's width fix)
and passed: dragged 260 → 400 px in Changes, hidden by History's rail, back at 400; the other way, 400 → 320 in
History, hidden by Changes' rail, back at 320. Row 12 not reachable: 0.10.12 is the latest release, so no update is
offered.

## BI. The AppImage's environment stays out of the processes it starts (0.10.14 hotfix, Ubuntu 26.04 VM)

Plan: `docs/archive/plans/2026-09-29-appimage-env-hotfix-plan.md` (step 6); BI 9 is walked on Windows. The build is the
hotfix as an AppImage **built on Ubuntu 22.04** and versioned **0.10.12** (a `workflow_dispatch` Release run of a
throwaway `walk/0.10.12` branch, the plan's D9): one built on the 26.04 VM would carry 26.04's libraries, and every
control would pass without the fix. The VM runs Ubuntu 26.04 with the rust-coreutils backport. Before rows 1–6
and 8, run the control: the same host program under the unscrubbed environment still fails (`smoke-linux.md` ›
*Testing an AppImage*), so a pass means the fix and not a changed host. BI 3's SSH fetch is a no-regression check
(ssh was never affected), BI 7 has no control, and BI 9 is Windows.

- [x] 1. **Coreutils hook:** a `pre-commit` hook that runs `cat` and `ls`: the commit goes through.
- [x] 2. **Env-shebang hooks:** a `#!/usr/bin/env bash` hook and a `#!/usr/bin/env python3` hook: both run.
- [x] 3. **Remotes:** HTTPS clone, fetch, pull and push against GitHub (a credential helper in use); one SSH fetch.
- [x] 4. **Tools:** a custom diff tool and a custom merge tool, both meld (itself a Python program); the VS Code
      fallback if installed. With no meld already running (meld may be single-instance and hand a new start off to
      the running one), the started meld's `readlink /proc/<pid>/cwd` is the folder the app was first started from,
      not a `.mount_` path. Not the VS Code fallback's: `code` hands off to a running instance, or forks and exits.
- [x] 5. **Editor-less git:** an interactive rebase with a reword, and a merge conflict resolved then *continue*.
- [x] 6. **Open:** *Open* a file from the tree: it opens in the host's default app, and
      `sudo strace -f -qq -e trace=execve -p <app pid> 2>&1 | grep xdg-open`, started before the click, shows
      exactly which `xdg-open` ran: an `= -1 ENOENT` line for each `PATH` folder tried first, then the `execve`
      line ending `= 0` shows `/usr/bin/xdg-open`, not the mount's. Open it in an app not already running (a
      running one shows its own old environment): the opened app's `/proc/<pid>/environ` has no `mount_` path, and
      its `readlink /proc/<pid>/cwd` is not a `.mount_` path (the folder the app was first started from, or the
      session's when D-Bus starts the app). The bundled `xdg-open` also exits 0, so the absence of an error toast
      proves nothing. The release-page button opens the browser; *Reveal*: the file manager shows the file; *Open*
      a file deleted since the tree loaded — a *could not open* toast (D12; before the fix, nothing happened).
- [x] 7. **A child's environment:** `/proc/<git pid>/environ` during a slow fetch: no `mount_` path, no
      `PYTHONHOME`.
- [x] 8. **Relaunch after an update:** update the 0.10.12-versioned build to the published 0.10.13 through
      Settings: the app comes back by itself, on 0.10.13, with its windows;
      `tr '\0' '\n' </proc/<new pid>/environ | grep ^OWD=` shows the folder the app was first started from, not a
      `/tmp/.mount_*` path (R1); a few seconds after the old process is gone, `findmnt -l | grep -c '\.mount_T4-Git'`
      shows 1 (only the new image's mount; other AppImages may be mounted too); after a Quit of the 0.10.12-versioned
      build itself (a separate run before the update) and after the relaunch, no new `signal 7` line in
      `/var/log/apport.log` (or `coredumpctl list` where installed) for `WebKitWebProcess` / `WebKitNetworkProcess`
      (the old image stays mounted until its WebKit helpers exit too; a SIGBUS means it unmounted under them; a Quit
      of the relaunched app tests 0.10.13, not this build). Walked from a terminal in the desktop
      session, on the desktop's display (not Xvfb), with the isolated store but without `smoke-linux.md`'s
      `dbus-run-session` (its bus dies with the old process):
      `HOME=$S/home WEBKIT_DISABLE_DMABUF_RENDERER=1 SSH_ASKPASS_REQUIRE=never GIT_ASKPASS= setsid ./<file>.AppImage > $S/appimage.log 2>&1 &`
      — and with no other T4 Git UI running (a running one would take the launch through single-instance, or add a
      `.mount_T4-Git` mount).
- [x] 9. **Windows over CDP:** open a file, the release-page button, an HTTPS fetch — unchanged (the gate never
      fires); open a file deleted since the tree loaded — still a *could not open* toast.

Rows 1–8 walked 2026-09-29 on the Ubuntu 26.04 VM with the `packages-Linux` AppImage of Release run 36531636558
(`walk/0.10.12` at `f79088d`), isolated `HOME`, the user's store folder and `~/.gitconfig` diffed unchanged after —
`docs/archive/walks/2026-09-29-group-bi-walk.md`. Every control failed as expected. Row 4's VS Code fallback isn't
installed here. Rows 5 and 8 were re-walked the same day on Release run 36540556155 (`walk/0.10.12-2` at `712481f`, the
T-A fix): row 5 with uutils `cp`, `mv` and `true` first on the app's `PATH` (on this host they are GNU by default, and
the first walk's control passed), its control now failing. Row 8 took three walks. On the first build `findmnt` counted
**2** `.mount_T4-Git` mounts until the relaunched app quit (triage T-A: the relaunch inherited the old runtime's
keepalive pipe). The first T-A fix (every inherited fd close-on-exec at startup) brought it to 1, but the old instance's
WebKitWebProcess and WebKitNetworkProcess then died with SIGBUS on every exit (apport's log: signal 7, 2 exits out of
2). **Passed 2026-09-29 on Release run 36548652011** (`walk/0.10.12-3` at `6c09b3f`, the narrowed fix: close-on-exec
only in the children the app starts): the app came back by itself on 0.10.13 with both tabs, `OWD` = the first start
folder, **1** mount at the old process's exit and after (never 2 at 50 ms sampling), 0 after Quit, and no new `signal 7`
in apport's log after the relaunch, after a clean Ctrl+Q quit of this build on Xvfb, or after the relaunched app's quit.
**Rows 1–7 re-walked and passed the same day on that final build** (run 36548652011; its code behaves as the hotfix
commits on `main`), every control failing again, with uutils `cp`, `mv` and `true` first on `PATH` for the whole
session; row 3 against a recreated scratch repo, row 6's browser check on the desktop. So **every row 1–8 passed on the
final build**; the earlier builds' results above are history. A Ctrl+Q of the 0.10.12-versioned build on the desktop
(the BI 8 addendum) logged nothing in apport. One apport entry at the quit of the Xvfb row 1–7 session is unexplained:
*executable was modified after program start* (most likely a crash of a process running from the image; not verified,
signal not recorded); it didn't recur in six later quits — see the walk file.

Row 9 walked 2026-09-29 on a Windows local build of `walk/0.10.12` (`f79088d`, the hotfix/0.10.14 code labelled
0.10.12), `tauri build --no-bundle` with the identifier `dev.topher.t4gitui.smoke` so it kept its own store folder;
the real store was never written (`cmp` against the backup, read-only) —
`docs/archive/walks/2026-09-29-group-bi9-windows-walk.md`. *Open* on `src/a.txt` started Notepad on
`C:\tmp\t4\work\src\a.txt` with no toast; *What's new* opened *Release T4 Git UI v0.10.13* in Edge; Fetch in an HTTPS
clone of the GitHub repository fast-forwarded `origin/main`; *Open* on a file deleted with its menu already open gave
*Couldn't open the file — could not open src/lib/b.txt: The system cannot find the file specified. (os error 2)*.

## BJ. Close-out Phase 1b: Windows signing, the signing environment, requireSignedVersion

Plan: `docs/archive/plans/2026-09-30-phase-1b-plan.md` (*Local checks › Group BJ*, *Outward actions* O4 and O8, D4).
Rows 1–3 are a local update test on Windows: a `tauri build --no-bundle` of `phase-1b` versioned **0.10.13**, its
`--config` pointing `endpoints` at `http://127.0.0.1:8765/latest.json` (with `dangerousInsecureTransportProtocol`),
`python -m http.server 8765 --bind 127.0.0.1` started in a scratch folder before the launch, and `smoke-launch.ps1`
without `-Proxy`. The updater runs the published setup into the owner's own install. Before the build, back up
`%APPDATA%\dev.topher.t4gitui` (the store, with the app open) and then, with it closed,
`%LOCALAPPDATA%\dev.topher.t4gitui` (the WebView2 profile). Rows 4–6 read the two Release dry runs.

- [x] 1. **Negative:** serve v0.10.12's `latest.json` with `version` set to `0.10.14` (its setup has a `.sig` with no
      `version:`), then Check now → Install → the download runs (in memory, not observed separately), then a
      refusal whose text names
      `requireSignedVersion`. Nothing installed: `%LOCALAPPDATA%\T4 Git UI\t4-git-ui.exe`'s file version is still
      0.10.14, and the test build's pid is unchanged. Walked 2026-09-30 on a local build of `3cf1a8a`
      (`docs/archive/walks/2026-09-30-phase-1b-walk.md`): refused within 3 s with the plugin's `MissingSignedVersion`
      text; pid and installed exe unchanged.
- [x] 2. **Positive:** copy v0.10.14's `latest.json` over it verbatim, then Install → it installs, restarts as the
      installed 0.10.14 with the window and its tabs back; Check now → *Up to date*. Walked 2026-09-30: restarted as
      the installed 0.10.14 with its four tabs; *T4 Git UI 0.10.14 is up to date*.
- [x] 3. **Restore:** close every window of the installed 0.10.14, restore both folders, and compare them against the
      backups. Walked 2026-09-30: store identical after `recents.json` was copied back; the profile differed only by
      the app's own log file.
- [x] 4. **First dry run** (Release dispatched on `phase-1b`, cold cache; walked 2026-09-30, run 36674994686, all
      items seen — `docs/archive/walks/2026-09-30-phase-1b-walk.md`): the log shows the six `OK` lines of *Pin
      the AppImage tools*; ``Installed package `tauri-cli v2.11.5` `` on all three legs; ``Installed package `ssign …` ``
      on Windows; no `Downloading` in the Linux bundle log; three `Valid | … | F06C…8151` lines in *Check the Windows
      signature*; *Verify the macOS signature* green; `verify` prints `OK` three times, each comment with
      `version:<the tree's version>`; the draft made, checked and deleted, and no `dry-run-*` tag left. One
      approval started all three legs. The run's AppImage, downloaded into WSL, reports type2-runtime `20251108`
      (`dd6cebe`) under `--appimage-version`.
- [x] 5. **Dry run on `main`,** after the four repo-level secrets are deleted and SHA pinning is on: the same list as
      row 4. Walked 2026-10-01: run 36753506004 on `main` at `edcc19c`, one approval, every job green, all of row 4's
      items seen, type2-runtime `dd6cebe`.
- [x] 6. **The dry run's setup by hand:** *Properties › Digital Signatures* on row 4's `T4-Git-UI_<ver>_x64-setup.exe`
      names "Open Source Developer Christopher Montevirgen" (Certum; the certificate's CN has no comma). Walked
      2026-10-01 on row 5's setup (dry run 36753506004 on `main`): named so; `Get-AuthenticodeSignature` `Valid`,
      thumbprint `F06C…8151`, timestamped by *Certum Timestamp 2026*, on both runs' setups.

## BK. Close-out Phase 2b: the design-needed rows

Plan: `docs/archive/plans/2026-10-01-phase-2b-plan.md` (each step names its row). Walked over CDP on a local
`tauri build --no-bundle` of `phase-2b` (`docs/smoke/smoke-cdp.md`), the store folder `%APPDATA%\dev.topher.t4gitui`
backed up first and restored byte-exact after. `T` below is `${T4_ROOT:-/c/tmp/t4}`, the fixtures' default. Linux-only
checks (the tool start's exit 126/127, non-UTF-8 names) are open-items §V, for the Linux track.

_Walked 2026-10-01 over CDP on a local release build of `18d7a3b` (Windows 11, `smoke-launch.ps1`, `layout.json`
seeded per row): all eight pass. BK 7's `main` run used a build of `b8f2e31` from a scratch worktree. BK 8's worktree
sat in a scratch folder, not `$T/linked-wt/sub-wt` (a local hook refuses worktrees there). One finding on the way, not
from this phase (it reproduces on `main`): the Stashes browser can preview the grid's selected commit instead of a
stash. Fixed (plan row 16) and walked as BK 9 the same day on a release build of `95f5b9b`: passes. The record is
`docs/archive/walks/2026-10-01-group-bk-walk.md`._

- [x] 1. **Ctrl+Q on the start screen** (row 1): on the start screen, Ctrl+Q → the process exits. Two windows, the
      main one's last tab closed (a secondary window closes itself with its last tab) → Ctrl+Q in it → both close,
      and a relaunch opens one window, the main one, holding the other window's tabs. With Settings open, Ctrl+Q
      does nothing. *(Walked 2026-10-01 over CDP on a local release build of `18d7a3b`: the process gone each time;
      `layout.json` after the two-window quit held only `bk-hooks`, and the relaunch was window `main` with it.)*
- [x] 2. **Hook failures** (row 2): a scratch repo with two diverged branches (each with its own commit, so a merge
      can't fast-forward), hooks under `.git/hooks` (Git for Windows runs them without chmod).
      - A pre-commit that prints two lines and exits 1 → commit in the app → the toast's detail is the **last**
        line; the dock shows both.
      - A pre-merge-commit that prints a line and exits 1 → merge the other branch → *Not committing merge; use 'git
        commit' to complete the merge.*, and the merge banner shows.
      - A post-checkout that prints a line and exits 1 → checkout another branch → *Operation failed* / *Checked
        out, but the post-checkout hook failed: <its line>*, and the branch did change (status bar, sidebar).
      - *(Walked 2026-10-01 over CDP on a local release build of `18d7a3b`, scratch repo `bk-hooks`: all three as
        written; `MERGE_HEAD` present after the merge, HEAD on `side` after the checkout.)*
- [x] 3. **Menus opened by the mouse** (row 4): AZ 6's fixture (a branch name over 280 px). Arrow keys in the grid,
      then a right-click on a row → the first item isn't `[data-kbd]`, is one line tall, has no accent background
      and a computed `box-shadow` of `none`. Shift+F10 instead → the first item is marked; arrowing onto the clipped
      row wraps it (the accepted shift, open-items §Q). AZ 6's bottom-edge step still passes. *(Walked 2026-10-01 over
      CDP on a local release build of `18d7a3b`: right-click → first item 26 px, transparent, `box-shadow: none`,
      unmarked; Shift+F10 → marked, 57 px; the Merge row 76 px when arrowed onto; at 600 px tall the wrapped Delete
      row ended at 592.)*
- [x] 4. **Toolbar tier after a tab switch** (row 5): two repositories, one named `x`, one with a name of 30+
      characters; `cdp.mjs --inner 1000`. The long-named tab → the `icons` tier; switch to `x` → `tight` (the
      `.tight` class on `[role=toolbar]`, an inline Branch button); back → `icons`; resize 990 ↔ 1100 → no flapping.
      *(Walked 2026-10-01 over CDP on a local release build of `18d7a3b`: 990 `icons`, 1100 `tight`, one class per
      1.5 s rAF sample, five resizes.)*
- [x] 5. **Stash leaves submodules out** (row 6): `bd2-fixture.sh` leaves both submodules of `$T/be` moved → Stash
      changes… → *Nothing to stash*, the button disabled, and *Submodules and nested repositories aren't stashed*.
      Edit `many.txt` → *Stash 1 file* lists only it; stash → the submodules are still in Changes. The Stashes
      browser's Working tree row shows the same note. *(Walked 2026-10-01 over CDP on a local release build of
      `18d7a3b`: `git stash show` = `many.txt` only, `subs/[ab]` and `subs/a` still modified; the browser's Stash
      disabled, title *No changes*.)*
- [x] 6. **Blame from Changes** (row 7): a text filter in History that hides HEAD, switch to Changes, Blame on a
      modified file → the toast *Not in the current view…*, and the view, the details tab and blame are unchanged. A
      stash preview's file row → Blame → the gutter is on, and no toast. *(Walked 2026-10-01 over CDP on a local release
      build of `18d7a3b`, scratch repo `bk-az`, filter `commit 1`. Re-walked the same day on `f3bc5fa`, the pushed
      squash: passes, and Blame from Changes under a History path filter opens the blamed file, not the filter's.)*
- [x] 7. **Details pane never blank** (row 8): a `git/git` clone, with a background loop touching a file every
      ~200 ms (so status scans keep taking the git2 lock). Grid focused, ArrowDown ×20 over CDP with a
      `requestAnimationFrame` sampler → frames with the details summary missing: 0. The same run against a build of
      `main` first, to show the difference. *(Walked 2026-10-01 over CDP: ×20 at 50 ms and at 400 ms, `main`
      (`b8f2e31`) 40 and 65 blank frames, every step blank for 1–5 frames; `18d7a3b` 0 and 0.)*
- [x] 8. **Main row for a submodule's worktree** (row 10): after `linked-fixture.sh`, `git -C "$T/linked/sub"
      worktree add -q --detach "$T/linked-wt/sub-wt"`; open `sub-wt` → the Worktrees list has the submodule
      checkout as its main row; right-click it → **Open** opens the submodule checkout. At the end, `git -C
      "$T/linked/sub" worktree remove --force "$T/linked-wt/sub-wt"`. If a local hook refuses worktrees under
      `$T/linked-wt`, put `sub-wt` in a scratch folder instead. *(Walked 2026-10-01 over CDP on a local release
      build of `18d7a3b`, the worktree in a scratch folder: the main row was `sub` at `c:/tmp/t4/linked/sub`, and
      Open added a `sub` tab on `c:\tmp\t4\linked\sub`.)*
- [x] 9. **Stashes browser opened from Changes** (row 16, D18; found in this group's first walk): in `$T/be`,
      `git stash clear`, edit `many.txt`, select a commit in History that changed other files (`side pages`), Stash
      changes… → stash it, Alt+2, Ctrl+Shift+S → the preview of stash@{0} lists only `many.txt` (as `git stash show`
      does), and its diff is `many.txt`'s. *(Walked 2026-10-01 over CDP on a local release build of `95f5b9b`: one file,
      `many.txt`, `+ bk9 edit`, as `git stash show --name-only` gives; the same after Working tree and back, and when
      opened from History. Re-walked the same day on `f3bc5fa`: passes.)*

## BL. Close-out Phase 3: the performance fixes

Plan: `docs/archive/plans/2026-10-01-phase-3-plan.md` (*Stage B — fix*; each step names its row or fix). Walked over CDP
on a local `tauri build --no-bundle` of the throwaway branch `phase-3b-time` (`phase-3b` plus Stage A's `p3` timing
lines, never pushed or merged), launched with `smoke-launch.ps1` (`docs/smoke/smoke-cdp.md`). The store folder
`%APPDATA%\dev.topher.t4gitui` is backed up before the installed app is closed, and restored byte-exact after. Fixtures:
Stage A's (`perf-synth`, `perf-git`, `perf-reset`), under `T` = `${T4_ROOT:-/c/tmp/t4}`. Judged as in Stage A: a step
fails at ≥ 250 ms on a real action, or jank (a frame gap ≥ 100 ms, or > 10 % of frames over 50 ms). Timings are taken on
Windows only; step 10 checks behavior on Linux.

_Walked 2026-10-02 over CDP on local release builds of `phase-3b-time` (Windows 11, `smoke-launch.ps1`): steps 1–9 on
`bf75367` (`phase-3b` `b6e3da6` plus the `p3` lines). Steps 1 and 6 failed; fixed (Q22, Q24) and re-walked the same
day on `420b545` (`ba6d754` plus the lines): pass. Step 10 walked 2026-10-03 in the Linux VM's session on a debug build
of the pushed `phase-3b` (`8246a97`), re-walked there on the same build after two slips (C-10); step 11 the same day
on the owner's Mac, on `8246a97` too. All eleven pass; the sub-items not exercised are named in each note. The
store was restored byte-exact after each Windows walk. The record, with the pre-squash commits mapped to `main`, is
`docs/archive/walks/2026-10-03-group-bl-walk.md`._

- [x] 1. **Refs read and merged badges** (fixes 1a, 1b), `perf-synth` and `perf-git`:
      - Commit → the sidebar's ahead count painted; checkout; cached F5. `refs read` < 250 ms each, and the commit's
        toast → sidebar painted < 250 ms.
      - A forward tip move onto a new commit no tip reaches (a fetch's shape), 5 times, a new message each time:
        `git commit-tree '<b>^{tree}' -p origin/<b> -m p3-<n>`, then `git update-ref refs/remotes/origin/<b> <new>`.
        Use the full ref name: a bare `origin/<b>` creates a stray `.git/origin/<b>`. `refs read` < 250 ms each.
      - A fetch-like move bringing a merge whose side branch forks in `origin/<b>`'s own history: check no branch tip
        sits on `origin/<b>~5` (after the 5 moves it is the tip from before this step; `at-main-1` / `at-master-1` sit
        one below it — go deeper until no tip does), then side = `git commit-tree '<b>^{tree}' -p origin/<b>~5
        -m p3-s<n>`, merge = `git commit-tree '<b>^{tree}' -p origin/<b> -p <side> -m p3-m<n>`,
        `git update-ref refs/remotes/origin/<b> <merge>`. `refs read` < 250 ms. (The quotes keep PowerShell from reading
        `{tree}` as a script block.)
      - Before any fallback walk: the merged badges on `perf-synth` read over CDP; then this build closed, the installed
        app (0.10.15) launched with `smoke-launch.ps1 -Installed` on the same ref state, its badges read: they match.
      - The installed app closed, this build relaunched: a backward tip move (`git update-ref
        refs/remotes/origin/<b> origin/<b>~1`) takes the full walk — recorded as is.
      - After (untimed): every moved `origin/<b>` back to its oid from before the step (on `perf-synth`, its local).
      - *(Walked 2026-10-02 over CDP on `bf75367`: failed on `perf-synth` — toast → sidebar 597 ms, refs read 576 ms
        after a commit, 535 ms after a forward move, 507 ms after the merge move — while `perf-git` passed (toast →
        sidebar 75 ms, forward 71, merge 74); the badges matched 0.10.15's (662 rows). Fixed (Q22: the hide-walk's
        order, a bitset loop) and re-walked the same day on `420b545`: pass. `perf-synth`: toast → sidebar 68.5 ms, refs
        read 61 after a commit, ~62 after a checkout, ~89 on F5, 74 after a forward move, 71 after the merge move;
        `perf-git` 70 / 53 / ~55 / ~72 / 59 / 63 ms; the badges match again. The backward move took the full walk, 498
        ms of a 555 ms refs read on `perf-synth`.)*
- [x] 2. **Line staging on deletions** (fix 2), `perf-synth`: stage one line of a working-tree deletion, and unstage one
      line of a staged deletion → updated < 250 ms after the click, each. *(Walked 2026-10-02 over CDP on `bf75367`:
      stage 218 ms, unstage 216 ms median (worst 220 / 221); the rebuild 4–5.5 ms, the rest the status scan and the
      reload.)*
- [x] 3. **A staged rename** (fix 2): `git mv` a file → its diff reads as a rename, and its lines unstage. After
      (untimed): `git reset --hard` in `perf-synth` (else step 4's touch recreates step 2's deleted files as empty
      Modified rows). *(Walked 2026-10-02 over CDP on `bf75367`: the staged row and its diff header read
      `src/d4/f4.txt → src/d4/f4-moved.txt`; one line unstaged in 233 ms, the index still `R100`.)*
- [x] 4. **Status through git** (fix 3, fix 2's B2 / D-10, Q12), `perf-synth`:
      - A warm edit → one scan (`p3 status`), < 250 ms.
      - Stale: the tab closed, every file touched (`git ls-files -z | xargs -0 touch`), the repo reopened → Changes
        current within the scan's time, then one `status repair` line; the scans after it (a queued one, the repair's
        rescan) start no repair, and none follows. The warm edit is kept, so the list has a real change: the commit
        panel's line counts appear < 1 s after the list, before or after the repair.
      - A file renamed on disk (no `git mv`) → a deletion plus an untracked file, line counts matching; both staged →
        one rename.
      - That rename edited on disk → its Unstaged row's external diff tool gets the staged content on the left. Needs a
        diff tool in the global git config (`diff.guitool` / `diff.tool`): use the one set; if none, back up
        `~/.gitconfig` before picking one in Settings › Diff tool and restore it after (Settings writes the real global
        config). The tool is a real window CDP can't see, so read the `LOCAL` file the app writes instead:
        `<new name's stem>.LOCAL.<ext>` in the newest folder under `%TEMP%/t4-git-ui-diff/`, holding the staged
        content (the old bug: an empty `<old name's stem>.LOCAL.<ext>`). Close the tool after.
      - With 12k changes (Stage A's row 6a setup): the counts call's `p3 changed files` line, recorded.
      - *(Walked 2026-10-02 over CDP on `bf75367`: a warm edit 89 ms, one scan per edit. Stale: the scan 4.79 s, the
        list painted with it, the counts 129 ms after the list, then one `status repair` (2.8 s), its rescan starting
        none and no other repair in the whole walk (no queued scan this time). The rename on disk read `D −2` +
        `U +2`, one `R` row once staged. The diff tool's `LOCAL` file held the staged content; it went to the owner's
        already-running VSCodium window, so the walk didn't close the tool. The 12k counts call: 9.4–10 s per call
        (one 35 s call failed), where review pass 9's bench had +12 ms — the same on `main`, recorded as an open row
        (Q23), not judged here.)*
- [x] 5. **One scan at a time** (fix 5), `perf-reset`: the `git add -u` control, the mixed reset, then `reset --hard` →
      Changes < 250 ms later than the control; no two scans overlap in the log (each `p3 status` starts — its end minus
      its elapsed — after the previous one ended). *(Walked 2026-10-02 over CDP on `bf75367`: the control 413 ms, the
      mixed reset 397 ms (worst 407), `reset --hard` 97 ms (worst 229); no overlap in the walk's 230 scans.)*
- [x] 6. **The output dock at the cap** (fix 4), `perf-git`: the dock filled to the cap (50 ops of `git log -n 5000`; it
      keeps 25,000 lines in all, Q24), 5 scroll samples → no jank. A gap ≥ 100 ms, or only the 10 % clause failing →
      put to the owner (the 25,000-line cap, Q24, is already in). *(Walked 2026-10-02 over CDP on `bf75367`, before
      the cap (50 ops, 250,100 rows): failed, one 696 ms gap in 10 samples, a major GC (Q24). Re-walked the same day
      on `420b545`, with the cap: pass — 5 ops / 25,010 rows held from op 10 on, the worst gap in 10 samples 49.2 ms,
      no frame over 50 ms; it follows the newest op, and text selects.)*
- [x] 7. **The Files tab** (fix 6a), `perf-synth`: expand, collapse and revisit < 250 ms; the first visit recorded (an
      accepted limit, B3). The pure timing script's `buildFileTree` + `compact` copy re-made from fix 6a's `fileTree.ts`
      (checked line by line) and run over CDP on the three 6a inputs; the script kept with the walk record. *(Walked
      2026-10-02 over CDP on `bf75367`: expand ~26 ms, collapse 21, revisit 28 (worst 32 / 26 / 29); the first visit
      274 ms (worst 300), recorded. The pure script: the 100k listing 35.7 ms (Stage A 141.6), every median under
      125 ms, so step 10 had no re-time to do.)*
- [x] 8. **Closing a tab stops its scan** (T7): the first stale scan of `perf-synth` (no `status repair` in the log
      since the touch). Just before the close, a `git.exe` whose command line holds `status --porcelain=v2` is listed
      (if not, the scan already ended: record "not exercised", not a pass). Close the tab → within a second no such
      process, and no `<gitdir>/index.lock`. *(Walked 2026-10-02 over CDP on `bf75367`, exercised: the scan listed
      before the close and gone at the first poll after; its `p3 status` line ended `ok=false` 5 ms after
      `closed repo`; no `index.lock`.)*
- [x] 9. **fsmonitor** (fix 3), `perf-git`: `git config core.fsmonitor true`, the repo opened and left idle a minute →
      no repeating scans in the log. After: the config removed and `git fsmonitor--daemon stop`. *(Walked 2026-10-02
      over CDP on `bf75367`: 70 s idle, no scan after the open's (one watch batch, which emitted nothing), the daemon
      running; the config removed and the daemon stopped after.)*
- [x] 10. **Linux** (the VM's remote session): `phase-3b`, pushed as a side branch on the owner's go, fetched and built
      and launched per `docs/smoke/smoke-linux.md` §1–2 (debug build, `.smoke` identifier, own `HOME`), with
      `NO_COLOR=1 … tauri-driver > $S/app.log 2>&1`. No timing lines; behavior only.
      - First, a `perf-git` open: its `opened repo` line is in `$S/app.log`. If not, rebuild without `--debug` (still
        `.smoke`), start `target/release/t4-git-ui` (§2's pid `pgrep` and §4's cleanup patterns change with it), and
        read the log under `$S/home/.local/share/dev.topher.t4gitui.smoke/logs/`.
      - Fixtures on the VM: `node docs/smoke/fixtures/perf-repo.mjs <dir>/perf-synth --files 100000` and a `perf-git`
        clone.
      - Step 4's behavior: the list is right; after the stale reopen, Changes current, then exactly one `status repair`
        line and none after — or none at all if the open's `slow status` elapsed is under 1 s or there is no
        `slow status` line (recorded as such); the deletion + untracked rows with matching counts, one rename once
        staged.
      - Step 8: no `status --porcelain=v2` in `pgrep -ax git` after the close, with the same before-the-close check.
      - Step 6: the dock at the cap scrolls and selects; `CSS.supports("content-visibility", "auto")` read in the page
        (true, or the dock recorded as working without it).
      - If any of step 7's Windows pure-timing medians is ≥ 125 ms: the same script re-timed through `wd.mjs eval`, the
        file handed over in the request.
      - *(Walked 2026-10-03 in the Linux VM's session on a debug build of `8246a97` (Ubuntu, kernel 7.0, WebKitGTK
        2.52.6, git 2.53.0; the fixtures in a folder under the home folder, since `/tmp` is too small a tmpfs there):
        `opened repo` was in `$S/app.log`, so the debug build stayed. Step 6: 5 ops / 25,010 rows, scroll, wheel and a
        4-line selection right, `content-visibility` supported. Step 4: the warm edit as git lists it; the stale reopen
        → one `status repair` (7.2 s) and none after; `D −2` + `U +2`, one `R` once staged. Step 8: the scan listed,
        then gone after Ctrl+W, no `index.lock`. That walk had two slips (a `git status` between a touch and the
        reopen, one broad-selector click), so it was re-walked the same day on the same build (C-10): steps 4 (a
        13.5 s stale scan, then exactly one repair, 0.5 s), 6 and 8 pass; step 8's first attempt was not exercised
        (the scan ended before the close), its retry passed. Not done, by the step's rule: step 4's 12k counts call and
        Q12 diff-tool check, and step 7's re-time (every Windows median under 125 ms). The re-walk's quit after step 6
        aborted WebKit's web process, open-items §X.)*
- [x] 11. **macOS** (the Mac's remote session, Q27): the pushed `phase-3b` (`8246a97`; this step's text came later, in a
      docs-only commit, and is handed over in the request) checked out detached, built with `npm ci` and
      `npm run tauri build -- --debug --no-bundle --config '{"identifier":"dev.topher.t4gitui.smoke"}'`; the commit
      built recorded. `$S` is an absolute plain folder under the home folder (not `/tmp`, `$TMPDIR`, Desktop, Documents
      or Downloads: they resolve under `/private` or raise file-access prompts), and the fixtures live under it too:
      `node docs/smoke/fixtures/perf-repo.mjs $S/perf-synth --files 100000` and a `perf-git` clone. `command -v git`
      recorded. No timing lines; behavior only.
      - **Preflight:**
        `osascript -e 'tell application "System Events" to get name of every window of (first process whose frontmost is true)'`
        runs with no error and returns a list (possibly `{}`; a UI read, so it needs both Automation and Accessibility).
        Any error stops the walk until the owner fixes it: -1743 is Automation; -25211, or -1719 whose message says
        "assistive access", is Accessibility (a bare -1719 "Invalid index" means no process was frontmost: retry once);
        -1712 is a consent prompt waiting; a key sent without Accessibility fails with 1002. And an app launched from
        the session shows a window.
      - **Launch** `<n>` (`first`, `s8`, `s9`; a redo takes a new name, `s8b`, so the earlier attempt's logs stay), from
        the repo root, each with its own log files: `rm -f $S/git-trace-<n>.log` (`GIT_TRACE` appends), then
        `NO_COLOR=1 HOME=$S/home GIT_TRACE=$S/git-trace-<n>.log nohup target/debug/t4-git-ui > $S/app-<n>.log 2>&1 &` (a
        debug build logs to stderr, in UTC; `GIT_TRACE` logs every git the app runs, in local time). The app's store,
        logs and the git global config then live under `$S/home` (WebKit's own cache may not). Before each launch,
        `$S/home/Library/Application Support/dev.topher.t4gitui.smoke/layout.json` is seeded with
        `[{"tabs":[<paths>],"active":"<one of them>"}]` — the per-launch seeds below, the paths as `realpath` prints
        them (the restore matches `active` against canonical paths). The seeded tabs opening shows the scratch `HOME`
        was honored; if they don't, stop and report, checking first for `layout.restoring` / `layout.crashed.json` in
        that folder (a killed launch makes the next one treat it as a crash and open nothing).
      - **Keystrokes** (⌘W, ⌘Q, and the redo's palette keys): one `osascript` run sets
        `frontmost of (first process whose unix id is <pid>)` to true, polls up to ~1 s until the frontmost process's
        `unix id` is `<pid>`, then sends the key — if it never is, no key is sent and the run aborts (a stray ⌘W/⌘Q
        would hit the owner's apps). Each key's time is logged in UTC
        (`node -e 'console.log(new Date().toISOString())'`). The app is quit with ⌘Q (never killed), and relaunched only
        once `layout.restoring` is gone. Other git tools of the owner's are closed during the walk.
      - **First:** seed `[{"tabs":["<perf-git>"],"active":"<perf-git>"}]`; its `opened repo` line and `probed git`
        (git's version) in `$S/app-first.log`.
      - **Step 8:** seed `[{"tabs":["<perf-git>","<perf-synth>"],"active":"<perf-synth>"}]` (`perf-synth` last, so its
        stale scan starts as the last `opened repo` line lands), every `perf-synth` file touched with the app quit, then
        the launch. One script, started with the launch: it waits for `opened repo` lines for both ids (canonical paths)
        in the launch's log and the title `T4 Git UI - perf-synth` (System Events), and polls
        `pgrep -fl 'status --porcelain=v2'` for a process whose parent is the app's pid and whose working directory is
        `perf-synth` (`lsof -a -p <pid> -d cwd -Fn`); it then records `ps -axo pid,ppid,pgid,command | grep porcelain`
        once and sends ⌘W at once. After ⌘W it polls for a second for any `status --porcelain=v2` process whose working
        directory is `perf-synth`, with no parent filter (a child the kill missed would be re-parented to launchd). A
        `perf-git` scan the tab switch starts is expected and ignored.
        - **Pass**, all read before the ⌘Q (quitting logs `closed repo` for `perf-git` too): within a second no
          `perf-synth` scan process, no `<gitdir>/index.lock`, the app still running, the title `T4 Git UI - perf-git`,
          exactly one `closed repo` line (for `perf-synth`), and no `slow status` or `status repair` line for
          `perf-synth` in the launch's log (a 100k-file stale scan that completed would log `slow status`; a killed one
          logs nothing).
        - **Not exercised** (not a pass): the process never showed (the `ps` line recorded anyway), or a `slow status`
          line for `perf-synth` is logged before the ⌘W (it then hit a later scan).
        - **⌘W closed the window instead** (macOS's default Window › Close Window item is ⌘W too; the app's own handler
          isn't proven to win in WKWebView; the last window closing ends the app): a product finding, recorded; the redo
          closes the tab through the command palette instead (⌘K is no macOS menu key; no mouse clicks on the owner's
          screen): as soon as both `opened repo` lines and the `perf-synth` title are in, before the process poll, the
          script sends ⌘K and then `Close tab` as one guarded `keystroke "Close tab"`; then, where it would send ⌘W, it
          sends only Return. In the redo, "the ⌘W" in the script and the clauses above means that Return.
        - **Redo** (either case, once): ⌘Q if still running; wait until no `git` with working directory `perf-synth` is
          left (a repair runs on after a close); seed again; touch every file again; launch `s8b`.
      - **Step 9:** seed `[{"tabs":["<perf-git>"],"active":"<perf-git>"}]`, `git config core.fsmonitor true` set before
        the launch (a config write on an open repo fires its own refresh). Within the first ~10 s after the open:
        `$S/app-s9.log` has a `watcher started` line for `perf-git` (a `watcher unavailable` line instead: "not
        exercised"), `git fsmonitor--daemon status` reports it watching and `ls -l .git/fsmonitor--daemon.ipc` shows the
        socket (if either fails: "not exercised"). No git runs in `perf-git` other than these two checks until the
        control (a `git status` or `git diff` there refreshes the index, which the app sees as a change). Pass: any
        number of `built-in: git status` lines in `$S/git-trace-s9.log` and `refs read` lines in `$S/app-s9.log` in the
        first ~10 s (the open, its refresh, the socket's creation — a refs change by `classify`'s rule), then none for
        the remaining ≥ 50 s; then a control: one line appended to a tracked file → a new `built-in: git status` line
        within ~2 s (`git checkout -- <file>` after). After: the config removed and `git fsmonitor--daemon stop`.
      - **Scope:** the walk proves close → cancel → kill on macOS. Whether the scan has children here is read from the
        recorded `ps` line (`git` may be the Xcode shim at `/usr/bin/git`); reaching a whole process group is the Unix
        unit test's (`crates/git-core/tests/status.rs`, run on macOS CI). The record says so.
      - **After:** no `t4-git-ui` or `git` process of the walk left; `$S` kept until the report is in.
      - *(Walked 2026-10-03 in the owner's Mac's session on a debug build of `8246a97`, Homebrew git 2.56.0 (not the
        Xcode shim): the first launch logged `opened repo` and `probed git`, the scratch `HOME` honored. Step 8, no
        redo: the scan listed by `ps` in its own process group, with no children; ⌘W closed the tab, not the window;
        within a second no `perf-synth` scan, no `index.lock`, the app on `perf-git`, one `closed repo`, no
        `slow status` or `status repair`. Step 9: watcher, daemon and socket up; 2 `git status` runs and 2 refs reads
        in the first 10 s, none in the next 52 s; the control edit scanned ~0.6 s later.)*

## BM. Close-out Phase 4 Stage B: the app fixes

Plan: `docs/archive/plans/2026-10-03-phase-4-plan.md` (*Part 1 — app fixes*; each row names its fix). One bullet per
row, from each row's "Walk:" line. Walked over CDP on the Windows VM (`docs/smoke/cdp.mjs`), on a local
`tauri build --no-bundle` of the Stage B commits, launched with `docs/smoke/fixtures/smoke-launch.ps1`. The store folder
`%APPDATA%\dev.topher.t4gitui` is backed up first and restored byte-exact after. Fixtures, built from the repo checkout
in this order into a fresh `C:\tmp\t4cap` (`smoke-fixtures.ps1` refuses a folder that exists, and `-Force` wipes it):
from PowerShell, `powershell -ExecutionPolicy Bypass -File docs/smoke/fixtures/smoke-fixtures.ps1 C:\tmp\t4cap` (`work`,
`other`), then in Git Bash `T4_ROOT=/c/tmp/t4cap bash docs/smoke/fixtures/irebase-fixture.sh` (`irebase`; without
`T4_ROOT` it writes to `/c/tmp/t4`), then `node docs/smoke/fixtures/perf-repo.mjs C:/tmp/t4cap/perf` (`perf`). Git steps
below run in Git Bash. Native confirms (Restore conflict) are answered from PowerShell with
`powershell -ExecutionPolicy Bypass -File docs/smoke/fixtures/smoke-dialog.ps1 -Title … -Button …`, as CDP can't click
them.

The merge conflict for 6, 7 and 10: in `work` (on `main`), right-click `conflict` in the sidebar → *Merge into main…* →
Merge (or `git merge conflict`) → `conflict.txt` conflicted; the fixture's other dirty files are untouched. After 10:
Restore conflict (as in 7) if the file is staged or unstaged with markers, then `git merge --abort` (an abort after a
stage and unstage leaves `conflict.txt` modified with markers, and a re-merge then refuses; if that happens,
`git checkout -- conflict.txt`).

_Walked 2026-10-04 over CDP on the Windows VM, on a local release build of `e13d479` (the pre-squash Stage B tip;
its app code is `7cea279`'s): all 13 pass. BM 11's row count (2 whole rows and most of a third, against the plan's
≥ 3) was accepted by the owner the same day, and its bullet reworded; BM 3, 5 and 10's bullets were clarified from
the walker's notes. The record is `docs/archive/walks/2026-10-04-group-bm-walk.md`._

- [x] 1. **The palette's input row keeps 40 px** (row 39): Ctrl+K, empty query → `.head` height 40, `.foot` keeps its
      height. *(Walked 2026-10-04 over CDP on a local release build of `e13d479`: `.head` 40 px empty and with "st",
      `.foot` 27 px both times.)*
- [x] 2. **No focus ring on the palette input** (row 34): open the palette →
      `getComputedStyle(document.activeElement).boxShadow === "none"`. *(Walked 2026-10-04: the palette input was
      `activeElement`, `boxShadow` "none".)*
- [x] 3. **`Dialog.module.css`, one batch** (rows 42 + 69), at 1440 × 900 (the Rebase canvas size):
      - the three full dialogs (Commit, Diff window, Stashes browser): each one's first Panel starts at the form's left
        edge and the title bar's bottom;
      - Interactive rebase: in `irebase` (on `main`), right-click `add a` → *Rebase main interactively from here…*
        → *Stash and continue* (the fixture is dirty) → 6 action rows plus a merge row (no dropdown); set `add a`'s
        action to `reword` so the message box shows (the canvas draws one) → "1 merge commit" near y 529, radios
        near 558, footer near 641 (the canvas values); Cancel (the tree comes back as it was);
      - a confirm dialog: right-click `mid` in the sidebar of `irebase` (or `twin-b` in `work`) → *Delete…* → the
        Delete branch dialog has no 12 px band above its text; Cancel.
      *(Walked 2026-10-04: dialogs' first Panel at dx 0 / dy 0 from the form's left edge and the title bar's bottom;
      rebase 6 action rows + 1 merge row, "1 merge commit" at y 530, radios at 559, footer centre at 641, Cancel left
      the tree as it was; Delete branch's title bottom 134 and message top 150, no 12 px band.)*
- [x] 4. **The Stashes browser's left pane fits** (row 66): Ctrl+Shift+S at the default pane width and at its 220 px
      minimum (where E2 clipped) → the list's scrollWidth equals its clientWidth, the help text wraps, "Stash N
      files" is whole. *(Walked 2026-10-04: at the default 280, list 280 = 280, help wrapped to 2 lines, "Stash 2
      files" 262 = 262; at the 220 minimum, 220 = 220, 2 lines, 202 = 202.)*
- [x] 5. **"Loading commits… 96 000"** (row 74): `perf` while it loads → the status bar reads "Loading commits… N"
      with N grouped by a plain space (U+0020) every three digits (e.g. `96 000`), not `96000`. *(Walked
      2026-10-04: "Loading commits… 2 000" → "37 000" → "73 000", the separator a plain space, U+0020.)*
- [x] 6. **No "Open commit panel" on the conflicts banner in Changes** (row 50): the merge conflict → the button in
      History, none in Changes. *(Walked 2026-10-04: History has the button, Changes has the same banner with
      none.)*
- [x] 7. **The Unstaged badge turns danger while an entry is conflicted** (row 51): the merge conflict → red; stage
      `conflict.txt` → grey; select `conflict.txt` in Staged → Restore conflict in the strip → *Restore* in the
      native confirm (`smoke-dialog.ps1 -Title "Restore conflict" -Button Restore`) to get back to conflicted for 10.
      *(Walked 2026-10-04: Unstaged badge `rgb(160,40,32)` (`--danger`) while conflicted, `rgb(168,171,176)`
      (`--bg-inset`) once staged; `smoke-dialog.ps1` Restore → back to UU.)*
- [x] 8. **The Working tree row's dashed circle** (row 67): Ctrl+Shift+S → the Working tree row's icon is the dashed
      circle (`svg.lucide-circle-dashed`), not the commit glyph. *(Walked 2026-10-04: class
      "lucide lucide-circle-dashed".)*
- [x] 9. **The branch being rebased in the status bar** (row 71): in `irebase`,
      `git checkout other; git rebase --autostash main` (the fixture ends dirty, so a plain rebase refuses; it stops
      on the `d.txt` add/add conflict) → the status bar's branch item reads `other`, not `<sha> (detached)`;
      `git rebase --abort; git checkout main` after (the autostash comes back). *(Walked 2026-10-04: status bar
      "other | 0 unstaged · 0 staged · 1 conflicted | Rebase in progress"; aborted, back on main.)*
- [x] 10. **The conflict strip** (row 54): the merge conflict at 1280 and 1000, staging `conflict.txt` before
      resolving it and then unstaging it, with the rail not forced at 1000 → the note and Restore conflict sit
      inside the strip, the header's scrollWidth ≤ its clientWidth, and the strip shows every control and wraps at
      1000. *(Walked 2026-10-04: at 1280 and 1000, the rail not forced at 1000, every state (conflicted, staged with
      markers, unstaged) had every control inside the strip and scrollWidth = clientWidth; strip heights 63/135 px
      conflicted, 33/75 px with markers, at 1280/1000.)*
- [x] 11. **Changes at 720 folds the commit options** (row 24): walked here, not at AU 6 (`:1723`) — in `work`, stage
      `src/a.txt`, `src/lib/b.txt` and `crlf-hunks.txt` first (3 staged, 3 left unstaged); Changes at 720 × 540: each
      list shows 2 whole rows and most of a third (owner-accepted 2026-10-04; the plan aimed for 3), the top row not
      clipped; ⋯ shows Amend, Signed-off-by and Sign inline, and the button reads `aria-expanded` true / false with
      no `aria-pressed`; with ⋯ open, scrolling the column to its end brings Commit fully into view (it doesn't
      scroll by itself); unstage the three after. *(Walked 2026-10-04: viewport 75 px, rows at
      100–126/126–152/152–178 against a bottom of 175 (3rd row cut by 3 px, top row not clipped) — accepted by the
      owner over the plan's ≥ 3; aria-expanded false→true→false, aria-pressed absent; column scrollTop 0 to max 102
      brought Commit from 557–585 (below the 540 window) to 455–483 (fully inside); folded, Commit at 443–471, fully
      visible.)*
- [x] 12. **The Commit dialog's author line** (row 43): the repro measured the line squeezed to 2 px on 0.10.16
      (2026-10-04); the Commit dialog at 1280 × 800 → the "<name> <email> · will commit N staged files" line is now
      painted, the buttons need no scroll, and with `git config user.name ""` run in `work` before it is opened (a
      local empty value hides the VM's global identity; libgit2 ignores `GIT_CONFIG_GLOBAL`; the author is read once
      per opened repo, so if it is open, close its tab and reopen it from recents) the "Set user.name and
      user.email" warning shows; `git config --unset user.name` after (not in `irebase`, whose local "Sam Doe"
      identity that would delete). *(Walked 2026-10-04: author line 16 px at y 718, painted, "… · will commit 0
      staged files"; column 320 = 320, no scroll; with `user.name ""` in `work`, reopened: "Set user.name and
      user.email" (role=alert); unset after.)*
- [x] 13. **No two separators side by side at the icons tier** (review pass 1): at 720 wide (the icons tier) the
      toolbar shows one separator between Push and the view switch, not two (Branch and Stash hidden). *(Walked
      2026-10-04 at 720: one separator between Push and the view switch, 4 in all.)*

## BN. Close-out Phase 5: menu marks and Option type-ahead

Plan: `docs/archive/plans/2026-10-04-phase-5-plan.md` (D6, M4). A menu row's keyboard mark is `data-kbd` on the focused
item (`src/lib/kbdFocus.ts`); read it over CDP on Windows, or through a scratch title readout on macOS (the plan's Order
step 3). Repository › **More recent** shows with more than five other recents: seed `recents.json` with seven or more
repositories first (store backed up, restored after). Bullet 4 is macOS only and needs a branch whose name starts with
an Option character (`ø-test`).

_Walked 2026-10-04 on the owner's Mac (macOS 26.7.1, input source U.S.; a `.smoke` debug build, keys through System
Events, the mouse through `cliclick`, 6 by hand with the owner's mouse) and over CDP on the Windows VM (local release
builds), on three pre-squash builds of `phase-5`: `ef1855d` (D6, M4, D7), `02c04f6` (plus D10, D11) and `cac41ed` (plus
T13, T10/T11). All eight pass on the last build each was walked on; after `ef1855d` only the submenu's open and focus
changed in menu code (D10, D11), and after `02c04f6` no menu or select code. 3 failed intermittently under `cliclick` on
`ef1855d` (the harness: triage T23), and with the owner's real mouse a click on a submenu row the hover had opened
failed 15 of 15 — fixed as D10 and walked as 6. Not reachable: 8's second display (each machine has one) and, on macOS,
8's shrink case, walked on Windows only. 1–3 and 5–7 walked again on the Linux VM on `1e58f7c` (WebKitGTK over
WebDriver, X11 with no window manager): pass; 8 there is under 8. The record is
`docs/archive/walks/2026-10-04-phase-5-macos-walk.md`._

- [x] 1. **A click never marks**: Tab to the toolbar's repository-name button (it shows the focus ring), then click it →
      the menu opens with its first item focused but not highlighted (no `data-kbd`). *(Walked 2026-10-04: on the Mac on
      `ef1855d` (twice, then 4 more) and again on `02c04f6`; on Windows over CDP on `ef1855d`, *Commit…* focused,
      `data-kbd` off.)*
- [x] 2. **A key always marks**: focus the same button, press Enter → the first item is highlighted (`data-kbd`); ↓
      moves the highlight. Escape, click a commit row (not the working-tree row), Shift+F10 → its menu opens
      highlighted. *(Walked 2026-10-04 on `ef1855d`, Mac and Windows; the names from the Windows walk: Enter marked
      *Commit…*, ↓ moved the mark to *Add remote…*; Shift+F10 on a commit row marked *Checkout (detached)*.)*
- [x] 3. **T12, the click on a marked submenu row** (scripted only): open the Repository menu, ↓ until **More recent**
      is highlighted, then click it with a press and release and no pointer move first — CDP `mousePressed` /
      `mouseReleased` with no `mouseMoved`, or `cliclick c:x,y` with no `m:`. A hand-moved mouse rests on the row and
      opens the panel by hover (150 ms) first; since D10 that passes too, but it walks BN 6's path, not this one. → the
      submenu's first row is focused, not highlighted. Pressing → instead of clicking → highlighted. *(Walked
      2026-10-04: on Windows over CDP on `ef1855d`, `02c04f6` and `cac41ed`, the first row focused and unmarked (marked
      on `a6a7a76`), → marked. On the Mac intermittent under `cliclick` on `ef1855d` (the harness, triage T23; a real
      mouse then found D10), 3 of 3 on `02c04f6`, and once more on `cac41ed`, all scripted.)*
- [x] 4. **macOS: Option-typed type-ahead**: a click doesn't focus a button on macOS, so selects are focused with Tab
      (*Keyboard navigation* on) or Option+Tab, or come focused. The Merge dialog's *Branch to merge* (focused when it
      opens): Option+o (`ø` on the U.S. / ABC layout) → the list opens on `ø-test`; Escape, then Option+↓ → the list
      opens. With the window wide enough that the branch filter is in the toolbar, in History, the filter focused:
      Option+2 → Changes; then the commit panel's *Sign this commit* select focused (open **Commit options** ⋯ first if
      the panel shows two columns): Option+1 → History. *(Walked 2026-10-04 on the Mac on `ef1855d`, input source U.S.:
      Option+o → the list on `ø-test`; Option+↓ opened it; Option+2 → Changes from the branch filter; Option+1 → History
      from *Sign this commit*.)*
- [x] 5. **A select opened by a click takes the keys** (WebKit gives a clicked button no focus): click the *Tool* select
      of Settings › Diff & merge › *Diff tool* → the list opens; ↓ / ↑ move the active option, a letter jumps to a
      match, Enter picks; reopen it with a click, click the select again → the list closes and stays closed; reopen it,
      then click elsewhere in the dialog → the list closes. *(Walked 2026-10-04: on the Mac on `ef1855d` and again on
      `02c04f6`; on Windows over CDP on `ef1855d`, the list open and the select focused, ↓ ↓ ↑ and "w" moved the option,
      Enter picked, a second click closed it for good, a click on a label closed it with the value unchanged.)*
- [x] 6. **A click on a submenu row the hover opened takes the focus in** (by hand, with a real mouse): open the
      Repository menu, rest the pointer on **More recent** until its submenu opens, then click it → the submenu's first
      row is focused (not highlighted), and ↓ moves through the submenu. Then keys first: reopen the menu, ↓ to **More
      recent** (highlighted), rest the pointer on it until its submenu opens (the focus stays on the row), then → (or
      Enter) → the submenu's first row is focused and highlighted. Last: click **More recent**, rest the pointer on
      another row until the submenu closes, then back on **More recent** until it reopens, then press ↓ → nothing in the
      submenu highlights (if the reopen had taken the focus, a row of it would). *(Walked 2026-10-04 on `02c04f6`: by
      hand on the Mac, the three parts 5 of 5, 3 of 3 and 3 of 3; on Windows over CDP (300 ms hovers, not by hand), all
      three. The first part again on `cac41ed`, both OSes. In the last part the hover close leaves the focus on `<body>`
      on both (↓ dead until Escape, measured on Windows): deferred, `docs/plans/open-items.md` §Z (triage T22).)*
- [x] 7. **The dock opens with no output yet** (triage T13): open a repository and run nothing → the dock's bar reads
      "No output yet" and its chevron is enabled; click it → the dock opens on an empty log with the `git` prompt.
      *(Walked 2026-10-04 on `cac41ed`, Mac and Windows: "No output yet", the chevron enabled, a click → an empty log
      and the prompt.)*
- [x] 8. **A torn-off window stays on screen** (triage T10/T11): with two tabs, drag one out and drop it near the
      screen's bottom-right corner → a new window opens wholly inside the screen's usable area (above the macOS Dock or
      the Windows taskbar), shrunk if the main window is bigger than that area; drop one near the top-left corner →
      likewise. With a second display (on a Mac, a Retina screen beside another), drop a tab on each display, including
      the right half of the left one → each window opens on the display it was dropped on. Close the new windows after.
      *(Walked 2026-10-04 on `cac41ed`. The Mac (1512 × 982, the Dock hidden): near the bottom-right corner → flush with
      it, near the top-left → under the menu bar, nearer the middle → at the drop. Windows (a 1920 × 1152 work area):
      the same, kept inside on the outer rect (the drawn frame stops 7 px short of the edges), and the shrink case:
      `main` at 1950 × 1230 → the new window exactly the work area. The shrink case can't be set up on macOS, which
      keeps the main window within the screen: walked on Windows only. The second-display step isn't reachable: neither
      machine has a second display. On Linux (X11, no window manager) `1e58f7c` kept every window on screen but shrank
      it to 700 × 500; fixed in `4705c6c`, which was walked on Linux (1280 × 800 kept, the corners clamped, the shrink
      case → the 1600 × 1000 screen) and on Windows ((a), a mid drop, and the shrink case with `main` maximized → the
      work area).)*

## BO. Tauri 2.12: the crate bumps, the installer's running-app check, the AppImage on X11

Plan: `docs/archive/plans/2026-10-04-tauri-2.12-plan.md` (*Verify*; N1, N3, N4 and N5 under *Decisions*). The bump moves
the crates under tear-off, window restore, single-instance, the updater and the installer (tauri 2.12.1, tao 0.37.1, wry
0.57.0, tauri-bundler 2.10.1), which unit tests and CI don't reach. Walked on a local build of the branch: the Windows
VM over CDP (the Chrome DevTools Protocol, which WebView2 exposes), the Linux VM over WebDriver (10 on its live GNOME
desktop, the folder picker by the owner's hand), and 1, 2, 6 and 7 on the Mac (the plan's D5 (a)). Local builds use the
npm CLI (`npm run tauri -- build …`, 2.12.1), never `cargo tauri`; each machine's `npx tauri --version` and
`rustc --version` (1.90 or later) are read before its first build. Each machine's store is backed up first and restored
after. Rows 11–13 are the fixes of the plan's *Triage (2026-10-05) and its fixes*, walked on a build with them.

_Walked 2026-10-05 on `102b47e` (Windows VM, Linux VM, Mac: 1, 2, 6, 7) and `75aecc3` (4's *Save as…* on all three,
and 10). Record `docs/archive/walks/2026-10-05-group-bo-walk.md`._

- [x] 1. **Launch and single-instance:** launch, open `work` → refs and status load; a second launch hands over to the
      running app.
- [x] 2. **Tear-off placement:** a tab dropped near the bottom-right corner opens wholly on screen at full size; one
      dropped mid-screen opens at the drop; on Windows, with `main` maximized, the new window is clamped to the work
      area (BN 8's three cases).
- [x] 3. **Restore:** two windows, one maximized, quit, relaunch → both come back with their tabs, the maximized one
      maximized. *(The maximized part walked on Windows only: no window manager under Xvfb on the Linux VM.)*
- [x] 4. **Plugins:** a native confirm (Discard) answers; *Copy SHA* shows the toast; *Open* a file, and *Reveal in
      folder*; *Save as…* in a commit's file menu (History › a commit › its file) opens in Downloads with the file's
      name (home when `~/.config/user-dirs.dirs` names none, Linux), and saves there.
- [x] 5. **Store:** a Settings change survives a relaunch.
- [x] 6. **Updater 2.13's check:** Settings › Check now on a build versioned 0.10.18 → "T4 Git UI 0.10.18 is up to
      date" (the check over HTTPS).
- [x] 7. **Menus:** BN 1 and BN 2 once (a click never marks the first item, a key always does).
- [x] 8. **Windows: the installer closes the running app and it comes back** (tao 0.37 exits on `WM_ENDSESSION`). The
      branch's NSIS setup, **built on the Windows VM** (`npm run tauri -- build --bundles nsis --config <file>`, the
      file holding `{"bundle":{"createUpdaterArtifacts":false}}`, as BO 10 does inline; a file because PowerShell
      mangles inline JSON quotes; UTF-8 with no byte-order mark, written with node or the Write tool, not PowerShell's
      `>` or `Set-Content`). Not code-signed, and with no updater signature no key is needed, unlike group BC's build.
      Install it first, so the app open during the next runs is the branch build (the installed 0.10.18 has tao 0.35).
      Start it with two windows, then run the same setup again:
      - (i) interactively (double-click, no flags; on the same-version page keep the default *Add/Reinstall*:
        *Uninstall* would run the uninstaller first, whose *Delete app data* box could wipe the store) → it asks to
        close the app; OK → Restart Manager closes it (`RmForceShutdown`, which sends `WM_ENDSESSION`), the install
        runs; the finish page's *Run* box → the app comes back with both windows;
      - (ii) restart it with two windows, then `setup.exe /P /UPDATE /R` → no question (passive mode), and the app
        comes back with both windows.
      Both test the `WM_ENDSESSION` exit, which a real update rarely sends: there the updater exits the app itself
      before the installer's check.
- [x] 9. **Windows: group BC's rename path, the hook's full path** (N3). First quit the branch app 8 left running, so
      nothing but 0.10.8 can answer the check (the installer runs our hook, then its own check for
      `$INSTDIR\t4-git-ui.exe`, and both show the same "T4 Git UI is running" box; 0.10.8 has no single-instance, so
      both apps could run side by side). Install the published 0.10.8 (the last under the old name `t4-git-ui`), start
      it, then run the branch's setup interactively → exactly one prompt, before the old copy is closed (only the hook
      can raise it now), then it's replaced (one install left, under `T4 Git UI`). Keep the default *Add/Reinstall* on
      the same-version page, as in 8. No prompt at all is the failure: 0.10.8's own uninstaller then closed it unasked
      (it runs with `/S`).
- [x] 10. **Linux: the AppImage stays on X11** (N1). A local AppImage of the branch, built on the Linux VM
      (`npm run tauri -- build --bundles appimage --config '{"bundle":{"createUpdaterArtifacts":false}}'`, so no
      signing key is needed there). Launched on the live GNOME session from a terminal there, with the real `HOME` and
      the session's own D-Bus, no other T4 Git copy running (single-instance would hand the launch to it), and
      `GDK_BACKEND=wayland WEBKIT_DISABLE_DMABUF_RENDERER=1` in the launching shell (the VMware guest opens blank under
      XWayland without the second). Both store folders backed up first and restored after:
      `~/.local/share/dev.topher.t4gitui` and `~/.config/dev.topher.t4gitui` (window state only, a dotfile).
      - it runs under X11: `xwininfo -root -tree | grep 'T4 Git'` (package `x11-utils`) lists the window, and
        `WebKitWebProcess`'s `/proc/<pid>/environ` shows `GDK_BACKEND=x11` (the app's own still shows what it was
        started with);
      - it renders;
      - **by the owner's hand:** the folder picker (*Open repository…*: Ctrl+O on the start screen, Ctrl+T in a
        repository window) opens on *Recent* (with GNOME's File History on), not inside the image's mount (the app
        sets `GSETTINGS_BACKEND=memory`, so a user's `startup-mode` of `cwd` can't send it there; a `usr` entry in
        the sidebar is the app's working folder, expected; the variable shows in WebKit's helper processes'
        `/proc/<pid>/environ`, not the app's own, which is its start-time one; N4). Its *Other Locations* lists the
        mounted volumes;
      - *Open* on a file in the Files list starts the host's handler;
      - **by the owner's hand:** *Save as…* in a commit's file menu opens the Save dialog in Downloads with the
        file's name, and the file saves there (N5).
      Built on Ubuntu 26.04, not CI's 22.04, so its bundled GIO modules differ from the release's: the GIO comparison
      stays with the dry run's AppImage (the plan's *Verify*). Left open: on a local Ubuntu 26.04 build the picker
      opens inside the mount (Ubuntu's `10_ubuntu-settings.gschema.override` sets `startup-mode` to `cwd`, bundled
      from the build host); decided on the dry run's CI-built AppImage. *(Walked 2026-10-05 on the release dry run's
      CI-built AppImage, run 37296029478 on `main` `e0936f6`, on the Linux VM's live GNOME session: `xwininfo` lists
      the window, `WebKitWebProcess` shows `GDK_BACKEND=x11` and `GSETTINGS_BACKEND=memory`; renders; the picker
      (Ctrl+T) opened on *Recent*, *Other Locations* listed the mounted volumes (the owner's hand); *Open* on
      `README.md` started the host's handler, with the user's `GDK_BACKEND`; *Save as…* opened in Downloads with the
      file's name and saved it byte-identical. The image bundles no `10_ubuntu-settings` override (only
      `10_gsettings-desktop-schemas`), no `libwayland-client`; `appimage-digest.py --check` ok; runtime `dd6cebe`.)*
- [x] 11. **Windows and the Mac: a second window comes back at its own rect** (N6). Each step waits about 1 s after
      the last move before Quit (the settle; a move in the last ~300 ms before Quit is lost, accepted):
      - `main` maximized and a second window at its own rect, not maximized; quit, relaunch → each back at its own
        rect, inside the work area;
      - a second window moved *after* the last tab change; quit, relaunch → at the moved rect;
      - a second window moved and resized, then maximized; quit, relaunch → back maximized, and un-maximizing
        returns it to the moved rect;
      - relaunched maximized, quit again without un-maximizing, relaunch, un-maximize → still the moved rect;
      - the Mac: a second window quit in full screen → back windowed at its last normal rect.
      On the Linux VM's harness (no window manager, so no maximize and no decorations): the second window's position
      and size. Not covered: a second monitor (none on any walking machine), and the Windows update path (a second
      window moved after its last tab change, then an update), which the v0.10.20 gate didn't exercise (one window); it
      moves to the v0.10.21 gate's Windows half (`open-items.md` §Q). *(Walked 2026-10-05 on `df14320`. Windows: 11.1 `other` at (300,150) 1100 × 700 →
      rect `{300,150,1084×661,false}`, relaunch there, `work` zoomed. 11.2 moved to (500,250) → relaunch there. 11.3
      (400,200) 1000 × 650 then maximized → rect `{400,200,984×611,true}`, relaunch zoomed, un-max → (400,200)
      1000 × 650. 11.4 quit again maximized → rect unchanged, relaunch, un-max → (400,200) 1000 × 650. Mac: 11.1
      `other` 300,200 900 × 600 → rect `{300,200,900×600,false}`, relaunch both. 11.2 moved 420,260 → there. 11.3
      200,150 1000 × 650 then zoom → rect `{200,150,1000×650,true}` (no intermediate frame), relaunch zoomed, un-zoom
      → 200,150 1000 × 650. 11.4 quit again zoomed → same rect, un-zoom → 200,150. 11.5 250,180 950 × 620 then full
      screen → rect `{250,180,950×620,false}`, back windowed there. Linux (Xvfb, no window manager, scratch `HOME`):
      `other` torn off, moved to 210,130 and sized 1000 × 700, Ctrl+Q → rect `{210,130,1000×700,false}`, relaunch
      `main` (0,0) 1280 × 800, `other` (210,130) 1000 × 700, rendered.)*
- [x] 12. **A second launch cascades from the last-focused window** (N7). A second launch → the new window offset from
      the last-focused one, at its size; with a second window in front → offset from it; with the last-focused window
      minimized → offset from another. On Windows and the Mac also with `main` maximized in front → offset and shrunk,
      not over `main`. On the Linux harness, a second launch's placement (no window manager: no maximize, focus events
      unverified). *(Walked 2026-10-05 on `df14320`. Windows: 12.1 `work` (208,208) 1296 × 839 focused → second launch
      at (240,240) 1296 × 839 = `work` + 32 at its size. 12.2 first looked like a hang: a synthetic lone Alt tap put the
      foreground window into system-menu mode (harness, not the app; see the walk record); without the Alt tap, `other`
      focused → second launch at outer (432,232) 1000 × 650 = `other` (400,200) + 32 at its size. 12.3 (focus by
      `AttachThreadInput` + `SetForegroundWindow`): `other` focused, foreground moved out of the app, `other` minimized
      → second launch at outer (240,240) 1296 × 839 = `work` + 32 at its size. 12.4 `work` maximized, focused → second
      launch at outer (16,16) 1904 × 1136, frame offset 23 px across / 16 px down from `main`'s (the invisible border
      and a shrink, not the full 32). Mac: A `work` focused (1,34 1280 × 800) → 33,66 1280 × 800; B `other` (250,180 950
      × 620) → 282,212 950 × 620; C `other` minimized → 33,66 from `work`; D `work` zoomed → 32,66 1480 × 916 (shrunk by
      32, on screen, not over `main`). Linux (real XTEST clicks): click `main` → second launch at (32,32) 1280 × 800;
      click `other` → (242,162) 1000 × 700; back to `main` → (32,32); focus tracking followed the XTEST clicks.)*
- [x] 13. **Linux: a program the AppImage starts gets the user's `GDK_BACKEND` and `GSETTINGS_BACKEND`** (N8). Run on
      a private Xvfb with a scratch `HOME`, not the live desktop: the diff tool is set in git's *global* config, so on
      the live desktop with the real `HOME` the walk would edit the walker's own `~/.gitconfig`. On the Linux VM's
      AppImage, the external diff tool pointed at a script that writes its `env` to a file (not a
      D-Bus-activated handler, whose environment comes from the session), started from the app three times:
      - the shell with `GDK_BACKEND=wayland` (10's launch recipe) → the child has `wayland`;
      - the shell without it → the child has no `GDK_BACKEND`;
      - the shell with `GSETTINGS_BACKEND=keyfile` → the child has `keyfile`.
      Each: no `T4_HOST_*` in the child, and `WebKitWebProcess` still shows `x11` and `memory`. *(Walked 2026-10-05 on
      `df14320`, a private Xvfb `:98` with a scratch `HOME`: `envdump.sh` as the diff tool; A shell with
      `GDK_BACKEND=wayland` → child `wayland`; B none → child none; C `GSETTINGS_BACKEND=keyfile` → child `keyfile`;
      each with no `T4_HOST_*` and no mount paths; WebKit's own helpers `x11` + `memory`; rendered.)*

**After BO 8 and 9:** reinstall the published 0.10.18 setup on the Windows VM, restore its store, and read the installed
exe's version (0.10.18) and signature. Otherwise the v0.10.19 gate would run the branch build's updater (2.13) instead
of 0.10.18's (2.12), and wouldn't prove what it's for.

## BP. The fix batch: focus, selection and small fixes

Plan: `docs/archive/plans/2026-10-06-fix-batch-plan.md` (Smoke group BP; each row's fix is in the Summary table). One
step per walk bullet, taking its row number, so the numbering has gaps on purpose — rows 8, 10, 11, 13 and 14 are
covered by their unit tests, not walked. Windows over CDP on a local `tauri build --no-bundle` of `fix-batch`
(`docs/smoke/smoke-cdp.md`), the store folder `%APPDATA%\dev.topher.t4gitui` backed up first and restored byte-exact
after; the Mac by the owner's Mac session; Linux under Xvfb with openbox (`docs/smoke/smoke-linux.md`, *A window
manager: openbox*). The Mac and Linux walks need `fix-batch` pushed as a side branch (its own go).

- [x] 1. **A hover close of a focused submenu drops the focus to `<body>`:** setup first — *More* exists only in the
      `icons` toolbar tier (`Toolbar.tsx:415-461`), so narrow the window to that tier first; or use *More recent*
      instead, which needs at least 6 other recents (`INLINE_RECENTS` = 5, `Toolbar.tsx:59`, used at `:243`). Windows
      (CDP) and the Mac: open *More › Branch* with a click, move the pointer to a plain row of *More*, then
      ArrowDown moves within *More*. *(Walked 2026-10-06 of `5392166` (fix D1). Windows: window narrowed to the icons
      tier; *More › Branch* → "Create branch…" unmarked; pointer to *Refresh* 500 ms → submenu closes, focus on
      *More*'s "Branch" row, unmarked; ArrowDown moves within *More*. The Mac: same shape, pointer rest 1.2 s, focus
      on "Branch", ArrowDown → "Stash…" marked. `docs/archive/walks/2026-10-06-bp-walk.md`.)*
- [x] 2. **After a dialog submits, the focus lands on `<body>`:** Windows: Tab to *Fetch options*, Enter, then Tab to
      the *Fetch* button (or the Prune checkbox), Enter — the Remote `Select` autofocuses and its own Enter would
      open its list instead of submitting (`OpsDialogs.tsx:54`; `Input.tsx:243-247`; §Q `open-items.md:504-512`,
      measured on the Windows VM) → the fetch runs, and when it ends the focus is on *Fetch options* (marked, since
      Enter submitted); the same for Pull and Push. The Mac: click *Fetch options*, submit → back on it at the end.
      Linux (openbox): click *Fetch options*, submit with the mouse, wait for the fetch to end → the focus is on it
      (ring? — D20, D29). *(Walked 2026-10-06 of `5392166` (fix D2, D20, D29; D21 deferred). Windows (keyboard):
      Fetch/Pull/Push each end with the focus marked back on their opener. The Mac: click *Fetch options*, submit
      → back on it, with a focus ring (`data-kbd=false`). Linux (openbox, mouse): submit, wait for the fetch to
      end → focus on *Fetch options*, `kbd=false`, no ring. `docs/archive/walks/2026-10-06-bp-walk.md`.)*
- [x] 3. **macOS WebKit: Enter after Escape on a click-opened menu does nothing:** D17 can't be tested on the Branch
      menu — every Branch item opens a dialog (`Toolbar.tsx:154-169`, `pickDialog`), which takes the focus. Walk the
      pointer close with an outside click, More › Refresh or the theme switch (`Toolbar.tsx:446-451`), or a Message
      history item (`MessageColumn.tsx:144-147`); not Stash › Apply/Pop latest (they disable the trigger). The Mac
      and Linux (openbox, real XTEST clicks): click Branch, Escape, Enter → the menu reopens (on Linux, a regression
      look only: WebKitGTK focuses a clicked button, measured, C1, so this row's fix shows on the Mac); click the
      chosen pointer-close trigger → no ring on the Mac (D17, D20); on Linux, a regression look: the focus is back
      on the trigger as on v0.10.20; note whether a ring shows (pre-existing if v0.10.20 shows it too); click the
      trigger, click it again → no ring on Linux (the re-entrant click); click *Fetch options*, Cancel → the focus
      is on it (ring? — D20; on Linux a regression look, same reason); click *Fetch options*, submit with the mouse,
      wait for the fetch to end → the focus is on it (ring? — D20, D29; on Linux the observer's refocus is new, so
      this step isn't a regression look there). Windows: focus back on the trigger as today (a regression look
      only). *(Walked 2026-10-06 of `5392166` (fix D3, D17, D19, D20, D22, D24, D26, D31, D32). The Mac: Branch
      click, Escape, Enter → reopens; only the outside-click pointer close walked (focus to the diff body, no ring
      on Branch); Fetch options Cancel and mouse submit → on the chevron, `kbd=false`, ring visible (D36). Windows:
      back on the trigger, no ring (an outside click on the status bar → `<body>`); a mouse submit goes `<body>` →
      Fetch options at 491 ms. Linux: back on the trigger, no ring anywhere.
      `docs/archive/walks/2026-10-06-bp-walk.md`.)*
- [ ] 4. **A row's native tooltip covers its context menu:** the Mac: hover a commit row until its tooltip shows,
      right-click → no tooltip over the menu. Linux, this recipe (the layout and clicks measured in the pre-check,
      which ran the installed AppImage under `dbus-run-session`; the smoke-build launch below is not run yet):
      - Fixture: `git init -b main`; `file-001.txt` … `file-600.txt` at the root (`for i in $(seq -w 1 600); do echo
        "line $i" > "file-$i.txt"; done`), one commit. The direct-launch setup (`smoke-linux.md` *Several windows: a
        direct launch*), with Xvfb at 1920×1200 instead of its 1600×1000 (`smoke-linux.md:213`) under openbox. `seed`
        `layout.json` with the repo as the only tab, and seed the main window maximized:
        `$S/home/.config/dev.topher.t4gitui.smoke/.window-state.json` (`mkdir -p` the folder first) =
        `{"main":{"width":1280,"height":800,"x":0,"y":0,"prev_x":0,"prev_y":0,"maximized":true,"visible":true,"decorated":true,"fullscreen":false}}`
        (the window-state plugin reads the config dir, not the data dir, and silently ignores the file if any field
        is missing; verified in the plugin source, window-state 2.5.0 `lib.rs:91-105`, `:423`, `:541`; not run —
        openbox then maximizes it to 1920×1179 at y 21, as in the pre-check). Launch by hand instead of `dlaunch`,
        which has no session bus of its own, so *Open* would reach the VM's live desktop
        (`smoke-linux.md:162-164`):
        `(HOME=$S/home DISPLAY=:99 GDK_BACKEND=x11 SSH_ASKPASS_REQUIRE=never GIT_ASKPASS= setsid dbus-run-session -- "$APP" >>$S/direct.log 2>&1 &)`;
        `killapp` still matches it (inferred). Dark theme via the toolbar toggle. X Y below are screen coordinates
        read off a root screenshot (under openbox, add the window's frame offset, `smoke-linux.md:230`).
      - The app opens in History with that commit selected; the details pane's file list (header "600 files
        changed", **Changes** tab, the default flat list). Rows 26 px apart.
      - Right-click the path text of a row near the top (file-002 … file-011) with no hover wait (`xdotool
        mousemove X Y click 3`); the menu opens downward (Copy path, *Open*, Save as…, Blame, History). Wait 1 s,
        screenshot → no tooltip over the menu (v0.10.20: the file-name tooltip, about 96×47, over *Open*'s icon and
        first letters).
      - Then the gate's click, no pause: `xdotool mousemove X Y click 1` onto *Open*'s left part (its icon and first
        letters) → the menu closes on that first click (root screenshot: no menu; G3's failure is *Open* highlighted,
        the menu still open) and *Open* runs: the handler starts (`pgrep -n gnome-text-editor` shows a new pid, not
        one there before the click; not `xdg-open`, which exits within milliseconds, `smoke-linux.md:319`); kill it
        before the next run, since a running editor gets reused (`smoke-linux.md:323`). 4 runs (v0.10.20: 0 of 4).
      *(Walked 2026-10-06 of `5392166` (fix D4, D14, D33): the Mac passed — hover 2.5 s, right-click, no tooltip over
      the menu (v0.10.20 wasn't walked the same way on the Mac, so row 4's share of the Mac pass isn't measured).
      Linux (openbox, the gate's 1920×1200 recipe) failed 0 of 4: the row's `title` IS stripped in the DOM,
      but a one-motion move-and-right-click still shows the old tooltip window — WebKitGTK reads the tooltip text off
      the motion event before `contextmenu` strips the attribute (inferred). Kept by the owner despite the Linux fail
      (D35); `open-items.md` §Z T15 and §Q's G3 row stay open with this measurement.
      `docs/archive/walks/2026-10-06-bp-walk.md`.)*
- [x] 5. **A drill-down in the Stashes browser snaps back to the stash:** Changes → Stashes browser → a stash's
      Files tab → turn Blame on before the gutter click → a gutter click on a line from an older commit → the
      browser closes, History shows that commit's Files tab with the blame on the file. *(Walked 2026-10-06 of
      `5392166` (fix D5) on Windows: stash 3 → Files → `a.txt` → Blame on → a gutter click on an older commit → the
      browser closes, History shows that commit's Files tab with Blame on. `docs/archive/walks/2026-10-06-bp-walk.md`.)*
- [x] 6. **A closed Stashes browser leaves History's pane on the stash:** History on a commit → open the browser,
      browse two stashes, Escape → the pane is back on the commit; preview a stash from the sidebar → open the
      browser from the pane's *Open browser* (`DetailsPane.tsx:310`), browse another, close → the pane is back on
      the first stash; set a compare pair, open the browser, close → the same compare is back. *(Walked 2026-10-06
      of `5392166` (fix D6, D15, D16, D27, D28; D18, D25, D30 accepted; D23 deferred) on Windows, three ways: a
      commit → browse two stashes, Escape → back on the commit; a sidebar stash preview → the pane's *Open
      browser* → browse another, close → back on the first stash; a compare pair → open the browser, close → the
      same compare. `docs/archive/walks/2026-10-06-bp-walk.md`.)*
- [x] 7. **Fast tab switching loses the grid selection:** a regression look only (D-3 never reproduced). Two tabs,
      each selected on a lower row; Ctrl+Tab ×20 quickly, then stop → both tabs keep their rows. *(Walked 2026-10-06
      of `5392166`: failed intermittently (5 of ~30 sequences) — the reselect judged a stale `null` against the
      log's post-await `complete`; fixed with a test each for reselect and reanchor, now in `8d5734e` (D37).
      Re-walked on `34dbdae`: 21 of 21 kept, 13 under added CPU load. `docs/archive/walks/2026-10-06-bp-walk.md`,
      which maps the day's hashes to the squashed ones.)*
- [x] 9. **The merge banner says "resolve conflicts" with nothing to resolve:** a `pre-merge-commit` hook that exits
      1, a conflict-free merge → the banner reads *Merge in progress — nothing to resolve…*; remove the hook, commit
      → the banner goes. *(Walked 2026-10-06 of `5392166` (fix D9, D12) on Windows: a refusing `pre-merge-commit`
      hook on a conflict-free merge shows "nothing to resolve…"; the hook removed, Commit merge clears the banner.
      `docs/archive/walks/2026-10-06-bp-walk.md`.)*
- [x] 12. **Alt+2 in the History search box does nothing:** Windows: focus History's search box, Alt+2 → Changes;
      Linux (openbox): the same with `xdotool key alt+2` → Changes (no input method under Xvfb, so whether IBus or
      fcitx claims Alt+digit stays untested); the Mac: Option+2 in the box keeps typing its character, no view
      switch; outside a text field, Option+2 still switches to Changes. *(Walked 2026-10-06 of `5392166` (fix D10,
      D13, D34). Windows: Alt+2 in History's search box → Changes. Linux (openbox): `xdotool key alt+2` → Changes
      (IBus/fcitx untested — no input method under Xvfb). The Mac: Option+2 in the box keeps typing "™", no view
      switch; outside a field it still switches. `docs/archive/walks/2026-10-06-bp-walk.md`.)*

## BQ. Checkout a remote branch whose local tracker sits elsewhere

Plan: `docs/archive/plans/2026-10-07-checkout-remote-elsewhere-plan.md` (D1–D4, D-multi, E1–E4). Fixture:
`docs/smoke/fixtures/bq-fixture.sh` (`T4_ROOT=/tmp/t4` on Linux) builds `bq`, one local branch per case, each
tracking its own `origin/<case>` from elsewhere, each case on its own file. Open `bq`; every row right-clicks the
History row of the commit carrying `origin/<case>` — the row, not the chip: once a case is checked out its chip
merges into "<case> (synced with origin/<case>)". Check outcomes in git (`git -C <fixture>/bq branch -vv`,
`rev-parse`, `branch --show-current`), not the UI's word. Windows over CDP on a local `tauri build --no-bundle`
of `checkout-remote-elsewhere` (`docs/smoke/smoke-cdp.md`, store backed up and restored); Linux under Xvfb
(`docs/smoke/smoke-linux.md`).

The records below are of the labels walked then. Since 2026-10-15 the checkout items sit in the menu's first group
as *Checkout `origin/<case>`* (*… as `<branch>`* when the names differ), the picker as *Checkout `origin/<case>`…*,
and the current branch is a candidate too; group BT walks those. The toasts read "… at origin/<case>" rather than a
short oid, the previews end in `refs/remotes/origin/<case>`, and a current branch only behind its remote (BQ 8's
`trio`) gets the *Fast-forward* row and the picker *Checkout `origin/<case>`…*.

- [x] 1. **Behind → a silent fast-forward:** `origin/behind`'s commit → the menu has *Checkout behind* and *Reset
      behind to origin/behind…*; *Checkout behind* → no dialog, a "Checked out behind at <short>" toast; `behind`
      now equals `origin/behind`, HEAD is `behind`, upstream still `origin/behind`. *(Walked 2026-10-07 of
      `201f136` on Windows (CDP) and Linux (Xvfb, XTEST): no dialog, the toast, `git checkout -B behind` in the
      dock; git agrees, upstream kept. Re-walked the same day of `3784d36` (with the moved-branch check) on both:
      same result. `docs/archive/walks/2026-10-07-bq-walk.md`.)*
- [x] 2. **Ahead → asks first:** `origin/ahead`'s commit → *Checkout ahead* → a dialog saying `ahead` is 2 commits
      ahead and they stay reachable only through the reflog, a danger *Checkout and reset*, preview
      `git checkout -B ahead --end-of-options <oid>`. Cancel → nothing moved. Again, confirm → `ahead` at
      `origin/ahead`, HEAD `ahead`, the 2 commits in `git reflog ahead`. *(Walked 2026-10-07 of `201f136` on
      Windows and Linux: the dialog text, danger button and preview as written; Cancel moved nothing; confirm →
      git agrees, the 2 commits at `ahead@{1}`. `docs/archive/walks/2026-10-07-bq-walk.md`.)*
- [x] 3. **Diverged → both counts:** `origin/diverged`'s commit → *Checkout diverged* → the dialog names 2 commits
      only on `diverged` and 3 only on `origin/diverged`; confirm → `diverged` at `origin/diverged`, HEAD
      `diverged`. *(Walked 2026-10-07 of `201f136` on Windows and Linux: both counts named, danger button; git
      agrees. `docs/archive/walks/2026-10-07-bq-walk.md`.)*
- [x] 4. **Held in another worktree → not offered:** `origin/held`'s commit → no *Checkout held* and no *Reset
      held to origin/held…* (`held` is checked out in `bq-held`); `held` unmoved. *(Walked 2026-10-07 of
      `201f136` on Windows and Linux: neither item in the menu; `held` unmoved, still in `bq-held`.
      `docs/archive/walks/2026-10-07-bq-walk.md`.)*
- [x] 5. **Two trackers → the pickers:** `origin/multi`'s commit → *Checkout local…* and *Reset local to origin/multi…*,
      no row naming `multi-a` or `multi-b`. *Checkout local…* → no branch picked, the button disabled; options read
      `multi-a — behind 1` and `multi-b — diverged 1·2`; picking `multi-a` → the button is primary and reads *Checkout*,
      `multi-b` → danger, *Checkout and reset*; confirm `multi-b` → `multi-b` at `origin/multi`, HEAD `multi-b`,
      `multi-a` unmoved. Then `git checkout main` and `git branch -f multi-b 'multi-b@{1}'` (quoted for PowerShell; the
      confirm made `multi-b` a branch here, so the reset item names `multi-a` alone until it's moved back); *Reset local
      to origin/multi…* opens the reset picker with both branches (Cancel). *(Walked 2026-10-07 of `201f136`, then
      re-walked of `3784d36` for the button label, on Windows and Linux: labels, options and button variants as written,
      *Checkout* on the `multi-a` pick; only `multi-b` moved; the reset picker lists both, Cancel moves nothing.
      `docs/archive/walks/2026-10-07-bq-walk.md`.)*
- [x] 6. **A refused checkout leaves the branch put:** `git -C <fixture>/bq checkout main`, then
      `echo edit > <fixture>/bq/shared.txt`; `origin/dirty`'s commit → *Checkout dirty* (a fast-forward, so no
      dialog) → an error toast quoting git's "would be overwritten"; `dirty` still on `main`'s commit, HEAD still
      `main`, `shared.txt` still reads `edit`. *(Walked 2026-10-07 of `201f136` on Windows and Linux: the toast,
      git's full refusal in the dock, exit 1; `dirty`, HEAD and `shared.txt` unchanged. Re-walked of `3784d36` on
      both: same result. `docs/archive/walks/2026-10-07-bq-walk.md`.)*
- [x] 7. **A branch moved while the menu is open → never moved blind:** `origin/racer`'s commit → open the menu,
      then move the branch from outside and click *Checkout racer* at once — scripted, the click within ~0.1 s of
      `git -C <fixture>/bq branch -f racer racer-next` (it was a fast-forward when the menu opened, so no dialog)
      → an error toast "racer moved since you looked — try again", no `git checkout` in the dock; `racer` still at
      `racer-next`, HEAD unchanged. At human speed (~1 s) the file watcher refreshes the open menu first, so the
      click compares the new position and opens the confirm dialog instead (1 commit only on `racer`) — also a
      pass; Cancel. Either way, reopen the menu → *Checkout racer* opens that dialog. *(Walked 2026-10-07 of
      `3784d36` on Windows and Linux: a ~1 s / ~0.3 s click got the confirm dialog (the watcher had refreshed the
      menu); a back-to-back move and click got the refusal toast, no `git checkout` in the dock, `racer` at
      `racer-next`, HEAD unchanged; reopened → the dialog. `docs/archive/walks/2026-10-07-bq-walk.md`.)*
- [x] 8. **The current branch plus two other trackers → "other local":** `git -C <fixture>/bq checkout trio`;
      `origin/trio`'s commit → *Reset trio to origin/trio…*, *Reset other local to origin/trio…* and *Checkout
      other local…*; *Checkout other local…* lists `trio-b — behind 2` and `trio-c — diverged 1·2`, not `trio`
      (Cancel); *Reset other local to origin/trio…* lists `trio-b` and `trio-c` (Cancel). Nothing moved.
      *(Walked 2026-10-07 of `3784d36` on Windows and Linux: the three items, both pickers as written; nothing
      moved. `docs/archive/walks/2026-10-07-bq-walk.md`.)*

## BR. App-wide fixes: the error toast, checkout mid-operation, the status bar's Clean

Plan: `docs/archive/plans/2026-10-08-app-wide-fixes-plan.md` (open-items §AG T7, T15, T19; T17 is a unit test only).
Fixture: `docs/smoke/fixtures/bq-fixture.sh` (`T4_ROOT=/tmp/t4` on Linux), **built fresh before row 1** — a `bq` already
walked through BQ won't match (BQ 1 leaves `behind` on `origin/behind`, BQ 8 leaves HEAD on `trio`). Rows in order, all
in `bq`. Check outcomes in git (`git -C <fixture>/bq status`, `branch --show-current`, `ls .git`), not the UI's word.
Windows over CDP on a local `tauri build --no-bundle` of `app-wide-fixes` (`docs/smoke/smoke-cdp.md`, store backed up
and restored); Linux under Xvfb with openbox (`docs/smoke/smoke-linux.md`).

- [x] 1. **The toast names the file (T7):** BQ 6's setup — `echo edit > <fixture>/bq/shared.txt`; `origin/dirty`'s
      commit → *Checkout dirty* → the error toast's detail ends "…would be overwritten by checkout: shared.txt".
      Then `git -C <fixture>/bq checkout -- shared.txt`. *(Walked 2026-10-08 of `5a88649` on Windows (CDP) and
      Linux (Xvfb + openbox, XTEST): the detail as written, git's full refusal in the dock; `dirty` and HEAD
      unmoved. `docs/archive/walks/2026-10-08-br-walk.md`.)*
- [x] 2. **Clean means a clean tree (T19):** the clean tree → the status bar shows `✓ Clean` (before the git version);
      edit any file → only `1 unstaged · 0 staged`, no `Clean`; undo the edit → `✓ Clean` again. *(Walked
      2026-10-08 of `5a88649` on Windows and Linux: as written. `docs/archive/walks/2026-10-08-br-walk.md`.)*
- [x] 3. **A merge in progress refuses every checkout (T15):** on `main`, `git -C <fixture>/bq merge --no-ff
      --no-commit ahead` (no conflict: `ahead` touches only `ahead.txt`) → the status bar reads `Merge in progress`.
      Each of these → an error toast "A merge is in progress — commit or abort it first", the merge banner stays,
      `MERGE_HEAD` still there, HEAD still `main`:
      - *Checkout* `diverged` from the sidebar's branch menu;
      - a double-click on `trio` in the sidebar;
      - *Checkout multi-a* on `multi-a`'s History row;
      - *Checkout behind* on `origin/behind`'s History row (a fast-forward: no dialog, `git checkout -B` with the
        moved-branch check, which the merge refusal comes before);
      - *Create branch…* with *Check out* ticked (no branch is created).

      Then the banner's **Commit merge** → the panel's **Commit** → *Checkout* `diverged` from the sidebar now works.
      *(Walked 2026-10-08 of `5a88649` on Windows and Linux: all five refused with the message as written — toast
      titles "Checking out <branch> failed" / "Creating <name> failed" — no dock line (git never ran), `MERGE_HEAD`
      and HEAD kept, no branch created; after the merge commit the checkout worked.
      `docs/archive/walks/2026-10-08-br-walk.md`.)*
- [x] 4. **A bisect still allows checkout (T15):** `git -C <fixture>/bq bisect start main main^` (HEAD detached on one
      of `ahead`'s commits) → *Checkout trio* on `trio`'s History row → it lands, the bisect banner stays,
      `BISECT_LOG` still there. Then `git -C <fixture>/bq bisect reset`. *(Walked 2026-10-08 of `5a88649` on Windows
      and Linux: as written. `docs/archive/walks/2026-10-08-br-walk.md`.)*

## BS. The activity bar under the toolbar, the opening overlay from the click

Plan: `docs/archive/plans/2026-10-09-activity-indicator-plan.md` (A, D; D1–D13). Fixtures: `perf-synth` and `perf-git`
(`node docs/smoke/fixtures/perf-repo.mjs <dir>/perf-synth --files 100000` and a `perf-git` clone of git.git, as in
group BL) and a small throwaway repository. Windows over CDP on a local `tauri build --no-bundle` of
`activity-indicator` (`docs/smoke/smoke-cdp.md`, store backed up and restored); Linux under Xvfb with openbox
(`docs/smoke/smoke-linux.md`); the owner's Mac session if free (D7). The open gap itself — a Recents click to the new
tab, timed over CDP on the code before the change (the plan's step 0) — is measured separately, not a row: 19–33 ms on
Windows (`docs/archive/walks/2026-10-09-bs-walk.md`).

- [x] 1. **The bar (A):** in `perf-git`, *Fetch* (a network fetch from GitHub, so it lasts) → a thin accent bar sweeps
      along the toolbar's bottom edge until the op ends; the status bar's spinner and text as before. In `perf-synth`,
      append a line to 1000 tracked files (a bare `touch` changes nothing git sees), then *Stage all* in the commit
      panel → the bar too; the panel's own bar may outlast it by the status refresh (it follows `applying`, the
      toolbar's follows `busy`, D1), not a fail; if the panel's own bar is gone within 150 ms, no toolbar bar is
      expected (D13). Idle → no bar. In the small throwaway repository, stage one file → no flash on the toolbar
      (D13; the panel's own bar has no delay and may flash). In `perf-synth`, *Unstage all*, open the commit dialog
      (it holds the commit panel, `CommitDialog.tsx:11-18`) and *Stage all* there → only the bar's 16 px ends show,
      dimmed (D9). Then `git reset --hard` in `perf-synth`. *(Walked 2026-10-09 of `41884df` on Windows (CDP), Linux
      (Xvfb + openbox, XTEST) and macOS: the bar on the toolbar's edge during the fetch and *Stage all*, faded in
      after 150 ms, none for a one-file stage (macOS by frame bursts); under the commit dialog only its 16 px ends,
      dimmed — measured on Windows, hit-tested on Linux, and on macOS thin: one frame with a dim left end, none in the
      other two runs. `docs/archive/walks/2026-10-09-bs-walk.md`.)*
- [x] 2. **Reduced motion (A):** Windows: Settings › Accessibility › Visual effects › *Animation effects* off, or CDP
      `Emulation.setEmulatedMedia` with `prefers-reduced-motion: reduce`; the Mac: System Settings › Accessibility ›
      Display › *Reduce motion* → a fetch shows the bar after the delay, still, full width, half opacity. Linux: not
      walked (how WebKitGTK reads it under the harness is unverified). *(Walked 2026-10-09 of `41884df` on Windows
      (CDP media emulation) and macOS (Reduce motion, restored after): the bar after the delay, still, full width,
      half opacity. `docs/archive/walks/2026-10-09-bs-walk.md`.)*
- [x] 3. **Opening (D):**
      - Close `perf-synth`'s tab (keep two others open, so the tab strip stays shown), then open it again from the
        toolbar's Recents → `perf-synth`'s tab open and active, no overlay left behind. On Windows, timed, three runs:
        step 0's click listener, installed again on this build, and a MutationObserver on `document.body`
        (`subtree: true`; the scrim is portalled there, `BusyOverlay.tsx:17`, found by its text, since it is
        `role="status"` like the status bar). Pass: in every run the scrim arrives in an earlier MutationObserver
        callback than the tab (without D both come in one React commit, so one callback; this holds however fast the
        open). Record click → scrim and click → tab per run; where tab − scrim exceeds 150 ms the overlay was visible
        before the tab. On Linux and the Mac (the gap unmeasured there), by eye: the overlay shows, or doesn't for a
        fast open, then clears.
      - Open a repository already in a tab (the palette's Recents list it) → no overlay left behind, that tab active.
      - A repository open in another window (two windows; Linux under openbox) → no overlay left behind, that window
        forward.
      - A Recents entry whose folder was deleted (open a throwaway repository, close its tab, delete the folder) → the
        "Couldn't open repository" toast, no overlay left behind.

      *(Walked 2026-10-09 of `41884df` on Windows, Linux and macOS: all four bullets as written. The scrim came in an
      earlier observer callback than the tab in every timed run — on Windows 2–3 ms against 21–23 ms, so never
      visible before the tab; on Linux (a debug build) the open took about 1 s and the *Opening perf-synth…* card
      showed over the previous tab. `docs/archive/walks/2026-10-09-bs-walk.md`.)*
- [x] 4. **The palette keeps its input (found on the BS walk's follow-up, S3):** open the command palette (Ctrl+K or
      its toolbar button), click a group header (e.g. "Views") with the mouse, then type → the list filters; click
      the footer line ("↑↓ navigate · ↵ run · Esc close"), then press Esc → the palette closes. Reopen it: right-click
      a header, then type → it filters; press on a header, drag out over the dimmed backdrop and let go, then type →
      it filters and the palette stays open. Press Tab, then Shift+Tab, then type → the focus stays in the input
      and it filters. Clicking an option still runs it. *(Walked 2026-10-09 on Windows with real mouse and keyboard
      input, on `perf-synth` (about 690 options) and a small repository: every step as written — the click steps of
      `86e2032`, the Tab steps of `9ebd391`. A header pressed inside the scrolled list moved the focus to `<body>`,
      not the list, and the release gave it back to the input. `docs/archive/walks/2026-10-09-bs-walk.md`.)*

## BT. "Checkout `origin/x`" in the commit menu's first group

Plan: `docs/archive/plans/2026-10-15-checkout-remote-first-group-plan.md` (P1–P4, F1, RA, RB, RC, RX). Fixture:
`docs/smoke/fixtures/bq-fixture.sh` (`T4_ROOT=/tmp/t4` on Linux), **built fresh before row 1** — a `bq` already walked
through BQ or BR won't match. Rows in order, all in `bq`; each right-clicks the History row of the commit carrying
`origin/<case>`, as in BQ. "The first group" is everything above the menu's first separator. Check outcomes in git
(`git -C <fixture>/bq branch -vv`, `rev-parse`, `branch --show-current`), not the UI's word. Windows over CDP on a
local `tauri build --no-bundle` of `checkout-remote-first-group` (`docs/smoke/smoke-cdp.md`, store backed up and
restored); Linux under Xvfb with openbox (`docs/smoke/smoke-linux.md`).

- [x] 1. **Placement (P1, P4):** on `main`, `origin/diverged`'s commit → the first group reads *Checkout
      origin/diverged*, *Checkout (detached)*, *Reset main to here…*; below it *Reset diverged to origin/diverged…*
      and no checkout row. *Checkout origin/diverged* → a dialog titled "Checkout origin/diverged", both counts
      named, preview `git checkout -B diverged --end-of-options refs/remotes/origin/diverged`. Cancel → nothing moved.
      *(Walked 2026-10-15 of `b16246d` on Windows (CDP) and Linux (WebDriver, openbox): as written, "2 commits only on
      diverged, 3 only on origin/diverged"; `diverged` unmoved. `docs/archive/walks/2026-10-15-bt-walk.md`.)*
- [x] 2. **A picker, then one tracker named (F1):** `origin/multi`'s commit → *Checkout origin/multi…* → a dialog titled
      "Checkout origin/multi", options `multi-a — behind 1` and `multi-b — diverged 1·2`; Cancel. Then
      `git -C <fixture>/bq branch --unset-upstream multi-b` (no longer a tracker) → the same commit → *Checkout
      origin/multi as multi-a* → no dialog, a "Checked out multi-a at origin/multi" toast; `multi-a` at
      `origin/multi`, HEAD `multi-a`. Then `git -C <fixture>/bq checkout main`. *(Walked 2026-10-15 of `b16246d` on
      Windows and Linux: as written; the dock ran `git checkout -B multi-a --end-of-options refs/remotes/origin/multi`,
      `multi-b` unmoved. `docs/archive/walks/2026-10-15-bt-walk.md`.)*
- [x] 3. **Fast-forward (RB):** `git -C <fixture>/bq checkout behind` (2 behind `origin/behind`) → `origin/behind`'s
      commit → the first row is *Fast-forward behind to origin/behind*; no *Checkout origin/behind*, no *Merge…*, no
      *Rebase behind onto…*; one *Reset behind to origin/behind…*, in the first group. *Fast-forward…* → no dialog, a
      "Fast-forwarded behind to origin/behind" toast, `git merge --ff-only --end-of-options refs/remotes/origin/behind`
      in the dock; `behind` at `origin/behind`, HEAD `behind`, upstream still `origin/behind`. *(Walked 2026-10-15 of
      `b16246d` on Windows and Linux: as written. `docs/archive/walks/2026-10-15-bt-walk.md`.)*
- [x] 4. **Already in the current branch (RX), one Reset row (RA):** `git -C <fixture>/bq checkout ahead` (2 ahead of
      `origin/ahead`) → `origin/ahead`'s commit → *Merge origin/ahead into ahead…*, *Rebase ahead onto origin/ahead…*
      and *Cherry-pick <short>…* greyed, each hovering "Already in ahead"; *Revert <short>…* not greyed; no row moved
      as they greyed. The first group has *Checkout origin/ahead* and *Reset ahead to origin/ahead…* (RC: both kept),
      and no Reset row for `ahead` below it. Escape. *(Walked 2026-10-15 of `b16246d` on Windows and Linux: as
      written; a MutationObserver on the items' positions saw none move as the three greyed (Linux: 0 ms vs 12 ms;
      Windows: watched ~1.5 s). `docs/archive/walks/2026-10-15-bt-walk.md`.)*
- [x] 5. **The current branch ahead → asks (P2):** the same commit → *Checkout origin/ahead* → a dialog titled "Checkout
      origin/ahead" saying `ahead` is 2 commits ahead, a danger *Checkout and reset*, preview `git checkout -B ahead
      --end-of-options refs/remotes/origin/ahead`; confirm → a "Checked out ahead at origin/ahead" toast; `ahead` at
      `origin/ahead`, HEAD `ahead`, the 2 commits in `git reflog ahead`. *(Walked 2026-10-15 of `b16246d` on Windows
      and Linux: as written; `ahead@{1}` the old tip. `docs/archive/walks/2026-10-15-bt-walk.md`.)*
- [x] 6. **The current branch behind → silent, and git sets the upstream (P2, P3):** `git -C <fixture>/bq checkout
      racer`, then `git -C <fixture>/bq branch --unset-upstream` (a short-name tracker: no counts, so no
      fast-forward row) → `origin/racer`'s commit → no *Fast-forward…*; *Checkout origin/racer* → no dialog, a
      "Checked out racer at origin/racer" toast; `racer` at `origin/racer`, and `branch -vv` shows it tracking
      `origin/racer` again. *(Walked 2026-10-15 of `b16246d` on Windows and Linux: as written, `branch -vv` shows
      `[origin/racer]`. `docs/archive/walks/2026-10-15-bt-walk.md`.)*
- [x] 7. **Fast-forward beside other trackers (RB):** `git -C <fixture>/bq checkout trio` (1 behind) → `origin/trio`'s
      commit → *Fast-forward trio to origin/trio* first, then *Checkout origin/trio…*, which lists `trio-b — behind 2`
      and `trio-c — diverged 1·2`, not `trio` (Cancel); *Reset trio to origin/trio…* in the first group, *Reset other
      local to origin/trio…* below. Nothing moved. Then `git -C <fixture>/bq checkout main`. *(Walked 2026-10-15 of
      `b16246d` on Windows and Linux: as written; the `trio*` branches' `branch -vv` identical before and after.
      `docs/archive/walks/2026-10-15-bt-walk.md`.)*

## BU. The diff viewer: the hunk header on ↑, a click moves the blame cursor, the drill-down's line, full headers

Plan: `docs/archive/plans/2026-10-17-diff-viewer-polish-plan.md` (S1, S2, S2b, S6; D1–D7). Beside AL (Blame) and F / AD
(staging) in subject, but on a fixture of its own. Windows VM over CDP on a local
`tauri build --no-bundle` of `diff-viewer-polish` (`docs/smoke/smoke-cdp.md`: other instances closed, store backed up
and restored, `smoke-launch.ps1`, `cdp.mjs`). Linux and macOS: not walked (D5 (a)).

Fixture, built in Git Bash on the VM, in a fresh repo `C:\tmp\t4\bu` (deleted after the walk, with row 13's clone
`C:\tmp\t4\bu-clone`):

- commit 1: `bu.txt`, 400 lines `line NNNN of the BU fixture, …`, padded to the length row 5 needs; `r.txt`, 100
  lines `r line NNN`;
- commit 2: 5 lines inserted after `bu.txt`'s line 10, lines 100–110 (now 105–115) edited, so blame has two commits
  and commit 1's lines below 10 sit 5 lower; `r.txt` renamed to `r2.txt` with 5 lines inserted at its top;
- unstaged: every 20th line of `bu.txt` edited, plus lines 300–340 replaced (one hunk taller than the pane).

A console.error / warn and unhandledrejection hook installed before row 1; the app log read for WARN / ERROR after.

- [x] 1. **↑ shows the header (S1):** Changes › `bu.txt` → click the first change → ↓ ×40 → ↑ one press at a time to
      the top. *Pass:* at every press the cursor row is focused and in view. At every press that lands on a hunk's
      first change, that hunk's `@@` row is wholly inside the region (its rect top ≥ the region's). Back at the top,
      scrollTop is 0. Record scrollTop per press.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. ↓×40 to 312−, ↑×41; every press focused
      and in view, every first-change press had its `@@` row whole; scrollTop 0 at the top.
      `docs/archive/walks/2026-10-17-bu-walk.md`.)*
- [x] 2. **Another context (S1, D1 (B)):** Settings › diff context 8 → row 1 again → the same pass. Context back to 3.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. scrollTop 5201 ×13, then pairs 4992 …
      384, 0, 0; header at 0, cursor at 204, then 184. Context back to 3.)*
- [x] 3. **A hunk taller than the pane (S1):** wheel-scroll to the bottom of the 300–340 hunk and click its last added
      line (a click doesn't reveal). Then ↑ one press at a time. *Pass:* the cursor stays pinned to the top edge while
      header-to-cursor is taller than the region. On the first press where it fits, the header jumps to the top once,
      with the cursor in view below it. Record scrollTop per press.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. Clicked 340+ at st 3800; the cursor
      pinned at top 0 while st fell 20 a press to 3180; at 326− header-to-cursor 624 > region 619; the next press
      (325−, 604) fit: st 2576 once, header at 0, cursor at 584.)*
- [x] 4. **A click doesn't scroll (S1):** wheel-scroll so a hunk's `@@` row is just above the top edge, click a fully
      visible change of that hunk → scrollTop unchanged. Double-click a word on a change row near the top → that word
      is selected (`getSelection()`), on the clicked line.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. Header `@@-237` at top −30 (st 2054);
      click on 240− (top 54): st unchanged, cursor there. Double-click on 240+'s "0235" selected "0235 " on that row.)*
- [x] 5. **The header in full (S6):** at `--inner 1280x800`, first measure the Changes diff column's width and the
      headers' text width. The fixture's line length is set so a header's text falls between (row width − ~170 px)
      and the row width; rebuild with another padding if it doesn't. Read every `@@` row in view while nothing is
      hovered: the header element's `scrollWidth` and `clientWidth`. *Pass:* `scrollWidth ≤ clientWidth` on the
      branch, where the installed 0.10.24 (`-Installed`, the same reading) has `scrollWidth > clientWidth`; both
      readings recorded. Hover a header → Stage hunk and Discard hunk show over its right end. Stage hunk → the hunk
      moves to the staged list. There, hover → Unstage hunk → back. Tab from a change row to the buttons → they show
      while focused.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. Diff column 345, header text 304 px.
      Branch: four headers scrollWidth 319 / clientWidth 319; installed 0.10.24 on the same fixture: 304 / 151. Hover
      showed the buttons (opacity 0 → 1, w 169); Stage hunk and Unstage hunk round-tripped; Tab and Shift+Tab showed
      them. The `@@ -297,47` text (330 px) is wider than the row, so it is cut on the branch too: outside the row's
      design range.)*
- [x] 6. **A click moves the blame cursor (S2):** History › commit 2 › Files › `bu.txt` → Blame → click line 50's
      text. *Pass:* line 50 has `aria-selected="true"` and `tabindex=0`; ↓ → line 51.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. Line 50: `aria-selected=true`,
      `tabindex=0`, focused; ↓ → 51.)*
- [x] 7. **Text selection kept (S2, D3 (a)):** drag across a word inside line 60 → the cursor on line 60, the
      selection non-empty. Drag from line 70 to line 72 → the selection kept, the cursor still on 60; ↓ → line 61.
      Right-click line 80 → the menu → Escape → the cursor on 80, as before.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. Drag in "0055" → cursor 60, selection
      " 005". Drag 70→72 kept the selection, cursor still 60; ↓ → 61. Right-click 80 → Escape → cursor 80.)*
- [x] 8. **Gutter click on the commit on screen (S2, D2 (a)):** on commit 2, click line 110's gutter (commit 2's own
      hunk). *Pass:* the grid stays on commit 2, nothing reloads, the cursor is on line 110, scrollTop unchanged.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. No remount, st 2000 before and after,
      cursor 110.)*
- [x] 9. **The drill-down keeps the line (S2b, D6):** on commit 2, scroll so line 200 is mid-view; note its text and
      its `y`. Click its gutter (commit 1's hunk). *Pass:* the grid selects commit 1; the Files tab shows `bu.txt`,
      blame on. The line with the same text (line 195 in commit 1, git's original line) has the cursor and the focus
      (`document.activeElement`), at the same `y` ±20 px. ↓ → the next line.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass, pane h 251. Line 200 at y 115 → commit
      1, `bu.txt`, blame on; cursor and focus on 195 at y 115 (Δ0), st 3765; ↓ → 196.)*
- [x] 10. **Enter and *Select in graph* (S2b):** back on commit 2: the cursor on line 250 by keys → Enter → commit 1,
      line 245, as row 9. Back again: right-click line 300 → *Select in graph* → line 295. Then right-click line 110
      (commit 2's hunk, its own line 110) → *Blame parent* → commit 1. *Record* the line with the cursor and its
      text, with no pass line to meet (D7 (b): expected near commit 1's line 110, an approximation). The cursor and
      the focus are in the view.
      *(Walked again 2026-10-17 of `6f1ca92b`, after the parser and clamp fixes: recorded. Enter → 245, Select in
      graph → 295, both at the clicked y. Blame parent from line 110 (commit 2's second hunk) is now enabled →
      commit 1 line 110, whose text is commit 1's line 105: D7 (b)'s approximation, 5 lines off. From line 13 →
      line 13 at y 231 (the clamp).)*
- [x] 11. **A rename (S2b):** commit 2 › `r2.txt` → Blame → line 50's gutter → commit 1's `r.txt`, line 45 with the
      cursor.
      *(Walked again 2026-10-17 of `6f1ca92b`: pass, `r.txt` line 45 at the clicked y. A renamed file's later
      commit-1 hunk couldn't be checked: the fixture has only one commit-1 hunk in `r2.txt`.)*
- [x] 12. **The diff window (S2b):** commit 2 › Files › `bu.txt` › Open diff window → Blame → line 200's gutter.
      *Pass:* the window's view lands on line 195 with the focus inside the window, not in the pane behind.
      *(Walked again 2026-10-17 of `6f1ca92b`: pass. The pane behind (251 px) now shows its cursor line at y 231 (=
      h − 20) before and after the window closes.)*
- [x] 13. **A tab switch doesn't carry the line (S2b):** the same repo can't have two tabs (`openTab` only switches to
      the existing one, `tabsStore.ts:100-103`), so tab B opens a clone: `git clone C:/tmp/t4/bu C:/tmp/t4/bu-clone`
      (forward slashes: Git Bash eats unquoted backslashes). Same oids and paths, another repo id. In B, commit 1 ›
      Files › `bu.txt` at the top. In tab A, drill down as row 9 (to commit 1's `bu.txt`). Switch to B. *Pass:* B's
      view stays at line 1, scrollTop 0, its cursor on line 1. This checks the `restore` clear: the switch clears
      `revealLine` before any repo comparison could run, so the `repoId` check itself is covered by the unit tests
      only.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. Clone opened as tab B by seeding
      `layout.json` and relaunching (the native open dialog can't be driven). B: commit 1 `bu.txt`, blame on, cursor
      1, st 0. A: line 200 (y 109) gutter → commit 1 line 195 at y 109. Switch to B: st 0, cursor on line 1.)*
- [x] 14. **The Stashes dialog route (S2b, the plan's *For triage* T2):** stash an edit to `bu.txt` (`git stash`),
      open the Stashes dialog → the stash → Files › `bu.txt` → Blame (on) → a commit-1 line's gutter. *Record:* the
      dialog closes, History shows commit 1 with the cursor on the line; where the focus is (expected: the Stashes
      opener, not the view). Then `git stash pop`, not `drop`: the stash holds the fixture's unstaged edits too,
      which a re-walk of rows 1–5 needs.
      *(Walked again 2026-10-17 of `6f1ca92b`: recorded. The cursor line lands on screen (pane 251 px, y 231); focus
      on the "Manage stashes" opener (T2, accepted).)*
- [x] 15. **Read-only diffs unchanged (S1, S6):** History › commit 2's diff of `bu.txt`, unified and split, and the
      diff window → headers in full, no buttons; ↑ / ↓ scroll the region as before.
      *(Walked 2026-10-17 on a Windows VM build of `a0c64572` over CDP: pass. Unified `@@-8,6` 684/684, split 684/684,
      diff window `@@-97,17` 897/897 (scrollWidth/clientWidth). ↓×3 then ↑: scrollTop 0 → 120 → 80 in all three;
      installed 0.10.24 the same.)*

## BV. A reloaded diff keeps the same line at the top

Plan: `docs/archive/plans/2026-10-17-diff-scroll-anchor-plan.md` (D1–D5). The same `DiffBody` as BU, on a fixture of its
own. Windows VM over CDP on a local `tauri build --no-bundle` of `diff-scroll-anchor` (`docs/smoke/smoke-cdp.md`: other
instances closed, store backed up and restored, `smoke-launch.ps1`, `cdp.mjs --inner 1280x800`, readings through
`--eval`). Linux: walked on 2026-12-25 on a release build of `a74d120c`, over WebDriver under Xvfb with openbox
(`docs/smoke/smoke-linux.md`), with the per-frame recorder `docs/smoke/recorder.js` in place of the 10 ms one
(`docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`). macOS: not walked (D5 (a)).

Fixture: `docs/smoke/fixtures/bv-fixture.sh` in Git Bash on the VM (`T4_ROOT`, default `/c/tmp/t4`), a fresh repo
`C:\tmp\t4\bv` (deleted after the walk):

- `a.txt` and `w.txt`, 2000 lines `line N` each, committed;
- a commit `ws` that changes every 10th line of `w.txt`: the odd tens get a trailing space, the even tens become
  `line N changed` (a commit, because Ignore whitespace is off while staging);
- every 10th line of `a.txt` changed to `line N changed`, left unstaged.

Each step reads scrollTop; the top row (the row under the scroller's top edge, with its two line numbers or its header
text); how many pixels of that row are scrolled off; and, through each reload, the 10 ms recorder from the #32 walk
(`docs/archive/walks/2026-10-16-npm-group-32-walk.md`: blank, gap and overlapping rows). A console.error / warn and
onerror hook installed before row 1; the app log read for WARN / ERROR after. Git appends a function-context suffix to
each hunk header (`@@ -817,7 +817,7 @@ line 816`): the headers below are the `@@ … @@` part, and the walk matches that
prefix. The numbers assume 184 px hunks (a 24 px header and 8 rows of 20 px: six context lines, the deleted line and the
added one); if the walk reads another hunk height (a font or zoom setting), it recomputes them from the measured one and
says so.

- [x] 1. **Whitespace, unified:** History › `ws` › `w.txt`. At scrollTop 15 000, Ignore whitespace on → scrollTop
      7 456, top row the deleted line 820, 12 px off. Off → 15 000, the same row.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass, pane H 251, hunks 184 px (24 + 7 ×
      20). 15 000 → 7 456 → 15 000, top row the deleted 820, 12 px off each time.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass, pane H 251, hunks 184
      px (24 + 8 × 20). 15 000 → 7 456 → 15 000, top row the deleted 820, 12 px off each time.)*
- [x] 2. **A hidden line:** at 14 816 (top row: the deleted line 810), on → 7 360, top row the header
      `@@ -817,7 +817,7 @@`. Off → 14 904, the same header.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass. 14 816 (deleted 810, 12 px off) →
      7 360, header `@@ -817,7 +817,7 @@ line 816` at 0 → off: 14 904, the same header. The app shows git's suffix.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. 14 816 (deleted 810,
      12 px off) → 7 360, header `@@ -817,7 +817,7 @@ line 816` at 0 → off: 14 904, the same header.)*
- [x] 3. **Split view, and the dialog:** the same commit in Split view, at 13 380 (top row: line 820's pair, 12 px off;
      split hunks are 164 px). Ignore whitespace on → 6 656, the same pair, 12 px off; off → 13 380. Then the same in
      **Open diff window**: the dialog's view gives the same numbers, and after closing it the pane's view does too.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass. Pane, dialog (H 696) and the pane
      again after Close: 13 380 → 6 656 → 13 380, the 820 pair 12 px off in all three.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. Pane, dialog (H 696)
      and the pane again after Close: 13 380 → 6 656 → 13 380, the 820 pair 12 px off in all three.)*
- [x] 4. **An edit above:** Changes › `a.txt` (unstaged). At 12 000 (top row: context line 657, 16 px off), insert 7
      lines right after `line 100 changed` from a shell (+140 px; after line 101 would add a context row and merge two
      hunks) → the reload → 12 140, top row old 657 / new 664, 16 px off. Restore the file → 12 000, 657 / 657.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass, H 643. 12 000 (657/657, 16 px) →
      12 140, 657/664, 16 px → restore → 12 000, 657/657.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. 12 000 (657/657, 16
      px) → 12 140, 657/664, 16 px → restore → 12 000, 657/657.)*
- [x] 4b. **The same, with the focus held (F1):** after a click on `line 670 changed` (in view), so the cursor sits
      there with the focus. Edit → 12 140; the recorder sees one scrollTop change. `document.activeElement` is still
      that line, and it is in view. Then ↓ → the cursor moves to the next change, the deleted `line 680`, at
      12 552–12 572 after the edit. With the diff region H px tall (read `clientHeight`): for H ≥ 432 it is in view and
      scrollTop stays 12 140; otherwise scrollTop becomes 12 572 − H, the line on the bottom edge. Restore the file.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass, H 619. Edit: one scrollTop change,
      12 000 → 12 140; focus still `line 670 changed` (12 388–12 408), in view. ↓ → deleted `line 680` at
      12 552–12 572, in view, scrollTop 12 140. Restore → 12 000.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass, H 619. Edit: one
      scrollTop change, 12 000 → 12 140; focus still `line 670 changed` (12 388–12 408), in view. ↓ → deleted `line 680`
      at 12 552–12 572, in view, scrollTop 12 140. Restore → 12 000.)*
- [x] 4c. **The cursor pushed below the view, then Space (pass 3, F6):** at 12 000, click `line 670 changed`
      (12 248–12 268) so the cursor sits there with the focus; the click selects it too. From a shell, insert 40 lines
      right after `line 660 changed`: inside the top row's own hunk, so the anchor goes by line number, and the
      cursor's hunk is pushed down 800 px. The reload → scrollTop stays 12 000, top row context line 657, 16 px off.
      The cursor line now sits at 13 048–13 068: wholly below the view while H ≤ 1 048, and at least partly below it
      while H < 1 068. Space, for any H < 1 068 → scrollTop 13 068 − H, with `line 670 changed` on the bottom edge,
      shown unselected (`aria-selected="false"`); `document.activeElement` is `line 670 changed`. A second Space
      selects it again; then restore the file.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass. Click → selected, focused,
      12 248–12 268, H 619. Insert 40 → 12 000 kept, 657/657, 16 px; the cursor line at 13 048–13 068, out of view.
      Space → 12 425 = 13 068 − 643 (unselecting hid the selection bar, so H became 643), the line on the bottom
      edge, `aria-selected="false"`, focused. Second Space → selected again; the bar came back (H 619) and covers the
      line.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. Click → selected,
      focused. Insert 40 → 12 000 kept, 657/657, 16 px; the cursor line at 13 048–13 068, out of view. Space → 12 425 =
      13 068 − 643, the line on the bottom edge, `aria-selected="false"`, focused. Second Space → selected again, H 619,
      and 12 449 = 13 068 − 619: the line sits just above the bar, not under it.)*
- [x] 5. **Stage the hunk at the top (D3):** at 11 960 (the header of line 660's hunk at the top), hover → Stage hunk
      → the unstaged diff stays at 11 960 with `@@ -667,7 +667,7 @@` at the top. Then
      `git -C <fixture>/bv reset -q a.txt` → the staged hunk comes back above → 12 144, the same `@@ -667,7 +667,7 @@`
      header still at the top.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass. Stage hunk → `git diff --cached`
      `@@ -657,7 +657,7 @@`; the view stays 11 960, `@@ -667,7 +667,7 @@` at 0. Reset → 12 144, the same header.)*
      *(Walked 2026-10-18 on a Windows release build of `38d55fab` over CDP: pass, twice. A, `line 670 changed`
      selected first; B, nothing selected. Both: 11 960 kept, `@@ -667,7 +667,7 @@` at 0; `[data-cursor]` and the focus
      on the deleted `line 670`; `line 670 changed` `aria-selected` true in A (its selection outline is the ring the
      first walk saw), false in B. Reset → 12 144, the same header.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. Stage hunk →
      `git diff --cached` `@@ -657,7 +657,7 @@`; the view stays 11 960, `@@ -667,7 +667,7 @@` at 0. Reset → 12 144, the
      same header.)*
- [x] 5b. **Enter on selected lines, with the focus held (F1, F2):** at 11 960, click `line 660` (the deleted line)
      and press Enter → it is staged alone. The hunk's text changes, so the anchor goes by line number, to the same
      hunk's header: the view stays at 11 960 with `@@ -657,6 +657,7 @@` at the top, and the recorder sees no scroll
      from the cursor. Then `git -C <fixture>/bv reset -q a.txt` → back to `@@ -657,7 +657,7 @@`.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass. Enter → `git diff --cached` is
      `-line 660` alone; 11 960 kept, `@@ -657,6 +657,7 @@` at 0, no scrollTop change. Reset → `@@ -657,7 +657,7 @@`.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. Enter →
      `git diff --cached` is `-line 660` alone; 11 960 kept, `@@ -657,6 +657,7 @@` at 0, no scrollTop change. Reset →
      `@@ -657,7 +657,7 @@`.)*
- [x] 5c. **Keys on a hunk button (triage T8):** at 11 960, click `line 660` (the deleted line), so it is selected.
      Shift+Tab twice: the header's Discard hunk, then its Stage hunk (the header comes before its lines; plain Tab
      goes on to the next hunk's buttons) → Stage hunk has the focus, the buttons shown. Space → `git diff --cached`
      shows the whole `@@ -657,7 +657,7 @@` hunk (both lines), not a toggle of the line. Then
      `git -C <fixture>/bv reset -q a.txt` (→ 12 144). Back at 11 960, again: click `line 660`, Shift+Tab twice,
      Enter → the whole hunk staged, not `-line 660` alone. Reset.
      Then a key press after a reload (pass 7, a), H the region's `clientHeight` with no selection bar (643 in the first
      walk), read before the click: set scrollTop to 12 198 − H, so the header `@@ -667,7 +667,7 @@` (12 144–12 168) is
      in view and its first change, the deleted `line 670` (12 228–12 248), wholly below the bottom edge. Click
      `line 660 changed` (12 064–12 084), then Space to unselect it. From a shell, insert 7 lines right after
      `line 100 changed` (as row 4) → the reload → scrollTop 12 338 − H, the focus still on `line 660 changed`. Tab →
      that header's Stage hunk (now 12 284–12 308, in view). Enter → `git diff --cached` shows the `@@ -667,7 +667,7 @@`
      hunk, and the recorder sees one scroll, to 12 388 − H: `line 670` on the bottom edge, focused. The stage's own
      reload then moves nothing (the deleted `line 680` takes that row). Reset, restore the file.
      Then Ctrl+Enter with nothing selected (pass 11), set up as (pass 7, a): scrollTop 12 198 − H, click
      `line 660 changed`, Space to unselect it, insert the 7 lines after `line 100 changed` → the reload → 12 338 − H.
      Tab → the `@@ -667,7 +674,7 @@` header's Stage hunk. Ctrl+Enter → scrollTop stays 12 338 − H (the recorder sees no
      scroll), and `document.activeElement` is still that Stage hunk. `git diff --cached` shows the
      `@@ -667,7 +667,7 @@` hunk staged, or nothing (the walk records which; `cdp.mjs` sends Ctrl+Enter with no
      character, so a CDP walk shows nothing; that a real key gives no click on Windows is reasoned). If it is staged,
      the button was clicked, and the scroll and focus play out as (pass 7, a)'s Enter instead. Reset, restore the file.
      Then Ctrl+Enter (pass 7, b): at 11 960, click `line 660`, so it is selected; Shift+Tab twice to its Stage hunk;
      Ctrl+Enter → `git diff --cached` shows `-line 660` alone, not the whole hunk (reasoned: on Windows the button gets
      no click from Ctrl+Enter either way; the unit test covers the keydown's cancel). Reset.
      *(Walked 2026-10-18 on a Windows release build of `38d55fab` over CDP: pass, H 643. Shift+Tab ×2 → Discard hunk,
      then Stage hunk, buttons shown. Space, and then Enter → the whole `@@ -657,7 +657,7 @@` hunk staged each time.
      Pass 7, a: 11 555; after the edit 11 695, focus on `line 660 changed`; Tab → Stage hunk (12 284–12 308); Enter →
      `@@ -667,7 +667,7 @@` staged, one scroll to 11 745, the stage's reload moved nothing. Pass 11: Ctrl+Enter →
      nothing staged, 11 695 kept, the focus on Stage hunk. Pass 7, b: Ctrl+Enter → `-line 660` alone.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: not a pass. Shift+Tab from
      the clicked line moved no focus, so the two Shift+Tab parts did not run as written; with Stage hunk focused by
      script instead, Space and then Enter staged the whole `@@ -657,7 +657,7 @@` hunk, and Ctrl+Enter with `line 660`
      selected staged `-line 660` alone. Pass 7, a: pass on the third run, H 643: 11 555; after the edit 11 695, focus
      on `line 660 changed`; Tab → Stage hunk (12 284–12 308); Enter → `@@ -667,7 +667,7 @@` staged, one scroll to
      11 745 (in the first two runs the recorder counted no scroll, ruled a measuring fault). Pass 11: Ctrl+Enter →
      nothing staged, 11 695 kept, the focus on Stage hunk. A probe the same day reads it (reasoned) as stuck only after
      a mouse press inside the line, until the focus next moves; `docs/plans/open-items.md` §BQ.)*
- [x] 6. **Context lines:** Settings › Diff & merge › context 10, with `a.txt` at 12 000 → 14 460, top row context line
      657, 16 px off. Back to 3 → 12 000.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass. 12 000 → 14 460, 657/657, 16 px →
      back to 3 → 12 000, 657/657.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. 12 000 → 14 460,
      657/657, 16 px → back to 3 → 12 000, 657/657.)*
- [x] 7. **What must not change:** another file → scrollTop 0; `touch a.txt` → nothing moves for 4 s; every recorder
      sample through rows 1–6 (4b, 4c, 5b and 5c included): 0 blank, 0 gap, 0 overlap; the console hook catches nothing;
      the app log shows 0 WARN and 0 ERROR.
      *(Walked 2026-10-18 on a Windows release build of `c87ecc2c` over CDP: pass. `base` › `a.txt` at 5 000 →
      `w.txt` → 0. `touch` → 386 samples over 4 s, scrollTop unchanged. Rows 1–6: 6 758 samples, 0 blank, 0 gap,
      0 overlap. Console hook empty; app log 0 WARN, 0 ERROR.)*
      *(Walked 2026-10-18 on a Windows release build of `38d55fab` over CDP, for rows 5 and 5c: pass. Row 5: 1 120
      samples, 5c: 4 475, 0 blank, 0 gap, 0 overlap. Console hook empty; app log 0 WARN, 0 ERROR.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. `base` › `a.txt` at
      5 000 → `w.txt` → 0. `touch` → 270 frames over 4.4 s, scrollTop unchanged. Rows 1–6 (of 5c, the parts that ran),
      read with the per-frame recorder `docs/smoke/recorder.js`: 0 blank, 0 gap, 0 overlap in every answer. Console hook
      empty; app log 0 WARN, 0 ERROR.)*
- *Observation, no box (D2 (a)):* Unified ↔ Split at 15 000 → scrollTop 0, recorded as it is.
  *(2026-10-18, `c87ecc2c`: Unified → Split at 15 000 → 0; Split → Unified at 15 000 → 0.)*

## BW. The History / Changes view per tab

Plan: `docs/archive/plans/2026-10-17-per-tab-view-plan.md` (D1–D6, Design 11). Windows VM over
CDP (`docs/smoke/smoke-cdp.md`), on a local `npm run tauri -- build --no-bundle`, launched with `smoke-launch.ps1`.
Linux and macOS: not walked (no window, restore or Rust code changes; the change is in stores that run the same on
every webview, reasoned). Set-up, with every build closed and in this order:

- Copy the store folder (`%APPDATA%\dev.topher.t4gitui\`) aside first, before anything below writes to it; copy it
  back after the walk, with every build closed, then `cmp`.
- `smoke-fixtures.ps1 -Root C:\tmp\t4bw` (`C:\tmp\t4bw\{work,other}`, with the `slow` remote), a root of its own:
  `-Force` over `C:\tmp\t4` would empty it, and it holds fixtures that need the network to rebuild. Delete
  `C:\tmp\t4bw` after the walk. It leaves `work` with six changes (`smoke-fixtures.ps1:275-305`), so set `work` to
  exactly two tracked edits: `git -C C:\tmp\t4bw\work stash -u`, then append a line to `hunks.txt` and to
  `src\a.txt`.
- `third`: `git init C:\tmp\t4bw\third`, then `git -C C:\tmp\t4bw\third commit --allow-empty -m init`.
- `perf-small`, deep enough to scroll (row 10; `work` has about 20 commits):
  `node docs/smoke/fixtures/perf-repo.mjs C:\tmp\t4bw\perf-small --commits 1000 --branches 5 --files 100`.
- First open, so `third` and `perf-small` are in Recents (rows 3 and 10): with the app closed, seed `layout.json`
  with one window, tabs `work`, `other`, `third`, `perf-small`, active `work`, written as `smoke-cdp.md:96-104`
  says (a file tool, the app's own spelling: backslashes, lowercase `c:\…`), and delete any `layout.restoring`.
  Launch; every opened tab lands in Recents (`App.tsx:213`). Close `third`'s and `perf-small`'s tabs.
- During rows 7 and 12, for cross-window drags: the drop hit-tests the topmost OS window at the drop point, so keep
  the target window topmost there (no terminal over it) and drop at a point outside the source window's own rect.

Every measurement carries `document.title`. Pass = the view each tab shows, read by
`[role="grid"][aria-label="Commits"]` present (History) or the Changes bar's text present (Changes), and the switch's
`aria-pressed`.

*(Walked 2026-10-17 of `022fd549` on Windows: rows 1–12 as written, row 10 recorded (the details split back at its
default, focus on `<body>` after each switch); fixtures under `-Root C:\tmp\t4bw`, as the set-up now says.
`docs/archive/walks/2026-10-17-bw-walk.md`. Rows 7 and 12 walked again 2026-10-17 of `c81833b5`, after the drop-slot
fix changed the path they walk: as written, every dropped tab appearing first at its caret slot.)*

- [x] 1. **Each tab its own view:** `work` and `other` open. In `work` Alt+2 → Changes. Ctrl+Tab → `other` in
      History. Ctrl+Tab → `work` in Changes. Ctrl+1 / Ctrl+2 and a strip click give the same.
- [x] 2. **Each writer on the active tab only:** with `other` in History, in `work` (from History each time): the
      toolbar switch's Changes; the palette's *Changes*; a working-tree row click; Enter on it. Then from Changes: the
      bar's ×; Alt+1; the palette's *History*; a file row's *History*; a file row's *Blame*. After each, `work` shows
      the view the action names and `other` still shows History when switched to.
- [x] 3. **New tab (D1 (a)):** `work` in Changes, open `third` from the toolbar's Recents → `third` in History; back
      to `work` → Changes. Open `work` again from Recents → its tab, still in Changes.
- [x] 4. **Close:** `work` in Changes, `other` in History, `work` active; close `work`'s tab → `other` in History.
      Reopen `work` → History.
- [x] 5. **Auto-close (AY 1 with a second tab):** `other` in Changes (its tree clean: the empty state), `work` active
      in Changes with two edits; stage both and commit → `work` back to History; Ctrl+Tab → `other` still in Changes.
- [x] 6. **Rail (D4 (a)):** window at 1280 wide, `work` and `other` both in History; Ctrl+Shift+` in `work` → rail;
      Ctrl+Tab → `other` on the rail too; Alt+2 there → the sidebar per the width (Changes has no override).
- [x] 7. **Two windows (D3 (a)):** `work` in Changes, `other` in History, `third` in Changes, one window. Drag
      `third` out of the strip → a new window with `third` in History; the first window's tabs keep their views. Drag
      `third` back onto the first window's strip → adopted, in History; the other two keep theirs. *Move to new
      window* on `work` (in Changes) → History in its new window. (Drag gestures as in `smoke-cdp.md` *A tab dragged
      into another window*.)
- [x] 8. **Restart (D2 (a)):** two windows with tabs in both views; quit; relaunch → every tab in History, the active
      tabs and windows as left. `layout.json` has no key it didn't have before (only `tabs`, `active`, `rect`).
- [x] 9. **The start screen (D1 (a)):** set-up from where row 8 leaves things: close the secondary window (its `×`);
      in the main window close every tab but `work` (open `work` from Recents if it was in the closed window). Alt+2
      in `work`, close its tab → the start screen. Open `other` from Recents → History. (Closing a secondary window's
      last tab closes the window, `tabsStore.ts:163`, and a repository open elsewhere focuses that window instead,
      `:103`, hence the order.)
- [x] 10. **Remount on Ctrl+Tab (accepted limits, Design 11):** open `perf-small` and `work` from Recents;
      `perf-small` in History, scrolled to about row 50 with a commit selected and the details split dragged up;
      `work` in Changes. Ctrl+Tab through the strip (it goes in strip order) back to `perf-small` → its same rows and
      selection. Record, without pass or fail: where the details split comes back, and `document.activeElement` after
      each switch.
- [x] 11. **Rail across views (D4 (a)):** window at 1280 wide; `work` in History with Ctrl+Shift+` → rail; `other`
      in Changes with no override. Ctrl+Tab to `other` → the full sidebar (the width's choice); Ctrl+Tab on, in strip
      order, to `work` → the rail again.
- [x] 12. **A tab dropped mid-operation waits for it** (§AH): from where row 10 leaves window 1 (`other`,
      `perf-small`, `work`), *Move to new window* on `work` → window 2 with `work` alone; window 1 keeps `other` and
      `perf-small`; open `third` there from Recents. In window 2, `work` in Changes, Fetch via the **▾ beside Fetch**
      from the fixture's `slow` remote (its upload-pack sleeps 60 s). While it runs, drag `third` from window 1's
      strip onto window 2's. Pass: window 2 stays on `work` (title, view, the fetch still running) and an info toast
      *Waiting to open* reads *third opens when the current operation or dialog closes*; window 1 loses `third`.
      When the fetch ends (or **Cancel** ends it sooner: expand the dock with Ctrl+` first, as `smoke-test.md` §5's
      `slow` fetch does), `third` opens in window 2 at the caret's slot, active, in History.
      - **A dialog:** in window 2 open Settings (Ctrl+,), then drag `perf-small` from window 1 onto window 2's
        strip. Pass: the same toast, Settings stays open and nothing opens; close Settings → `perf-small` opens in
        window 2, active, in History.
      - **Commit & Push:** slow the commit with group BB's hook, made longer (15 s, not BB's 6: the cross-window drag
        is a scripted real pointer, group AS): `printf '#!/bin/sh\nsleep 15\n' >
        C:/tmp/t4bw/work/.git/hooks/pre-commit` (Git Bash). In window 2 switch to `work`, append a line to
        `hunks.txt`, stage it, write a summary, press **Commit & Push**, and inside the hook's 15 s drag `other`
        (window 1's last tab: drag it by the toolbar's repository button, group AS) onto window 2's strip. Pass: the
        same toast; the commit lands and Push opens for `work`; `other` doesn't open while Push is up; close Push
        without pushing → `other` opens in window 2, active, in History. Delete the hook afterwards, and the walk
        record says it did.

## BX. The view switch keeps the top line, whitespace follows another window, the bar, Escape

Plan: `docs/archive/plans/2026-10-18-diff-viewer-deferred-plan.md` (D1, D2, D4). The same `DiffBody` as BV, on a fixture
of its own. Windows VM over CDP on a local `tauri build --no-bundle` of `diff-viewer-deferred`
(`docs/smoke/smoke-cdp.md`: `smoke-launch.ps1`, `cdp.mjs --inner 1280x800`, readings through `--eval`). Linux: walked on
2026-12-25 on a release build of `a74d120c`, over WebDriver under Xvfb with openbox (`docs/smoke/smoke-linux.md`): `bx`
copied from `bv` in a fixtures root of its own, a scratch home in place of the store backup, the per-frame recorder
`docs/smoke/recorder.js` and a frame sampler (`docs/archive/walks/2026-12-25-bv-bx-linux-walk.md`). macOS: not walked
(D4 (a)).

Fixture: `docs/smoke/fixtures/bv-fixture.sh` in Git Bash on the VM (`T4_ROOT=/c/tmp/t4`), then
`rm -rf /c/tmp/t4/bx && cp -r /c/tmp/t4/bv /c/tmp/t4/bx` (both `bv` and `bx` deleted after the walk), so the two
repos, their tabs and their windows have different names. `cdp.mjs` picks a window by its title (`CDP_TITLE="- bv"` /
`"- bx"`, `smoke-cdp.md:129`).

Readings as BV: scrollTop, the top row, the 10 ms recorder, the console.error / warn and onerror hook (installed in
`bx`'s window too once it exists, and read at the end of row 3, because its window closes in 6b), the app log read for
WARN / ERROR after. The numbers assume BV's 184 px hunks (164 in split); if the walk reads another height, it
recomputes them and says so.

The store folder is backed up before launch and restored after (`smoke-cdp.md:84-89`): BX writes `layout.json` and adds
`bx` to the recents. `bx` is a fresh copy, not in the recents: `layout.json` is seeded with both tabs in one window
(`smoke-cdp.md:96-104`), `bv` active. Before row 1: Settings › Diff & merge › "Ignore whitespace by default" off, then
close Settings (an open dialog blocks the window's shortcuts, `useShortcuts.ts:39`); the store folder is the real one,
so the default may be on.

- [x] 1. **AO4, Unified → Split:** `bv`, History › `ws` › `w.txt` at 15 000 (deleted 820, 12 px) → Split → 13 380,
      line 820's pair, 12 px off.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass, pane H 238. 15 000 (deleted 820,
      12 px off) → Split → 13 380, the 820 pair, 12 px off.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass, pane H 238. 15 000
      (deleted 820, 12 px off) → Split → 13 380, the 820 pair, 12 px off.)*
- [x] 2. **AO4, Split → Unified:** at 13 380 → Unified → 15 000, the deleted line 820, 12 px off.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass. 13 380 → Unified → 15 000, the
      deleted 820, 12 px off.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. 13 380 → Unified →
      15 000, the deleted 820, 12 px off.)*
- [x] 3. **AO3, another window:** the default is off (setup). Make `bx` the active tab and tear it off into a window of
      its own (Ctrl+Shift+N). In `bv`'s window (`CDP_TITLE="- bv"`), `ws` › `w.txt` at 15 000, whitespace off. In
      `bx`'s window (`CDP_TITLE="- bx"`), Settings › Diff & merge › "Ignore whitespace by default" on → `bv`'s toggle
      shows on and its diff reloads to 7 456, the same row. Off again → 15 000. Close Settings; read `bx`'s console
      hook.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass. Set on in `bx`'s window → `bv`'s
      toggle on, its diff reloaded to 7 456, the same row; off → 15 000, the same row. `bx`'s console hook empty.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. `bx` torn off with a
      real Ctrl+Shift+N. Set on in `bx`'s window → `bv`'s toggle on, its diff reloaded to 7 456, the same row; off →
      15 000, the same row. `bx`'s console hook empty.)*
- [x] 4. **AR1, the keyboard:** `bv`, Changes › `a.txt`, nothing selected; H = the region's `clientHeight` with no bar
      (643 in BV). At 12 000, click `line 670 changed` (12 248–12 268), Space to unselect it (as BV 4c); set scrollTop
      (`--eval`) = 12 268 − H (11 625 at H 643), so it sits on the bottom edge; Space → the bar shows, scrollTop =
      11 649 (12 268 − (H − 24)), the line in view and focused. Then Space to unselect it, so nothing is selected;
      scrollTop set (`--eval`) so the cursor line is out of view below but within about 20 rows (the overscan is 30, so
      it stays mounted); `document.activeElement` still the line → Space → the bar shows, scrollTop unchanged.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass, H 643. 11 625 → Space → 11 649, the
      line in view and focused. 11 405 (the line about 10 rows below the view) → Space → 11 405 kept, the line
      selected.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass, H 643. 11 625 → a real
      Space → 11 649, the line in view and focused. 11 405 (the line 10 rows below the view) → Space → 11 405 kept, the
      line selected.)*
- [x] 4b. **AR1, Shift+↓ from the bottom edge (an observation; change review pass 1):** Space to unselect row 4's line
      (the selection's anchor stays on it), so nothing is selected; scrollTop (`--eval`) = 12 248 − H (11 605 at H 643),
      so the deleted `line 670` (12 228–12 248) sits on the bottom edge; ↑ onto it (the cursor moves, nothing scrolls);
      Shift+↓ → the added `line 670 changed` alone selected (the range runs from the anchor to itself), the bar shows,
      the cursor on it. With a requestAnimationFrame sampler of the line's and the bar's rects (a 10 ms one can miss a
      single frame), record whether the line sits under the bar in any frame, and where scrollTop ends (reasoned: under
      it for about a frame, then 11 649, its bottom − (H − 24)). The box is ticked when the end state has the line in
      view; a flash is triaged.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: the end state passes, 11 649 with `line 670
      changed` alone selected; the line sat under the bar for two frames first (11 625 at 10 ms, H 619): W1, fixed after
      the walk.)*
      *(Walked 2026-10-20 on a Windows release build of `eb447e70` over CDP: pass, twice: 11 605 → 11 649 in one frame,
      no frame under the bar.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass: a real Shift+↓, 11 605
      → 11 649 in one change, `line 670 changed` alone selected; no frame under the bar in 114 sampled frames.)*
- [x] 5. **AR1, the mouse (D2 (a)):** Space to unselect row 4's line, so nothing is selected; the cursor line (from row
      4) on the bottom edge (`--eval`, as row 4); click it → selected, the bar shows, scrollTop = its bottom − (H − 24),
      the line in view. Then Space to unselect it, so nothing is selected; another changed line (not the cursor) on the
      bottom edge; click it → the same.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass, no frame under the bar. 11 625 →
      click → 11 649; the deleted `line 680` on the edge at 11 789 → click → 11 813.)*
      *(Walked 2026-10-20 on a Windows release build of `eb447e70` over CDP: pass, no frame under the bar: 11 625 →
      11 649, 11 789 → 11 813.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass on the second run, no
      frame under the bar: 11 625 → click → 11 649; the deleted `line 680` on the edge at 11 789 → click → 11 813. Real
      clicks at a point; the first run's clicks missed the line and count for nothing.)*
- [x] 6. **AR2, the Changes view:** select 3 lines by keyboard (click a deleted line, Shift+↓, then plain ↓ into the
      next hunk and Space: every `a.txt` hunk has two changed lines, Shift+↓ stops at the hunk's edge, and `cdp.mjs`
      can't Ctrl+click) → Escape → the bar gone, `aria-selected` false on all, the focus on the cursor line. Escape
      again → nothing changes.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass. `line 680`, Shift+↓, then ↓ and Space
      on the deleted `line 690`: 3 selected. Escape → none selected, the bar gone, H 643, the focus on the cursor line;
      Escape again → no change.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. The deleted
      `line 680`, Shift+↓, then ↓ and Space on the deleted `line 690`: 3 selected. A real Escape → none selected, the
      bar gone, H 643, the focus on the cursor line; Escape again → no change.)*
- [x] 6b. **A tab drag:** close `bx`'s window (Ctrl+W) and reopen `bx` from Repository › recents as a tab in `bv`'s
      window, then make `bv` active. Lines selected in `bv`'s `a.txt`; a one-off script in a single CDP session presses
      on the `bx` tab, moves down off the strip (the drag detaches), sends Escape, and releases there, not over a tab
      (`cdp.mjs` releases within each step; the pattern of `smoke-cdp.md:115-118`) → the drag cancels, `bv` is still the
      active tab, and the lines stay selected (reasoned: the press focuses the tab). Record where the focus was.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass. The focus on the `bx` tab once
      pressed, then `<body>` off the strip, after Escape and after the release; `bv` still active, the 2 lines still
      selected, no new window.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. `bx`'s window closed
      with a real Ctrl+W, `bx` reopened from the recents as a tab. The focus on the `bx` tab once pressed, then `<body>`
      off the strip, after Escape and after the release; `bv` still active, the 2 lines still selected, one window.)*
- [x] 7. **AR2, a dialog:** the commit dialog on `bv` with `a.txt`'s diff; select a line → Escape → selection cleared,
      the dialog still open; Escape → the dialog closes.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass. Escape → the dialog's selected line
      cleared, the dialog open, the focus on the line; Escape → the dialog closed, the main view's selection kept.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass. Escape → the dialog's
      selected line cleared, the dialog open, the focus on the line; Escape → the dialog closed, the main view's
      selection kept.)*
- [x] 8. **What must not change:** BV rows 1–6 again in short (whitespace, context, an edit, a stage keep the top
      line); recorder 0 blank / gap / overlap through rows 1–7; console hook empty; app log 0 WARN / 0 ERROR.
      *(Walked 2026-10-19 on a Windows release build of `13d6b50f` over CDP: pass. Context 12 000 → 14 460 → 12 000; the
      edit 12 140 → 12 000; the stage keeps 11 960, the reset 12 144. The recorder ran through rows 1–4 and 8 (4b–7 used
      frame samplers instead): 0 blank / gap / overlap; console hook empty; app log 0 WARN / 0 ERROR.)*
      *(Walked 2026-12-25 on a Linux release build of `a74d120c` over WebDriver under Xvfb: pass, as totals: BV's rows
      were walked on the same build the same day (group BV above) and not walked again here. The recorder through rows
      1–7: 0 blank / gap / overlap; the frame samplers of 4b and 5: no frame under the bar; console hooks empty; app log
      0 WARN / 0 ERROR.)*

## BY. The new HEAD after a commit, a moved tab's state, a tab's diff and scroll, the line above the scrollbar

Plan: `docs/archive/plans/2026-10-21-tabs-grid-deferred-plan.md` (AP2, AO1, AO5, AO6, AO7); walk record
`docs/archive/walks/2026-10-22-by-walk.md`. Windows VM over CDP on a local `tauri build --no-bundle` of
`tabs-grid-deferred` (`docs/smoke/smoke-cdp.md`: `smoke-launch.ps1`, `cdp.mjs --inner 1280x800`, readings through
`--eval`), all rows. Linux VM (`docs/smoke/smoke-linux.md`, under openbox): rows 3 and 4's *Move to new window* and
tear-off (D5 (a)). macOS: not walked.

Fixtures: `docs/smoke/fixtures/bv-fixture.sh` in Git Bash on the VM (`T4_ROOT=/c/tmp/t4`) for rows 1–2 and 5–7, plus,
for the window moves, a repository with more than 500 commits: AW's `c:/tmp/t4/big-repo-clone` (10 956 commits) on
Windows, any repository that size on Linux. The moved tab is that one, so a selected commit and a top row below the
first screen survive a text filter. Rows 1–2 commit into `bv`; the walk deletes it after.

The store folder is backed up before launch and restored after (`smoke-cdp.md:84-89`). Readings: `document.title` with
every one, the grid's top row (`--eval` on its scroller), the selected row's oid against `git rev-parse HEAD`, and the
app log read for WARN / ERROR after.

- [x] 1. **AP2, the commit panel:** `openCommitPanel` (the working-tree row selected), commit everything → History shows
      the new HEAD selected, with its details.
      *(Walked 2026-10-22 on a Windows release build of `548925d1` over CDP: pass. The tree clean, back in History on
      its own, the new HEAD selected at row 0 with its details, `git log` HEAD the same.)*
- [x] 2. **AP2, what stays:** a partial commit keeps the working-tree row. With the old HEAD selected in History, a
      commit from the commit dialog moves the selection to the new HEAD. With an older commit selected, it stays.
      *(Walked 2026-10-22 on a Windows release build of `548925d1` over CDP: pass, all three.)*
- [x] 3. **AO1, *Move to new window*:** on the big repository, a draft, a text filter, a selected commit below the first
      screen and the Changes view → the new window has all four, and back in History its grid at the same top row.
      Again from a background tab, and with the working-tree row selected and no filter (the two can't coexist). Again
      from the History view: the new window opens in History at the same top row (the unit test pins the count's raise;
      the walk can't tell it from timing). Keep the top row well inside the first 1000 rows, a screen or more short of
      row 1000: past that is an accepted gap (`open-items.md` §Q), so a lost row there is not a fail.
      *(Walked 2026-10-22 on a Windows release build of `548925d1` over CDP: pass, all four, on a 1500-commit stand-in
      for the big clone (gone from the VM), top rows 150–300. And on a Linux debug build of `548925d1` under openbox:
      pass, all four, on a 538-commit clone, top rows 80–120.)*
- [x] 4. **AO1, the other ways:** the same by a drag onto another window's strip, by a tear-off, and by a one-tab
      window's toolbar drag onto another window. The two drops onto a window are Windows only (`window_at` finds no
      window elsewhere, `src-tauri/src/commands/window.rs`), so Linux walks the tear-off alone.
      *(Walked 2026-10-22 on a Windows release build of `548925d1` over CDP: pass, all three ways; the torn-off window
      moved into the work area. And on a Linux debug build of `548925d1`: the tear-off passes; the toolbar drop moved
      nothing, as expected off Windows.)*
- [x] 5. **AO5, History:** a History tab on its third file, scrolled down; Ctrl+Tab away and back → the same file, the
      same top line. Again with a commit made in that repository from a terminal while the tab is in the background.
      *(Walked 2026-10-22 on Windows release builds of `548925d1` and `49482200` over CDP: pass both times, 4 010 kept,
      the recorder 0 → 4 010 directly.)*
- [x] 5b. **AO5, a path filter:** History filtered to the commit's third file, another file clicked and scrolled down;
      Ctrl+Tab away and back → still that file at the same top line, not the filtered one.
      *(Walked 2026-10-22 on a Windows release build of `49482200` over CDP: pass, 3 010 kept.)*
- [x] 5c. **AO5 / AO6, another file at the top:** a diff scrolled down, another file clicked and left at the top;
      Ctrl+Tab to a tab with a same-named file scrolled down, and back → the file at the top, not that tab's offset.
      *(Walked 2026-10-22 on a Windows release build of `49482200` over CDP: pass, 0 kept against the other tab's
      8 010.)*
- [x] 5d. **AO5, a switch during the reload:** under the path filter, a click on another commit and Ctrl+Tab away
      before its file list lands; back → the filtered file selected, not the first.
      *(Walked 2026-10-22 on a Windows release build of `49482200` over CDP: pass, three runs with Ctrl+Tab 53–82 ms
      after the click, each away before the list landed.)*
- [x] 6. **AO6, Changes:** the same for the Changes diff, between a tab on a staged file and one on an unstaged file,
      both ways.
      *(Walked 2026-10-22 on Windows release builds of `548925d1` and `49482200` over CDP: pass both times, 8 010 and
      6 010 kept both ways.)*
- [x] 7. **AO7, the line above the scrollbar,** where ↓ moves a cursor: the Changes view's staging diff (History's
      diff scrolls natively) and the file content view with blame on.
      - A staging diff wider than the pane (a horizontal scrollbar from the start): ↓ to a line below the edge stops
        with the line flush above the scrollbar; the bar shown and hidden keeps it so.
      - The scrollbar coming after the mount with no resize: an unstaged file's staging diff that fits, then a long
        line appended to the file, so the watcher's reload keeps the body mounted and the scrollbar appears; the same
        ↓. This is the content-box callback the jsdom tests can't show.
      - The same after narrowing the split until a fitting diff doesn't fit.
      - The file content view (Files tab, blame on, a wide file): the same ↓.

      *(Walked 2026-10-22 on a Windows release build of `548925d1` over CDP: pass, all four, each ↓ one scroll with
      the line flush above the scrollbar.)*

## BZ. A failed open's landing, the output dock per tab

Plan: `docs/archive/plans/2026-10-30-tabs-dock-deferred-plan.md` (AO2, AP3); walk record
`docs/archive/walks/2026-10-30-bz-walk.md`. A failed open now lands on the tab that was active before it, not on the tab
that took the failed tab's slot (AO2). The output dock now lists the open repository's records plus the repo-less ones
(the clone), so each tab shows its own commands (AP3). Windows VM over CDP on a local `tauri build --no-bundle` of
`tabs-dock-deferred` (`docs/smoke/smoke-cdp.md`: `smoke-launch.ps1`, `cdp.mjs --inner 1280x800`, readings through
`--eval`); row 1 also on the installed 0.10.24 (`smoke-launch.ps1 -Installed`). Linux and macOS: not walked.

Fixtures: one set under `C:\tmp\t4bw` (`smoke-fixtures.ps1 -Root C:\tmp\t4bw`, no `-Force`; the root must not exist
yet). It gives `work` the `slow` and `nowhere` remotes and makes `other` a clone of `bare.git`. `third` and `bz-b`:
`git init` each, then an empty commit with `-c user.name=smoke -c user.email=smoke@example.invalid`. `bz-b` is opened
by no other row.

The store folder (`%APPDATA%\dev.topher.t4gitui`) is backed up before the first launch and restored, `cmp`'d, at the
end. `layout.json` is re-seeded and `layout.restoring` deleted before every launch (the app rewrites the layout on
each tab change). Every reading carries `document.title`.

- [x] 1. **AO2, a failed open lands on the tab that was active:** the failure comes from a seeded
      `"remoteTags:c:\\tmp\\t4bw\\bz-b": 1` in `recents.json` (the id's spelling: lowercase drive letter, backslashes;
      a wrong spelling fails silently, so a seeded key that does not fail the open is itself a finding).
      - Setup: `layout.json` seeded with `bz-b` alone, launch, Ctrl+W its tab, quit, so Recents has it. With the app
        quit, add the key to `recents.json` (a file tool, no BOM) and seed `layout.json` with `work` and `third`,
        `work` active.
      - On the installed 0.10.24 first: Recents › `bz-b` → the toast with the detail
        `Cannot use 'in' operator to search for 'remote' in 1`; the strip `work | third`, `third` active (today's
        pick; 0.10.24 has no per-tab view, so the view is not read). Quit; re-seed `layout.json`.
      - On the fixed build: `work` to Changes, then Recents › `bz-b` → the toast "Couldn't open repository" with the
        same detail; the strip `work | third`, `work` active, in Changes.
      - Then quit and delete the seeded key from `recents.json` with a file tool (not a restore: a restored file gets
        the seed written back on the next save) before any other row.

      *(Walked 2026-10-30 on a Windows release build of `612fc826` over CDP, and on the installed 0.10.24: pass. Both
      builds: the toast with `Cannot use 'in' operator to search for 'remote' in 1`. Installed: `work | third*`. Fixed
      build: `work* | third`, Changes pressed.)*
- [x] 2. **AP3, the dock follows the tab; a clone shows in every tab:** `layout.json` seeded with `work` (Recents gets
      it), launch, Ctrl+W on every tab for the start screen.
      - Clone from the start screen's Clone dialog (Clone… or Ctrl+Shift+O): `C:\tmp\t4bw\bare.git` into
        `c:\tmp\t4bw\bz-clone`. It opens as tab 1; its dock's bar reads `$ git clone …`.
      - Recents › `work` as tab 2: its bar reads `$ git clone …` too.
      - In `work`'s dock prompt type `status` (the prompt supplies `git`); in `bz-clone`'s, `log -1`.
      - Each tab's dock lists the clone line and its own command only; the collapsed bar names the tab's own last
        command; Ctrl+Tab both ways keeps it so.
      - The expanded dock scrolls to its bottom after each switch (a smoke check only: the two lists differ in row
        count; the equal-count case is covered by its unit test).

      *(Walked 2026-10-30 on a Windows release build of `612fc826` over CDP: pass. Each dock listed the clone line and
      its own command only; the collapsed bar followed the tab over 4 switches; the expanded dock sat at its bottom
      after every switch, 157/157 and 67/67.)*
- [x] 3. **AP3, Cancel still reaches the running op; a cancel does not open the dock, a failure does:** continuing
      row 2's window (`bz-clone | work`; after a relaunch, seed `layout.json` with both, in that order), in `work`, the
      dock collapsed.
      - Right-click the sidebar's `slow` remote › Fetch slow (not typed into the dock prompt, which opens the dock
        itself). Cancel on the collapsed bar → the op exits non-zero and the bar stays collapsed.
      - The dock collapsed again, right-click `nowhere` › Fetch nowhere → the fetch fails at once and the dock opens
        on it; the failure is listed in `work`'s dock and not in `bz-clone`'s.

      *(Walked 2026-10-30 on a Windows release build of `612fc826` over CDP: pass. Cancel: exit 1 after 10.6 s, the
      dock stayed collapsed. Fetch nowhere: exit 128 at once, the dock opened; listed in `work`'s dock, not in
      `bz-clone`'s.)*

## CA. The output dock's resize bar and the keyboard focus

Plan: `docs/archive/plans/2026-11-13-dock-end-key-focus-plan.md`; walk record
`docs/archive/walks/2026-11-13-dock-end-key-focus-walk.md`. Closing the dock from its resize bar (*Resize output*)
used to drop the keyboard focus to `<body>`; the header's toggle now takes it, and keeps it when it opens or closes
the dock. Windows VM over CDP on a local `tauri build --no-bundle`, and Linux VM over WebDriver on the `.smoke` build
(`docs/smoke/smoke-cdp.md`, `docs/smoke/smoke-linux.md`). macOS: not walked.

Fixture: `work` alone (`smoke-fixtures.ps1 -Root C:\tmp\t4dk`, or `T4_ROOT=/tmp/t4dk` with `smoke-fixtures.sh`), at
1280×800; its `slow` remote holds an operation open for row 6. Use real keys and a real pointer, never `.focus()` or
`.click()` from script. After each step read the dock's height and `document.activeElement`; "the same button" means
the same element, kept in a page variable (`[data-dock-toggle]`) and compared with `===`.

On Windows the store folder (`%APPDATA%\dev.topher.t4gitui`) is backed up before launch and restored, `cmp`'d, after:
row 6's theme switch writes `recents.json`.

- [x] 1. **End on the bar:** dock open (Ctrl+`), Tab to *Resize output*, End → the dock collapses to 28 px and the
      focus is on *Expand output*, with its ring. Enter → the dock opens at the height it had, the focus on the same
      button, now *Collapse output*. Enter → closed, the same button focused. Space → open, the same.

      *(Walked 2026-11-13 on a Windows release build and a Linux debug build of `fa39e797`: pass on both. End,
      Enter and Enter again on `42359765`, without the Space step: pass on both.)*
- [x] 2. **↓ at the smallest height:** the bar focused by key, ↓ until the dock reads 160 px, then one more ↓ → the
      dock collapses and the focus is on the toggle.

      *(Walked 2026-11-13, Windows and Linux, `fa39e797`: pass. 200 → 163.45 → 160 → 28.)*
- [x] 3. **Ctrl+` pressed on the bar,** the bar reached by Tab and again by a click on it → the dock closes and the
      focus is on the toggle both times.

      *(Walked 2026-11-13, Windows and Linux, `fa39e797`: pass. After the click, Windows draws the toggle's ring and
      Linux does not.)*
- [x] 4. **A focus elsewhere stays where it is:** the revision grid focused by a click, Ctrl+` → the dock closes and
      the focus is still on the grid. A mouse click on the toggle opens or closes the dock, leaves the focus on the
      toggle and draws no ring.

      *(Walked 2026-11-13, Windows and Linux, `fa39e797`: pass. The click that draws no ring again on `42359765`:
      pass on both.)*
- [x] 5. **The dock's boxes are unchanged:** collapsed, the header is 28 px high and as wide as the window, with a
      top border and no bottom border; open at 200 px, the header, the log and the prompt sit as on the build
      before the fix.

      *(Walked 2026-11-13, Windows and Linux, `fa39e797` against `main` at `20dbeef2`: identical on the two builds.
      Collapsed: header 0,748,1280,28, toggle 1248,750.5,24,24. Open: header 0,576,1280,28, log 0,604,1280,135.)*
- [x] 6. **The header's focus ring is whole:** the toggle focused by key, collapsed and open, in both themes → a
      1 px accent line on all four sides inside the button, none of it cut, nothing outside; it stays under the
      pointer's hover. With `fetch slow` typed in the prompt, Shift+Tab twice from the prompt to Cancel while it
      runs → the same line just inside the button's own border.

      *(Walked 2026-11-13, Windows and Linux, `42359765`: pass. The toggle's ring by pixel in both themes on both;
      Cancel's in one theme on each, dark on Windows and light on Linux; the hover on Linux in the light theme
      only.)*

Not a row: a mouse drag of the bar down onto the header closes the dock and leaves the focus on `<body>`. The
library takes the focus off a bar when a drag that moved it ends; it is left so (the plan's decision A).

Rows 1 to 4 were walked again on 2026-11-14 with group CB's fix (branch `focus-loss` at `3977b5b6`): pass on both.

## CB. The keyboard focus when its control goes away

Plan: `docs/archive/plans/2026-11-14-focus-loss-plan.md`; walk record
`docs/archive/walks/2026-11-14-focus-loss-walk.md`; the readings before the fix are in
`docs/archive/walks/2026-11-14-focus-loss-measurement.md`. A focused control that was removed used to leave the
keyboard on `<body>`: arrows and letters did nothing until the next Tab or click. In the output dock the header's
toggle now takes the focus, and across a window width that rebuilds the details pane or the commit panel the same
control takes it back, or a file row's control hands it to its list; the Changes view does the same when its tree
turns dirty or clean. Windows VM over CDP on a local `tauri build --no-bundle`, and Linux VM over WebDriver on the
`.smoke` build (`docs/smoke/smoke-cdp.md`, `docs/smoke/smoke-linux.md`). macOS: not walked.

Fixture: `work` (`smoke-fixtures.ps1 -Root C:\tmp\t4fl`, or `T4_ROOT=/tmp/t4fx` with `smoke-fixtures.sh`), at
1280×800 unless a row names a width; its `slow` remote holds an operation open for the Cancel rows. Use real keys
and a real pointer, never `.focus()` or `.click()` from script. Set the window's width through the driver
(`setWindowBounds`, or WebDriver's window rect) and check `innerWidth` each time. Before each step keep the focused
element in a page variable; "a new node" means `document.activeElement` is not that element and that element reads
`isConnected` false; "the same node" means `===`. The app's own ring mark (`data-kbd`) follows the last input that
was not a Ctrl shortcut: a key sets it, a click does not. On Windows `:focus-visible` can still draw a ring after a
click, on a text field and after Ctrl+` (group CA, row 3).

On Windows the store folder (`%APPDATA%\dev.topher.t4gitui`) is backed up before launch and restored, `cmp`'d, after.

- [x] 1. **Ctrl+` from the dock's prompt:** a click in *Run git command*, Ctrl+` → the dock collapses and the focus is
      on the toggle, labelled *Expand output*.

      *(Walked 2026-11-14 on a Windows release build and a Linux debug build of `3977b5b6`: pass on both. No ring,
      since the last input before the shortcut was the click.)*
- [x] 2. **The prompt keeps its text:** `status` typed, Ctrl+` twice → the text is back and no completion list is
      open. A click in the text opens none; an edit that leaves a match opens it. After a command was run, ↑ walks
      the history.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 3. **Enter on Cancel, the dock open:** `fetch slow` run from the prompt, Shift+Tab to Cancel, Enter → the
      operation is cancelled and the focus is on the toggle, *Collapse output*, with its ring.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass. Windows needs three Shift+Tab, the log being in the
      tab order there, and Linux two.)*
- [x] 4. **Enter on Cancel, the dock collapsed:** during `fetch slow`, Ctrl+` from the prompt → the toggle; Shift+Tab →
      Cancel in the collapsed header; Enter → the focus is on the toggle, *Expand output*, with its ring.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 5. **Cancel leaves by itself:** Cancel focused by key during `fetch slow`, nothing pressed → when the operation
      ends, after about 60 s, the focus is on the toggle, with its ring.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 6. **Ctrl+` from the log (Windows):** Tab onto the log (*Command output*), Ctrl+` → the focus is on the toggle.
      On Linux the log takes no focus, so the row does not apply there.

      *(Walked 2026-11-14, Windows, `3977b5b6`: pass.)*
- [x] 7. **Left alone:** from the prompt, a mouse click on the toggle → the focus on the toggle, no ring. The revision
      grid focused by a click, Ctrl+` twice → the same grid node. Cancel focused by key while `fetch slow` runs,
      Ctrl+` → the dock collapses and Cancel keeps the focus. An operation ending with the grid focused → the same
      grid node.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 8. **The file list across 1340 px:** History view, a commit with several files, *Changed files* reached by Tab at
      1400 px wide; to 1300 and back → each time a new node holds the focus, with its ring, and one ↓ moves the
      selection at once. The same for the diff (*Diff*) and for *Unified view*.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 9. **The file list across 800 px, and across both at once:** the list focused by key, 1300 → 780 → 1300, then
      780 → 1400 in one step → a new node with the focus and its ring each time; the selected file is kept.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 10. **Summary across 800 px:** Changes view at 820 px, *Summary* reached by Tab, some words typed, ← a few
      times; to 780 and back → a new node with the focus each time, the same text and the caret at the same place.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 11. **A file row's control hands the focus to its list:** Changes view in tree mode at 820 px, a folder row
      clicked twice (it ends as it was) → 780: the *Unstaged files* tree has the focus, with no ring, and ↓ moves the
      selection. A file's *Stage* button pressed and released outside the list (nothing is staged: check
      `git diff --cached`), then the width changed → the tree again. The same for a folder row of the History view's
      file list in tree mode, 1400 → 1300 → the *Changed files* tree.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass. On Linux the `nowhere` remote's error toast lay over
      the *Stage* button at 820 px and had to be dismissed first.)*
- [x] 12. **Kept as before the fix, the same node:** the bar *Resize commit details* focused by key, 1400 → 1300 → the
      same node, now *Resize side column*; the revision grid, 1400 → 1300; the History view's diff, 1300 → 780; the
      Changes view's diff (Tab lands on a diff line), 820 → 780.

      *(Walked 2026-11-14, Windows and Linux, `3977b5b6`: pass.)*
- [x] 13. **Typing in Summary while the tree turns dirty, and clean again:** Changes view on a clean tree (a clean
      clone, or everything committed from a terminal), some words typed in *Summary*, the caret moved left; a line
      appended to a tracked file from a terminal → the pane shows the file lists, and *Summary* has the focus as a
      new node, with its text and its caret; a typed character lands at the caret. `git restore` on that file → back
      at *Working tree clean*, *Summary* has the focus as a new node, with its text and its caret.

      *(Walked 2026-11-17 on a Windows release build and a Linux debug build of `c28b77e7`: pass on both, with
      Summary reached by Tab and by click. Row 10 again on that build: pass on both.)*

Not rows:

- **A control with no twin in the new layout stays lost** (an accepted limit, `open-items.md` §Q). *Copy SHA* reached
  by Tab at 1300 px, then 780, where the commit details fold → `<body>`; Tab then lands on *Show commit details*, at
  the details' place. Walked 2026-11-14 on both VMs: as designed. The same in the Changes view: the *Unstaged files*
  list focused by key, then the tree made clean from a terminal → `<body>` (measured 2026-11-17 on both VMs, a
  reading with no expectation).
- **A tab switch while Cancel holds the focus** cannot be reached: the app refuses a tab switch while an operation
  runs (the toast *Operation in progress*), on both VMs.

## CC. A git older than 2.24 is refused where it is picked; a list's typed match under a resting pointer

Plan: `docs/archive/plans/2026-11-30-git-floor-and-select-pointer-plan.md`; walk record
`docs/archive/walks/2026-12-01-git-floor-select-pointer-walk.md`. Settings › Git › *Path* and *Locate git…* used to take
a git older than 2.24, and the next launch stopped on the git-missing screen; now the pick is refused with the reason
and nothing is saved, and a launch with such a path already saved goes on with `PATH`'s git. In a list (`Select`),
WebKitGTK follows a scroll with a mouse move of its own at the resting pointer's position, and that move used to take
the highlight from the option a key had just reached; now a key in an open list holds the highlight until the pointer
really moves or a wheel scroll starts. Since 2026-12-02 a wheel event less than 200 ms after the one before continues a
scroll, as a trackpad's coast does past a typed letter: it leaves the hold, and once such a scroll has stopped the list
shows the active option again (rows 13–17; plan `docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md`, walk
record `docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`). Windows VM over CDP on a local `tauri build
--no-bundle`, and Linux VM over WebDriver on the `.smoke` build under openbox (`docs/smoke/smoke-cdp.md`,
`docs/smoke/smoke-linux.md`). macOS: walked on 2026-12-02 on the owner's Mac, where the session had no WebDriver for the
app's webview, so the build carried a probe that logs the events
(`docs/archive/walks/2026-12-02-group-cc-macos-walk.md`).

Rows 1–6 need a stand-in git that answers `--version` with `git version 2.23.0` and exits 0, kept outside the
repository: on Windows a `git.cmd` whose only line is `@echo git version 2.23.0`, on Linux an executable shell script.
Back up the store folder before launch and restore it after; rows 4 and 5 edit `recents.json` with the app closed. The
*Path* field is on the Settings dialog's Git tab.

Rows 7–12 need a list long enough to scroll: a repository with 24 branches (`apple` … `xigua`) on one commit, and the
*Branch* list of *Reset branch to here…* on another commit. Use a real pointer, real keys and a real wheel, with the app
in the foreground: on Linux `xdotool` under openbox, never `wd.mjs hover`, which WebKit does not take for the mouse.
"The pointer rests" means it was moved onto an option in two steps and then left alone. Read the active option from the
trigger's `aria-activedescendant`, and record every `mousemove` on the document when a row asks what follows a key.

Rows 13–17 are about a wheel scroll that goes on across a typed letter, in the same list. Row 13 is scripted, with the
same real input as rows 7–12. Send its wheel events from one command: separate calls can leave a gap of 200 ms or more,
and a wheel event that late starts a new scroll (on Linux, one chained `xdotool` command of `mousedown` and `mouseup`
steps on buttons 4 and 5). Rows 14–17 need a hand on a Mac's trackpad, where a swipe's wheel events run on for up to a
second or two (a coast); a coast cannot be scripted. The build there carries the walk probe, which logs the wheel
events, the keys, the active option and the list's scrolls; it is kept on the owner's Mac as
`~/t4-walk-probe-2026-12-02.patch`, made on `9b05314c`.

- [x] 1. **Settings refuses an old git:** Settings › Git › *Path*, the stand-in's path, applied → the field's help line
      reads *Found git version 2.23.0, which is older than the required git 2.24.* A fetch still works, and the status
      bar names the same git as before.

      *(Walked 2026-12-01 on a Windows release build and a Linux debug build of `fe8e4ca5`: pass on both. On Windows the
      fetch brought in a new branch; on Linux it had nothing new to bring. macOS, 2026-12-02, `1c2ccbfb` with a walk
      probe: pass; the fetch brought in a new branch.)*
- [x] 2. **Nothing was saved:** quit and relaunch → the app opens as before, the *Path* field is empty, and the store's
      `recents.json` has no `gitPath` key.

      *(Walked 2026-12-01, Windows and Linux, `fe8e4ca5`: pass. Linux read the store and the status bar, not the field.
      macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass; the store and the field were both read.)*
- [x] 3. **The refusal is logged:** the app log has a line `git path refused: below the floor` with the path and the
      version. A Linux debug build writes it to the driver's log.

      *(Walked 2026-12-01, Windows and Linux, `fe8e4ca5`: pass. macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass; a
      debug build writes the line to stderr.)*
- [x] 4. **A saved old git falls back to `PATH`:** with the app closed, `"gitPath"` set to the stand-in in
      `recents.json`; launch → the repository opens with `PATH`'s git in the status bar, and the log has the refusal and
      then the probe of `PATH`'s git. The saved path stays in the store and in the *Path* field.

      *(Walked 2026-12-01, Windows and Linux, `fe8e4ca5`: pass. Windows read the refusal in the log and the saved path
      in the *Path* field; Linux read the refusal and the probe in the log, and the saved path in the store. macOS,
      2026-12-02, `1c2ccbfb` with a walk probe: pass; the log had the refusal and then the probe, and the saved path
      stayed in the store and in the field.)*
- [x] 5. **A saved old git and no git on `PATH`:** as row 4, launched with every folder that holds a git taken off
      `PATH` → the *Git not found* screen, with *Found git version 2.23.0, which is older than the required git 2.24.*
      under its buttons and no *git executable not found*.

      *(Walked 2026-12-01, Windows and Linux, `fe8e4ca5`: pass. Windows used a wrapper that drops those folders before
      `smoke-launch.ps1`; Linux started `tauri-driver` with a `PATH` of one folder of links to everything in `/usr/bin`
      but git. macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass; `/usr/bin/git` is the Xcode shim there, so `PATH`
      was a folder of links to everything in `/usr/bin` but `git*`, with `/bin`, `/usr/sbin` and `/sbin`.)*
- [x] 6. ***Locate git…* on that screen:** the stand-in picked → the screen stays with the same message, and the log has
      a new refusal line (the screen alone cannot tell this refusal from the launch's); a current git picked → the app
      gets in and the store holds its path. Remove the key afterwards.

      *(Walked 2026-12-01, Windows and Linux, `fe8e4ca5`: pass. The native picker was answered through window messages
      on Windows and with `xdialog.sh` on Linux. macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass; the native panel
      was answered with Cmd+Shift+G and a typed path.)*
- [x] 7. **A typed match under a resting pointer:** the list opened by a click, the pointer resting on an option near
      the top, a letter typed whose match is far down (`v` → *vanilla*) → the match is still the active option half a
      second later, and Enter puts it in the field. Three runs.

      *(Walked 2026-12-01, Windows and Linux, `efd5a84f`: pass, 3 of 3 on each. On Linux the engine's own move arrives
      about 100 ms after the scroll and is not taken; Windows sends none. Before the fix Linux lost the match to the
      option under the pointer, 3 of 3, on `29b69169`. macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass, 3 of 3;
      WKWebView sends the same move, 101 ms after the key at the resting pixel, and it is not taken. The fault before
      the fix was not walked there.)*

      *(Walked again 2026-12-02 on `9b05314c`, the build with the trackpad fix: pass, 3 of 3 on Windows, on Linux and on
      macOS. The engine's move came 101 to 102 ms after the key on Linux and 252 to 253 ms after it on macOS, where it
      was 101 ms on `1c2ccbfb` in the walk before; why is not known. It was not taken on either.)*
- [x] 8. **A real move takes the highlight back:** after row 7's typed match, the pointer moved a pixel or two → the
      option under it is the active one.

      *(Walked 2026-12-01, Windows and Linux, `efd5a84f`: pass. macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass, 3
      of 3.)*

      *(Walked again 2026-12-02 on `9b05314c`: pass on all three; 3 of 3 on Windows and on macOS, and Linux gives no
      count.)*
- [x] 9. **A wheel that starts a scroll takes it back (Linux and macOS):** after a typed match, the wheel turned over
      the list, with no wheel event in the 200 ms before its first one → the option under the pointer is the active one.
      On Windows a list's highlight does not follow the wheel at all (`docs/plans/open-items.md` §AY), so the row does
      not apply there.

      *(Walked 2026-12-01, Linux, `efd5a84f`: pass. Windows, read only: the typed match stayed active. macOS,
      2026-12-02, `1c2ccbfb` with a walk probe: pass, 3 of 3; the highlight follows the engine's move about 100 ms after
      the last wheel scroll. The wheel there was two pixel steps of 20 px, a much smaller scroll than on the VMs.)*

      *(Walked again 2026-12-02 on `9b05314c`: pass, 3 of 3 on Linux and on macOS. No wheel event came before the key in
      any run, and the first one came 615 to 626 ms after it on Linux and 1039 to 1075 ms after it on macOS. Windows,
      read only, 3 of 3: the typed match stayed active.)*
- [x] 10. **The wheel with no key before it (Linux and macOS):** the pointer resting, the wheel turned → after the
      scroll the option under the pointer is the active one, as before the fix.

      *(Walked 2026-12-01, Linux, `efd5a84f`: pass. Windows, read only: the highlight stayed where it was. macOS,
      2026-12-02, `1c2ccbfb` with a walk probe: pass, 3 of 3, with the same small wheel steps as in row 9; "as before
      the fix" was not walked there.)*

      *(Walked again 2026-12-02 on `9b05314c`: pass, 3 of 3 on Linux and on macOS. Windows, read only, 3 of 3: the
      highlight stayed where it was.)*
- [x] 11. **A list opened by a key follows the first move:** a value far down selected, the list shut, the pointer
      resting where the list will open; ↓ → the selected option is active and stays so for half a second; then the first
      move of a pixel or two → the option under the pointer is active. The same with Enter and with Alt+↓. Three runs
      each.

      *(Walked 2026-12-01, Windows and Linux, `efd5a84f`: pass, 3 of 3 for each key on each. No move of the engine's
      follows such an opening on either. On `fe8e4ca5` such a list ignored the first move, 3 of 3 on each; the owner had
      that hold taken out. macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass, 3 of 3 for each key, with Option+↓ for
      Alt+↓; no move of the engine's follows such an opening there either.)*

      *(Walked again 2026-12-02 on `9b05314c`: pass, 3 of 3 for each key on all three, with Option+↓ for Alt+↓ on
      macOS.)*
- [x] 12. **A list opened by a click:** real moves over the options → each takes its option at once.

      *(Walked 2026-12-01, Windows and Linux, `efd5a84f`: pass. macOS, 2026-12-02, `1c2ccbfb` with a walk probe: pass.)*

      *(Walked again 2026-12-02 on `9b05314c`: pass on all three.)*
- [x] 13. **A wheel scroll that goes on across a typed letter (scripted):** the list opened by a click, the pointer
      resting on an option in the middle of the list; wheel events less than 200 ms apart, a letter typed between two of
      them whose match is far from the pointer (`v` → *vanilla*), and the wheel going on for about half a second in the
      direction that carries the list away from the match → the match stays the active option throughout; about 200 ms
      after the last wheel event the list scrolls once, back to the match; Enter puts the match in the field. With one
      wheel event a second after the run: on Linux the option under the pointer becomes the active one, as in row 9; on
      Windows the highlight stays. Three runs. On Windows start the run with the list away from the edge the wheel
      scrolls toward: a run begun at that edge did not scroll the list at all.

      *(Walked 2026-12-02 on `9b05314c`. Linux: pass, 3 of 3 ending with Enter and 3 of 3 ending with the later wheel
      event; the scroll back came 216 to 219 ms after the last wheel event. Windows: pass, 3 of 3, each run with the
      later wheel event and then Enter; the scroll back came 207, 211 and 224 ms after the last wheel event. Not asked
      of the session on macOS; rows 14–17 are the Mac's.)*
- [x] 14. **A letter typed while a trackpad coasts at an end of the list (macOS, by hand):** a two-finger swipe to the
      top or the bottom of the list, and a letter typed while the wheel events still arrive → the typed match keeps the
      highlight through the coast, whatever moves the engine sends at the resting pointer's position; about 200 ms after
      the last wheel event the list shows the match, if it was out of view; Enter picks it.

      *(Walked 2026-12-02 on `9b05314c` with a walk probe, the owner's hand on the built-in trackpad: 11 keydowns, 10 at
      the bottom and 1 at the top, and the match kept the highlight in all 11. In the 10 at the bottom the list scrolled
      to the match 202 to 204 ms after the last wheel event; in 7 of those it had not jumped to the match at the key and
      stayed near the bottom until then. At the top the match was in view already and nothing scrolled. Enter after a
      coast at an end was not read.)*
- [x] 15. **A letter typed while a trackpad coasts in the middle of the list (macOS, by hand):** the same, with the list
      still moving in its middle when the letter is typed → the highlight stays on the typed match while the list drifts
      on; about 200 ms after the last wheel event the list scrolls once, back to the match; Enter picks it.

      *(Walked 2026-12-02, as row 14: 2 keydowns. The match kept the highlight in both, and the list scrolled back to it
      203 and 204 ms after the last wheel event. Enter was read after one of the two and picked the match.)*
- [x] 16. **A control (macOS, by hand):** a letter typed after the list has been still for a second → the typed match
      keeps the highlight, as in row 7, and the engine's move at the resting position is not taken.

      *(Walked 2026-12-02, as row 14: 1 keydown, not three. The list's last scroll was 1.17 s before the key; the last
      wheel event, a tail that scrolled nothing, was 512 ms before it. The match took the highlight and kept it; the
      engine's move 253 ms after the key was not taken.)*
- [x] 17. **A new swipe after a pause (macOS, by hand):** a second or more after a typed match, a new swipe over the
      list → the option under the pointer becomes the active one, as in row 9.

      *(Walked 2026-12-02, as row 14: 1 keydown read in full. The swipe came 6.4 s after the key; the engine's move
      after it gave the highlight to the option under the pointer, and Enter picked that option. In three more keydowns
      a new swipe followed the key and the next letter came before any move of the engine, so they show nothing either
      way.)*

Known and accepted (`docs/plans/open-items.md` §Q): after a key in the open list, or a letter that types a shut list
open, the first real move can be only noted and the second takes the option. Do not fail rows 8 or 11 for that; those
rows start from a pointer the list has already seen, or from a list a key merely opened.

## CD. Tauri 2.13: the crate bumps, the page's stored data, the installer, the Linux packages

Plan: `docs/archive/plans/2026-12-07-tauri-2.13-plan.md` (step 4; D3 under *Decisions*); walk record
`docs/archive/walks/2026-12-07-tauri-2.13-walk.md`. The update moves the crates under windows, menus, native dialogs,
drags and the installer (tauri 2.13.0, wry 0.58.2, tao 0.38.0, muda 0.22.2, rfd 0.18.0, tauri-bundler 2.11.0) and the
Linux bindings (webkit2gtk 3.1.0, gtk 0.19.0), which unit tests and CI don't reach. Walked on release builds of the
branch: the Windows VM over CDP, the Linux VM over WebDriver and on its desktop, the Mac by hand with real input and,
for some steps, by script through accessibility. Local builds use the npm CLI (`npm run tauri -- build …`, 2.13.0),
never `cargo tauri`; each machine's `npx tauri --version` and `rustc --version` (1.94 or later) are read before its
first build. Each machine's store is backed up before its first row and restored after its last.

- [x] 1. **Launch and single-instance (every system):** launch, open a repository → refs and status load; a second
      launch hands over to the running app (BO 1).

      *(Walked 2026-12-07 on a Windows release build of `bba73655`, on a Linux one (reported 2026-12-08) and, on
      2026-12-08, on a macOS one: pass on all three. On macOS a second launch twice left the terminal in front; twelve
      more, six of them on a build of `origin/main` (`89447ec5`), all brought the app forward.)*
      *(Walked again 2026-12-22 on release builds of `a74d120c` with #63, #66 and #67 merged in, on the Windows VM, the
      Linux VM and the Mac: pass on all three. `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`.)*
- [x] 2. **Tear-off (every system):** a tab torn off near a screen corner opens wholly on screen; the new window moves,
      resizes and closes (BO 2).

      *(Walked 2026-12-07 on a Windows release build of `bba73655`, on a Linux one (reported 2026-12-08) and, on
      2026-12-08, on a macOS one: pass on all three, the new window flush with the screen's right and bottom edges each
      time.)*
      *(Walked again 2026-12-22 on the same builds, on the Windows VM, the Linux VM and the Mac: pass on all three.
      `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`.)*
- [x] 3. **Restore, plugins, store, updater check (every system):** two windows, one maximized, quit, relaunch → both
      come back, the maximized one maximized (BO 3). A native confirm answers; *Copy SHA* copies; *Open* and *Reveal*
      work; *Save as…* saves a file; the *Open repository…* picker opens and returns a folder; a Settings change
      survives a relaunch; *Check now* answers (BO 4 to 6).

      *(Walked 2026-12-07 on a Windows release build of `bba73655`, on a Linux one (reported 2026-12-08) and, on
      2026-12-08, on a macOS one: pass on all three. On Linux *Open* and *Reveal* mapped no window under Xvfb and were
      done on the desktop by the owner's hand. On macOS the save panel's name field hides the extension, as on a build
      of `origin/main`.)* *(The restore half walked again 2026-12-12 with `tauri-plugin-window-state` 2.5.1, on builds
      of `c96e8b8a` with #58, #61 and #62 merged in, on the Windows VM, the Linux VM and the Mac: pass on all three; a
      single window also kept its place and size over three readings with a quit and a start between them.
      `docs/archive/walks/2026-12-12-deps-58-61-62-walk.md`, rows R1 and R2.)*
      *(Walked again 2026-12-22 on release builds of `a74d120c` with #63, #66 and #67 merged in: pass on the Windows VM;
      pass on the Linux VM without *Open* and *Reveal*, which were not walked; on the Mac the first sentence (restore)
      only, pass. `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`.)*
- [x] 4. **Stored page data survives the move (every system):** on a build of `main`, set the theme, the diff view mode
      and the file list mode away from their defaults and make a commit with a message; then start the branch's build on
      the same store → all four are as left (the message in the commit message history). On macOS and Linux the page's
      address gains a slash with this update; on Windows it does not change, so Windows is the control.

      *(Walked 2026-12-07 on a Windows release build of `bba73655`, on a Linux one (reported 2026-12-08) and, on
      2026-12-08, on a macOS one: pass on all three, the four values the same on both builds. The address read
      `http://tauri.localhost/` on both builds on Windows, and `tauri://localhost` then `tauri://localhost/` on Linux;
      on macOS it could not be read, and the values were read from WebKit's storage file.)*
- [x] 5. **Windows, drags:** drag selected text inside the commit message box; drag a file from Explorer onto the window
      → nothing breaks, and the window stays usable.

      *(Walked 2026-12-07 on a Windows release build of `bba73655`: pass. The text drag gave the same events as a build
      of `origin/main` (`89447ec5`), so the refusal the plan expected could not be told apart from 2.12 (injected input;
      no drag by hand); the file drag gave `tauri://drag-enter`, `drag-over` and `drag-drop` on both builds.)*
      *(Walked again 2026-12-22 on the Windows VM, a release build of `a74d120c` with #63, #66 and #67 merged in: pass.
      `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`.)*
- [x] 6. **Windows, the focus under a window drag:** with the caret in an input, drag the window by its title bar and
      resize it → the caret stays where it was.

      *(Walked 2026-12-07 on a Windows release build of `bba73655`: pass, with no focus or blur event. Not read on a
      build of `origin/main`.)*
      *(Walked again 2026-12-22 on the Windows VM, the same build: pass, with no focus or blur event; not compared with
      a build of `origin/main`. `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`.)*
- [x] 7. **Windows, the installer:** the branch's NSIS setup, built on the VM as BO 8 says (no updater files, so no
      signing key), with `makensis` not on the VM's `PATH` and `NSIS_PATH` not set, checked first. First the path a user
      takes: the last published release installed and running with two windows, then the branch's setup run over it, as
      BO 9 does → one question before the old copy is closed, then one install left, and the app comes back. Then the
      setup over its own running copy, as BO 8 (i) and (ii). Then an uninstall → it asks about app data as before.
      Afterwards the last published setup is installed again, and the installed program's version and signature are
      read.

      *(Walked 2026-12-07 on a Windows release build of `bba73655`: pass. The bundler downloaded NSIS 3.13 and
      `nsis_tauri_utils` 0.6.1 and validated both hashes. Over the published copy and as BO 8 (i): one "T4 Git UI is
      running!" question, one install left, both windows back. As BO 8 (ii): no question, both windows back. The
      uninstall kept the app data with its box unticked. The published v0.10.27 setup put back: file version 0.10.27,
      signature valid. The pages' wording was compared with BO 8 and BO 9 for the running question only; the window's
      title has a trailing space from the install-location page on.)*
      *(Walked again 2026-12-22 on the Windows VM with the NSIS setup of `a74d120c` (bundler 2.11.1), over the published
      0.10.29: pass, with BO 8 (i) and (ii), `/P /UPDATE /R` over the published copy, an uninstall and a non-default
      folder; the published setup put back, file version 0.10.29, signature valid.
      `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`, *The new installer*.)*
- [x] 8. **macOS, *Save as…*:** the Mac's macOS version is recorded first. *Save as…* on a file row → the dialog opens
      in Downloads with the file's name filled in.

      *(Walked 2026-12-08 on a macOS release build of `bba73655`, macOS 26.7.1: pass. The panel is titled "Save
      README.md" and opens in Downloads; its name field reads "README", the extension hidden, as on a build of
      `origin/main`. The saved file equals git's.)*
- [x] 9. **macOS, menus and keys:** the Edit menu's Undo, Cut, Copy, Paste and Select All work in the commit message
      box; Cmd+Q, Cmd+W and Cmd+M work.

      *(Walked 2026-12-08 on a macOS release build of `bba73655` by the owner's hand: pass.)*
- [x] 10. **macOS, windows and input:** a second window saved at a spot of its own, and one saved maximized: quit and
      relaunch → each appears where it was, with no jump from another place. A tab torn off, and windows closed quickly
      while a repository still loads → no crash. In a new window, type at once without clicking, press Tab and Cmd+. →
      no crash and no beep. In the commit message box, a line with an accented letter made with a dead key (Option+E,
      then E) types. A long History scrolls with the trackpad, slowly and with a flick. The pointer changes over a
      resize bar and over text. A window zooms and unzooms, enters and leaves full screen, and closes; a click on the
      Dock icon with every window minimized brings one back.

      *(Walked 2026-12-08 on a macOS release build of `bba73655`: ticked by the owner's ruling of 2026-12-10 with one
      part not met as written: Cmd+. gives one beep, as on a build of `origin/main`. The app quits when its last window
      closes, on both builds, so the Dock click was walked with every window minimized, and it brought the window back.
      Everything else passed.)*
- [x] 11. **Linux, X11 and Wayland:** rows 2 and 3 on a `--no-bundle` build run directly, once under X11 and once under
      Wayland on the VM's desktop. (An AppImage is always X11: the app sets that itself.) A blank window on this VM is
      first tried again with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, its known workaround (BO 10), and compared with
      `main`'s build before it counts.

      *(Walked on a Linux release build of `bba73655`, reported 2026-12-08: pass, with no blank window in either run.
      Two restore faults were seen, both on a build of `origin/main` (`89447ec5`) too: under Wayland a second,
      unmaximized window grows by 52 x 89 px at every relaunch, and under either a window can come back maximized when
      the window labelled `main` was gone at quit. The tear-off, *Open*, *Reveal*, *Save as…* and the picker were done
      by the owner's hand.)*
- [x] 12. **Linux, a `%` in a native confirm:** a file named `100%d.txt` with a change: *Discard hunk* on it → a native
      confirm whose text has the name as typed. The confirm is outside the page: read from a screenshot, or by hand.

      *(Walked on a Linux release build of `bba73655`, reported 2026-12-08: pass, under Xvfb from a screenshot: "Discard
      this hunk from 100%d.txt? This cannot be undone." A build of `origin/main` reads "10012.txt" there.)*
- [x] 13. **Linux, the `.deb`:** a local `.deb` of the branch and one of `main` (`--bundles deb` with
      `createUpdaterArtifacts` off, as BO 10 builds its AppImage) → the listings (`dpkg -c`) differ by the plugin file
      `libgsttauriasset.so` and its folders only, and the control fields (`dpkg -I`) by the installed size only.
      Installed, the app starts, and its log has no GStreamer line that `main`'s lacks. The local `.deb` is removed
      afterwards. The `.rpm` is not walked: no machine of the walks installs one.

      *(Walked on a Linux release build of `bba73655`, reported 2026-12-08: pass. Four more entries in the listing
      (`usr/lib`, `usr/lib/T4 Git UI`, its `gstreamer-1.0` and the plugin file, mode 0644, the pinned SHA-256);
      `Installed-Size` 20641 against 21081. The one download was the plugin, hash validated. Installed, 10 s under Xvfb:
      no GStreamer line in the terminal output or the log. The package was removed and the published 0.10.23 put back;
      the two `.deb` files are still in the VM's scratch folder.)*

## CE. A theme change reaches every open window

From the triage of group CD's walk (`docs/archive/plans/2026-12-07-tauri-2.13-plan.md`, step 5); walk record
`docs/archive/walks/2026-12-07-tauri-2.13-walk.md`. With two windows open, a theme set in one, by the theme toggle or
under Settings › General › *Theme*, used to apply in that window alone, and the other kept the old theme until it was
reloaded. Now the window that sets the theme tells every other one, and a Settings dialog open in another window shows
the new choice. Each row is walked on a release build of the branch `tauri-2.13`, with two windows of one running app:
the Windows VM over CDP, the Linux VM over WebDriver, the Mac by hand.

- [x] 1. **The toggle (every system):** two windows, both light; where they are not, *Light* is picked in Settings
      first. Click the theme toggle in one (an entry of the *More* menu when the window is narrow) → both windows turn
      dark, the other with no click and no reload. Click the toggle in the other window → both turn light.

      *(Walked 2026-12-11 on release builds of `efe2d0de`, on the Windows VM over CDP, on the Linux VM over WebDriver
      and on the Mac by the owner's hand: pass on all three. The toggle in A turned both windows dark and the toggle in
      B both light, read from each root element's `data-theme` on the VMs, and by eye and from screenshots on the Mac,
      where the toggle was the *More* menu's entry. That neither page reloaded was read on Windows alone.)*
      *(Walked again 2026-12-22 on the Mac, a release build of `a74d120c` with #63, #66 and #67 merged in: pass, read
      from screenshots; whether a page reloaded was not read. `docs/archive/walks/2026-12-22-deps-63-66-67-walk.md`.)*
- [x] 2. **Settings (every system):** after row 1, with both windows light: Settings open on General in both, A and B.
      Pick *Dark* in A → both windows turn dark, and B's Theme list reads *Dark*. Pick *Light* in B → both turn light,
      and A's list reads *Light*. Pick *Follow system* in A → both follow the system's theme, and B's list reads
      *Follow system*.

      *(Walked 2026-12-11 on the same builds: pass on all three. Each pick turned both windows, and the other window's
      Theme list read it. *Follow system* left both windows dark on Windows and on the Mac, which are dark systems, and
      light on Linux, where the virtual display's system reads light, so there the pick showed in the lists alone. On
      the Mac the last pick was made, and the lists read, by script.)*
- [x] 3. **A later window, and a relaunch (every system):** pick the theme the system is not on (*Dark* on a light
      system, *Light* on a dark one), then tear off a tab → the new window has the picked theme. Quit and relaunch →
      every window comes back with it.

      *(Walked 2026-12-11 on the same builds: pass on all three, with *Light* on Windows and on the Mac and *Dark* on
      Linux. The new window came from a tab dragged out with the real mouse on Linux, from a drag made over CDP on
      Windows, and from the keys of *Move to new window* on the Mac, where the row was driven by script. It had the
      picked theme, and after a quit and a relaunch all three windows came back with it.)*

## CF. The start screen in a small window; a tab dragged out sideways

From `docs/archive/plans/2026-12-16-three-small-fixes-plan.md`; walk record
`docs/archive/walks/2026-12-18-three-small-fixes-walk.md`. Step 2 needs Windows: only there can the app tell which
window is under the pointer.

- [x] 1. **The start screen fits**: the start screen at 800 × 600 and at the least window size → no horizontal
      scrollbar, each Start card on its two lines with its shortcut inside, long names in Recent cut with an ellipsis

      *(Walked 2026-12-18 on release builds of `d5058f57` with the three fixes, on the Windows VM over CDP and on the
      Linux VM over WebDriver: pass on both. At 800 × 600 and at 700 × 500 the Start column is 320 px, each card's title
      and hint are one line with the shortcut inside, and nothing overflows sideways; a name of about 60 characters is
      cut with an ellipsis. Before the fix the Start column was 152 px and 42 px there.)*
- [x] 2. **Across to a window beside it** ⌂: two windows side by side at the same height, a tab dragged level onto the
      other → the caret shows there; release → the tab moves there (Windows)

      *(Walked 2026-12-18 on the same build on the Windows VM, with the real pointer: pass. Released 151 px inside the
      window beside it, the tab moved there, with the caret in its strip on the way.)*
- [x] 3. **Out sideways**: a tab dragged level past the window's edge and released on the desktop → a window of its own;
      with Escape instead → back in its slot; past the edge by a few pixels only → still a reorder

      *(Walked 2026-12-18 on the same builds, with the real pointer on both VMs: pass on both. No ghost up to 24 px past
      the edge on Windows and 20 px on Linux, a ghost from 28 px and 30 px; released 150 px out, a window of its own;
      Escape put the tab back; 10 px past the edge stayed a reorder.)*

## Reporting

As in the main doc: for anything that fails, note the group and bullet (`G2`), what you saw, and the
tail of the output dock or the terminal/log file; say which fixture repo it happened in.
