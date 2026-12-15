# A Windows update keeps the main window's place — plan

Status: done, 2026-12-15. The walk is in `docs/archive/walks/2026-12-15-update-window-state-walk.md`.

## The problem

On Windows, an in-app update brings the main window back at the place and size of the last normal quit, not where it
stood when the update was pressed. Found on 2026-12-15 by the walk of 0.10.27 to 0.10.28
(`docs/archive/walks/2026-12-15-v0.10.28-update-walk.md`, *The finding on Windows*). The owner ruled to fix it.

- `tauri-plugin-window-state` writes `.window-state.json` on `RunEvent::Exit` only.
- On Windows `Update::install` ends the process itself, so that event never runs.
- `install_update` (`src-tauri/src/commands/update.rs:207-211`) already writes the app's own layout before the install
  for that reason. The plugin's file was left out.

## Success

1. On Windows, a main window moved and resized and then updated comes back at the same place and size.
2. A maximized main window comes back maximized.
3. A save that fails is logged and does not stop the update.
4. Linux and macOS run the same code as before.

## The change

### 1. One home for the flags

`src-tauri/src/lib.rs:188` gives the plugin `StateFlags::all() & !StateFlags::VISIBLE`. The new save needs the same set,
so it becomes a constant in `src-tauri/src/commands/window.rs`, and `lib.rs` uses it:

```rust
/// What window-state keeps of `main`. Not `VISIBLE`: the window starts hidden,
/// and restoring the flag would show it before its background is set.
pub(crate) const WINDOW_STATE: StateFlags = StateFlags::all().difference(StateFlags::VISIBLE);
```

The comment at the plugin's registration in `lib.rs` stays; its import of `StateFlags` goes. `window.rs` gains `use
tauri_plugin_window_state::{AppHandleExt, StateFlags};` (the save is a method of that trait).

### 2. The save, on the main thread

A new function beside `save_on_exit` in `window.rs`:

```rust
/// How long the update waits for [`save_main_frame`].
const SAVE_WAIT: Duration = Duration::from_secs(2);

/// Writes window-state's file now, for the Windows update install: it ends the
/// process without `RunEvent::Exit`, where the plugin saves. On the main thread,
/// as the plugin's own save is: it holds the plugin's lock while it asks the
/// window for its frame, and from another thread that deadlocks with a move or
/// a resize being handled on the main one. A failure only costs the frame, so
/// the wait is bounded: a stuck main thread must not hold the update back.
pub(crate) async fn save_main_frame(app: &AppHandle) {
    let (tx, rx) = std::sync::mpsc::channel();
    let handle = app.clone();
    let sent = app.run_on_main_thread(move || {
        if let Err(e) = handle.save_window_state(WINDOW_STATE) {
            tracing::warn!(error = %e, "could not save the window state");
        }
        let _ = tx.send(());
    });
    if sent.is_ok() {
        let _ = tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(SAVE_WAIT)).await;
    }
}
```

### 3. The call

In `install_update`, after the second `refuse_while_busy` and before `save_on_exit`:

```rust
    if cfg!(windows) {
        crate::commands::window::save_main_frame(&app).await;
    }
```

The comment above `save_on_exit` gains one sentence: window-state's file is written first, for the same reason.

**Windows only, and why:** on Linux the plugin's own save ran during the update (measured in the walk), and on macOS the
restart goes through the same exit event (reasoned, not walked). `cfg!` rather than `#[cfg]`, so that clippy and the
compiler read the code on every system.

## Why on the main thread

Read in the plugin's source (2.5.1), not run:

- `save_window_state` takes the lock on the plugin's cache and, holding it, asks the window for its state
  (`src/lib.rs:137-157`, `316-355`). Asked from another thread, each question waits for the main thread to answer.
- The plugin's handlers for a move and a resize run on the main thread and take the same lock (`src/lib.rs:498-545`).
- So a save from the command's own thread, while the window is being moved, can leave each side waiting for the other:
  the app freezes at 100 %. This is reasoned from the source; the freeze was not produced. On the main thread the
  questions are answered in place (`tauri-runtime-wry` 2.13.0, `src/lib.rs:261-278`), as they are in the plugin's own
  save at exit.

## What was considered and left out

- **Calling the save straight from the command:** two lines shorter, with the freeze above.
- **The plugin's own JavaScript command:** it is an async command (`src/cmd.rs`), so it runs off the main thread too,
  with the same risk.
- **A save after every move:** more writes for every user, to cover a moment that happens once per release.
- **The updater's `on_before_exit` hook:** the plugin fills it itself with Tauri's cleanup, which a hook of ours would
  replace. It also runs on the installing thread, with the same risk.

## Tests

- **No unit test.** The save needs a real window and the real event loop, and the defect is in when the process ends.
  The check is the walk below.
- **Gates:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test
  --workspace`, `tsc`, vitest. CI on three systems after the push.

## The walk, on the Windows VM

No later release is needed. The save runs in the old copy, so a build of the fix that calls itself 0.10.27 can update
itself to the published 0.10.28:

- A scratch clone at the commit of the fix, the version set to 0.10.27 in `Cargo.toml` and `package.json` there only,
  built with `tauri build --no-bundle`. Nothing of that is committed.
- The installed copy is quit first, or the single-instance lock hands the start over to it. Then that program runs
  against the real store, backed up before. The installer it downloads is the published, signed one, and the installer
  starts the installed 0.10.28, which reads the same file.

| Row | What is done | Expected |
| --- | --- | --- |
| 1 | Move and resize the main window, then update | Back at the same place and size; the file written before the app ends |
| 2 | Maximize the main window, then update | Back maximized |
| 3 | Keep dragging the window's edge while the download reaches 100 % | No freeze; the update goes through |
| 4 | Two windows, the second one moved, then update | Both back in place, as today for the second |
| 5 | The log of the old copy | No "could not save the window state" |

The VM's installed copy is 0.10.28 and stays so: each run installs the same version over it. That the installer accepts
the same version was not checked; row 1 shows it, and if it does not, the published 0.10.27 is installed first. One
build serves every row. The walk shows that the fix works while the window is dragged; it does not show the freeze of
the version that was left out.

## Documents

- `docs/smoke/smoke-test-post-v1.md`, group AC, a new step after **The install**:

```text
- [ ] **The window comes back in place**: move and resize the main window, then press **Update to <v>…** → after the
      restart the window stands where it was, at the same size; maximized, it comes back maximized
```

- The walk gets a record in `docs/archive/walks/`, and the finding's row goes to `docs/plans/open-items-done.md`.

## Risks

- **The main thread does not answer.** After two seconds the install goes on without the save, as it does today. Two
  seconds is a choice, not a measurement: the save is one small file.
- **A move after the save.** Between the save and the end of the process the installer is unpacked and started; a move
  made in that moment is lost.
- **The install fails after the save.** The file then holds the window's current place, which is also true of the
  running app. Nothing to undo.
- **Who benefits, and when.** The old copy does the saving. A user gets the fix with the next release and sees it on the
  update after that one.

## Steps

1. The change, with its gates: `window.rs` (the constant, the save, the import), `lib.rs` (uses the constant, its import
   goes), `update.rs` (the call and the comment).
2. The change review loop.
3. The walk on the Windows VM, its record, and the tick of the new step.
4. Commits on the owner's word: the fix, then the records.
