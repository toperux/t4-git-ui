# Three small fixes: the start screen in a small window, a sideways tab drag, Cancel's fallback — plan

Status: done, 2026-12-18. The walk is in `docs/archive/walks/2026-12-18-three-small-fixes-walk.md`; it measured the 320
px of fix 1 and found them enough. At 700 px it read the recents at 282 px, not the 292 worked out below: a vertical
scrollbar takes 10.

Asked for by the owner on 2026-12-16, from the open rows of `docs/plans/open-items.md`. The three do not touch each
other; each gets its own commit.

| Fix | Rows it closes | Files |
| --- | --- | --- |
| 1. The start screen fits a small window | §AT *The start screen's cards wrap at 800×600*; §AW *On Linux a start-screen window opened at 800×600 is squeezed* | `StartScreen.module.css` |
| 2. A tab dragged sideways out of the window comes out | §BF *A tab dragged straight across to a window beside it is not adopted* | `useTabDrag.tsx`, `TabStrip.test.tsx` |
| 3. Cancel falls back when Windows will not end the job | §Q *Windows: a failed job-object kill leaves Cancel doing nothing* | `runner.rs` |

## Fix 1: the start screen in a small window

### The problem

The start screen has two columns, `grid-template-columns: 560px 1fr` with a gap of 40 px, in a page padded by 24 px on
each side. The recents column never gives way, so the Start cards get what is left: 360 px in a wide window, 152 px at
800 px, 52 px at 700 px, the least width of a window. There the texts of the cards wrap or run over, and a horizontal
scrollbar shows. Seen on Linux at 800 x 600 and on a Mac at 700 px.

### The change

In `src/screens/StartScreen/StartScreen.module.css`:

```css
.grid {
  /* The recents give way first: below about 970px of window the cards keep the 320px their texts need. */
  grid-template-columns: minmax(0, 560px) minmax(320px, 1fr);
}
```

```css
.rowName {
  font-weight: var(--weight-medium);
  overflow: hidden;
  text-overflow: ellipsis;
}
```

- **From 968 px of window width on, nothing changes:** recents 560 px, and the cards the rest.
- **Below that the recents shrink:** 392 px at 800 px, 292 px at 700 px. The cards stay at 320 px.
- **The name needs the ellipsis** because the column can now be narrow: today only the path is cut, and a long name
  would run over the date. The row's tooltip shows the whole path.
- **320 px is worked out from the texts, not measured.** The longest are *Create a new repository in a folder* beside
  `Ctrl+N` and *From a URL, with progress* beside `Ctrl+Shift+O`, each about 290 px with the icon and the padding. The
  walk measures it on both engines; if a card still wraps, the number changes and the plan records it.

### Left out

- **One column in a narrow window.** The cards would move below the list, or above it, and need scrolling at a height of
  500 px.
- **The top of a tall list at the least height.** The page centres its content, so when the recents are taller than the
  window their top cannot be scrolled to (read in the CSS: about 460 px of list against about 435 px at a window height
  of 500). It is so today, and this fix does not touch it. Walk row 1 looks at it; if it shows, it goes to the owner as
  a finding.
- **A bigger default for a window opened by a second launch.** It is 800 x 600 only when no other window can give its
  size. With this fix that size works.

## Fix 2: a tab dragged sideways out of the window

### The problem

On Windows, with two windows side by side at the same height, a tab dragged level from one strip onto the other window
stays where it was. While the pointer moves, `onPointerMove` decides between a reorder and a tab that comes out, and
looks at the height alone (`src/screens/RepoWindow/useTabDrag.tsx:183`): level with the strip, the pointer counts as in
it however far to the side it is.

### The change

```ts
    // Sideways the bound is the window, not the strip: a window beside this one has its strip at the same height.
    const inStrip =
      reorder && !!r && e.clientY >= r.top - STRIP_SLACK && e.clientY <= r.bottom + STRIP_SLACK &&
      e.clientX >= -STRIP_SLACK && e.clientX <= window.innerWidth + STRIP_SLACK;
```

- The slack of 24 px is the one the strip has above and below, so a drag to the first or the last slot that overshoots
  the window's edge a little still reorders. It also holds towards a window right beside this one: a tab has to be 24 px
  into it before it can be dropped there.
- Coming back over the strip makes it a reorder again, by the code that is there.
- The repository button of a window with one tab already comes out sideways (the same function, its other branch), 24 px
  beside the button. The two then both come out sideways, each past its own bound.

### D1: the drop on empty desktop

With the change a tab released more than 24 px beside the window, level with the strip, comes out into a window of its
own, as one released below the strip does today. Today that release only reorders. It is so on every system; only
Windows can tell which window is under the pointer, so on Linux and macOS a release over another window of the app also
opens a new one, as it does today below the strip.

- **(a) Accept it everywhere (recommended).** One rule: outside the window the tab comes out. It is what the repository
  button does, and Escape still cancels.
- **(b) Only where another window of the app is under the pointer.** On empty desktop the drag would stay a reorder. It
  needs the question to Rust before the tab comes out, on every move beside the window, and more code; on Linux and
  macOS nothing would change.

**Ruled by the owner, 2026-12-16: (a).** A tab released beside the window comes out, on every system.

### The test

In `TabStrip.test.tsx`, beside *leaving the strip shows the ghost and probes for another window*. A window in jsdom is
1024 px wide:

- level with the strip at x = 1040, inside the slack: no ghost, no probe;
- at x = 1100: the ghost shows and `dragOver` is asked at that point;
- back at x = 100: the ghost goes and `dragCancel` is called; Escape ends the drag;
- in a drag of its own, at x = -40: the ghost shows and `dragOver` is asked there. Not in the first drag: a second probe
  within 30 ms (`PROBE_MS`) is skipped.

All but the first step fail on today's code, where the drag never comes out.

## Fix 3: Cancel's fallback on Windows

### The problem

Cancel ends git and all it started through a job object. `ProcessTree::kill`
(`crates/git-core/src/cli/runner.rs:588-607`) calls `job.terminate()` and returns, and `terminate` drops the result of
`TerminateJobObject`. If Windows refuses, nothing is ended and nothing is logged. On Unix the same function already
falls through to `child.start_kill()` when the group cannot be killed. Never seen; read in the code.

### The change

```rust
        #[cfg(windows)]
        if let Some(job) = &self.job {
            match job.terminate() {
                Ok(()) => return,
                Err(e) => tracing::warn!(error = %e, "failed to end the job; killing git itself"),
            }
        }
```

```rust
        pub fn terminate(&self) -> io::Result<()> {
            // SAFETY: valid job handle; exit code 1 for every member.
            if unsafe { TerminateJobObject(self.0, 1) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }
```

The fallback ends git alone, not what it started, as when no job could be made.

### The test

Windows only, in the `tests` module of `runner.rs`: a job with a null handle, which `TerminateJobObject` refuses, and a
`ping -n 30 127.0.0.1` as the child, its output discarded and `kill_on_drop(true)` so that a failed test leaves nothing
running. `kill` is called, and the child has to end within five seconds. On today's code it runs on and the test fails.
For that the field of `job::Job` becomes `pub(super)`; `Drop` then closes a null handle, which does nothing.

## Gates

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `tsc`,
vitest. Each new test is seen to fail before its fix. CI on three systems after a push.

## The walk

A build of the three fixes on the Windows VM and the Linux VM. The Mac is not walked: fix 1 is the same CSS, fix 3 is
not compiled there, and fix 2 does there what it does on Linux.

| Row | Where | What is done | Expected |
| --- | --- | --- | --- |
| 1 | Both | The start screen at 1280, 968, 800 x 600 and 700 x 500, with recents, one of them with a very long name and path | No horizontal scrollbar; each card's title and hint on one line, the shortcut inside the card; the long name cut with an ellipsis, the date and the pin in place; at 1280 as before |
| 2 | Linux | A second start with the only window minimized | The 800 x 600 window reads as in row 1 |
| 3 | Windows | Two windows side by side at the same height; a tab dragged level from one onto the other, at least 100 px into it | The caret shows in the other strip; the tab moves there |
| 4 | Both | A tab dragged level past the window's edge onto empty desktop; then again, with Escape | A window of its own at the pointer; with Escape it goes back to its slot |
| 5 | Both | A tab dragged to the last slot, past the window's edge by about 10 px | A reorder, no ghost |
| 6 | Windows | A long fetch cancelled | It stops as before; no warning in the log (the fallback itself only runs in the test) |

## Documents

- `docs/smoke/smoke-test-post-v1.md`: a new group **CF**, before *Reporting*, ticked by the walk:

```text
## CF. The start screen in a small window; a tab dragged out sideways

- [ ] 1. **The start screen fits**: the start screen at 800 × 600 and at the least window size → no horizontal
      scrollbar, each Start card on its two lines with its shortcut inside, long names in Recent cut with an ellipsis
- [ ] 2. **Across to a window beside it** ⌂: two windows side by side at the same height, a tab dragged level onto the
      other → the caret shows there; release → the tab moves there (Windows)
- [ ] 3. **Out sideways**: a tab dragged level past the window's edge and released on the desktop → a window of its own;
      with Escape instead → back in its slot; past the edge by a few pixels only → still a reorder
```

- The walk's record in `docs/archive/walks/`, and the four rows moved to `docs/plans/open-items-done.md`, their text
  shown to the owner first.
- The design canvas of the start screen draws it at 960 px of content, which does not change.

## Risks

- **Fix 1:** at 700 px the recents are 292 px wide, and about 95 px of that is left for the name and path (worked out).
  Less to read than today, in a window that today cannot show the cards.
- **Fix 2:** the drop beside the window now opens a window (D1, accepted). Also, on a screen with a second monitor
  beside it, a fast drag to the last slot can overshoot by more
  than 24 px; the ghost shows it, and moving back undoes it.
- **Fix 3:** none known. The new path runs only where today nothing happens.

## Steps

1. The three fixes with their tests, then the gates.
2. The change review loop.
3. The walk on both VMs, its record, the smoke group.
4. On the owner's word, local commits: one for each fix, one for the records.
