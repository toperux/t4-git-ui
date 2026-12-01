# Plan: a git below the floor is refused where it is picked; a resting pointer and a list's typed match

_Drafted 2026-11-30 against `main` `8d032214`. Status: **executed on the owner's go, walked on both VMs on 2026-12-01,
and archived.** The review record at the end holds what changed on the way._

**Goal:** two leftovers from September, ruled "fix it" by the owner on 2026-11-30 (`open-items.md` §AY):

1. Settings no longer accepts a git executable older than the floor (2.24).
2. In a dropdown list, the option reached by typing is not taken over by a mouse pointer that rests on the list, if
   that turns out to happen at all: the owner's ruling is **reproduction first**.

## Where it stands

### 1. The git floor

- **The floor.** `git_core::MIN_GIT_VERSION` is `(2, 24)`: every op passes `--end-of-options`, which landed in 2.24
  (`crates/git-core/src/lib.rs`, the constant and its comment). Below it every op fails.
- **At launch** the floor is checked. `probe_git` returns `too_old` (`src-tauri/src/commands/app.rs`), and `App.tsx`
  shows the git-missing screen with *Found <version>, which is older than the required git 2.24.* That screen has
  *Retry* and *Locate git…* (`GitMissingScreen.tsx`).
- **In Settings** it is not. `set_git_path` (`app.rs`) probes `--version`, and any git that answers becomes the
  configured one; the store then saves the path (`settingsStore.ts`, `setGitPath`: `persist("gitPath", path)` on
  success). The dialog shows the version as the field's help text.
- **What the user gets today** (read, not run): an old git picked in Settings looks accepted, every op in that
  session then fails, and the next launch stops on the git-missing screen.
- **The same command has two more callers** in `App.tsx`:
  - *Locate git…* on the git-missing screen: `setGitPath(file)`, and a rejection keeps the screen up with the
    error's message; on success the path is saved and the launch probe runs again, which is where an old git is
    caught today.
  - the launch itself: a saved path is applied with `setGitPath(saved).catch(() => undefined)`, so a saved git that
    no longer answers falls back to `PATH`'s git (the comment there says so), and `probe_git` then judges whichever
    git is configured.
- **Rare.** Git 2.24 is from November 2019. No report of it; it was review item Q3 in September, fixed then for the
  launch probe only.

### 2. The pointer and the typed match

- **The list is the app's own** (`src/components/ui/Input/Input.tsx`, `Select`): a native popup ignores the theme.
- **Typing** builds a buffer, and the option it names becomes the active one; an effect scrolls the active option
  into view (`scrollIntoView({ block: "nearest" })`). The list scrolls past 320 px (`Input.module.css`,
  `max-height`).
- **The pointer:** each option's `onMouseMove` makes it the active one, unless it is disabled.
- **The suspected clash (reasoned, not measured).** With the pointer resting on the open list, a typed match off
  screen scrolls the list. If the engine then reports a mouse move for the option now under the pointer, that option
  becomes active, and Enter picks it, not the typed one. Chromium is believed to send such a move after a scroll
  (from the planner's memory, not checked against a source); whether WebView2 and WebKitGTK do it here is not known.
- **Where it would show:** any `Select` with more options than fit, for example the branch picker of *Reset branch*
  (`ResetBranchDialog`) in a repository with many branches. A wrong pick there is visible before it acts: the field,
  the sentence under it and the command preview all name the branch, and *Reset* still has to be pressed.
- **The source.** The memory note that carried this said only "review #6 (pointer vs type-ahead scroll)", from the
  2026-09-20 review. That review's text is not in the repository, so the item is as read from the code.
- **`jsdom` cannot show it:** it has no layout and sends no move after a scroll. The reproduction needs the real
  app.

## Decisions

- **D1. Where the old git is refused: (a), ruled by the owner on 2026-11-30.**
  - **(a) In `set_git_path`, for every caller.** After the probe and before the path is stored, a version below the
    floor is refused with *Found <version>, which is older than the required git 2.24.* and the previous git stays
    configured, as for a path that does not answer. Settings shows the message under the field (its existing error
    path). *Locate git…* on the git-missing screen shows it on that screen, one step earlier than today. An
    unparseable version is still taken at its word, as `probe_git` does.
  - **(b) In the Settings store only.** The backend has switched gits by the time the store sees the version, so the
    store would have to switch back. Two round trips, and a moment with the old git configured.
  - **(c) `set_git_path` returns `too_old` beside the version,** and each caller decides. A changed return type and
    three callers to touch, for the same result as (a).
- **D2. A launch that finds a saved path to an old git: (a), ruled by the owner on 2026-11-30.** This follows from
  D1 (a): the launch applies the saved path through the same command.
  - **(a) It falls back to `PATH`'s git, like a saved git that no longer answers.** Today that launch stops on the
    git-missing screen. After the change the saved path is refused quietly, and the app starts on `PATH`'s git if that
    one is new enough. If it is not, or there is none, the git-missing screen comes up with the saved git's own refusal,
    which is the message that launch shows today: the launch keeps it for that (ruled by the owner on 2026-11-30, on the
    independent review; without it the screen would say *git executable not found* for a git that is there, or name
    `PATH`'s version). Settings then still shows the saved path in its field, as it already does for a saved git that no
    longer answers. Who can be in this state: someone who saved an old git before this change and never replaced it
    (today every launch stops them on the git-missing screen), or a git that was replaced by an older one at the same
    path.
  - **(b) Keep today's stop.** The launch would tell a refusal for age from a path that does not answer, and show
    the git-missing screen for the first. More code in `App.tsx`, for a state that is hard to reach.
- **D3. The pointer guard, if the clash reproduces: (a), ruled by the owner on 2026-11-30.**
  - **(a) An option becomes active on a mouse move only when the pointer's position changed** since the last move
    the list saw (`clientX` / `clientY` kept in a ref). A move the engine makes up after a scroll has the old
    position and is ignored; a real move of one pixel still works.
  - **(b) A quiet time after a keyboard move** (ignore mouse moves for some milliseconds). A guessed number, and a
    real mouse move inside the window would be lost.

## Steps

1. **Reproduce the pointer clash, before any app code** (the owner's condition for item 2). On a build of the
   branch at its first commit (below), on the Windows VM (WebView2) and the Linux VM (WebKitGTK):
   - a fixture repository with at least 20 local branches whose names start with different letters, so the branch
     picker scrolls and a typed letter has a match off screen;
   - open *Reset branch to here…* on a commit, open the list, and rest the real pointer on a visible option without
     clicking (CDP `Input.dispatchMouseEvent` `mouseMoved` on Windows; a WebDriver pointer move on Linux);
   - type a letter whose match is off screen, wait half a second, and read the list's `aria-activedescendant` and
     that option's text;
   - **reproduced** when the active option is the one under the pointer and not the typed match;
   - before the key, add a `mousemove` listener on the document from the helper's eval that keeps each event's
     `clientX`, `clientY` and time, and read it back after: a move after the key at the resting pointer's own
     coordinates means D3 (a) can work. A move at other coordinates, or none while the option still changed, goes
     back to the owner before step 3.
   The walk helpers have no step that only moves the pointer: `cdp.mjs` sends `mouseMoved` inside its click and drag
   steps, and `wd.mjs` sends `pointerMove` inside its click. Add a move-only step to each (`--hover "sel"`, `hover`),
   with a line in `smoke-cdp.md` and `smoke-linux.md`. They are the branch's first commit (step 7), and the VMs get
   them from the pushed branch, so this step needs that push first, on the owner's go for it. `main`'s commits ahead
   of `origin/main` on 2026-11-30 are docs only, so a build of the branch at that commit is `main`'s code.
   - **If it reproduces on either engine:** step 3 is in. **If on neither:** step 3 is out, no `Select` code changes,
     and the measurement is recorded (step 6).
2. **The floor in `set_git_path`** (D1 (a)), in `src-tauri/src/commands/app.rs`:
   - one small function that takes a `git --version` line and says whether it is below `MIN_GIT_VERSION`, with the
     message built from the constant; `probe_git` uses it for `too_old`, so the two cannot drift;
   - `set_git_path` returns that message as `GitError::Refused` (kind `refused`) before it stores the path, and
     logs the refusal;
   - `App.tsx`'s launch remembers a saved git's refusal for age and shows it on the git-missing screen when `PATH`'s
     git cannot stand in (D2 (a)); a saved git rejected for another reason is not remembered;
   - **Rust tests** on that function: `git version 2.23.9` is refused and the message names the version and 2.24;
     `git version 2.24.0` and `git version 2.55.0.windows.1` pass; an unparseable line passes.
   - **Frontend tests:** `settingsStore.test.ts` already has *setGitPath leaves the stored path untouched when git
     refuses*, and `SettingsDialog.test.tsx` shows a rejection's message under the field; both hold for any
     rejection, so no new case there. `App.test.tsx` has no case for *Locate git…* and none for a saved path (its
     `kvGet` mock answers only `lastOpen`), so it gets two: *Locate git…* with a rejection for age keeps the
     git-missing screen with the message; a launch whose saved `gitPath` is rejected goes on with `PATH`'s git
     (D2 (a)). Three more for the kept refusal: no git on `PATH`, an old git on `PATH`, and a saved git rejected
     for another reason, which is not kept.
3. **The pointer guard** (only if step 1 reproduced and its coordinate reading fits D3 (a)), in `Input.tsx`:
   - the list remembers the last pointer position it saw; an option's `onMouseMove` makes it active only when the
     position differs;
   - **tests** in `Input.test.tsx`: after a typed match, a mouse move with the same coordinates leaves the typed
     option active; a move with new coordinates takes it. The existing mouse-move case there fires with no
     coordinates: check that it still passes, and give it coordinates if two moves in one test now look the same.
4. **Gates,** as `.github/workflows/checks.yml` runs them: `cargo fmt --all --check`,
   `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`,
   `npm test -- --run`, `npm run build` (which runs `tsc`). On this machine the npm gates run from the uppercase
   `F:/` path.
5. **Walk** on both VMs, on a build of the branch:
   - Settings › Path with a stand-in git that answers `--version` with `git version 2.23.0` (a shell script on
     Linux; on Windows a `.cmd` if the probe runs one, which is not checked, else an old portable Git): the field
     shows the message, a fetch still works (the previous git is in use), and after a relaunch the app starts as
     before (nothing was saved);
   - the git-missing screen (git off `PATH`) › *Locate git…* with the same stand-in: the screen stays, with the
     message; *Locate git…* with a current git still gets in;
   - if step 3 is in: step 1's recipe again, and the typed option stays active; moving the pointer one pixel then
     takes the option under it. On Linux the pointer is a real one (`xdotool mousemove`, not `wd.mjs hover`), under
     openbox. Also there: after a typed match, a wheel scroll hands the highlight to the option under the pointer;
     and a list opened with ↓ onto a selected option far down keeps that option.
6. **Records:**
   - a new lettered group in `docs/smoke/smoke-test-post-v1.md` (CC, if CB is still the last) with the walked rows;
   - the walk record in `docs/archive/walks/`;
   - `open-items-done.md` §AY: one row per item, fixed, or for item 2 "did not reproduce, closed" with the
     measurement; `open-items.md` §AY's opening lines updated to match;
   - this plan moves to `docs/archive/plans/` when done.
7. **Commits,** on a branch `git-floor-select-pointer`, in this order: `docs(smoke): the walk helpers can rest the
   pointer` (step 1's helpers); `fix: Settings refuses a git older than 2.24`; if step 3 is in,
   `fix: a resting pointer no longer takes over a list's typed match`; the records as one `docs:` commit. No push,
   tag or release without the owner's go at that moment. The fixes ship with the next release; no version bump here.

## Not in this plan

- **The launch message's own "2.24"** in `App.tsx` stays a literal there. The new message is built from the
  constant; making the frontend read the floor from the backend is a change of its own.
- **Settings showing a saved path that is not the git in use** (D2 (a)) is how a saved git that no longer answers
  behaves today. Not changed here.
- **A search box in the branch picker** and **the commit menu before the linked checkouts have loaded:** ruled by
  the owner on 2026-11-30, accepted (`open-items-done.md` §AY, `open-items.md` §Q).
- **Other `onMouseMove` lists** (menus, the commit grid): not looked at. If step 1 reproduces, say in the walk
  record whether the same clash was seen in a menu, and put that to the owner.

## Review record

- **D1, 2026-11-30:** the owner ruled (a), on the three options as written above.
- **D2, 2026-11-30:** the owner ruled (a), told that the fallback is silent and that Settings keeps showing the
  saved path. The ruling was given on "the git-missing screen comes up as today", which the independent review
  below showed to be wrong in two cases; the owner then ruled that the launch keeps the saved git's message there.
- **D3, 2026-11-30:** the owner ruled (a). Step 1 gained a reading of the move's coordinates, since (a) rests on a
  made-up move carrying the old position.
- **Pass 1 (2026-11-30), against the code: 4 findings, all taken.**
  - **The walk helpers cannot rest the pointer.** `cdp.mjs` and `wd.mjs` move it only as part of a click or a drag,
    so step 1's recipe could not be run as written. Step 1 now adds a move-only step to each.
  - **`App.test.tsx` has no case to extend.** It mocks `kvGet` for `lastOpen` only and has no *Locate git…* case, so
    step 2 names two new cases outright.
  - **The Rust gates were named by reference.** Step 4 now gives the three commands from `checks.yml`.
  - **D2 (a) said nobody who picked the path in the app can have an old one saved.** Someone who saved it before
    this change can; the sentence now says so.
- **Pass 2 (2026-11-30): 1 finding, taken.** Step 1 sends the helpers' new steps to step 6, and step 6 did not list
  them. Checked and left: `App.tsx` calls the IPC `setGitPath`, which throws, so D2 reads the launch correctly; git
  is started with a plain `Command::new`, so whether the Windows walk's `.cmd` stand-in runs stays for the walk.
- **Pass 3 (2026-11-30), the whole plan read again: 2 findings, taken.**
  - **"Chromium-based engines are known to send such a move"** read as a fact. It is from memory; the line says so.
  - **Step 1 did not say how the new helper steps reach the VMs.** They ride on the branch, so step 1 now names the
    push it needs and the owner's go for it.
- **Pass 4 (2026-11-30): 1 finding, taken.** Pass 3's fix left the helpers in two places: needed on the VMs for
  step 1, yet committed with the records at the end. They are now the branch's first commit, and step 6 no longer
  lists them.
- **Pass 5 (2026-11-30): 2 findings, taken.** Step 1 still said "a build of `main`" and "before any code" beside
  the helpers' commit; it now says the branch at its first commit, and "app code". One line in step 7 ran past 120.
- **Pass 6 (2026-11-30): no findings.** Steps 1, 6 and 7 read again after pass 5's edits, and every line is within
  120 characters.
- **Pass 7 (2026-11-30), after the three rulings: 2 findings, taken.** The status line still said "draft"; step 3's
  condition did not name the coordinate reading that D3's ruling added to step 1.
- **Pass 8 (2026-11-30): no findings.** The status line, the three decision headings, step 1's new bullet and step
  3's condition read again; every line is within 120 characters.
- **The owner's go, 2026-11-30.** The helpers' move-only steps and step 2 went in on the branch the same day; the
  five gates passed on step 2 (85 test files, 1323 tests; the Rust suites all ok).
- **Independent review of the helpers and step 2 (2026-11-30): two read-only reviewers, neither told the earlier
  passes' conclusions. No defect in the code; one weak test, one item for the owner, nits.**
  - **For the owner: D2 (a)'s "as today" did not hold.** With the saved git refused for age and no git on `PATH`,
    the launch showed *git executable not found*; with an old git on `PATH` too, it named that one's version. The
    owner ruled: keep the saved git's message in both cases. D2 (a), step 2 and its tests now say so.
  - **The *Locate git…* case could not tell the refusal's message from the launch's:** both were the same string.
    Taken: the launch in that case finds another version, and the case checks that text is gone.
  - **The Rust test had no later major version.** Taken: `git version 3.0.0` passes.
  - **Two comments made inaccurate by the change** (`ipc.ts` on `setGitPath`, `App.tsx` on the saved path).
    Taken.
  - **A refusal for age left no log line.** Taken, with the owner's ruling above.
  - **Left, for the owner's list at the end of the change review:** no automated test covers the order inside
    `set_git_path` (refuse, then store); the repository has no harness for commands. The walk's Settings row shows
    it.
  - **Nits left as they are:** `cdp.mjs`'s header usage comment lists few steps and not `--hover`;
    `smoke-linux.md` says "the element's centre" where WebDriver moves to its in-view centre.
- **Independent review of the follow-up (2026-11-30, a third reviewer, read-only): no defect.** The follow-up's gates
  passed (85 test files, 1326 tests; the Rust suites all ok), and the two age cases fail with the fix taken out.
  - **Left as it is,** taken under the owner's 2026-10-21 rule and listed to the owner: the kept refusal also stands
    in for a `PATH` error other than "not found" (a `git` on `PATH` that exits with an error). That is what the
    launch showed before the change, which is the ruling's own measure.
  - **Nits left:** no case for a *Retry* after the refusal's screen (the kept message lives in one probe call, so a
    retry starts clean); the screen's title says "Git not found" over a message that names a git, as before this
    change.
- **Step 1, measured 2026-11-30 on both VMs** (their own reports, relayed; a build of `29b69169`):
  - **Windows, WebView2 158:** not reproduced, 3 of 3, with the helper's pointer and again with the real cursor
    (`SetCursorPos`); no mouse move follows the scroll.
  - **Linux, WebKitGTK 2.52.6:** not reproduced with `wd.mjs hover`; **reproduced 3 of 3 with a real X pointer**
    (`xdotool mousemove`): one trusted move at the pointer's own position about 100 ms after the scroll, and the
    option under it became active. That round ran on bare Xvfb. Under openbox the same follow-up move was measured
    after a wheel scroll, where it is what moves the highlight today.
  - So step 3 is in, and the position test alone cannot do it: the wheel's move and the key's arrive alike.
- **D3 as built, 2026-11-30.** The guard holds only after a key has moved the highlight or opened the list, until the
  pointer is somewhere new or the wheel is used; with no key in between every move is taken. The main session
  narrowed it twice on review (the wheel's case; a list opened by a key) and listed both to the owner; the owner
  ruled the last point, that the wheel hands the highlight back. An independent reviewer found no defect in the
  version before that ruling; the wheel handler after it was read by the main session only.
  - **Left as it is, listed to the owner:** the last position is the last one an option saw, so a pointer that
    leaves the list and returns to the same pixel after a key has one move ignored.
  - **Not measured:** macOS; and the follow-up move after the scroll that a key-open causes, which is reasoned
    from the typed-match reading.
  - Gates on the final guard: 85 test files, 1338 tests, the build. The Rust tree is unchanged since its last green
    run.
- **`wd.mjs hover` cannot show this clash** (the Linux VM's finding): WebKit does not take the WebDriver pointer for
  the real mouse. `smoke-linux.md` now says so and names `xdotool mousemove`.
- **Independent review of the final guard and the docs (2026-11-30, a fifth reviewer, read-only): no defect.** It read
  the wheel handler and the newest cases, which no reviewer had seen.
  - **Taken:** the wheel case fires its wheel on an option, so it also shows the event bubbling to the list; the
    refs' comment says a real move or a wheel releases the hold; `smoke-linux.md` says a *plain* `click`.
  - **Left, listed to the owner (inferred, not measured):** where a trackpad's momentum arrives as wheel events
    after a typed key, they release the hold, and the engine's follow-up move takes the typed match again. That is
    the old behaviour in a narrow case, not a new one; macOS is where it is most likely, and macOS is not walked.
- **The walk of both fixes, 2026-12-01, on both VMs, a build of `fe8e4ca5`** (their own reports, relayed). The floor's
  six rows pass on both. The pointer's rows pass on both but one: **a list opened with ↓ ignores the first real move
  after it, 3 of 3 on each engine;** the second move takes the option. On Windows the highlight does not follow a
  wheel scroll in a list, with a key before it or without (no follow-up move comes there); on Linux it does.
  - **Measured on Linux, against the reasoning above:** no follow-up move comes after the scroll that a key-open
    causes (none in 0.5 s, 3 of 3). So the hold on a key-open guarded against nothing, and cost the user's first
    move.
  - **The owner's ruling, 2026-12-01: take that hold out.** A list that ↓, ↑, Enter, Space or Alt+↓ opened no longer
    holds the highlight. A key pressed in an open list still does, and so does a letter that types the list open.
  - **Left, for the owner's list:** with no position seen since the list opened, the first move after a key in the
    open list, or after a letter typed it open, is still only noted. On Linux the engine's own follow-up is that first
    move when the key scrolled the list under the pointer; everywhere else it is the user's own, about a pixel of
    delay.
  - **Not measured:** whether a follow-up move comes after a letter types the list open. Reasoned as none, from the ↓
    reading; the hold is kept there, so the typed match is safe either way.
  - Gates after the change: 85 test files, 1338 tests, the build. Three cases rewritten: the ↓ and Alt+↓ cases now
    take the first move; the earlier-opening case presses ↑ after the key-open.
- **Independent review of that change (2026-12-01, a sixth reviewer, read-only): no defect.** Each rewritten case
  fails with its removed line put back.
  - **Taken:** two comments in `Input.tsx` now name the typed open and say the hold belongs to one opening.
  - **Inferred, for the walk:** only ↓ was measured as an opening that draws no follow-up move. Enter, Space, ↑ and
    Alt+↓ open through the same code, so the same is expected; the walk measures Enter and Alt+↓ on Linux.
- **The re-walk of the list's rows, 2026-12-01, on both VMs, a build of `efd5a84f`** (their own reports, relayed): every
  row with an expectation passes on both, the ↓ row 3 of 3; on Windows the two wheel rows are readings, not passes.
  Enter and Alt+↓ were measured as well, 3 of 3 each on each: no move of the engine's follows such an opening, and the
  first real move takes the option. Read only: after a letter types a shut list open, and after ↑ in a list that ↓
  opened, the second real move takes the option on both; after Home, which scrolls, Linux needs one move and Windows
  two.
  - **Measured there, and left by the owner (2026-12-01):** no move of the engine's follows a typed open on WebKitGTK
    2.52.6, so the hold on that path guards nothing on that engine. It stays, under the accepted limit below.
- **The owner's rulings on the list at the end of the change review, 2026-12-01,** one at a time:
  - no automated test for the order inside `set_git_path`: accepted and closed (`open-items-done.md` §AY);
  - the kept refusal standing in for other `PATH` errors: accepted as built (`open-items-done.md` §AY);
  - one mouse move ignored after a key, with the pointer that returns to the same pixel: accepted, with a reopen trigger
    (`open-items.md` §Q);
  - a trackpad still coasting when a key is typed: deferred (`open-items.md` §AY);
  - on Windows a list's highlight does not follow the wheel: deferred (`open-items.md` §AY);
  - macOS not walked: deferred (`open-items.md` §AY).
- **Records:** smoke group CC in `docs/smoke/smoke-test-post-v1.md`; the walk record
  `docs/archive/walks/2026-12-01-git-floor-select-pointer-walk.md`. The first walk of the floor ran on `fe8e4ca5`; the
  list's code is all that changed after it.
- **Closing pass on the records, 2026-12-01** (a reader with the four raw VM reports): no statement contradicted; five
  statements in four places were stronger than the reports and are corrected (which VM read what in the saved-path row;
  Enter and click after a wheel on Windows are read from the code; the wheel rows on Windows are readings; the reviews
  found no defect, none is recorded as checking the order alone).
  - **Nits left, listed to the owner:** two wordings in `Input.tsx`'s comment on the options' `onMouseMove` ("keeps
    moving the highlight" holds only where the engine sends a move after a scroll; "and scrolled the list to it" reads
    as if the hold needed a scroll). Left so that the file stays as it was walked. Taken on the owner's word on
    2026-12-02, after the squash and before the walk on macOS: a comment-only edit, in the commit that adds this
    sentence.
