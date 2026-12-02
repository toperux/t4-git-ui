# Plan: a letter typed while a list coasts keeps its typed match

_Drafted 2026-12-02 against `main` `f5df0531`. Status: **done on 2026-12-02: executed on the owner's go,
change-reviewed, walked on three machines, recorded, and its four limits accepted by the owner at triage.** The review
record at the end holds what changed on the way._

**Goal:** in a dropdown list (`Select`), a letter typed while a trackpad's scroll is still running keeps the option it
reached: the highlight stays on the typed match, and once the scroll has stopped the list shows that match again. Ruled
"fix it, in full" by the owner on 2026-12-02, from the measurement on the owner's Mac that day
(`docs/archive/walks/2026-12-02-group-cc-macos-walk.md`, *The trackpad coast*; the row *A trackpad still coasting when a
key is typed in a list*, then in `open-items.md` §AY and since the fix in `open-items-done.md` §AY).

## Where it stands

- **The hold.** In `src/components/ui/Input/Input.tsx`, a key that moves the highlight (an arrow, Home, End, or a typed
  letter with a match, the list open or shut) sets `keyed`. While it is set, a mouse move at an unchanged or unknown
  position is only noted (the options' `onMouseMove`): that is what keeps WebKit's own move after a scroll from taking
  the highlight. A real move releases the hold, and so does **every** wheel event over the list (the listbox's
  `onWheel`), by the owner's ruling of 2026-11-30 that the wheel hands the highlight back to the pointer.
- **What was measured** on the owner's Mac (WKWebView, the built-in trackpad, a debug build of `1c2ccbfb` with a walk
  probe): a letter typed while a swipe's wheel events were still arriving lost its typed match on 7 of 9 keydowns. The
  match took the highlight within 2 ms; then the engine's move at the resting pointer's position took the option under
  the pointer. In the middle of the list the scroll also went on after the typed jump, away from the match (the listbox
  at 39 went to 126, and at 48 to 219; an option is 26 px tall).
- **The wheel events of one run,** as measured there: about every 8 ms, then every 16 to 67 ms as the run dies down, for
  224 to 1002 ms after the key. The last event before the key is given for two keydowns: 71 ms before it (K1) and 13 ms
  (K2). The time from the key to the first event after it is not in the report, so the gap across the key is known only
  as more than 71 ms in K1.
- **Reasoned, not measured:** each of those wheel events releases the hold, so the engine's next move is taken. The code
  says so: `onWheel` sets `keyed.current = false` unconditionally.
- **The scroll itself cannot be stopped.** A page can cancel only the first wheel event of a scroll; the events that
  continue it are not cancelable (WebKit's tracker, bugs 218764 and 219384, and MDN's page on the `wheel` event; looked
  up on 2026-12-02, not measured in this app). React also registers `onWheel` as a passive listener. So the list drifts,
  and the fix can only bring the match back.
- **Other engines.** Windows (WebView2) sends no move after a scroll, so no highlight is lost there; whether a
  touchpad's run scrolls a typed match out of view there is not measured, and the VMs have no touchpad. A touchpad on
  Linux (WebKitGTK) is not measured either.
- **How common.** Judged, not measured: swiping a list and typing a letter within about a second is an uncommon
  sequence. When it happens on this trackpad, the match is lost most of the time.

## Decisions

- **D1. Fix it, in full: ruled by the owner on 2026-12-02.** Not taken: the narrow fix alone (the highlight kept, the
  match free to scroll out of view), accepting it as a limit, leaving it deferred.
- **D2. How the match comes back into view: one scroll once the wheel events have stopped, ruled by the owner on
  2026-12-02.** The list drifts for as long as the run lasts, then returns to the typed match. Not taken: bringing the
  match back on every wheel event (the look is unknown, and the app would be scrolling against the engine many times a
  second); a test build to compare the two by hand first; dropping this part.
- **D3. What counts as the same run: a wheel event less than 200 ms after the one before it.** A plan detail, for the
  owner to overturn. The measured gaps inside a run reach 67 ms, and the one across the key was more than 71 ms in K1
  (how much more is not in the report), so 200 ms leaves room for that and for another trackpad's slower tail. The price
  of a larger number: a scroll the user begins on purpose sooner than that after the last wheel event counts as the old
  run. Not measured: another trackpad, Linux, Windows.
- **D4. The clock is `Date.now()`,** as the type-ahead buffer beside it uses, so the tests drive it with the fake timers
  they already use.

## Steps

1. **The run and the hold,** in `Input.tsx`:
   - a constant `WHEEL_RUN_GAP = 200` with its reason, and two refs in `Select`: `wheelAt`, the time of the last wheel
     event over the list, `useRef(-Infinity)` so the first event is never part of a run, and `settle`, a timer,
     `useRef<ReturnType<typeof setTimeout> | undefined>(undefined)` (React 19's `useRef` takes an initial value).
     `wheelAt` is not reset when the list opens: a wheel event less than 200 ms after one from the opening before, with
     a key in between, is not a case a hand can make;
   - the listbox's `onWheel` notes the time and whether this event continues a run (less than `WHEEL_RUN_GAP` since the
     last one). With no hold set, nothing more. With the hold set: an event that **starts** a run releases the hold, as
     every wheel event does today; an event that **continues** one leaves the hold alone and restarts `settle` for
     `WHEEL_RUN_GAP`;
   - when `settle` fires and the hold is still set, the active option is scrolled into view (`scrollIntoView({ block:
     "nearest" })`, as the effect on `active` does). The active option is read from the trigger's
     `aria-activedescendant` at that moment, not from the render the wheel event belonged to, so a key pressed in
     between is not undone. With the list shut or gone there is no such id and nothing happens, so the timer needs no
     cleanup;
   - the sketch:

     ```tsx
     onWheel={() => {
       const now = Date.now();
       // `abs`: a clock set back must not make every later wheel event part of one run.
       const run = Math.abs(now - wheelAt.current) < WHEEL_RUN_GAP;
       wheelAt.current = now;
       if (!keyed.current) return;
       if (!run) {
         keyed.current = false;
         return;
       }
       clearTimeout(settle.current);
       settle.current = setTimeout(() => {
         if (!keyed.current) return;
         const id = btn.current?.getAttribute("aria-activedescendant");
         if (id) document.getElementById(id)?.scrollIntoView?.({ block: "nearest" });
       }, WHEEL_RUN_GAP);
     }}
     ```

   - the comments that say a wheel hands the highlight back (above the two refs, where the new refs are named too, above
     `onWheel`, and above the options' `onMouseMove`) say what is now true: a wheel that starts a scroll does, one that
     continues a scroll under way does not.
2. **Tests** in `Input.test.tsx`, with fake timers as its type-ahead cases use. Where a scroll is asserted,
   `scrollIntoView` is stubbed (jsdom has none, and the test file has no stub yet); the effect on `active` calls the
   stub too, on every key, so a case clears the stub after its keys or asserts on the element scrolled to. The timer
   sets no state, so advancing it needs no `act`.
   - **a key inside a run:** a wheel event, a typed match less than 200 ms later, a wheel event less than 200 ms after
     the first → the move at the pointer's last position that follows leaves the typed option active;
   - **the run goes on:** the same, then several more wheel events, each less than 200 ms after the one before → still
     the typed option;
   - **a new scroll:** after that run, a wheel event 200 ms or more after the last one hands the highlight back;
   - **a key, then the first wheel the list has seen:** the existing case, *after a typed match, a wheel over the list
     hands the highlight back to the pointer*, still passes as it is;
   - **the return:** 200 ms after the last event of a run that continued under a hold, the active option is scrolled
     into view; not when a real move released the hold in between; not when no key was pressed; and after a key pressed
     in between, it is the new active option that is scrolled to;
   - **the timer outlives the list:** with the timer pending, the list closed by Escape, and the component unmounted →
     nothing is scrolled and nothing throws; the list shut and opened again by a click → nothing is scrolled;
   - **a clock set back:** a wheel event dated more than 200 ms before the last one starts a run (the `abs`), so it
     hands the highlight back.
3. **Gates:** `npm test -- --run` and `npm run build` (which runs `tsc`), from the uppercase `F:/` path on this machine.
   No Rust file changes, so the cargo gates are left to CI.
4. **Walk.** The trackpad rows need the owner's hand on the Mac: a coast cannot be scripted. On a build of the fix's
   commit with the walk probe of 2026-12-02 on top, uncommitted, as before:
   - **a coast at an end of the list:** a swipe, a letter while the wheel events still arrive → the typed match keeps
     the highlight; Enter picks it;
   - **a coast in the middle of the list:** the same → the highlight stays on the typed match, the list drifts, and
     after the wheel events stop it shows the match again; Enter picks it;
   - **a control:** a letter typed after the list has been still for a second → the typed match, as in group CC row 7;
   - **a new swipe after a pause** hands the highlight back to the option under the pointer, as row 9;
   - **what the probe should show:** no change of the active option by a move at the resting position while the hold is
     set, and one scroll of the listbox about 200 ms after the last wheel event of a run in the middle of the list;
   - **rows 7 to 12 of group CC again,** scripted, on all three: the Mac (the session's own input tools), the Windows VM
     and the Linux VM. Rows 9 and 10 are the ones this change could break. The sessions build from a pushed branch, so
     the walk needs a push of the branch first, on the owner's go at that moment.
5. **Records:**
   - new rows in group CC of `docs/smoke/smoke-test-post-v1.md` for the four trackpad cases, marked as by hand on a Mac;
     the group's intro, which says a key holds the highlight "until the pointer really moves or the wheel is used", and
     row 9, *The wheel takes it back*, are reworded for a wheel that starts a scroll;
   - the walk record in `docs/archive/walks/`;
   - `open-items.md` §AY: the trackpad row moves to `open-items-done.md` §AY as fixed, with what was walked and what was
     not;
   - whatever the owner rules at triage on the limits below;
   - this plan moves to `docs/archive/plans/` when done.
6. **Commits,** on a branch `select-trackpad-coast` from `main`: `fix: a letter typed while a list coasts keeps its
   typed match` (code and tests), then the records as one `docs:` commit. No push, tag or release without the owner's go
   at that moment. The fix ships with the next release; no version bump here.

Nothing here is executed before the owner's go on the reviewed plan. After the code is committed locally comes the
change review loop, then triage with the owner, one item at a time, then packaging (`CLAUDE.md`, steps 4 to 7).

## Limits this leaves, for the owner at triage

All four were accepted by the owner on 2026-12-02, one at a time, each with a reopen trigger. This plan is frozen in the
archive, so the rows are in `docs/plans/open-items.md` §Q: the first and third limits as one row, the second and the
fourth as a row each.

- **A swipe or a wheel continued on purpose after a key.** The page cannot tell a coast from a scroll the user keeps
  making: both are wheel events less than 200 ms apart. So after a letter typed inside such a run, a swipe continued
  without a pause, or a mouse wheel turned on in quick notches, does not hand the highlight back, and when it stops the
  list returns to the typed match. That holds on every platform. It needs wheel events less than 200 ms apart across the
  key, the last before it and the first after it: a wheel begun after a longer pause hands the highlight back at its
  first event, as before, and so does a real move of the pointer.
- **The drift before the return.** For up to about a second the list shows other options while the typed match holds the
  highlight out of view; Enter in that time picks the typed match. Walked 2026-12-02 on the Mac: the coasts ended 0.6 to
  2.2 s after the key, not within a second; and at the bottom of the list, in 7 of 10 coasts, the list did not jump to
  the match at the key at all and stayed near the bottom until the return.
- **A new scroll begun less than 200 ms after the last wheel event** counts as the old run (D3).
- **Not walked:** a touchpad on Linux or Windows, a mouse that coasts, another Mac trackpad; and from the walk of
  2026-12-02 (`docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`, *Not covered*): Enter after a coast at an
  end of the list, the control and the new swipe after a pause more than once each by hand, and a coast whose wheel
  events pause for 200 ms or more inside it (none was seen; the longest gap inside a coast was 69 ms).

## Not in this plan

- **On Windows a list's highlight does not follow the wheel** (`open-items.md` §AY). Its reopen trigger was the next
  change to `Select`, which this is. Kept out by the owner on 2026-12-02: it is a different question (what a native
  Windows list does, then a decision), Windows-only where this fix is about the Mac's trackpad. The row stays deferred,
  and its trigger now reads: the next change to what the wheel does to the highlight of a `Select` on Windows, or a
  report. This plan's change does not count: on Windows it keeps the hold through a run and scrolls the active option
  into view when the run ends, and the highlight there does not follow the wheel before or after.
- **Stopping the scroll.** Not possible from the page (see *Where it stands*).
- **Other lists with their own `onMouseMove`** (menus, the commit grid): not looked at, as in the plan of 2026-11-30.
- **The accepted limit that one mouse move can be ignored after a key** (`open-items.md` §Q) is unchanged.

## Review record

- **Pass 1, 2026-12-02, an independent reader against the code, the tests and the walk record.** The sketch was walked
  through nine sequences and held, and no existing test changes result. Fixed: the gap across the key was quoted from
  the relayed report with a figure the walk record did not have (the two readings are now in the walk record, and the
  plan says what is not known); the refs' declarations for React 19; the test list (where the key falls, the timer
  outliving the list, a clock set back, and how `scrollIntoView` is stubbed); the wording of what sets the hold; the
  smoke group's intro and row 9 added to the records; the workflow line under the steps; the indentation of the
  sub-steps.
- **Pass 2, 2026-12-02, the same reader, the whole plan again:** clean. The two readings added to the walk record match
  the relayed report. Left, listed to the owner: one more test, a second key in the middle of a run (the reader calls it
  optional; the case for the return covers part of it); that the nine keydowns are not nine separate trials is said in
  the walk record and not repeated here.
- **After pass 2, 2026-12-02:** the owner's answer on the Windows wheel row went into *Not in this plan*, and the row's
  reopen trigger in `open-items.md` §AY was reworded with it.
- **Pass 3, 2026-12-02, the same reader:** one finding. The reworded trigger could be read as fired by this plan itself,
  whose change to `onWheel` runs on Windows too. Taken, as the obvious answer and listed to the owner: the trigger names
  what the wheel does to the highlight on Windows, and both places say this plan's change does not count; the row also
  says a later fix has to respect the way the wheel releases the hold at that time.
- **Pass 4, 2026-12-02, the same reader:** two findings, both fixed. The bullet on the Windows row said the change only
  keeps the hold there; it also scrolls the active option into view when a run ends, on every platform. The first limit
  named a swipe only; a mouse wheel turned on in quick notches across a key is the same case.
- **Pass 5, 2026-12-02, the same reader:** one wording finding, fixed. The first limit said it needs a wheel event less
  than 200 ms before the key; what it needs is less than 200 ms between the last event before the key and the first
  after it.
- **Pass 6, 2026-12-02, the same reader, the whole plan again:** clean.
- **Executed 2026-12-02, on the owner's go:** the code and the tests as one commit on `select-trackpad-coast`; the gates
  pass (`npm test -- --run`: 85 files, 1350 tests; `npm run build`: exit 0). Twelve new cases; the six that test new
  behaviour were run against the old `onWheel` by the implementer and fail there.
- **Change review, pass 1, an independent reader against the whole component:** no fault in the logic. Four small
  findings, all fixed: no case for a list closed but still mounted (added); the constant's comment gave the 71 ms as
  general where one keydown has it; a local named `id` beside the component's own, a comment that was not a sentence,
  and the return said without its condition; the test helper removed a `scrollIntoView` it had not checked for.
- **Change review, pass 2, the whole commit again:** clean. Left, listed to the owner: the comment above the options'
  `onMouseMove` says a trackpad's coast goes on past a key as a plain fact, from one Mac's measurement (the reader: not
  worth a change).
- **Walked 2026-12-02,** after the owner's word to push the branch ("ok push then walk"): nothing failed on the Windows
  VM, the Linux VM or the owner's Mac (`docs/archive/walks/2026-12-02-select-trackpad-coast-walk.md`). One case was
  added to the walk by the main session, a scripted wheel run across a typed letter on the two VMs; it is row 13 of
  smoke group CC, and is listed to the owner. The records of step 5 were written from the raw reports. The push started
  no CI: the workflow runs on pushes to `main` and on pull requests.
- **Records review, 2026-12-02, an independent reader against the four raw reports and the code.** Pass 1: no wrong
  number; three wording findings, all fixed (this plan's goal still cited the row in `open-items.md` §AY after it had
  moved; the done row said the match had been out of view in all twelve coasts with a return, which is measured for
  seven; "about 14 hours earlier" beside two records of the same date). Pass 2, the fixes and the whole changed text
  again: clean. Left, listed to the owner: row 14 of the smoke group is ticked though Enter after a coast at an end was
  not read (its note says so; the reader would keep the tick); the constant's comment in `Input.tsx` gives 67 ms as the
  longest gap inside a scroll, and this walk saw 69 ms.
- **Triage, 2026-12-02, the owner, one limit at a time:** all four accepted with a reopen trigger
  (`docs/plans/open-items.md` §Q). Not taken: a gap shorter than 200 ms (limits one and three); pulling the list to the
  match during the coast (limit two); a second hand walk on the Mac for Enter after a coast at an end and for three
  controls and three new swipes (limit four). Listed to the owner with the walk's report and not overturned: row 13 of
  the smoke group, added to the walk by the main session; the tick on row 14; the sentence added to §Q's row on one
  mouse move ignored after a key; the two comments in `Input.tsx` left as they are; the two tests that pass through one
  of two overlapping checks; D3's 200 ms.
