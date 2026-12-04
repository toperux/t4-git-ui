# Plan: the walk tips of September and October 2026 move into the smoke docs

_Drafted 2026-12-03 against `main` `8f720ae8`. Status: **done on 2026-12-03. Executed on the owner's go, who chose to
move the nine tips that could not be re-tested as marked; the owner ruled on the triage the same day (two items fixed,
one accepted); change review closed (four passes, the last with no findings).**_

**Goal:** 27 tips from the walks of September and October 2026 are kept in a note outside the repository. The sessions
that walk on the Windows VM, the Linux VM and the owner's Mac read `docs/smoke/` and not that note, so the tips do not
reach them. The owner's plan of 2026-11-30 was to move them into the smoke docs as a task of its own, checking each
first. This plan does that: each tip is checked, the ones that hold go into `docs/smoke/smoke-cdp.md` in the words given
below, and the note is retired.

## How each tip was checked

- **Run:** run on 2026-12-03 on the main Windows machine, in Git Bash (MSYS runtime 3.6.9) with git 2.55.0.windows.1, in
  throwaway repositories in a scratch folder.
- **Read:** read in the source of `8f720ae8` (its code is that of `93fdef73`; the two commits after it change docs
  only). A reader agent went through the claims; the ones this plan leans on were then read again by the main session.
  Nothing here was walked in the running app.
- **Not re-tested:** it needs an install run, a running app or a flake that cannot be called up. Such a tip moves with
  the words *not re-tested* on it, as the walk of that time found it.

## The 27 tips

**Windows shell traps**

- **1.** A silent install needs `MSYS2_ARG_CONV_EXCL`, because Git Bash rewrites `/S`. *Checked:* run: `/S` reached a
  Windows program as `S:/`, and as `/S` with the variable set. That a setup started with a bare `/S` opens its wizard
  and looks like a hang (a setup process at the same memory for 90 s) is not re-tested. *Outcome:* moves, the second
  part marked.
- **2.** `Start-Process -Wait` on a setup with `/R` hangs until the relaunched app exits; `taskkill` without `/F` does
  not close the app. *Checked:* not re-tested: it needs an install run. *Outcome:* moves, marked.
- **3.** `node cdp.mjs … | grep` can lose all output when node dies at exit. *Checked:* not re-tested: it needs a
  running app, and the note calls it a "can". Read: the script still ends by closing its socket, with no exit call.
  *Outcome:* moves, marked.
- **4.** MSYS does not convert a `/c/…` path that has a `[` in it. *Checked:* run: `/c/tmp/ab/x` arrived as
  `C:/tmp/ab/x`, `/c/tmp/[ab]/x` unchanged. *Outcome:* moves.
- **5.** Playwright's `filename` option only writes under the repository (`.playwright-mcp/`, a folder to delete before
  committing). *Checked:* not re-tested. *Outcome:* moves, marked.

**Proof in git**

- **6.** `git diff --cached` lists a conflicted path whether or not it was staged; `git ls-files -u` is the evidence.
  *Checked:* run: `--name-only` lists the path both times; `ls-files -u` gave three lines, then none. New:
  `--name-status` does tell them apart (`U`, then `M`). *Outcome:* moves, with the new part.
- **7.** `git merge` is refused by a staged-added file that is in neither tree. *Checked:* run: a true merge was
  refused, and went through once the file was unstaged; a fast-forward was not refused. *Outcome:* moves, with the
  fast-forward case.
- **8.** `git submodule update` ignores the literal-pathspec switches; fixed with `:(literal)<path>`; a test of an
  argument's shape proves nothing. *Checked:* read: the fix, the reason and a test that runs git are in
  `crates/git-core` (`src/cli/ops.rs`, `tests/stage.rs`). *Outcome:* **not moved**: it is about the app's code and its
  tests, not about walking, and the code's own comment records it.
- **9.** A fixture's `commit -a` re-records rewound submodule pointers, so rewind submodules last. *Checked:* run: after
  a rewind, an unrelated `commit -a` in the parent recorded the rewound commit. Read: `bd2-fixture.sh` rewinds last and
  says why. *Outcome:* moves.
- **10.** The `work` fixture's `slow` remote has a 60 s upload-pack that delays a tag check; remove it for tag walks.
  *Checked:* read: both fixture scripts set it up so. That it held up the tag rows is not re-tested. *Outcome:* moves,
  the second part marked.
- **11.** Do not check an install by hashing against the built exe: Tauri patches the exe per bundle. *Checked:*
  not re-tested. *Outcome:* moves, marked.
- **12.** External tools show in `Get-Process` and `Win32_Process` as children of the app, with their argument line.
  *Checked:* read: on Windows the app starts the tool itself, with no shell; on Linux and macOS through `sh -c`.
  *Outcome:* moves, with the platform difference and without `Get-Process`.

**Clicking the right thing**

- **13.** The commit dialog mounts a second copy of both lists and both header buttons; scope to `[role="dialog"]`.
  *Checked:* read: holds. The panel is behind the dialog only while the changes view shows a dirty tree, and it comes
  first in the DOM. *Outcome:* moves, with that condition.
- **14.** `commitFileListMode` persists, so tree mode makes the listbox and option selectors return null. *Checked:*
  read: holds. *Outcome:* moves.
- **15.** Mid-operation the banner has its own Commit beside Abort, which a text match finds first. *Checked:* read: the
  label is `Commit` for a cherry-pick or a revert, `Commit merge` for a merge; a stopped rebase has `Abort`, `Skip`,
  `Continue`. The banners come before the panel in the DOM. *Outcome:* moves, with the labels of the two Commit buttons;
  the new bullet is about Commit and leaves the rebase labels out.
- **16.** The Push button's text carries the ahead badge; match `/^Push/`. *Checked:* read: holds (`Push2`); Pull the
  same. *Outcome:* moves.
- **17.** The Settings Select is a custom combobox; the first click on its trigger after the dialog opens can be
  swallowed. *Checked:* read: the selectors hold, and the list is rendered at the end of `body`, outside the dialog. The
  swallowed click is not re-tested, and the Select has changed since. *Outcome:* moves, the second part marked.
- **18.** A dialog whose Select has focus swallows Escape; with the list shut, Escape closes the dialog. *Checked:*
  read: with the list open Escape shuts only the list; with it shut, Escape closes the dialog, also with the focus on
  the Select. *Outcome:* moves, reworded to what the code does.
- **19.** Interactive rebase dialog: the action Select and the message textarea, by their labels. *Checked:* read: the
  labels hold. There is one message field for the dialog, named after the first commit of the selected row's group.
  *Outcome:* moves, corrected.
- **20.** Esc after a click on a toast's Dismiss does not close the dialog, because the focus left it. *Checked:* read:
  the code now keeps that from happening. A toast swallows the mouse-down that would move the focus (`Toast.tsx`), a
  dismissed toast gives the focus back to the dialog (`toastStore.ts`), and the dialog closes on Escape even with the
  focus on `body` (`Dialog.tsx`). Not walked today. *Outcome:* **not moved**: today's code contradicts it.
- **21.** Right-click menus flake on the first try after a heavy render; retry after about 500 ms. *Checked:*
  not re-tested: a flake cannot be called up on demand. *Outcome:* moves, marked.
- **22.** The dock toggle is disabled until an op has run; `Ctrl+Shift+R` only opens the Run command dialog; a command
  opens the dock at 200. *Checked:* read: the toggle is **not** disabled any more (`OutputDock.tsx`); the rest holds.
  *Outcome:* moves without the first part, which is told as history.
- **23.** Pick walk keys that exist in the fixture (there is no `f` branch in `ba`). *Checked:* read: `ba-fixture.sh`
  now ends on a branch named `feature`. *Outcome:* moves as the general rule; the example is dropped.

**Measuring**

- **24.** Native `title` tooltips are outside the DOM; a script cannot see one painted. *Checked:* read: every hover
  hint in the app is a `title` attribute; there is no tooltip component. *Outcome:* moves.
- **25.** Flipping `data-theme` from a script gives bogus numbers; use the app's own select and restore the theme.
  *Checked:* read: the colours hang on the attribute alone, so the source does **not** explain identical colours across
  a flip. It does show what a bare flip leaves out: the app's own state and the stored choice. The select is
  `[aria-label="Theme"]` in Settings › General. *Outcome:* moves, reworded; the old reading marked.
- **26.** When a key does nothing, check what the page received. *Checked:* a habit; nothing to check. *Outcome:* moves.

**Habits**

- **27.** After two blind fix attempts, instrument the built app. *Checked:* a habit. The probe it names,
  `window.__dockLog`, is gone from the code. *Outcome:* moves, without the name.

Count: 25 move (9 of them with a part or the whole marked *not re-tested*: 1, 2, 3, 5, 10, 11, 17, 21, 25), 2 do not
move (8, 20).

## The change

Two files: `docs/smoke/smoke-cdp.md` and one sentence in `docs/smoke/smoke-linux.md`. The smoke-walk skill is not
changed: it sends the walker to these two docs.

### 1. `smoke-cdp.md`, *Selectors that hold*: the Toolbar bullet

The bullet says the toolbar has a `Commit` button with two `title` texts. It has none today (`Toolbar.tsx` has only the
repository menu's *Commit…* item), and tip 15 would sit beside a line that contradicts it. Replace the bullet with:

```markdown
- Toolbar: it has no Commit button (read in the source on 2026-12-03): *Commit…* is an item of the repository menu, and
  the commit panel and the commit dialog each have a `Commit` button. `Branch` › menu items `Create branch…` /
  `Checkout…` / `Merge…` / `Rebase…`; the Merge dialog's combobox is `button[aria-label="Branch to merge"]`.
```

### 2. `smoke-cdp.md`, *Selectors that hold*: new text after the bullet *Panels*

After the bullet that reads *Panels:* `[data-panel]` and before *Two traps that cost a walk on 2026-09-11*, with a blank
line on each side:

```markdown
More of the same, moved here on 2026-12-03 from the notes of the walks of September and October 2026. Each was read
again in the source that day unless it says *not re-tested*; such a bullet stands as the walk of that time found it, so
check it before relying on it.

- **The commit dialog has its own copy of both file lists** and of their header buttons, and while the changes view
  shows a dirty tree the commit panel stays mounted behind it, first in the DOM. An unscoped
  `document.querySelector('[aria-label="Unstaged files"]')` therefore finds the panel's list, behind the dialog. Scope
  to `[role="dialog"]`.
- **The tree mode is remembered.** *Show as tree* is kept in `localStorage.commitFileListMode`, one value for the panel
  and the dialog. In tree mode the file lists have no `[role="listbox"]` and no `[role="option"]`, so those selectors
  return null: read the mode before a row that needs one of the two.
- **A banner's button comes before the panel's.** With a cherry-pick or a revert to commit the banner has `Abort` and
  `Commit`; with a merge, `Abort` and `Commit merge`. The banners are above the commit panel in the DOM, so a text match
  on `Commit` finds the banner's button before the panel's. Tag the one you mean and click the tag (`--tag` here; on
  Linux the tagging recipe of `smoke-linux.md` § 3). Match the whole text, too (`/^Commit$/`): a match on part of it
  also fits `Commit merge` and `Commit & Push`, the button beside the `Commit` of the panel and of the dialog, which
  commits and then opens the Push dialog.
- **A toolbar button's text carries its count.** With two commits to push, Push's `textContent` is `Push2`; Pull carries
  the count of commits behind the same way. Match `/^Push/`, not the whole text.
- **The app's own Select** (Settings › *Diff & merge* › *Diff tool* is one): the trigger is
  `button[role="combobox"][aria-label="Diff tool"]`, and the list is `[role="listbox"][aria-label="Diff tool"]` with
  `[role="option"]` items. The list is in the DOM only while it is open, and at the end of `body`, not inside the
  dialog: a query scoped to `[role="dialog"]` misses it. *Not re-tested:* the first click on the trigger just after its
  dialog opened could be swallowed (September 2026; the Select has changed since). Check that the list is there, and
  click again if it is not.
- **Escape, with a Select in a dialog.** While the list is open, Escape shuts the list and the dialog stays. With the
  list shut, Escape closes the dialog, also when the Select has the focus. A busy dialog does not close on Escape.
- **Interactive rebase dialog.** A commit row's action is a Select,
  `[role="combobox"][aria-label="Action for <short hash>"]`; a merge row has none. There is one message field for the
  whole dialog, `textarea[aria-label="Message for <short hash>"]`, labelled with the short hash of the first commit of
  the selected row's group. It is there only while a commit row is selected whose group needs a message: its first
  commit set to `reword`, or a later one set to `squash`, and that first commit not dropped.
- **The output dock.** `Ctrl+Shift+R` opens the *Run git command* dialog, whose input is
  `input[aria-label="Git command"]`, not the dock, whose own input, `input[aria-label="Run git command"]`, is there
  while the dock is open. A command run from that dialog opens the dock by itself, 200 px high unless the dock was
  dragged to another height before, so a click on the dock's toggle (`[data-dock-toggle]`) right after closes it. With
  no dialog open, ``Ctrl+` `` toggles the dock too. The toggle works before any command has run; the walk notes of
  September 2026 have it disabled until then.
- **Hover hints are native `title` tooltips,** drawn by the OS outside the page; the app has no tooltip component of its
  own. A script can show which element is under the pointer and what its `title` says, never that the tooltip was
  painted: that is a hand look.
- **To measure in the other theme,** change it through Settings › General › `button[aria-label="Theme"]` (*Light*,
  *Dark*, *Follow system*) and put it back after: the choice goes into the profile's localStorage and into
  `recents.json` in the store folder, which every build shares. The toolbar's theme toggle is the app's switch too, but
  it only sets light or dark: going back to *Follow system* needs Settings. Setting `data-theme` on `documentElement`
  from a script is not the app's switch: the app's own idea of the theme and the stored choice stay as they were, and
  the app sets the attribute again at its next theme change. *Not re-tested:* in September 2026 a pill's colours came
  back byte-identical across such a flip; nothing in today's source explains that.
- **A letter typed for a type-ahead** needs a name in the fixture that it matches (in the app's Select: one that starts
  with it, else one that contains it). Read the fixture's script before picking the letter.
- **When a key does nothing,** look at what the page received (a `keydown` listener installed through the driver's eval
  step) before suspecting the feature.
- **Right-click menus,** *not re-tested:* a menu could fail to open on the first try just after a heavy render
  (September 2026). Try again after about 500 ms.
- **After two blind tries at the same failure, instrument the build** instead of guessing a third time: a temporary log
  on `window`, read back through the driver's eval step, settled one such case in a single run. Take it out again after.
```

### 3. `smoke-cdp.md`: two new sections before *Fixture and cleanup*

```markdown
## Proof outside the page

What the walks used as evidence, and what misled them. Moved here on 2026-12-03 from the notes of the walks of September
and October 2026. *Run* marks what was run again that day, with git 2.55.0.windows.1 in Git Bash (MSYS runtime 3.6.9);
*not re-tested* marks what stands as the walk of that time found it. All of it was run or read on Windows; the git
bullets are expected to hold on Linux too, and the bullet on the installed exe is for Windows only.

- **Is a conflict still open?** Ask `git ls-files -u <path>`: it prints the path's stages while the conflict is open
  (three lines for a file changed on both sides) and nothing once it is resolved and staged (run).
  `git diff --cached --name-only` lists the path both times; only `--name-status` tells the two apart, `U` then `M`
  (run).
- **A staged new file blocks a true merge.** `git merge` refuses, with *Your local changes to the following files would
  be overwritten by merge*, while a new file is staged, even one that neither side of the merge has; a fast-forward goes
  through (run). Unstage the file, merge, and add it again.
- **A rewound submodule and `commit -a`.** In a fixture with submodules (`bd2-fixture.sh`, `linked-fixture.sh`),
  `git commit -a` in the parent records a submodule at the commit it is on now (run, with one submodule), so a pointer
  rewound for a row is committed as rewound; that the row then has nothing left to update is reasoned, not run. Rewind
  the submodules last, as `bd2-fixture.sh` does.
- **The `work` fixture's `slow` remote** answers after 60 s: `remote.slow.uploadpack` is a script that sleeps first
  (read in both fixture scripts). *Not re-tested:* that held up the tag rows, whose check asks every remote; the walk
  removed the remote for them and added it back after, with that setting.
- **On Windows an installed exe is not the built exe,** *not re-tested:* Tauri patches the exe for each bundle type, so
  the installed `t4-git-ui.exe` and `target/release/t4-git-ui.exe` differ, and a hash comparison fails on a good
  install. Compare the modified time, or check the behaviour.
- **An external diff or merge tool on Windows** is started by the app itself, with no shell in between (read in
  `crates/git-core/src/tools.rs`), so `Win32_Process` shows it with the app's pid as its parent and with its whole
  command line. That is how the two sides handed to a tool were checked. On Linux and macOS the tool is started through
  `sh -c`.

## Shell traps on Windows

From the same walk notes, moved here on 2026-12-03, with the same marks: *run* (that day, in Git Bash) and
*not re-tested*.

- **Git Bash rewrites an argument that starts with a slash** before a Windows program sees it: `/S` arrives as `S:/`,
  and as `/S` with `MSYS2_ARG_CONV_EXCL='*'` set for the command (run). So start a silent install as
  `MSYS2_ARG_CONV_EXCL='*' "<setup>.exe" /S`. *Not re-tested:* a setup started with a bare `/S` opened its wizard, and
  the silent install looked like a hang; a setup process whose memory stayed the same for 90 s was that wizard waiting,
  not a stuck install.
- **A path with `[` in it is not rewritten.** `/c/tmp/ab/x` arrives as `C:/tmp/ab/x`, and `/c/tmp/[ab]/x` arrives as it
  was written (run, with these two paths). Write such a path as `C:/…`.
- *Not re-tested:* `Start-Process -Wait` on a setup run with `/R` returns only when the app that the setup started again
  exits, and `taskkill` without `/F` does not close the app.
- *Not re-tested:* `node docs/smoke/cdp.mjs … | grep …` can print nothing at all: node died at exit on a libuv assertion
  and the piped output was lost. Send the output to a file and read the file.
- *Not re-tested:* the Playwright MCP server's screenshot `filename` only writes under the repository, into
  `.playwright-mcp/`, the folder *Fixture and cleanup* says to delete.
```

### 4. `smoke-linux.md`, § 3 *Drive*: the first paragraph

So that a walker on Linux is sent to the new section too. The paragraph becomes:

```markdown
The DOM is the one `smoke-cdp.md` § *Selectors that hold* describes, and its traps apply too; so does its § *Proof
outside the page*, the bullet on the installed exe aside. Carry `document.title` in every measurement, and never select
a toolbar button by position.
```

### 5. After the commit

The note outside the repository is deleted, with its line in that note store's index, and the one link to it is pointed
at `docs/smoke/smoke-cdp.md`. That is not a change to the repository.

### 6. From the triage of 2026-12-03

Two fixes, ruled by the owner (*From the change review, for triage* below). The last sentence of the banner bullet in
step 2, on matching the whole text, is the first. The second: the older *Banners* bullet of *Selectors that hold*, which
named four of the buttons, is replaced with:

```markdown
- Banners: `[class*="banner"]`. Their buttons (read in `banners.ts` on 2026-12-03): a merge has `Abort` and
  `Commit merge`; a rebase, `Abort`, `Skip` and `Continue`; a cherry-pick or a revert, `Abort` and `Commit`; a bisect,
  `Good`, `Bad`, `Skip` and `Reset`, and `Reset` alone until a good and a bad commit are both marked; a detached HEAD
  with nothing in progress, `Create branch…`, and before it `Checkout <branch>` when there is a local branch to offer
  (`main`, else `master`, else the first one); open conflicts, `Open commit panel`, in every view but the changes view.
  More than one banner can show at once (a merge and its conflicts), and while an operation runs every banner button is
  disabled but `Commit merge`, `Commit` and `Open commit panel`.
```

The third item of that triage was accepted, and has a row in `docs/plans/open-items-done.md` §AZ.

## Taken in this plan, for the owner to overturn

- **Tips 8 and 20 do not move,** and tips 22 and 23 lose a part (the reasons are in the list above). They stay findable
  in this plan, which is archived when the work is done.
- **The stale Toolbar bullet is fixed in the same change** (step 1), because the new banner bullet contradicts it.
- **Everything goes into `smoke-cdp.md`,** the doc both the Windows and the Linux how-to already point at for selectors,
  with one sentence added to `smoke-linux.md`. The git and process tips are not Windows-only, so their section says so.

## Put to the owner, and ruled on 2026-12-03

- **Nine tips are not re-tested** (1 in part, 2, 3, 5, 10 in part, 11, 17 in part, 21, 25 in part). The plan moves them
  marked. The other way is to walk them first on the Windows VM: an install run for 1, 2 and 11, a driven app for 3, 5,
  10, 17 and 25; a flake (21, and the swallowed click of 17) may not show in a walk at all.
- **The note is deleted after the commit** (step 5). Tips 8 and 20, and the parts dropped from tips 22 and 23, are then
  kept only in this plan. A go on the plan covers that deletion unless the owner says otherwise.

## Noticed, left alone

- `smoke-cdp.md`, *Never select a toolbar button by position*: the reader agent reports that every toolbar control now
  sits in a wrapper of its own, so the selector the paragraph quotes would no longer resolve to **Pull**. Read again
  after the change review, by the main session and then by the reviewer: `ToolbarButton`, `Button` and `IconButton` each
  put their button inside a `<span role="none">` (`DisabledHint.tsx`), and the one button left as a direct child of the
  toolbar is the *Branch filter* of the History view (the app's own Select, `Toolbar.tsx`; not there at the narrowest
  toolbar tier). So the selector resolves to the Branch filter in the History view and to nothing elsewhere; not run in
  the app. The rule the paragraph gives still stands. **Ruled 2026-12-03, the owner: accepted as it stands,** with no
  reopen trigger; the row is in `docs/plans/open-items-done.md` §AZ. The ruling was given on a report that said the
  selector matched no button; the Branch filter was found after it, and the owner was told the same day.
- `smoke-cdp.md`, *Icon buttons have no text* ("a text match on Stage finds **Stage all** first"): read by the main
  session after the change review, and it holds: the header button's text is *Stage all* (*Stage selected* while rows
  are selected) and a row's button is an icon button labelled `Stage` (`FilesColumn.tsx`).

## From the change review, for triage

- **A text match on `Commit` also hits *Commit & Push*,** the button beside the panel's and the dialog's Commit; the
  banner bullet does not say to anchor the match (`^Commit$`). Skipped: it is new advice, not one of the tips.
  **Ruled 2026-12-03, the owner: fix it** (step 6).
- **The older *Banners* bullet lists only four of the banner buttons** (`Abort`, `Commit merge`, `Open commit panel`,
  `Continue`); the new bullet adds `Commit`, and a stopped rebase also has `Skip`. Skipped: the older bullet is not part
  of this change.
  **Ruled 2026-12-03, the owner: fix it** (step 6).

## Verification

- No line over 120 characters in the new text; each place the text goes in is found exactly once before the edit.
- `git diff --stat` shows the two docs and this plan, nothing else.
- A change review by a fresh reader: every claim in the new text against the source, and the text against this plan.

## Review record

- 2026-12-03: drafted. Checks: five shell and git experiments run; 17 claims read in the source by a reader agent, the
  ones the text leans on read again by the main session.
- 2026-12-03, review pass 1 (a fresh reader, against the source): no wrong selector, label or count; 12 findings, all
  taken. The text no longer sends a Linux walker to `cdp.mjs` flags; the Windows-only exe bullet names Windows, and the
  git bullets say they were run on Windows only; the wizard after a bare `/S`, the submodule row's consequence and the
  dock toggle's history are marked as not run; `--name-only` was run again for the resolved state; the banner bullet
  keeps to Commit; the dock bullet names both inputs; the theme bullet names the trigger as a button and the toolbar
  toggle; the type-ahead bullet gives the Select's rule; the rebase bullet names the dropped case; tip 5's line names
  the folder; the note's deletion is put to the owner.
- 2026-12-03, review pass 2 (the same reader): the 12 fixes hold; 4 small findings, all taken. Tip 15's outcome says the
  rebase labels are left out; tip 12's says `Get-Process` is not named; the dock bullet says its input is there while
  the dock is open; the count of experiments is five.
- 2026-12-03, review pass 3 (the same reader): the four fixes hold; one finding, taken: "a command run from it" in the
  dock bullet now says "from that dialog".
- 2026-12-03, review pass 4 (the same reader): no issues. After it, only the status line and this bullet were added.
- 2026-12-03: the owner gave the go and chose to move the nine tips marked *not re-tested* instead of walking them
  first; the go covers the deletion of the note. The text of this plan went into the two docs as it stands here, by
  script.
- 2026-12-03, change review pass 1 (a fresh reader, the changed docs against the source): nothing false, the docs word
  for word the plan's text; five small findings. Three taken: the Linux pointer now sets aside only the bullet on the
  installed exe, because the bullet on external tools holds the Linux fact; ``Ctrl+` `` is said to work with no dialog
  open; the bracket-path bullet says it was run with two paths. Two skipped and listed for triage above.
- 2026-12-03, change review pass 2 (the same reader): no issues. After it, only the status line and this bullet were
  added.
- 2026-12-03, triage: the owner ruled on the three items in one answer, taking the recommendation on each: the two
  skipped findings are fixed (step 6), and the dated paragraph on the toolbar selector is accepted as it stands.
- 2026-12-03, change review pass 3 (the same reader, the triage fixes against the source): the two fixes hold; one
  finding, taken. The accepted row and this plan said the old toolbar selector matches no button; it resolves to the
  Branch filter in the History view. The owner's ruling was given before that was found, and the owner was told. Three
  optional notes: the header button also reads *Stage selected*, taken; the *Banners* bullet left out that banners stack
  and that most of their buttons are disabled while an operation runs, taken as one sentence, for the owner to overturn;
  the row cites this plan's archive path, settled by the move.
- 2026-12-03, change review pass 4 (the same reader): no issues. One optional note, put to the owner: "while an
  operation runs" also covers the time a native confirm box is open. After it, only the status line and these bullets
  were added, and the plan moved to `docs/archive/plans/`.
- 2026-12-04: the owner kept the acceptance of the toolbar paragraph with the corrected facts, and accepted the optional
  note of pass 4 as written; both are in `docs/plans/open-items-done.md` §AZ.
