# t4-git-ui

A GitExtensions-style git client for Windows, macOS and Linux: commit graph, staging down to the line, branch / remote operations with live output — in a compact, keyboard-friendly desktop app.

Rust core (`git2` for reads and the index, the system `git` for everything that touches the network, hooks or merges), Tauri 2 shell, React UI.

## Features

- **Revision grid** — lane graph for all branches or the current one (the graph column fits the rows in view), ref chips (HEAD, local, remote, tags, stashes), text filter, working-tree row while the tree is dirty; virtualized, fine with very large histories. Right-click a commit to check out or reset the branches sitting on it, merge it (or a branch on it) into the current branch, rebase the current branch onto it, create a branch or tag there, or copy the SHA.
- **Sidebar** — local branches, remotes, tags and stashes; branches with `/` nest in folders (remote ones too), a branch whose tip is already inside another is marked `merged`.
- **Worktrees and submodules** — each gets a sidebar section once the repository has a second worktree or a submodule. Worktrees: open one in a tab, add (from the Repository menu too), remove, lock / unlock, prune. Submodules: open one in a tab or update it, and a moved submodule pointer shows as a change.
- **Details pane** — commit metadata, changed files (flat / tree), unified and side-by-side diffs with per-line syntax highlighting (JS/TS, Rust, CSS, JSON, HTML, Python), whitespace toggle.
- **Files tab** — beside a commit's changed files, every file in that commit: a folder tree with a filter, the selected file's content, and a row menu (copy path, open, save as, blame, history).
- **Blame** — a toggle in the content view adds a gutter with each hunk's commit, author and age; click a hunk to select its commit in the graph, or step back to the blame of its parent.
- **File history** — History on a file filters the graph to the commits that touched it, following renames; a chip beside the search field clears it.
- **Compare two commits** — Ctrl+click a second row: the details pane lists the files that differ between the two, in the direction of the clicks.
- **Diff window** — a button in the details pane's diff header opens the file list and the diff full-window.
- **Commit panel** — unstaged / staged lists (flat or as a folder tree — chains of single folders fold into one row, guide lines mark the depth) with multi-select and a right-click menu (stage / unstage, discard, copy path, open, reveal in folder), stage / unstage / discard whole files, hunks or selected lines (mode changes ride along), keep *ours* or *theirs* per conflicted file, amend, Signed-off-by, message history, Commit & Push; or the same as a full-window commit dialog (lists and message stacked left, diff right). Hooks and GPG signing run through the real `git`.
- **Branch and remote operations** — fetch / pull / push, merge, rebase (continue / abort), checkout, create / rename / delete branches, create (optionally pushing right away) / push / delete tags (locally or on a remote), stash push / apply / pop / drop, each with a dialog that previews the exact `git …` command; output streams into a dock with Cancel. Anything else: **Run git command…** (`Ctrl+Shift+R`, or the prompt line in the dock) runs any `git …` line with completions for subcommands, flags, refs and your history.
- **Cherry-pick and revert** — from a commit's row menu, each with a dialog that previews the command: commit right away or leave the result staged, and for a pick optionally record the source commit (`-x`). With commit right away on, a conflict stops it on a banner with Abort and Commit.
- **Interactive rebase** — from a commit's row menu: git writes the todo and a dialog edits it. Reorder the commits, mark each pick / reword / edit / squash / fixup / drop, keep or flatten any merges in the range, and optionally update the branches inside it (`--update-refs`, git 2.38 or newer). A dirty tree is stashed first and restored after.
- **Remotes** — add one from the Repository menu; a remote's own menu in the sidebar fetches it, renames it, changes or copies its URL, or removes it.
- **State banners** — detached HEAD, merge / rebase in progress, conflicts.
- **Start screen** — recent repositories (pin, filter), open, clone with progress, init; a friendly screen when `git` is missing.
- Light and dark themes following the OS, or a toggle in the toolbar; no flash on launch; every colour pair audited for WCAG contrast.
- **Settings** — git executable, theme (light / dark / follow the OS), diff context lines and whitespace default, and whether the Changes view closes itself after a commit that leaves nothing to commit; applied on change, the git path on Apply.
- **External diff and merge tools** — pick one in Settings from the built-in templates or give a custom command; **Open in diff tool** sends a file's diff there, and **Resolve in editor** on a conflicted file opens the merge tool (VS Code's merge editor when none is set and `code` or `codium` is on `PATH`).
- **Tabs and windows** — every open repository is a tab; drag a tab (or the toolbar's repository name) to reorder it, tear it off into a window of its own, or drop it on another window; Quit brings every window back next launch.
- **Bisect** — mark a commit good or bad from its row, then drive the loop from the banner; the marks show as chips.
- **Stashes** — click one to preview it in place of the commit panel (untracked files included), or manage them all in a browser.
- **Signing** — a Settings section over the global `gpg.format` / `user.signingkey` / `commit.gpgsign` / `tag.gpgsign`, a per-commit override, and a `signed` chip on signed commits.
- **Two views** — History (graph + details) and Changes (staging) take turns in the content area; Alt+1 / Alt+2 switch; each tab keeps its own. Below 1000px the sidebar folds to a rail, below 800 the toolbar to icons and the panes to two columns; the window goes down to 700 × 500.
- **Command palette** — Ctrl+K: every action, view, branch and recent repository behind one search box.

## Install

Grab the installer for your platform from the [Releases](../../releases) page:

- Windows: `T4-Git-UI_<version>_x64-setup.exe` (NSIS, per-user, no admin prompt). Signed with a
  Certum Open Source certificate, publisher "Open Source Developer Christopher Montevirgen"
  (v0.10.14 and earlier are unsigned). SmartScreen can still warn while the certificate builds a
  download reputation: **More info** → **Run anyway**.
- macOS: `T4-Git-UI_<version>_universal.dmg` (Apple Silicon and Intel). Gatekeeper stops the first
  launch either way: v0.5.0 and earlier are unsigned, and releases after v0.5.0 are signed with a
  self-signed certificate but **not notarized**. Open it from **System Settings → Privacy &
  Security → Open Anyway**; on macOS 14 and earlier, right-click → Open does the same. What
  signing buys is a stable identity, which is what macOS keys Documents / Desktop / Downloads
  access to — an unsigned build re-asks every launch.
- Linux: `.deb`, `.rpm` or `.AppImage`
  - If the AppImage opens a blank window (seen under XWayland on some GPUs, e.g. a VMware VM),
    run it with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, on every launch (in the launcher, say). An
    in-app update's restart keeps it.

Every package has a `.sha256` sidecar next to it.

Requirements: `git` ≥ 2.24 on `PATH`. Windows installs the WebView2 runtime automatically if it is missing.

## Updating

On launch the app asks GitHub once whether there is a newer release; if there is, a badge
appears next to the Settings gear, on the start screen and in the repo toolbar. Clicking it
opens **Settings → Updates**.

That page has a *Check for updates on launch* toggle, a status line naming the version you
are on, a **Check now** button that works with the toggle off, and an **Update to X…** button
beside it — greyed out and reading *Up to date* until a check finds something. Clicking it
downloads with a progress bar, installs, and restarts. Nothing installs without that click.

`.deb` and `.rpm` installs are not updated in place — those belong to the package manager, so
the button reads **Download…** and opens the releases page instead. An AppImage updates in
place, like Windows and macOS.

Downloads are verified against a signing key held outside this repository. A release built
without that key ships no signatures, and the app refuses it.

Anything installed before v0.5.0 predates all of this and has to be replaced by hand once.

## Build from source

Prerequisites: Rust stable, Node 24, `git`. Linux additionally needs the Tauri 2 packages
(`libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`).

```sh
npm install
npm run tauri dev        # run with hot reload
npm run tauri build      # installers under target/release/bundle/

cargo test --workspace   # core tests (temp repos; some need the git CLI) + the Tauri crate's
npm test                 # frontend tests (vitest)
cargo clippy --workspace --all-targets -- -D warnings
```

`npm run tauri build` needs `TAURI_SIGNING_PRIVATE_KEY` and
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` set — the bundler now generates updater signatures, and a
public key with no private key is an error, not a warning. `npm run dev` and plain `cargo
build` are unaffected.

Layout: `crates/git-core` (pure Rust, no Tauri) · `src-tauri` (IPC glue) · `src` (React; see [`src/README.md`](src/README.md)).
Design: [`docs/design/style-guide.md`](docs/design/style-guide.md) is the token source of truth; `node docs/design/canvases/build/build.mjs` regenerates `src/theme/tokens.css` and the canvases, `node docs/design/canvases/build/contrast.mjs` audits contrast.
Plan and milestone log: [`docs/archive/plans/2026-08-31-git-ui-v1-plan.md`](docs/archive/plans/2026-08-31-git-ui-v1-plan.md).

## Keyboard shortcuts

Ctrl is ⌘ on macOS.

| Where | Keys | Action |
|---|---|---|
| Start screen | `Ctrl+O` / `Ctrl+Shift+O` / `Ctrl+N` | Open / Clone / Initialize |
| Start screen | `↑` `↓` `Home` `End` `Enter` `Delete` | Navigate recents / open / remove |
| Both screens | `Ctrl+,` · `Ctrl+Q` | Settings · Quit |
| Repo window | `Alt+1` · `Alt+2` | History · Changes |
| Repo window | `Ctrl+K` | Command palette |
| Repo window | ``Ctrl+Shift+` `` | Collapse / expand the sidebar (remembered per view: History, Changes) |
| Repo window | `F5` · `Ctrl+F5` | Refresh · Fetch |
| Repo window | `Ctrl+Shift+L` · `Ctrl+Shift+U` | Pull… · Push… |
| Repo window | `Ctrl+B` | Create branch… |
| Repo window | `Ctrl+Shift+R` | Run git command… |
| Repo window | `` Ctrl+` `` | Toggle output dock |
| Repo window | `Ctrl+Shift+W` | Close repository |
| Lists | `↑` `↓` `Home` `End` · `Shift`/`Ctrl`+click · `Ctrl+A` | Move · multi-select · select all |
| Commit panel | `Enter` / double-click · `Delete` | Stage / unstage selection · discard |
| Commit panel | `Ctrl+Enter` | Commit |
| Commit panel | double-click the working-tree row | Open the commit dialog |
| Diff (staging) | click · `Shift`+click · `Ctrl`+click · `Enter` · `Delete` | Select lines / extend / toggle · stage · discard |
| Grid · Sidebar · Commit panel rows | `Shift+F10` · right-click | Context menu |
| Sidebar | double-click | Checkout |
| Dialogs | `Enter` · `Esc` | Submit · close |

## Status / roadmap

What is still open — deferred features, verification that needs other machines, and the longer
roadmap (custom titlebar, i18n, plugins) — is listed in one place: `docs/plans/open-items.md`.

This file's history is in `README-history.md`.
