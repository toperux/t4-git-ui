# Driving the smoke tests over CDP

How the 2026-09-05/06 walks of `smoke-test.md` and `smoke-test-post-v1.md` were driven from a
script instead of by hand. WebView2 exposes the Chrome DevTools Protocol, so Playwright can click
and read the real installed app; the few native pieces (folder pickers, `ask()` message boxes, the
OS theme, DPI) are the steps this cannot reach — they stay hand-walked.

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
with `CloseMainWindow()` (or the window's ×) so `recents.json` is written; edit that store only
while the app is closed.

## Driving it without Playwright

`docs/smoke/cdp.mjs` is a dependency-free CDP driver, used for the 2026-09-15 pane-resize and
toast/toolbar walks. Steps run in argv order:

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

Three more gestures, added for the 2026-09-16 walk:
- `--clickat "sel" dx dy` clicks at an offset from an element's top-left corner, for example a
  toast's padding.
- `--dragto "from" "to"` presses near the end of one element and releases on another, for example
  a selection that overshoots.
- `--dragpath "Separator label" 150,0` makes several vertical legs inside one press.

`--click` and `--dblclick` dispatch real `Input.dispatchMouseEvent` pairs (`clickCount` 1 then 2).
Synthetic DOM events do not reach library handlers, which is what made the output dock's
double-click unprovable in an earlier walk.

Two more steps, added for the 2026-10-01 BK re-walk (`docs/archive/walks/2026-10-01-group-bk-walk.md`):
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

Five more steps and one more way to pick a window, added for the 2026-11-11 and 2026-11-13 dependency walks
(`docs/archive/walks/2026-11-11-deps-41-42-walk.md`, `docs/archive/walks/2026-11-13-deps-npm-walk.md`):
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

One more step, added 2026-11-30 for a reproduction that needs the pointer resting on a list:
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
- `jumps` counts the frames in which `scrollTop` changed. That is ordinary scrolling, not a fault. `minRows` is the
  fewest rows in view in any frame.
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

It prints the pid, the profile directory and whether the port answered. Group AU was walked this
way on 2026-09-14 against a local `tauri build --no-bundle` while 0.10.1 stayed installed.

**The store folder is not isolated.** `%APPDATA%\dev.topher.t4gitui\` — `recents.json`, `layout.json`,
`.window-state.json` — is one folder for every build on the machine, and a local build rewrites all three:
opening a fixture pushes it into the installed app's recents, and closing the walk's windows replaces the
installed app's saved session. Before a walk that opens or closes anything: close the installed app, copy
the folder's files aside, and copy them back with every build closed — then `cmp` them. Group AZ was walked
that way on 2026-09-19.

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
  by the build's pid and the title). That is what AZ 3 was walked with; a killed process is row 3h, not a close.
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

`docs/smoke/fixtures/throttle-proxy.mjs` is a CONNECT proxy: `node throttle-proxy.mjs 8888 [bytesPerSecond]`.
Launch the app with `smoke-launch.ps1 -Proxy http://127.0.0.1:8888`, which sets `HTTPS_PROXY` and `HTTP_PROXY` for
it. The updater follows those variables, and so does git over https. Stop the proxy and the app is
offline; start it with a rate and a download slows enough to kill it mid-transfer. That is how group AC's
failed-check and failed-install boxes were walked on 2026-09-24, with no admin rights and no firewall rule. With
several windows open, `CDP_TITLE="- <repo>"` picks the one `cdp.mjs` drives.

### Inside Windows Sandbox (a clean machine)

Group BF was walked this way on 2026-09-24. It needs the Store-updated Windows Sandbox, the one that ships
`wsb.exe`: start the built-in one once and the update installs itself in the background. The scripts are in
`docs/smoke/fixtures/sandbox/`, shared into the Sandbox read-only as `C:\t4in`, with a writable `C:\t4out`:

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
- Banners: `[class*="banner"]` with buttons `Abort`, `Commit merge`, `Open commit panel`,
  `Continue`.
- Toolbar: `button` with text `Commit` (`disabled` + `title="No changes"` on a clean tree,
  `title="Merge to commit"` mid-merge), `Branch` › menu items `Create branch…` / `Checkout…` /
  `Merge…` / `Rebase…`; the Merge dialog's combobox is `button[aria-label="Branch to merge"]`.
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
- **The Save dialog** (*Save as…* on a commit's file): its file-name box and **Save** button aren't in UI
  Automation, so the script can neither read the name nor press Save. Read the name with `WM_GETTEXT` on the
  dialog's `Edit` control with id 1001, and press Save by sending the dialog `WM_COMMAND` with `IDOK` (group BO 4,
  2026-10-05). Setting a name should be `WM_SETTEXT` on the same control; not tried yet.
- **Never focus a window with a synthetic lone Alt tap** (`keybd_event VK_MENU`): if an app window already holds
  the foreground, the tap puts it into its system-menu modal loop. A second launch's new window then stays hidden,
  `WM_CLOSE` is ignored, and CDP dies (diagnosed in BO 12.2, `GetGUIThreadInfo` flags `0xc`). Focus a window with
  `AttachThreadInput` + `SetForegroundWindow` instead, and check `GetGUIThreadInfo` flags read 0 before a launch
  (group BO 12, round 2, 2026-10-05).


## Fixture and cleanup

`docs/smoke/fixtures/smoke-fixtures.ps1 -Force` rebuilds `C:\tmp\t4\{bare.git,work,other}`; the app follows the
rebuild through its watcher, but close it first if the rebuild hangs on a locked file. Delete any
`.playwright-mcp/` directory the MCP server leaves in the repo before committing. Steps that pass
are ticked in the two smoke docs; findings go into a dated file under `docs/archive/walks/`.

On Linux, WebKitGTK has no CDP: `docs/smoke/smoke-linux.md` drives it over WebDriver instead. The
Linux-only steps before that were walked by hand on a WebKitGTK build under WSLg — see the "Not
walked" section of `docs/archive/walks/2026-09-05-full-rewalk.md`.
