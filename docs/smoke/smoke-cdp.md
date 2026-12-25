# Driving the smoke tests over CDP

How to drive the walks of `smoke-test.md` and `smoke-test-post-v1.md` from a script instead of by hand. WebView2 exposes
the Chrome DevTools Protocol, so Playwright can click and read the real installed app. The native dialogs, which the
page cannot see, have scripts of their own (*Native dialogs*, below): `ask()` message boxes and the file dialogs. The
few native pieces left (a Save dialog under another name or folder, the OS theme, DPI) are the steps this cannot
reach — they stay hand-walked.

This file's history is in `docs/smoke/HISTORY.md`.

## Launch

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9222"
Start-Process "$env:LOCALAPPDATA\T4 Git UI\t4-git-ui.exe"
```

`http://127.0.0.1:9222/json/version` answers once the window is up. **Close every other instance
first.** Since the single-instance guard a second launch is not a second process: it hands over to
the running app — which opens the new window — and exits, so the installed app must be closed
before a local build is launched, or the walk drives the installed build without knowing it.
WebView2 shares one browser process per user-data folder, and a launch whose browser
arguments differ from the process already running (this flag on one side, not the other) never
gets its webview: the new `t4-git-ui` process sits without a window, logs only "logging to file",
and only `Stop-Process` ends it. Two instances with the same arguments — both with the flag, or
neither — each open a window; only one of them answers on the port. Connect the
Playwright MCP server with `--cdp-endpoint http://localhost:9222`; after every relaunch of the app
call its `browser_close` once to drop the page handle from the previous process. Close the app
by its window's ×, or with `docs/smoke/fixtures/smoke-close.ps1`, which posts `WM_CLOSE` to its
`Tauri Window` windows (*Several windows*, below) and waits for the process to end, so
`recents.json` is written; edit that store only while the app is closed. Not with
`CloseMainWindow()`: the process has hidden windows that count as visible, that call can pick one
of them instead of the app's (reported in `tao` issue 1467, not measured here), and a close to
`tao`'s one leaves the app unable to exit. That holds until the app has a `tao` release with that
issue's fix.

## Driving it without Playwright

`docs/smoke/cdp.mjs` is a dependency-free CDP driver. Steps run in argv order:

```
node docs/smoke/cdp.mjs --inner 1280x800 --wait 400 --eval "expr" --eval @file.js \
                        --drag "Resize sidebar" 60 0 --key Alt+2 --click "sel" --dblclick "sel" \
                        --tag "[role=menuitem]" "^Blame$" --click "[data-w]" --shot <scratch>/shot.png
```

`--inner` resizes the real window through `Browser.setWindowBounds` and converges on an exact CSS
viewport, because `setWindowBounds` counts the frame and the script does not. Do **not** reach for
Playwright's `setViewportSize` or the MCP `browser_resize` for layout work: both install a
device-metrics override that pins the viewport and leaves the window unable to reflow until it is
cleared with a 0x0 `Emulation.setDeviceMetricsOverride`.

Three more gestures:
- `--clickat "sel" dx dy` clicks at an offset from an element's top-left corner, for example a
  toast's padding.
- `--dragto "from" "to"` presses near the end of one element and releases on another, for example
  a selection that overshoots.
- `--dragpath "Separator label" 150,0` makes several vertical legs inside one press.

`--click` and `--dblclick` dispatch real `Input.dispatchMouseEvent` pairs (`clickCount` 1 then 2).
Synthetic DOM events do not reach library handlers, which is what made the output dock's
double-click unprovable in an earlier walk.

Two more steps:
- `--tag "<css>" "<regex>"` clears every `data-w` mark, then marks the first element, in document order, that
  matches the selector and whose `textContent` matches the regex, and prints the first 80 characters of its text.
  A `--click "[data-w]"` after it clicks that element. The regex has no flags (case-sensitive, unanchored) and
  `textContent` runs child text together (`Mf.txt+1`), so anchor it with `^` and use a selector narrow enough
  that no ancestor matches first. When nothing matches it prints `{"tag":null}`, and the next `--click "[data-w]"`
  throws `no element [data-w]`. Tagging by hand instead, clear the old mark first: `querySelector('[data-w]')`
  returns the **first** one in the DOM, so an old tag on a grid row makes every later click land on that row.
- `--shot <file.png>` saves a screenshot of the page viewport through `Page.captureScreenshot`: no title bar, no
  native `ask()` box, nothing outside the webview (as with `wd.mjs shot`, `smoke-linux.md`). A relative path lands
  in the working directory and `.gitignore` doesn't cover `*.png`, so write shots to the session's scratch folder.

Five more steps and one more way to pick a window:
- `--dragtest "Separator label" "d1,d2,d3"` drags a separator along its own axis by each distance in turn and
  prints, per drag, how far its centre moved, the error against the pointer's distance, and `aria-valuenow` before
  and after. It leaves the separator where the last drag put it.
- `--edgegrab "Separator label" d` presses 1 px inside and 2 px outside each of the two edges across the separator's
  axis (left and right of a vertical bar, top and bottom of a horizontal one), halfway along the bar, and drags by
  `d` each time. After a press that moved the bar it drags it back from its centre, unchecked. It prints the bar's
  size and orientation; per press, what `elementFromPoint` gave there, the centre's move and `aria-valuenow` before
  and after; then, with the pointer resting on the bar and again 120 px away from it, the element under the pointer
  and its computed `cursor` (both null where that point is outside the page), and `body`'s `cursor`. A press outside
  the bar lands on whatever is there, and can select a row.
- `--wheel "sel" dy times` sends real wheel events over an element's centre and prints what holds the focus after.
- `--sclick "sel"` is a Shift+click with real input, for range selections.
- `--fling "sel" yDistance speed key|- clickSel|- delayMs` makes a touch scroll with the fling allowed. A positive
  `yDistance` moves the finger down, which scrolls a list up; scrolling it down takes a negative one. `delayMs` after
  the gesture resolves it presses the key, if one is given (real input, with the key step's own 400 ms wait after
  it), and then calls the DOM's `.click()` on the selector, if one is given: that click sends no pointer events and
  moves no focus. It prints two lines: the answer to switching touch emulation on, then a summary with the times of
  `touchstart` and `touchend`, the count of scroll events with the first, the last and the largest `scrollTop`, and
  `afterEnd` and `msAfterEnd`: how many scroll events came after the `touchend`, and how long after it the last one
  came. Both are null when no `touchend` was seen, as with a gesture source that sends no touch events. `FLING_RAW`
  set to any non-empty value sends raw touch events instead of `Input.synthesizeScrollGesture`; `FLING_SRC` sets the
  synthesized gesture's source type.
- `CDP_EXACT="T4 Git UI - work"` picks the window whose title is exactly that, where `CDP_TITLE` would also match
  `work-2`. With both set, both must match. When no window matches, the script stops on reading `id` of
  `undefined`.
- `--key` knows `Backspace` too.

One more step, for a reproduction that needs the pointer resting on a list:
- `--hover "sel"` moves the real pointer to an element's centre and leaves it there, with no press.

`--inner` does not size the native window at a display scale other than 100 %: at 150 % it resized only the
WebView, which then overflowed the window (2026-11-13). Size the window by other means there (that walk used
`SetWindowPos`), and read `innerWidth` and `innerHeight` back instead of trusting the request: WebView2 reports them
as whole CSS pixels. `--inner` prints the size it reached and does not fail when that is not the size asked for.

### The frame recorder

`docs/smoke/recorder.js` watches virtualized lists frame by frame. Install it with `--eval @docs/smoke/recorder.js`,
call `window.__rec.start()` before the gesture and `window.__rec.stop()` after. `stop()` returns a JSON string (so
`--eval` prints it quoted), or `not started`. Per list it holds the frames seen and the counts of three faults:
- **blank:** no row intersects the view although the list has rows;
- **gap:** more than 1 px uncovered between rows in the view, or above the first row or below the last while more
  content lies that way;
- **overlap:** two rows overlapping by more than 1 px.

What else it holds, and how to read it:
- `err` must be absent. The probe swallows its own exceptions, so a recorder that threw on every frame returns zero
  faults and only `err` says so.
- `jumps` counts the frames in which `scrollTop` changed. That is ordinary scrolling, not a fault. A change counts only
  against the frame before it, and `start()` takes no frame itself, so a scroll that lands before the first frame is not
  counted: let a few frames pass after `start()` before a key whose scroll is to be counted. (On Linux, 2026-12-25, a
  real key sent straight after `start()` read `jumps` 0 in two runs, and 1 once 12 frames had passed first; that the
  scroll beat the first frame in those two runs is reasoned, not timed.) `minRows` is the fewest rows in view in any
  frame.
- `ex` has up to eight examples per list, over the three kinds together, each with its time, `scrollTop` and
  `scrollHeight`.
- `frames` and `ms` for the whole run, the title, and `window.__ch` if a console hook of that name is installed.

A row is any element with an inline `translateY`, or with an inline style that starts with `top:`; its list is the
nearest ancestor with `overflow-y` `auto` or `scroll` and a height, `body` excepted. A row inside a dialog whose
scroller lies outside it is left out. A list is named by its scroller's `aria-label`, else its first class, else its
tag; the class is a hashed one, so take the name from a first `stop()`. Two scrollers with the same name are counted
as one. `start({ "<list name>": px })` tolerates a band of that height above the first row, for a sticky header.
Calling `start()` again, or evaluating the file again, stops the run in progress and drops its counts; after the
file is evaluated again, `stop()` answers `not started` until the next `start()`.

### A local build, isolated from the installed app

`docs/smoke/fixtures/smoke-launch.ps1` starts a build on the debugging port with its own `WEBVIEW2_USER_DATA_FOLDER`, so
a walk cannot fight the installed app over the WebView2 profile (localStorage: theme, view toggles, message history;
splitter sizes aren't stored). A fresh profile has no stored theme, so the build follows the OS theme, whatever the
store's files say:

```powershell
pwsh -File docs/smoke/fixtures/smoke-launch.ps1              # the local release build
pwsh -File docs/smoke/fixtures/smoke-launch.ps1 -Installed   # the installed app instead
```

It prints the pid, the profile directory and whether the port answered.

**The store folder is not isolated.** `%APPDATA%\dev.topher.t4gitui\` — `recents.json`, `layout.json`,
`.window-state.json` — is one folder for every build on the machine, and a local build rewrites all three: opening a
fixture pushes it into the installed app's recents, and closing the walk's windows replaces the installed app's saved
session. Before a walk that opens or closes anything: close the installed app, copy the folder's files aside, and copy
them back with every build closed — then `cmp` them. Copying back removes nothing: a file the app made since the copy
(`layout.json`, where the store had none) has to be deleted by hand, or the folder no longer equals the copy.

### Several windows, and what else group AZ needed

- **One page target per window.** `http://127.0.0.1:9222/json/list` lists them; match on the title
  (`T4 Git UI - <repo>`) and open one WebSocket per target. The title follows the active tab, so read the
  list again after a tab change or an adopted tab.
- **N windows at launch**: write `layout.json` first — `[{"tabs":[…],"active":…}, …]` — with the paths
  exactly as the app writes them (copy the spelling from a file the app wrote: backslashes and a lowercase drive
  letter on Windows, `c:\…`). A forward-slash path or an uppercase `C:\` opens, but its `active` tab is not restored
  (the #32 walk, 2026-10-16). A kill before the restore report leaves
  `layout.restoring` next to `layout.json`, which trips the crash breaker on the next launch — delete it as
  part of seeding. Write the file with a file tool, not through shell-quoted JSON: a seed escaped through bash and
  `node -e` came out with mangled paths on 2026-10-01 (three *Couldn't open repository* toasts). And an empty `[]`
  is not a clean start: a launch can open the most recent repository from `lastOpen` instead of the start screen
  (open-items §V, F2), so seed the tabs the walk needs.
- **Closing a window** the way its × does: `WM_CLOSE` posted to the top-level HWND (`EnumWindows`, filtered
  by the build's pid and by the window's class, `Tauri Window`, or its title). That is what AZ 3 was walked with; a
  killed process is row 3h, not a close. Never post to every window of the process, nor to every visible one: the
  process also has two 16 × 16 windows that Windows reports as visible, `Tao Thread Event Target` and one whose class
  ends in `-sic`. A `WM_CLOSE` to the first leaves the app unable to exit: alive with no window, and later starts open
  nothing (measured 2026-12-23, `docs/archive/walks/2026-12-23-windows-leftover-process-walk.md`).
- **The log file is buffered**: a killed process loses its tail. Close the window properly before reading
  the `stage_paths` line.
- **The CSP blocks an injected `<style>`** — the tag is there and nothing applies. Try a CSS change through
  the CSSOM (`el.style.display = …`) before rebuilding for it.
- **`:focus-visible` follows CDP key events.** After keys in the grid, a CDP right-click on a row opens the
  menu with its first item natively `:focus-visible` — the grid never gave up the keyboard focus — but not
  marked `data-kbd`, and the menu styles items on the mark alone: no highlight, no wrap. Check the mark, not
  `:focus-visible`. Elsewhere, for a pure mouse path, start from a fresh launch with no key sent.
- **A tab dragged into another window**: `Input.dispatchMouseEvent` takes coordinates outside the source
  window (the strip captures the pointer). Target = the other window's `screenX/Y` minus this one's, plus
  the point on its strip; press, a dozen `mouseMoved` steps, half a second over the target so the hover
  probe runs, release — all in one CDP session.
- **Icon buttons have no text**: `button[aria-label="Stage"]`. A text match on "Stage" finds **Stage all**
  first, which is disabled while every listed file is conflicted.

### Pulling the network for the app alone

`docs/smoke/fixtures/throttle-proxy.mjs` is a CONNECT proxy: `node throttle-proxy.mjs 8888 [bytesPerSecond]`. Launch the
app with `smoke-launch.ps1 -Proxy http://127.0.0.1:8888`, which sets `HTTPS_PROXY` and `HTTP_PROXY` for it. The updater
follows those variables, and so does git over https. Stop the proxy and the app is offline; start it with a rate and a
download slows enough to kill it mid-transfer. It needs no admin rights and no firewall rule. With several windows open,
`CDP_TITLE="- <repo>"` picks the one `cdp.mjs` drives.

### Inside Windows Sandbox (a clean machine)

It needs the Store-updated Windows Sandbox, the one that ships `wsb.exe`: start the built-in one once and the update
installs itself in the background. The scripts are in `docs/smoke/fixtures/sandbox/`, shared into the Sandbox read-only
as `C:\t4in`, with a writable `C:\t4out`:

```
wsb start --raw --config "<Configuration><Networking>Enable</Networking><MappedFolders>…</MappedFolders></Configuration>"
wsb connect --id <id>          # opens the window; -r ExistingLogin needs a logged-on session
wsb exec --id <id> -r ExistingLogin -c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\t4in\probe.ps1 -Name before"
wsb exec --id <id> -r ExistingLogin -c "C:\t4in\T4-Git-UI_<ver>_x64-setup.exe /S"
wsb exec --id <id> -r System        -c "powershell … -File C:\t4in\forward.ps1"   # port proxy 9223 → 9222 + firewall
wsb exec --id <id> -r System        -c "powershell … -File C:\t4in\policy.ps1"    # CDP flag via WebView2 policy
wsb exec --id <id> -r ExistingLogin -c "powershell … -File C:\t4in\launch.ps1"
CDP_HOST=$(wsb ip --id <id>):9223 node docs/smoke/cdp.mjs --eval "document.title"
```

- `wsb exec` returns only an exit code, so every script writes its findings to `C:\t4out`. Read them from the host.
- **The environment variable does not work there.** `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`, set in the
  launching PowerShell, never reached WebView2 when the app was started through `wsb exec`. The policy key
  `HKLM\SOFTWARE\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments`, value `t4-git-ui.exe`, did.
- WebView2 serves CDP on `127.0.0.1` only, hence the port proxy. The page's `webSocketDebuggerUrl` comes back
  with the Sandbox's own address, so `cdp.mjs` needs nothing beyond `CDP_HOST`.
- A silent install skips the installer's own pages and SmartScreen. Those still want a hand look.

## Selectors that hold

- Start screen: `input[aria-label="Filter repositories"]`,
  `[role="listbox"][aria-label="Recent repositories"] [role="option"]`.
- Commit grid: `[role="grid"][aria-label="Commits"] [role="row"]` — row 0 is the header, row 1 is
  the working-tree row when the tree is dirty (or a merge is still to be committed).
- Banners: `[class*="banner"]`. Their buttons (read in `banners.ts` on 2026-12-03): a merge has `Abort` and
  `Commit merge`; a rebase, `Abort`, `Skip` and `Continue`; a cherry-pick or a revert, `Abort` and `Commit`; a bisect,
  `Good`, `Bad`, `Skip` and `Reset`, and `Reset` alone until a good and a bad commit are both marked; a detached HEAD
  with nothing in progress, `Create branch…`, and before it `Checkout <branch>` when there is a local branch to offer
  (`main`, else `master`, else the first one); open conflicts, `Open commit panel`, in every view but the changes view.
  More than one banner can show at once (a merge and its conflicts), and while an operation runs every banner button is
  disabled but `Commit merge`, `Commit` and `Open commit panel`.
- Toolbar: it has no Commit button (read in the source on 2026-12-03): *Commit…* is an item of the repository menu, and
  the commit panel and the commit dialog each have a `Commit` button. `Branch` › menu items `Create branch…` /
  `Checkout…` / `Merge…` / `Rebase…`; the Merge dialog's combobox is `button[aria-label="Branch to merge"]`.
- Commit panel: list mode (the default) is `[role="listbox"][aria-label="Unstaged files"]` /
  `"Staged files"` with `[role="option"]`; tree mode is `[role="tree"]` with `[role="treeitem"]`
  (an item's text is glyph + name + stats, e.g. `Mhunks.txt+3−1`, so match the name with
  `^M*hunks\.txt`, not a substring — `crlf-hunks.txt` also contains it). Right-click an
  item for the file menu (`[role="menuitem"]`: Stage, Keep <branch>'s version, Copy path, Open,
  Reveal in folder). `[aria-label="Summary"]` is the message field; the panel's Commit is the
  primary `button` with text `Commit`.
- Diff: `[role="region"][aria-label="Diff"]` is the scroll element itself; the lines are
  `[role="listbox"][aria-label="Diff lines"] [role="option"]`, virtualized — scroll the region
  before locating a row, and read `scrollTop` before and after an action to check for a jump. Hunk
  headers are `:text("@@ -")`; a header's buttons live in its row:
  `hdr.locator('xpath=ancestor::*[.//button][1]').locator('button', { hasText: /^Stage hunk$/ })`
  (hover the header first — they are hover-visible). The keyboard cursor is the row with
  `[data-cursor]`; the selected-lines bar is `[role="toolbar"][aria-label="Selected lines"]`.
- Run git command: `input[aria-label="Git command"]`, `[role="listbox"][aria-label="Completions"]`;
  the dock is `input[aria-label="Run git command"]` + `[role="log"][aria-label="Command output"]`.
- Toasts: `[role="alert"]` (errors) / `[role="status"]` (the rest) with `Dismiss` / `Remove from
  list` buttons. A toast can cover what you want to click — dismiss first, through its own button
  or by waiting it out. Never `el.remove()` a toast: React still owns the node, and its later
  unmount throws `removeChild` on a node that is gone, which blanks the whole window (seen
  2026-09-13; a reload recovers). The status bar is a `[role="status"]` too — match toasts by
  their text, not by role alone.
- Clipboard: never `navigator.clipboard.readText()` from the script — WebView2 raises a permission
  prompt in a second tab that CDP can neither answer nor close, and the call hangs. The `Copied …`
  toast carries the copied text as its detail; read that instead.
- Panels: `[data-panel]`.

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

Two traps that cost a walk on 2026-09-11, both of which look like something else:

- **Never select a toolbar button by position.** `[role="toolbar"][aria-label="Repository"] > button:first-of-type`
  resolves to **Pull**, not the repository button: the repo button sits inside a wrapper that the
  accessibility tree flattens away, so the snapshot shows it as the toolbar's first child and the DOM
  does not. The click reports success and opens the Pull dialog, and the symptom — "the menu never
  opened" — reads like a stuck menu rather than a wrong target, so it survives a retry. Use the
  snapshot's `ref`, or a title selector (`button[title="Branch operations"]`).
- **The app under test is a window a person can use.** Mid-walk the open repository changed and a
  dialog appeared that no scripted action had opened, because the same window was being worked in by
  hand. Nothing in the harness says so. What caught it was `document.title` in a routine measurement,
  after several steps had already been driven against the wrong repository. So carry the title (or
  the status bar) in **every** measurement, and treat a change you did not cause as a stop condition
  rather than noise — then check `git reflog` in both repositories before trusting anything measured
  either side of it.

Playwright's `click()` scrolls the target into view first, which skews a "no scroll jump" check;
measure `scrollTop` after a plain `scrollIntoViewIfNeeded()` settles, then click. Its click does
focus the target the way a real mouse does, so focus checks are meaningful; jsdom's does not.

## Native dialogs

`ask()` boxes (Discard, Resolve conflict, Abort merge, Install the update…) are native dialogs the page
cannot see. `docs/smoke/fixtures/smoke-dialog.ps1` finds them through UI Automation, lists them, and presses a
button by its label:

```powershell
pwsh -File docs/smoke/fixtures/smoke-dialog.ps1                                      # what is open
pwsh -File docs/smoke/fixtures/smoke-dialog.ps1 -Title "Install the update"         # its text and buttons
pwsh -File docs/smoke/fixtures/smoke-dialog.ps1 -Title "Resolve conflict" -Button Replace
```

On Windows `ask()` is a **task dialog**. Its buttons are child windows of class `CCPushButton`, not `Button`.
To UI Automation they are a Pane with no patterns at all, so `InvokePattern` fails on them.
- An older version of the script looked for class-`Button` children and found nothing on these boxes.
- `SendKeys {ENTER}` answers them, but it presses only the default button.

The script finds the button by name among the box's descendants, then sends `BM_CLICK` to that button's own
window handle. An element with no window of its own is invoked instead. Checked on 2026-09-25 against a Discard
hunk confirm: **Cancel** kept the edit and **Discard** reverted it.

- **Timing:** start the script right after the click that opens the box. With `-Title` it waits up to
  `-WaitSeconds` (default 10) for the box, and after the press it reports whether the box went away. An
  unanswered confirm looks exactly like an action that silently did nothing, so check that line.
- **Matching:** only the app's own windows match, so a box with the same title from another program is
  never pressed.
- **File dialogs** (a folder picker, a file picker, Save) have a script of their own, `smoke-picker.ps1`
  (*File dialogs*, below).
- **Never focus a window with a synthetic lone Alt tap** (`keybd_event VK_MENU`): if an app window already holds
  the foreground, the tap puts it into its system-menu modal loop. A second launch's new window then stays hidden,
  `WM_CLOSE` is ignored, and CDP dies (diagnosed in BO 12.2, `GetGUIThreadInfo` flags `0xc`). Focus one of the
  app's windows with `AttachThreadInput` + `SetForegroundWindow` instead, and check `GetGUIThreadInfo` flags read 0
  before a launch (group BO 12, round 2, 2026-10-05). That call did not bring another program's window forward
  (`SetForegroundWindow` answered False); raising it without activating it, checking that it is the window under the
  point, then one real click on its title bar, did (2026-12-24).

### File dialogs

The folder picker (*Open repository*, *Clone into folder*), the file picker (*Locate the git executable*) and the Save
dialog (*Save as…*, titled `Save <name>`) are native too. `docs/smoke/fixtures/smoke-picker.ps1` lists them, sets the
path, and confirms or cancels:

```powershell
pwsh -File docs/smoke/fixtures/smoke-picker.ps1                                          # what is open
pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Open repository"                 # its kind, folder and box
pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Open repository" -Path "C:\some\repo" -Button Confirm
pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Save a.txt" -Button Confirm      # under its default name
pwsh -File docs/smoke/fixtures/smoke-picker.ps1 -Title "Open repository" -Button Cancel
```

It writes the path into the dialog's box with `WM_SETTEXT`, reads it back, and posts `BM_CLICK` to the dialog's own
button; it sends no keys and moves no pointer. Tried on 2026-12-24 against the installed v0.10.29 on an English
Windows, under Windows PowerShell 5.1 (`powershell -NoProfile -ExecutionPolicy Bypass -File`); under PowerShell 7
only one confirm of each kind of dialog was tried (`docs/archive/walks/2026-12-24-windows-picker-driver-walk.md`).

- **Timing and matching:** start it right after the click that opens the dialog. With `-Title` it waits up to
  `-WaitSeconds` (default 10) for a file dialog whose title is exactly that (`smoke-dialog.ps1` also takes the start
  of a title). Only the app's own dialogs match, and after a `-Button` its last line says whether the dialog went
  away. Exit 1 means a step was refused or failed, and the last line says why.
- **Give `-Path` in full.** A folder or file picker opens with an empty box, in a folder set by what ran before it,
  so a confirm with no `-Path` on one is refused.
- **Do not end a quoted path with a backslash.** Called from `cmd.exe`, or from Windows PowerShell 5.1 when the path has
  a space in it, a call ending in `-Path "C:\some folder\" -Button Confirm` reaches the script with the path
  `C:\some folder" -Button Confirm` and no `-Button`; by the script's code that text then goes into a folder or file
  picker's box, nothing is pressed, and the exit is 0. Called from PowerShell 7.7.1 or Git Bash it arrived whole
  (measured 2026-12-24 and 2026-12-25 with a script that only prints its arguments; the driver was not run on it).
- **A Save dialog is confirmed under its default name only.** `WM_SETTEXT` on its name box (the `Edit` with id 1001)
  changes what the box reads back, but the dialog still saved under its default name, into the folder it opened in,
  in 5 of 5 confirms after a write (four writes to the box and one to its combo box; four by the button and one by
  `WM_COMMAND`), so the script refuses `-Path` on it. In the trial its listing showed the name without its extension
  (`crlf` for `crlf.txt`, as where Explorer hides extensions; the setting was not read) and the folder by name
  (*Downloads*), not as a path. Check the saved file there and delete it. A row that needs another name or folder
  stays a hand walk. Setting the name through UI Automation or by typed characters was not tried.
- **A folder that does not exist,** picked or in a file's path, leaves the dialog open under a box from Windows
  (*Path does not exist*). The script exits 1 with the box's text, refuses another path while the box is up, and
  `-Button Cancel` closes the box and then the dialog.
- **Press the button, not `IDOK`.** `WM_COMMAND` with `IDOK` posted to a folder picker goes into the typed folder and
  leaves the dialog open (2 of 2).
- **No foreground window is needed:** the confirm and the cancel of a folder picker worked with another program's
  window in front, 2 of 2 each.
- **Not tried:** the other pickers (*Initialize repository in folder*, *Add the worktree in*, the signing program, a
  tool); under PowerShell 7 a cancel, a refusal and a path that does not exist; a file that does not exist in a folder
  that does; `-Path` with no `-Button` on a folder or file picker; the refusals for a dialog of unknown kind, for two
  file dialogs under one title, for a confirm with no `-Path` on a file picker and for a bad or incomplete argument; the
  exit 1 for a path that does not read back, and for a dialog still there after 3 s with no box from Windows; either
  script with the app not running; `smoke-close.ps1` with a process left (its exit 1); saving over an existing file; a
  dialog of an elevated program; any display language but English.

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
  exits.
- `taskkill` without `/F` does not close the app: it prints "SUCCESS: Sent termination signal", exits with code 0 and
  closes none of the app's windows (run 2026-12-23 by image name, 5 of 5).
- *Not re-tested:* `node docs/smoke/cdp.mjs … | grep …` can print nothing at all: node died at exit on a libuv assertion
  and the piped output was lost. Send the output to a file and read the file.
- *Not re-tested:* the Playwright MCP server's screenshot `filename` only writes under the repository, into
  `.playwright-mcp/`, the folder *Fixture and cleanup* says to delete.


## Fixture and cleanup

`docs/smoke/fixtures/smoke-fixtures.ps1 -Force` rebuilds `C:\tmp\t4\{bare.git,work,other}`; the app follows the
rebuild through its watcher, but close it first if the rebuild hangs on a locked file. Delete any
`.playwright-mcp/` directory the MCP server leaves in the repo before committing. Steps that pass
are ticked in the two smoke docs; findings go into a dated file under `docs/archive/walks/`.

On Linux, WebKitGTK has no CDP: `docs/smoke/smoke-linux.md` drives it over WebDriver instead.
