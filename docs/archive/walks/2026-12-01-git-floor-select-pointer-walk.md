# Git floor and list pointer walk — 2026-12-01

The walk of `docs/archive/plans/2026-11-30-git-floor-and-select-pointer-plan.md`: a git older than 2.24 is refused where
it is picked, and a resting pointer no longer takes over a list's typed match. Both VMs were driven over Remote Control
through a relay session and reported back; nothing was ticked or committed there. Every reading below was measured on
the VM unless it says otherwise. The rows are smoke group CC in `docs/smoke/smoke-test-post-v1.md`.

Hashes here are commits of the branch `git-floor-select-pointer` as it was walked; the branch was squashed for `main` on
2026-12-02, and the squash map is in `docs/plans/open-items-done.md` §AY. Two builds were walked: `fe8e4ca5` for the git
floor and the first round on the list, and `efd5a84f` for the second round on the list. Between the two only the list's
code changed (`Input.tsx` and its tests), so the floor's rows were not walked again.

## Setup

- **Windows VM:** Windows 11 Pro 10.0.26300, WebView2 158 (runtime 158.0.4370.45, read on 2026-11-30), 96 DPI. A release
  build (`npx tauri build --no-bundle`), launched with `smoke-launch.ps1` and set up over CDP. System git
  2.56.0.windows.2. The store folder was backed up first and restored, `cmp`'d, at the end.
- **Linux VM:** Ubuntu 26.04.1 LTS, WebKitGTK 2.52.6, Xvfb :99 at 1600×1000 under openbox, an isolated HOME. The
  `.smoke` debug build over `tauri-driver`. System git 2.53.0.
- **Stand-in old git:** on Windows `C:\tmp\t4-oldgit\git.cmd`, whose only line is `@echo git version 2.23.0`; on Linux a
  `/bin/sh` script that prints the same line and exits 0. Both outside the repository.
- **Fixtures:** Windows used one repository, `selptr` (3 commits on `main`, 24 branches `apple` … `xigua` at commit 2),
  with a local bare origin holding one more branch for the floor's rows. Linux used `work` from `smoke-fixtures.sh` for
  the floor and a like `pick` repository for the list. The list walked is *Branch* in *Reset branch to here…*.
- **Input on the list:** real on both. Windows: the real cursor (`SetCursorPos`), real clicks, wheel and keys
  (`mouse_event`, `keybd_event`), each key sent only with the app in the foreground. Linux: `xdotool` for the pointer,
  clicks, wheel and, in the second round, keys. Every recorded event read `isTrusted` true. The pointer rested at page
  635,263 after a two-step approach.

## The git floor, `fe8e4ca5`: rows 1–6 pass on both

- **Row 1, Settings › Git › Path:** the stand-in applied → *Found git version 2.23.0, which is older than the required
  git 2.24.* The status bar named the system git before and after. A fetch worked: on Windows `origin/fetchme` arrived;
  on Linux the toast said *Fetched origin* but nothing new came, because a permission prompt on the VM refused the push
  that would have put a new commit on the fixture's origin.
- **Row 2, nothing saved:** after a quit and a relaunch the app opened the repository with the system git, and
  `recents.json` had no `gitPath` key. Windows also read the *Path* field: empty, with *Leave empty to use the git found
  on PATH.*
- **Row 3, the log:** `INFO t4_git_ui_lib::commands::app: git path refused: below the floor path=… version=git version
  2.23.0` on both (on Linux in the driver's log, the build being a debug one).
- **Row 4, a saved old git:** `gitPath` written into `recents.json` with the app closed → the repository opened with the
  system git on both, and the log had the refusal. Linux also read `probed git … too_old=false` after it, and the saved
  path still in the store; Windows read the saved path in the *Path* field, with the plain help line.
- **Row 5, no git on `PATH`:** the *Git not found* screen, with *Found git version 2.23.0, which is older than the
  required git 2.24.* under *Retry* and *Locate git…*, and no *git executable not found*.
- **Row 6, *Locate git…*:** the stand-in → the screen stayed and the log had a new refusal line; a current git → the app
  got in and the store held its path. On Linux `git path set` was logged twice, 9 ms apart, after the second pick: read
  from the code by the main session, the picker's call and then the launch's own call with the saved path, as before
  this change.

## The list, first round, `fe8e4ca5`: one row failed on both

- **A typed match under a resting pointer** passed 3 of 3 on each. On Linux the engine's move came at the pointer's own
  position about 100 ms after the scroll and was not taken; Windows sent none.
- **A real move after the match,** and **a list opened by a click,** passed on both.
- **The wheel** handed the highlight to the option under the pointer on Linux, after a typed match and with no key. On
  Windows the highlight did not follow the wheel in either case: no move follows a scroll there.
- **A list opened with ↓ failed its second half, 3 of 3 on each:** the selected option stayed active, as it should, but
  the first real move of a pixel was only noted, and the second took the option. The build held the highlight after a
  key-open, on the reasoning that the engine would send a move after the scroll such an opening makes. Linux measured
  none in 0.5 s, 3 of 3, so that hold guarded nothing and cost the user's first move.
- **The owner's ruling, 2026-12-01:** take that hold out (`eb911d6a`, reviewed by an independent reader, no defect).

## The list, second round, `efd5a84f`: rows 7–12 pass on both

- **Row 7:** 3 of 3 on each; Linux's follow-up move at +101 to +102 ms, not taken; Enter put *vanilla* in the field.
- **Row 8:** a move of one or two pixels made the option under the pointer active on both.
- **Rows 9 and 10 (Linux):** pass. Windows, read only: the highlight stayed where it was after the wheel.
- **Row 11:** with ↓, with Enter and with Alt+↓, 3 of 3 for each on each: no mouse move in the 0.5 s after the opening,
  the selected option stayed active, and the first real move took the option under the pointer.
- **Row 12:** each move took its option at once.
- **Read only, a letter that types a shut list open:** no mouse move followed on either VM, 3 of 3; the typed match
  stayed; the first real move was only noted and the second took the option.
- **Read only, a key in a list that ↓ opened:** after ↑, which did not scroll the list, no mouse move followed and the
  second real move took the option, on both. After Home, which scrolled it, Linux's follow-up move came at about +101 ms
  and the first real move took the option; Windows sent none and needed the second.
- Windows: the console hook was empty and the day's app log had no WARN and no ERROR.

## Rulings and where they went

All by the owner on 2026-12-01.

- **The two September leftovers are fixed:** rows in `docs/plans/open-items-done.md` §AY.
- **One mouse move can be ignored after a key** (the two read-only readings above, and a pointer that returns to the
  same pixel): accepted, `docs/plans/open-items.md` §Q. The hold after a letter types a list open guards nothing on
  WebKitGTK 2.52.6, as measured; the owner left it in, under the same limit.
- **No automated test for the order inside `set_git_path`,** and **the kept refusal standing in for other `PATH`
  errors:** accepted and closed, `docs/plans/open-items-done.md` §AY.
- **Deferred, `docs/plans/open-items.md` §AY:** a trackpad still coasting when a key is typed; on Windows a list's
  highlight does not follow the wheel; macOS is not walked.

## Harness notes

- `wd.mjs hover` cannot show the clash on Linux: WebKit does not take the WebDriver pointer for the mouse.
  `smoke-linux.md` names `xdotool mousemove`.
- On the Windows VM a Windows Terminal window covered the app before each round on the list. In the first round one
  click meant for the app landed in it; no key followed, the foreground check having stopped it. The owner brought the
  app forward by hand.
- On Linux a relaunch after a quit needed `tauri-driver` started again: WebKitWebDriver kept the dead session (*Maximum
  number of active sessions*).
- Reports from the VMs to the relay failed to send more than once and arrived on a later try; nothing was held for
  approval.
- On Linux, in the second round, the field was focused with `element.focus()` before each key-open; the keys themselves
  were real X keys.
- Home scrolled the list to 30, not 0, on both: `scrollIntoView` with `nearest` stops once the first branch is in view,
  with the placeholder row just above it.
- The fixtures differ by one name: the 23rd branch is `walnut` on Windows and `watermelon` on Linux.
