# Smoke group CC on macOS — 2026-12-02

The walk on macOS of smoke group CC in `docs/smoke/smoke-test-post-v1.md`: a git older than 2.24 is refused where it is
picked, and a resting pointer no longer takes over a list's typed match. Windows and Linux were walked on 2026-12-01
(`docs/archive/walks/2026-12-01-git-floor-select-pointer-walk.md`); this is the row that walk left open (then in
`docs/plans/open-items.md` §AY, now in `docs/plans/open-items-done.md` §AY, *macOS: the git floor and the list's fix
were not walked*). The session on the owner's Mac was driven through a relay session and reported back; nothing was
ticked or committed there, and the session says the owner approved the walk there. Every reading below is that session's
own, measured there unless it says otherwise; the main session checked none of it on the machine.

**Result: rows 1–12 pass.** The trackpad measurement, made later the same day, is its own section below: a letter typed
while the list coasts lost its typed match on 7 of 9 keydowns.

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

## The trackpad coast: the typed match is lost on 7 of 9 keydowns

Measured after the walk. What the owner asked for, in the main session (this is the main session's own knowledge, not
the report's): real swipes by hand, recorded by the probe, with no event tap and no faked swipe. It is the case of the
row *A trackpad still coasting when a key is typed in a list* (then in `docs/plans/open-items.md` §AY, now in
`docs/plans/open-items-done.md` §AY), which until then was inferred from the code. Same build and fixture as above. The
session says it was done that way: that the owner approved it there too, opened the list by a click, swiped with two
fingers on the built-in trackpad and typed the letter. The letter was always `a`, whose match is `apple`, the first
branch.

- **Asked for:** three runs (a swipe, a letter while the list coasts, a second's wait, Enter) and one control run with
  the letter typed after the list had been still for a second.
- **Done:** several swipes and several `a` per opening: 9 keydowns over three openings, three Enters, and no control
  run. So what Enter picked is known per opening, not per keydown, and the nine are not nine separate trials: one
  letter, one list, several keys per opening, and K1 and K2 with the pointer at the same pixel.
- **Whether each key fell in a coast:** the session says all nine did, since wheel events kept arriving after each key:
  to between 616 and 1002 ms after it by the report's summary, though its own line for K8 gives 224 ms. The page cannot
  tell a wheel event sent while the fingers are down from one sent after they lift, so a key typed with the fingers
  still down is not ruled out. The owner answered "coast too short" afterwards; what was meant by it is not recorded.

Times are from the key's `keydown`. On all nine the active option became `apple` at +1 to +2 ms, so the typed match
itself worked. The wheel events after the key came about every 8 ms, their step falling to 1, then every 16 to 67 ms.
Every wheel event of one gesture had the same option as its target.

- **K1, lost** (the list at the top, overscrolling; the last wheel event before the key 71 ms before it; 96 wheel events
  after the key, to +1002 ms; the listbox scrolled 0 → −1 → 0 at +123 ms): a `mousemove` at +105 ms at the resting
  pixel, `isTrusted` true, over `apricot`, which became active at +106 ms.
- **K2, lost** (at the bottom, overscrolling, 362 → 369 and back to 338 at +116 ms; the last wheel event before the key
  13 ms before it; wheel events to +974 ms): a move at +105 ms at the resting pixel took `papaya`; another at the same
  pixel at +208 ms took `orange`.
- **K3, kept** (at the top, overscrolling, −49 → −59; wheel events to +927 ms; Enter at +945 ms): the move at +106 ms
  was over the placeholder *Pick a branch*, which is not taken, so `apple` stayed. Enter put *apple* in the field.
- **K4, lost** (top overscroll, −10 → 0 at +129 ms; wheel events to +639 ms): a move at +114 ms at the resting pixel
  took `cherry` at +118 ms; one at +222 ms at the same pixel took `date`.
- **K5, lost** (bottom overscroll, 343 → 338 at +121 ms; wheel events to +636 ms): a move at +107 ms took `quince`.
- **K6, lost** (at the top, −5 → 0 at +12 ms; wheel events to +616 ms): a move at +104 ms took `date`. Enter put *date*
  in the field.
- **K7, lost** (coasting in the middle of the list, 267 → 300): the typed jump put the list at 39 at +21 ms, and the
  coast kept scrolling it, 47, 55 … 126 by +466 ms; wheel events to +634 ms. Nothing took the highlight while the scroll
  ran. One move at +568 ms, at the pixel of the pointer's last move, took `kiwi`: about 100 ms after the last scroll.
- **K8, kept** (the tail of a coast only, steps of 2 and 1, no scroll of the listbox; wheel events to +224 ms): no
  `mousemove` followed, and `apple` stayed until the next swipe about 1.1 s later.
- **K9, lost** (the middle of the list, 295 → 313, then the jump to 48 at +26 ms): the coast kept scrolling to 219 at
  +611 ms; wheel events to +749 ms. One move at +713 ms, at the pixel of the pointer's last move, took `papaya`. Enter
  put *papaya* in the field.

What it shows:

- **Measured:** 7 of 9 lost. The two kept are the one where no scroll followed the key (K8) and the one where the
  engine's move fell on the placeholder (K3).
- **Measured:** it is lost at the list's ends too (K1, K2, K4, K5, K6), by a move about 105 ms after the key. In four of
  those five the listbox's recorded scroll back came after that move, not before it (K6 is the other). **Reasoned, by
  the session:** the overscroll at an end still scrolls a few pixels, and that draws the move.
- **Measured:** in the middle of the list the scroll goes on after the typed jump, away from the match (K7 and K9), and
  the engine's move comes about 100 ms after the last scroll, not after the key.
- **Reasoned, by the session from `Input.tsx` and these readings:** the key sets the hold; the next wheel event releases
  it in `onWheel`; the engine's move is then taken. The main session reads the same in the code: the listbox's `onWheel`
  releases the hold on every wheel event.
- **Not measured:** a control run, with the letter typed after the list has been still for a second. The system's
  gesture and momentum phases: at page level a momentum wheel event looked like any other (`isTrusted` true, `deltaMode`
  0). A touchpad on Linux, and a mouse that coasts.
- **Also in the log, not a run:** one `a` typed a shut list open on `apricot`, with no coast, and three openings were
  closed without a key. Reasoned by the main session from the code, not from the log: *apple* was the selected value by
  then (the Enter after K3), and a single letter typed on a shut list walks on from the selected option, so `apricot` is
  the type-ahead's own answer.
- The full log of events is on the Mac, `~/t4-cc-walk-fx/coast.jsonl`, for as long as the fixtures are kept. It was
  deleted with the fixtures on 2026-12-02.

## Left open

- **The trackpad case** was ruled "fix it, in full" by the owner on 2026-12-02, after this record was written, and then
  fixed and walked (`docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md`;
  `docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`).
- The scratch clone and the fixtures were deleted on 2026-12-02, on the owner's word, after the trackpad fix had landed.
  The walk probe is kept on the Mac as `~/t4-walk-probe-2026-12-02.patch`.