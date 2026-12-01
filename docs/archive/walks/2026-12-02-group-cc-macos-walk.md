# Smoke group CC on macOS — 2026-12-02

The walk on macOS of smoke group CC in `docs/smoke/smoke-test-post-v1.md`: a git older than 2.24 is refused where it is
picked, and a resting pointer no longer takes over a list's typed match. Windows and Linux were walked on 2026-12-01
(`docs/archive/walks/2026-12-01-git-floor-select-pointer-walk.md`); this is the row that walk left open (then in
`docs/plans/open-items.md` §AY, now in `docs/plans/open-items-done.md` §AY, *macOS: the git floor and the list's fix
were not walked*). The session on the owner's Mac was driven through a relay session and reported back; nothing was
ticked or committed there, and the session says the owner approved the walk there. Every reading below is that session's
own, measured there unless it says otherwise; the main session checked none of it on the machine.

**Result: rows 1–12 pass.** The trackpad measurement was not made (see the end).

## Setup

- **Machine:** the owner's Mac, macOS 26.7.1 on an M1 Pro, the system WKWebView (Safari there is 27.0), a built-in
  Retina display of 1512×982 pt, a built-in trackpad.
- **Build:** `main` at `1c2ccbfb`, a debug build (`tauri build --debug --no-bundle`) from a scratch clone, with the
  identifier `dev.topher.t4gitui.smoke` and an isolated HOME. The owner's real store was not touched; the scratch store
  was backed up before rows 1–6 and restored after (`diff -r` clean, no `gitPath` left).
- **A walk probe on top of `1c2ccbfb`, never committed.** The session had no WebDriver for the app's webview and no
  other way to read the DOM, so the build carried `src/probe.ts` and a `probe_log` command that writes to stderr. The
  probe listens on the document, in the capture phase, for `mousemove` (time, client and screen position, `isTrusted`,
  the option under the pointer, `aria-activedescendant`), `keydown`, `wheel`, `mousedown` and the listbox's scroll, and
  a `MutationObserver` logs the trigger's `aria-activedescendant` and `aria-expanded`. `Input.tsx` was not touched. So
  the build walked is not byte for byte the pushed commit: it has the probe's listeners and one more command.
- **Input:** real. Pointer moves with `cliclick` (CGEvent); keys with System Events, sent only after a check that the
  app was frontmost; the wheel with a CGEvent tool in pixel units, 2 steps of 20 px. Every recorded event read
  `isTrusted` true.
- **Fixture:** a repository `pick`, 3 commits on `main`, 24 branches on the second (`apple`, `apricot`, `banana` …
  `watermelon`, `xigua`; `v` matches only `vanilla`). The list is *Branch* in *Reset branch to here…* on the first
  commit; an option is 26 px tall. The pointer rested after two moves 18 px apart and 0.6 s of stillness.
- **Stand-in old git:** a `/bin/sh` script outside the repository that prints `git version 2.23.0` and exits 0. The
  system git is 2.56.0.

## The git floor: rows 1–6 pass

- **Row 1:** the stand-in applied in Settings › Git › *Path* → the help line, in red, *Found git version 2.23.0, which
  is older than the required git 2.24.* A fetch worked (`origin/fetchme` arrived from a local bare origin), and the
  status bar read git 2.56.0 before and after.
- **Row 2:** after Cmd+Q and a relaunch, `recents.json` had no `gitPath` key and the *Path* field was empty, with *Leave
  empty to use the git found on PATH.*
- **Row 3:** `INFO t4_git_ui_lib::commands::app: git path refused: below the floor path=… version=git version 2.23.0`,
  on stderr, the build being a debug one.
- **Row 4:** `gitPath` written into `recents.json` with the app closed → the log had the refusal, `probed git
  version=git version 2.56.0 too_old=false` 8 ms later, then the repository opened; the status bar read git 2.56.0; the
  saved path stayed in the store and in the *Path* field, with the plain help line.
- **Row 5:** on macOS `/usr/bin/git` is the Xcode shim, so it had to go as well: `PATH` was a folder of links to
  everything in `/usr/bin` but `git*`, plus `/bin`, `/usr/sbin` and `/sbin`. → the *Git not found* screen, with *Found
  git version 2.23.0, which is older than the required git 2.24.* under *Retry* and *Locate git…*, and no *git
  executable not found*.
- **Row 6:** *Locate git…* opened the native panel, answered with Cmd+Shift+G and a typed path. The stand-in → the
  screen stayed with the same message and the log had a new refusal line; a current git → the app got in and the store
  held its path. The panel's go-to sheet would not take `/opt/homebrew/bin/git`, a symlink, so the resolved path under
  `Cellar` was picked. `git path set` was logged twice, 14 ms apart, as on Linux (read from the code by the main
  session: the picker's call, then the launch's own call with the saved path).
- No WARN and no ERROR in any of the four app logs.

## The list: rows 7–12 pass

Times are from the key's `keydown`.

- **Row 7, 3 of 3** (the pointer resting on `banana`, `cherry`, `apricot`; then `v`): the active option became `vanilla`
  at +1 ms and the list scrolled from 0 to 282 at +1 to +2 ms. **The engine then sent one `mousemove` at +101 ms each
  time, at the resting pixel, `isTrusted` true,** over `nectarine`, `orange` and `mango`. It was not taken: `vanilla`
  stayed active through 0.8 s, and Enter put *vanilla* in the field.
- **Row 8, 3 of 3:** a real move of 2 px, about 0.7 s after the key, made the option under the pointer active at once.
- **Row 9, 3 of 3** (the wheel after a typed match): the engine's move came at the resting pixel 97 to 100 ms after the
  last wheel scroll and took the option under the pointer. The highlight follows that move, not the wheel event, so it
  trails the wheel by about 100 ms.
- **Row 10, 3 of 3** (the wheel with no key): the list scrolled 0 → 20 → 40, and the engine's move at about +100 ms took
  the option under the pointer.
- **Row 11, 3 of 3 for each of ↓, Enter and Option+↓** (`vanilla` selected, the list shut, the pointer resting where it
  opens): the key opened the list on `vanilla`, scrolled to 282, at +6 to +7 ms; no `mousemove` in the next 0.6 s on any
  run; `vanilla` held; the first real move of 2 px took `papaya` at once.
- **Row 12:** a list opened by a click, real moves every 26 px over `apple` … `elderberry`: each took its option within
  1 ms.

Read only, the accepted limit in `docs/plans/open-items.md` §Q (one mouse move ignored after a key):

- **A letter that types a shut list open** (`v`, 3 runs): no `mousemove` of the engine's in 0.6 s; the first real move
  was only noted and the second took `papaya`.
- **A key in a list that ↓ opened** (3 runs each): after ↑, which did not scroll, no move of the engine's; the first
  real move was only noted and the second took the option. After Home, which scrolled the list from 282 to 30, the
  engine's move came at +101 ms at the resting pixel and was not taken; the first real move then took the option.

## What it shows

- **Measured:** WKWebView sends a `mousemove` of its own at the resting pointer's position about 100 ms after a scroll
  that a key or the wheel causes, and none after a key merely opens a list, although that opening scrolls.
- **Measured:** with the fix, that move does not take the highlight from a typed match (row 7), and rows 8 to 12 pass.
- **Reasoned, by the session:** WKWebView behaves like WebKitGTK 2.52.6 on every reading here, so the fix's reasoning
  holds on macOS too.
- **Not walked:** the fault before the fix. Only a build of the fixed code was walked on the Mac, so that macOS had the
  fault is reasoned from the engine's move, not seen.
- **How it differs from the VMs' walk:** the probe in the build; the fixture's branch names and its preselected value
  (`vanilla`, where the VMs used `xigua`, so the list scrolled to 282, not 334); the wheel, 2 pixel steps of 20 px,
  where the VMs turned three notches.

## Left open

- **The trackpad** (`docs/plans/open-items.md` §AY, *A trackpad still coasting when a key is typed in a list*): not
  measured, and no swipe was faked. The probe can record every DOM wheel event with its time and delta, each scroll, the
  engine's moves and the highlight, so one real two-finger swipe by the owner, with a letter typed while it coasts,
  would measure it. The scroll and momentum phases are not in the DOM; reading them would need a listen-only event tap,
  which was not built.
- The scratch clone and the fixtures stay on the Mac until the owner says to delete them.
