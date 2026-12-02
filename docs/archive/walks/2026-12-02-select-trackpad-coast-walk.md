# The trackpad coast fix, walked — 2026-12-02

The walk of `docs/archive/plans/2026-12-02-select-trackpad-coast-plan.md`, step 4: in a list (`Select`), a letter typed
while a wheel scroll is still running keeps its typed match, and the list shows that match again once the scroll has
stopped. The two VMs and the session on the owner's Mac were driven through a relay session and reported back; nothing
was ticked or committed there. Every reading below is the reporting session's own, measured there unless it says
otherwise; the main session checked none of it on the machines. The rows are smoke group CC in
`docs/smoke/smoke-test-post-v1.md`.

The build is the branch `select-trackpad-coast` at `9b05314c`; its code change is `93fdef73` (`Input.tsx` and its
tests), and the commit after it changes a doc only. The branch was pushed for the walk on the owner's word of
2026-12-02. The fault before the fix was measured in the walk before, on `1c2ccbfb`
(`docs/archive/walks/2026-12-02-group-cc-macos-walk.md`, *The trackpad coast*).

**Result: nothing failed.** Rows 7–12 pass again on all three machines (rows 9 and 10 are read only on Windows, as
before). A scripted wheel run across a typed letter kept the match and came back to it, on Linux and on Windows. By the
owner's hand on the Mac's trackpad, the typed match kept the highlight in 13 of 13 keydowns typed during a coast; before
the fix it was lost on 7 of 9. What the hand runs do not cover is under *Not covered*.

## Setup

- **Linux VM:** Ubuntu 26.04.1 LTS, WebKitGTK 2.52.6, Xvfb :99 at 1600×1000 under openbox, an isolated HOME, the
  `.smoke` debug build. Fixture `pick`. Input by `xdotool`: the pointer in two steps, clicks, keys, and wheel buttons 4
  and 5.
- **Windows VM:** Windows 11 Pro 10.0.26300, WebView2 158 (the full runtime number, 158.0.4370.45, was read on
  2026-11-30), 96 DPI. A release build (`npx tauri build --no-bundle`), launched with `smoke-launch.ps1`. Fixture
  `selptr`. The real cursor (`SetCursorPos`), real clicks and wheel (`mouse_event`, one notch per event, 40 ms apart in
  the driver) and real keys (`keybd_event`), each key sent only with the app in the foreground. The store folder was
  backed up first and restored at the end: two files byte-identical by `cmp`, and a `layout.json` the app had written
  removed.
- **The owner's Mac:** macOS 26.7.1 on an M1 Pro, the system WKWebView, the built-in trackpad. A debug build (`tauri
  build --debug --no-bundle`) from the scratch clone, with the identifier `dev.topher.t4gitui.smoke` and an isolated
  HOME, and the walk probe of the earlier walk on top, uncommitted. The probe gained one reading: whether the active
  option is inside the listbox's rectangle. Scripted input for rows 7–12: `cliclick` for the pointer, System Events key
  codes sent only with the app frontmost, and a CGEvent wheel of two 20 px steps 3 to 8 ms apart. The session says the
  owner approved the walk on the Mac and made the swipes by hand.
- **The list** is *Branch* in *Reset branch to here…*, 24 branches `apple` … `xigua`, as in the walks before. Every
  recorded event read `isTrusted` true on all three.
- **Readings:** the active option from the trigger's `aria-activedescendant`, each change logged with its time;
  `mousemove`, `wheel`, `keydown` and the list's `scroll` events.

## Rows 7–12 again: pass on all three

- **Row 7,** 3 of 3 on each: `v` made *vanilla* active within about a millisecond and the list jumped to it (scrollTop
  282). The engine's move at the resting position came 101 to 102 ms after the key on Linux and 252 to 253 ms after it
  on the Mac, and was not taken; Windows sent none. *vanilla* was still active half a second later, and Enter put it in
  the field.
- **Row 8:** a real move of one or two pixels made the option under the pointer active. 3 of 3 on Windows and on the
  Mac, within a millisecond; Linux reports a pass without a count or a time.
- **Row 9,** Linux and the Mac, 3 of 3 on each: no wheel event came before the key in any run, and the first one came
  615 to 626 ms after it on Linux and 1039 to 1075 ms after it on the Mac, so it started a scroll. The option under the
  pointer took the highlight through the engine's move: on Linux 50 to 65 ms after the second of three wheel events
  about 100 ms apart, on the Mac 253 to 259 ms after the first of two wheel events 3 to 7 ms apart.
- **Row 10,** Linux and the Mac, 3 of 3 on each: with no key before it, the wheel scrolled the list and the engine's
  move gave the highlight to the option under the pointer.
- **Rows 9 and 10 on Windows,** read only, 3 of 3 each: three notches 31 to 60 ms apart scrolled the list, no mouse move
  followed, and the highlight stayed where it was (on *vanilla* after the key, on *banana* with none). As on `efd5a84f`.
  With no move from the engine the highlight stays in the old build and the new one alike, so these two rows show
  nothing about the fix on Windows.
- **Row 11,** 3 of 3 for each of ↓, Enter and Alt+↓ on each (Option+↓ on the Mac): the selected option was active after
  the opening, no mouse move came in the half second after, and the first real move took the option under the pointer.
- **Row 12:** each real move took its option at once, on all three.

## A wheel run across a typed letter, scripted: the match is kept and returned to

Added to the walk by the main session; it is not in the plan's list, and is now row 13 of the group. Asked of the two
VMs: wheel events less than 200 ms apart, a letter typed in the middle of them, the wheel going on for half a second,
then what Enter picks, and what one more wheel event does a second later. Both VMs chose to turn the wheel away from the
match after the key, so that a scroll back could be seen.

- **Linux, 6 runs** (3 ending with Enter, 3 with the later wheel event). The pointer rested on *fig*; one chained
  `xdotool` command sent 3 wheel events down, `v`, and 10 wheel events up.
  - **Timing:** the last wheel event before the key came 46 to 50 ms before it; the first after it 63 to 67 ms after it,
    which is 110 to 117 ms after the one before; then gaps of 46 to 57 ms, the last event 514 to 518 ms after the key.
  - **The highlight:** *vanilla* was active within 2 ms of the key and stayed so through all ten wheel events. The list
    jumped to the match (scrollTop 282) and the wheel carried it back to 0. The engine's move at the resting position,
    on *fig*, came 398 to 436 ms after the key and was not taken.
  - **The return:** exactly one scroll, to 282, 216 to 219 ms after the last wheel event, with *vanilla* in view after
    it. One more move of the engine followed, on *quince*, and was not taken. Half a second after the last wheel event
    *vanilla* was still active.
  - **Enter** put *vanilla* in the field, 3 of 3.
  - **One wheel event a second later,** 3 of 3: the list scrolled, and the engine's move 182 to 183 ms after it gave the
    highlight to *mango*, the option under the pointer.
  - **Tries not counted:** with separate `xdotool` calls the gaps were about 150 ms, and 213 to 226 ms across the key.
    The wheel event after the key then started a new scroll and released the hold, and the engine's move took *fig*.
    That is the 200 ms boundary from its other side, met through the tool's timing and not as a planned case.
- **Windows, 3 runs.** The pointer rested on *fig*, four notches took the list to its bottom (scrollTop 338), and it
  stood still for 1.5 s. Then 2 wheel events up, `v`, and 12 wheel events up.
  - **Timing:** the two events before the key were 29 to 52 ms apart; the key came 61 to 66 ms after the second, and the
    next wheel event 32 to 46 ms after the key; then gaps of 35 to 61 ms.
  - **The highlight:** *vanilla* was active within a millisecond of the key, through the twelve wheel events and half a
    second after the last. No mouse move came.
  - **The list:** the two events before the key had started a smooth scroll up, and in the first run *vanilla* was in
    view when the key came, so the key did not jump the list; in the third the list stepped from 249 to 260 at the key.
    The VM says the second run has the same shape and gives no figures for it. The events after the key carried the list
    on to 0, which took about six of the twelve.
  - **The return:** one scroll event, from 0 to 282, came 207, 211 and 224 ms after the last wheel event, and none after
    it. The visible list then ran *juniper* … *vanilla*.
  - **One wheel event a second later,** 3 of 3: the list scrolled (282 to 182), no mouse move came, and the highlight
    stayed on *vanilla*, as Windows does.
  - **Enter,** pressed after that wheel event, put *vanilla* in the field, 3 of 3.
- **Windows, a first design, 3 runs: the run never reached the list.** The list stood at its top with the pointer on
  *fig*; 6 wheel events up, `v`, 12 more up, 29 to 60 ms apart. The events before the key could not scroll a list at its
  top. The key jumped the list to the match (282). The twelve events after it scrolled nothing: no scroll event came
  until the run was over. *vanilla* stayed active and in view, so no return was needed. A wheel event a second later did
  scroll. The VM's reading, reasoned and not measured: the engine ties a run of wheel events to what could scroll when
  the run began. A trackpad's coast at the top edge on WebView2 could do the same; nobody has measured one.

## The owner's hand on the Mac's trackpad: the match held in 13 of 13 coasts

The session asked for four cases of three keydowns each: a coast at an end of the list, a coast in its middle, a
control, and a new swipe after a pause. The owner made more and freer runs than that: 20 letter keydowns, with extra
swipes, real moves of the pointer, and pauses of minutes and once of about two hours. So the session sorted the keydowns
by what the log shows for each, not by the case it had asked for. The owner left no note of what they saw. The session's
first report counted 21 keydowns and put one coast at the wrong place in the list; it corrected both from the same logs
when asked (the 21st was its own Cmd+Q).

- **13 keydowns during a coast,** that is, with wheel events still arriving after the key less than 200 ms apart.
  - **The wheel events:** the last one before the key came 4 to 21 ms before it. After the key came 48 to 426 of them
    per coast, about 8 ms apart as a rule and at most 66 to 69 ms apart inside one coast; the coast ended 608 to 2194 ms
    after the key.
  - **The highlight:** the typed match took it within 2 ms and kept it through the whole coast, 13 of 13. Each coast had
    one to three moves of the engine at the resting position (255 to 565 ms and 1204 to 1515 ms after the key); none was
    taken while the hold stood.
  - **What ended the hold:** a real move of the hand, a new swipe begun 382 ms to 32 s after the last wheel event (the
    engine's move after it was taken), the next key, or Enter. The report does not say which keydown ended in which way.
  - **2 in the middle of the list:** the list drifted on during the coast, then scrolled back to the match 203 and 204
    ms after the last wheel event, and the match was in view. After one of the two, Enter picked the match, *apple*.
  - **10 at the bottom,** the list bouncing past its end when the key came: the list scrolled to the match 202 to 204 ms
    after the last wheel event in all ten, and the match was in view after it. In 7 of the ten the probe logged only
    that one scroll: the list had not jumped to the match at the key, and stayed near the bottom until then. The
    session's reading, reasoned: WebKit drops or overrules a scroll into view while the list bounces, so there the
    return is what showed the match.
  - **1 at the top,** the list bouncing there: the match, *banana*, was in view, and no scroll came.
  - **Enter** after a coast was read once, in the middle of the list. None of the openings with a coast at an end
    finished with Enter.
- **The control, 1 keydown:** `a` with the list still for 1.17 s by its scroll events; the last wheel event, a tail that
  scrolled nothing, was 512 ms before the key, and none followed. *apple* was active at +1 ms, the engine's move at +253
  ms was not taken, and the match held until a real move about two hours later.
- **A new swipe after a pause, 1 keydown:** `v` made *vanilla* active, and the engine's move at +259 ms was not taken. A
  new swipe 6.4 s later sent 132 wheel events; the engine's move after it gave the highlight to *nectarine*, the option
  under the pointer, and Enter picked *nectarine*.
- **The other 5 keydowns** fit no case, and none lost its match to a move at the resting position while the hold stood.
  - Two were followed by a real move of the hand, which took the highlight as it should. After one of them, with the
    hold already released, the engine's moves took the option under the pointer twice.
  - Three were followed by a new swipe 763 to 1543 ms after the key, and by the next letter before any move of the
    engine came, 7 to 9 ms after the last wheel event. They show nothing either way about the hand-back.
  - Two of the five were pressed with an option of that letter already active: `a` on *apple* moved on to *apricot*, the
    next `a`, and `b` on *banana* changed nothing, *banana* being the only `b`.

## Not covered

- **Enter after a coast at an end of the list:** not read. Read once in the middle of the list, and on both VMs in the
  scripted case.
- **The control and the new swipe after a pause:** one keydown each by hand, not three. Row 7, scripted on the Mac 3 of
  3, is the same control with a list that was never scrolled.
- **A coast whose wheel events pause for 200 ms or more inside it:** none was seen; the longest gap inside a coast was
  69 ms. Such a pause would start a new scroll and release the hold.
- **The scripted wheel case on the Mac:** not asked for.
- **What the owner saw or felt:** no note.
- **The fault before the fix** was not walked again on these builds. It was measured on the Mac in the earlier walk, and
  met on Linux in the tries that were not counted, where a gap over 200 ms released the hold.
- **A touchpad on Linux or Windows, a mouse that coasts, another Mac trackpad:** not walked.

## Readings nobody has explained

- **The return comes a little after 200 ms:** 202 to 204 ms after the last wheel event on the Mac, 207 to 224 ms on
  Windows, 216 to 219 ms on Linux, where the code's timer is 200 ms. The main session's reading, not measured: the timer
  starts when the wheel event is handled, and the scroll shows up a frame or so after the timer fires.
- **The engine's move on the Mac came about 250 ms after a scroll,** where it came about 100 ms after one in the walk
  before on the same Mac. From the session's logs, over an option: 85 to 103 ms in both launches of the earlier walk
  (`1c2ccbfb`), 234 to 255 ms in both of this one's (`9b05314c`), with one at 96 ms; over no option, with the pointer on
  the trigger, 96 to 102 ms in this walk too, with two at about 250 ms. All four launches were debug builds. What
  differs: the fix, the probe's new reading of a rectangle on each change of the highlight and each scroll, and about 14
  hours between the launches, with a screen lock in between. The session could not tell which it is, and its own split
  of the moves by whether the probe had just read a rectangle separated nothing. The fix adds no work to a mouse move,
  by the session's reading of the diff. The hold does not depend on that delay, by the main session's reading of the
  code: it is a flag, not a timer.
- **A move of the engine after a typed open, on the Mac:** in the second launch, a letter that typed a shut list open
  drew a move of the engine 101 to 103 ms later, with the pointer resting on the trigger and so over no option. The
  walks before measured none after such an opening, with the pointer resting where the list opens;
  `docs/plans/open-items.md` §Q, *After a key, a list can ignore one mouse move*, now says so.
- **A wheel run begun at the list's edge on WebView2** did not scroll the list at all (the Windows first design above).

## Rulings and where they went

- **The trackpad's coast is fixed** (the owner's ruling of 2026-12-02, "fix it, in full"): the row is in
  `docs/plans/open-items-done.md` §AY.
- **The limits the fix leaves** were accepted by the owner on 2026-12-02, one at a time, each with a reopen trigger:
  three rows in `docs/plans/open-items.md` §Q (a scroll that goes on across a typed letter; other options shown until a
  coast stops; what was not walked). Not taken: a gap shorter than 200 ms, pulling the list to the match during the
  coast, and a second hand walk on the Mac.

## Harness notes

- On Linux, wheel events from separate `xdotool` calls, or from `xdotool click`, were about 150 ms apart and over 200 ms
  apart across a key. One chained command of `mousedown` and `mouseup` steps gave 46 to 57 ms.
- On Windows the recorder installed for rows 7–12 was still on the page in the scripted case, so each event but the
  scrolls was recorded twice; the repeats were dropped when reading. The owner brought the app's window forward by hand
  before the runs. The console hook was empty and the day's app log had no WARN and no ERROR.
- On the Mac the first launch's new probe reading looked up the wrong listbox and was always false. The session fixed
  the probe and launched again; rows 7–10 are from the first launch and rows 11–12 and the hand runs from the second.
  The session says the app's code was the same in both.
- Cleaned up on 2026-12-02, after the fix had landed, on the owner's word; the Mac's session and the Windows VM's each
  report that the owner also chose so at the machine. On the Mac the scratch clone `~/t4-cc-walk` and the folder
  `~/t4-cc-walk-fx` are deleted, and with them the fixtures, the walk's isolated store and every log of the hand runs;
  the walk probe is kept there as `~/t4-walk-probe-2026-12-02.patch` (three files; checked to apply on `9b05314c`, not
  checked against a later `main`). On the Windows VM the raw outputs and screenshots in `C:\tmp\t4-sp-2f` and the report
  `C:\tmp\t4-walk-cc-coast-report.md` are deleted, with two reports and a store backup from the earlier walks of the
  same work, which the owner chose there; the checkout is back on `main`. The Linux VM had deleted its fixture after the
  walk; its checkout is back on `main`, and its local branch `select-trackpad-coast`, which `git branch -d` had refused,
  was force-deleted just after midnight, on 2026-12-03, on the owner's ruling, confirmed by the owner on the VM as its
  session reports. With those logs, outputs and screenshots gone, the readings stand as this record has them.
- The Windows VM's report was sent twice, the first send not being confirmed; it had arrived.
- The walk before on the Mac is dated 2026-12-02 in its record, as this one is; the Mac session's answers call it
  yesterday, and put about 14 hours between its launches and this walk's.
