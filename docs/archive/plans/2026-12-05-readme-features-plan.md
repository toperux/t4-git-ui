# Plan: the README's Features section lists what the app ships

_Written 2026-12-05. Status: **executed 2026-12-05**, on the owner's go; the owner answered D1, D2, D3 and D5 to D8
that day._

**Goal:** `README.md` › *Features* has a bullet for each shipped feature that has a dialog or a surface of its own.
Today six of them appear only in a closing line, `Shipped since v1: …`, under a heading that still says `(v1)`.

**Source:** the history sweep of 2026-12-05 left that line in place because it is the only mention of those six features
(`docs/plans/open-items-done.md` §BC, *The README's Shipped since v1 line stays*).

**Not in this plan:** the wording of the bullets that exist today, the keyboard table, screenshots, the *Install* and
*Updating* sections, `src/README.md`.

## Part 1 — the edits

1. The heading `## Features (v1)` becomes `## Features`.
2. Ten new bullets. Five cover the six features the closing line names and no bullet covers: cherry-pick and revert,
   interactive rebase, blame, file history, and worktrees and submodules in one. One is for the Files tab, which the
   closing line does not name and which holds the Blame toggle (D6). Four more are for features that ship and have no
   bullet (D2): compare two commits, the diff window, external diff and merge tools, remotes. Exact text in Part 2; the
   order below (D1, D8).
3. The closing line
   `Shipped since v1: cherry-pick / revert from a commit row, interactive rebase, in-app updates, blame, file history, submodules, worktrees, bisect, tabs and windows.`
   leaves the README (D5). Bisect and tabs already have bullets; in-app updates has the *Updating* section (D3).
4. The line goes to `README-history.md` as written, after the section that file has now, under a new heading:
   ``## From *Features*, moved <the day of the edit>``. The README's pointer sentence under *Status / roadmap*, today
   ``The history of this section is in `README-history.md`.``, becomes
   ``This file's history is in `README-history.md`.`` and stays where it is (D5).
5. The empty line between the *Settings* bullet and the *Tabs and windows* bullet goes, so the section is one list (D4).
6. No existing bullet changes by a word.
7. `docs/plans/open-items-done.md` §BC, the row *The README's Shipped since v1 line stays*, gets a dated note at its
   end, as other closed rows carry:
   ``*(<the day of the edit>: the rewrite ran, `2026-12-05-readme-features-plan.md`; the line is in `README-history.md`.)*``
   The row's own text stays as written.

**The order of the section after the edit** (D1, D2; new bullets marked +):

Revision grid · Sidebar · + Worktrees and submodules · Details pane · + Files tab · + Blame · + File history · + Compare
two commits · + Diff window · Commit panel · Branch and remote operations · + Cherry-pick and revert · + Interactive
rebase · + Remotes · State banners · Start screen · the themes bullet · Settings · + External diff and merge tools ·
Tabs and windows · Bisect · Stashes · Signing · Two views · Command palette.

## Part 2 — the new bullets, exact text

Written in the form the section already uses: a bold name, a dash, a compact description, one unwrapped line each.

**The five, and the Files tab (edit 2):**

```markdown
- **Cherry-pick and revert** — from a commit's row menu, each with a dialog that previews the command: commit right away or leave the result staged, and for a pick optionally record the source commit (`-x`). With commit right away on, a conflict stops it on a banner with Abort and Commit.
- **Interactive rebase** — from a commit's row menu: git writes the todo and a dialog edits it. Reorder the commits, mark each pick / reword / edit / squash / fixup / drop, keep or flatten any merges in the range, and optionally update the branches inside it (`--update-refs`, git 2.38 or newer). A dirty tree is stashed first and restored after.
- **Files tab** — beside a commit's changed files, every file in that commit: a folder tree with a filter, the selected file's content, and a row menu (copy path, open, save as, blame, history).
- **Blame** — a toggle in the content view adds a gutter with each hunk's commit, author and age; click a hunk to select its commit in the graph, or step back to the blame of its parent.
- **File history** — History on a file filters the graph to the commits that touched it, following renames; a chip beside the search field clears it.
- **Worktrees and submodules** — each gets a sidebar section once the repository has a second worktree or a submodule. Worktrees: open one in a tab, add (from the Repository menu too), remove, lock / unlock, prune. Submodules: open one in a tab or update it, and a moved submodule pointer shows as a change.
```

**Four more features that ship and have no bullet (D2):**

```markdown
- **Compare two commits** — Ctrl+click a second row: the details pane lists the files that differ between the two, in the direction of the clicks.
- **Diff window** — a button in the details pane's diff header opens the file list and the diff full-window.
- **External diff and merge tools** — pick one in Settings from the built-in templates or give a custom command; **Open in diff tool** sends a file's diff there, and **Resolve in editor** on a conflicted file opens the merge tool (VS Code's merge editor when none is set and `code` or `codium` is on `PATH`).
- **Remotes** — add one from the Repository menu; a remote's own menu in the sidebar fetches it, renames it, changes or copies its URL, or removes it.
```

**Where each claim comes from** (read in the source on 2026-12-05, not run in the app):

| Bullet | Claim | Source |
|---|---|---|
| Cherry-pick and revert | row menu items; dialog with *Commit right away* and *Record the source commit (-x)* | `src/screens/RepoWindow/dialogs/OpsDialogs.tsx`; smoke group U |
| Cherry-pick and revert | a pick or a revert that stops shows a banner with **Abort** and **Commit**; a pick left staged (`-n`) keeps no `CHERRY_PICK_HEAD`, so it has none | `src/screens/RepoWindow/banners.ts`; `src/screens/RepoWindow/dialogs/OpsDialogs.tsx` (`PickDialog`); smoke group U |
| Interactive rebase | the six actions; `--update-refs` needs git 2.38 | `src/screens/RepoWindow/dialogs/rebaseTodo.ts` (`ACTIONS`, `updateRefsSupported`) |
| Interactive rebase | starts from a commit's row menu; git writes the todo; *Keep merges* / *Flatten*, `--update-refs`, *Stash and continue* | `src/screens/RepoWindow/dialogs/RebaseInteractiveDialog.tsx`; smoke group Z |
| Files tab | the tab, the tree, the filter, the content view | smoke group AK |
| Files tab | the row menu items | `src/screens/RepoWindow/ChangedFileList/FileRowMenu.tsx` |
| Blame | the toggle and the gutter (short SHA, author, age) | smoke group AL |
| Blame | *Select in graph*, *Blame parent* | `src/screens/RepoWindow/DiffViewer/FileContent.tsx` |
| File history | `git log --follow`; the chip beside the search field | `crates/git-core/src/log/history.rs`; smoke group AM |
| Worktrees and submodules | worktree row menu (*Open*, *Lock…* / *Unlock*, *Remove…*), section menu (*Add worktree…*, *Prune*); *Open* opens a tab of this window | `src/screens/RepoWindow/Sidebar.tsx`, `Sidebar.test.tsx`; `src/screens/RepoWindow/actions.ts` (`switchRepo`) |
| Worktrees and submodules | the Worktrees section renders with more than one worktree, Submodules with at least one; *Add worktree…* is in the Repository menu | `src/screens/RepoWindow/Sidebar.tsx` (`worktrees.length > 1`, `submodules.length > 0`); `src/screens/RepoWindow/Toolbar.tsx` |
| Worktrees and submodules | submodule *Open* (a tab) / *Update*; a moved pointer is a change | `src/screens/RepoWindow/Sidebar.tsx`; smoke group AP |
| Compare two commits | Ctrl+click, *From* / *To* in click order, files that differ between the two trees | `src/screens/RepoWindow/DetailsPane.tsx` (`CompareDetails`); smoke group N |
| Diff window | *Open diff window* in the details pane's diff header; the commit panel's diff has none | `src/screens/RepoWindow/DiffViewer/DiffViewer.tsx`; `src/README.md`; smoke group Q |
| External diff and merge tools | Settings *Diff tool* / *Merge tool*, templates and Custom | `src/screens/SettingsDialog/ToolSection.tsx`; smoke group R |
| External diff and merge tools | *Open in diff tool*; *Resolve in editor* hands a conflict to the set merge tool, else to VS Code's merge editor, launched as `code` or `codium` from `PATH` | `src/screens/RepoWindow/CommitPanel/CommitPanel.tsx` (`resolveInEditor`); `crates/git-core/src/conflict.rs` (`open_merge_editor`, `EDITORS`) |
| Remotes | *Add remote…* in the Repository menu; the remote row's *Fetch*, *Copy URL*, *Rename…*, *Change URL…*, *Remove…* | `src/screens/RepoWindow/Sidebar.test.tsx`; smoke group P |

## Decisions for the owner

_The owner answered on 2026-12-05: (a) on each of D1, D2, D3, D5, D6, D7 and D8. D4 was taken as obvious and stands
unless the owner overturns it._

- **D1. Where the new bullets go.** (a) Beside the bullet of the same area: *Worktrees and submodules* after *Sidebar*;
  *Files tab*, *Blame*, *File history* (and *Compare two commits*, *Diff window*) after *Details pane*; *Cherry-pick and
  revert*, *Interactive rebase* (and *Remotes*) after *Branch and remote operations*; *External diff and merge tools*
  after *Settings*. A reader finds a feature next to its neighbours; the diff interleaves new lines with old ones. (b)
  All at the end, after *Command palette*. The diff is one block; the list reads as old features, then newer ones, which
  is the framing the sweep set out to remove. **Recommendation: (a).**
- **D2. The four further bullets.** Compare two commits, the diff window, external diff and merge tools and remote
  management ship and have no bullet, and the closing line never named them. (a) Add all four. The Features list is then
  complete for every feature that has a dialog or a surface of its own; the section grows by four lines. (b) Add none:
  the plan stays at the six. (c) Pick some. Smaller things with no bullet are left out on purpose in every option:
  deleting or renaming a branch from a commit row, the tags tree, intra-line highlighting, folder staging, the recents
  submenu. They would extend existing bullets, which this plan does not reword. **Recommendation: (a).**
- **D3. In-app updates.** The closing line names it and no Features bullet does, but *Updating* is a section of its own,
  the next but one after *Features*. (a) No bullet. (b) A one-line bullet:
  `- **Updates** — on launch the app asks GitHub for a newer release and installs it on a click; see *Updating* below.`
  **Recommendation: (a)**, since the section says more and a reader scrolling for it finds it by its heading.
- **D4. The empty line inside the list** (edit 5). It is a leftover of the split between v1 bullets and later ones.
  Taken as obvious: it goes. The owner can overturn this.
- **D5. What happens to the closing line** (edits 3 and 4). (a) It moves to `README-history.md` as written, and the
  pointer sentence is reworded to cover the whole file. Cost: a sentence the owner approved is reworded. (b) It
  moves, the pointer sentence stays as it is, and *Features* gets the same sentence at its end. No wording changes; the
  README then says it twice. (c) It is deleted. Nothing is lost that the repo does not hold elsewhere:
  `docs/smoke/smoke-test-post-v1.md` lists the post-v1 features group by group. Edit 4 then falls away and edit 7's note
  ends at the plan's name. **Recommendation: (a)**, the same treatment the sweep gave the other journal lines.
- **D6. The Files tab bullet.** The closing line does not name the Files tab, and D2's four did not include it, so it is
  a bullet nobody asked for. The Blame bullet says "a toggle in the content view", and the content view is the Files
  tab's. (a) Keep it. (b) Drop it and reword the Blame bullet to stand alone. **Recommendation: (a).**
- **D7. Conditions the bullets leave out.** The reviewer of pass 6 listed these, none stated in a bullet; they are the
  reviewer's reading of the source, which the main session did not check again: the interactive rebase item is offered
  only on a branch that is checked out, with no operation in progress, on a commit that has a parent; cherry-pick is not
  offered on HEAD's own commit; on macOS the compare gesture is ⌘+click (the README says "Ctrl is ⌘ on macOS" only under
  *Keyboard shortcuts*, as it does for the existing `Ctrl+K` and `Ctrl+Shift+R`); the compare needs a commit selected
  first and never takes the working-tree row; Blame is greyed for a binary or a truncated file; the Files tab's row menu
  also has *Show in Changes*; *Open in diff tool* is an icon button, greyed with no tool set and absent on a conflicted
  or untracked file; two of the tool templates are Windows-only; *Open*, *Lock…* and *Remove…* are greyed on the rows
  where they cannot apply; the existing Settings bullet lists the settings and does not name the tools. (a) Leave all of
  them out: a Features bullet says what the feature is, and the existing bullets carry no such conditions either. (b)
  Name which to add. **Recommendation: (a).**
- **D8. Where the Remotes bullet sits.** (a) After *Interactive rebase*, in the operations cluster, as the order above
  has it. (b) After *Worktrees and submodules*, by *Sidebar*: the reviewer found the name close to the Sidebar bullet's
  "remotes" and the menu is the sidebar's. Either reads; the difference is small. **Recommendation: (a)**, since adding
  and configuring a remote is an operation and the Sidebar bullet describes what the sidebar shows.

## Verification

- **Before the go:** every claim in a new bullet is checked against the file in the table above (the plan review).
- **After the edit:** a word-level diff shows that no existing bullet changed; `git diff --check` is silent; the section
  is one list of 25 bullets (15 before, 10 added); the moved line is in `README-history.md` word for word.
- **Not run:** no gate and no walk. The change is prose in three markdown files. The claims are read from source, so a
  feature that is in the code but broken in the app would still be listed.

## Review record

_Pass 1 (2026-12-05, the main session, against the source): 7 findings, all fixed. Two bullets said a worktree or
submodule opens "in the window"; it opens a tab. The merge-tool clause did not name the button or the VS Code fallback.
The banner claim cited a style-guide row that was not read; it now cites smoke group U and covers a pick only, since a
revert's banner was not checked. The interactive rebase bullet did not say where it starts. D3 said "three screens
down", unmeasured. The pointer sentence and the fate of the closing line had no decision (now D5). The final order and
the §BC note were missing._

_Pass 2 (2026-12-05, the main session): 4 findings, all fixed. Three code spans nested backticks and would not
render. The status line named D4, which is taken. D5 (a) miscounted the reworded words. *Not run* said two files; the
edits touch three._

_Pass 3 (2026-12-05, the main session): none found._

_Pass 4 (2026-12-05, the main session, after the owner's answers): 2 findings, fixed. The goal said "every shipped
feature", which D2 does not deliver. The status line ran past 120._

_Pass 5 (2026-12-05, the main session): none found._

_Pass 6 (2026-12-05, an independent read-only reviewer on Sonnet, asked for by the owner): 9 findings and 2 notes on the
order. The main session checked findings 1, 2, 3, 4, 5 and 7 in the source before acting. Fixed: the banner sentence was
false for a pick left staged and wrongly left out revert (1); the two sidebar sections are conditional and the first
worktree is added from the Repository menu (2); `--update-refs` needs git 2.38 while the README asks for 2.24, and
merges are offered only when the range has them (3); the diff window's button is the details pane's only (4); the VS
Code fallback needs `code` or `codium` on `PATH` (5); edit 2 said the closing line names the Files tab, which it does
not (7, now D6). Put to the owner: the remaining unstated conditions (3, 5, 6, 8, 9: D7) and the place of the Remotes
bullet (D8). The reviewer found no stale reference elsewhere and no dialog left without a bullet. Completeness was also
checked by the main session against the group headings of `smoke-test-post-v1.md`, headings only._

_Pass 7 (2026-12-05, the main session, on the text pass 6 changed): 1 finding, fixed. D7 called the reviewer's list
"true in the source" though the main session had not checked it._

_Pass 8 (2026-12-05, the main session): none found._

_Pass 9 (2026-12-05, the main session, after the owner's answers to D6, D7 and D8, which changed no bullet and no
edit): none found._

_Change review (2026-12-05, the main session, the full diff against this plan): pass 1 found nothing. Triage, one item:
the bullets were checked by reading, not in the running app; the owner accepted it, closed (`open-items-done.md` §BD).
Pass 2, on that record: 2 wording findings, fixed. Pass 3: none._
