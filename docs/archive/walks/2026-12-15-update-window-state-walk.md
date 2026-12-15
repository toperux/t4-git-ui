# The main window's place across a Windows update — walk of the fix, 2026-12-15

The walk that `docs/archive/plans/2026-12-15-update-window-state-plan.md` asks for, on the Windows VM. The fault it
checks is in `docs/archive/walks/2026-12-15-v0.10.28-update-walk.md`: after an update the main window came back at an
older place and size. The VM was driven over Remote Control and reported back as text. Times are UTC. Every reading was
measured there unless it says otherwise, and none was run again to check it.

**The outcome: all four runs and the log pass, with no freeze.** The old copy now writes the window's place before the
installer starts, and the new copy puts the window back there.

## The build

- The fix does its work in the copy that is replaced. So a build of the fix that calls itself 0.10.27 updated itself to
  the published 0.10.28, and no new release was needed.
- A scratch worktree at `d5058f57` with the fix as a patch; the three changed files matched the main session's by their
  git hashes. The version was set to 0.10.27 in that worktree only.
- Node 24.21.0, tauri-cli 2.13.0, rustc 1.99.0. `tauri build --no-bundle`, exit 0, no signing key asked for.
- That program ran on the real store, backed up first. In each run the published installer (its hash equal to the
  release's where it was read) installed over the same version, 0.10.28, and started it.

## The runs

Seconds are counted in the minute given. "Rect" is the window's outer rectangle; the file holds its inner size.

- **1. Moved and resized** — pass. Rect (350, 120), 1150 x 720; the file held 1280 x 800 at (208, 208). At 13:37: 100 %
  at 53.709, the file written at 53.713, the installer at 54.696, the old app gone at 54.821, so 1.11 s after the write.
  Afterwards the same rect.
- **2. Maximized** — pass. The file was written 4 ms after 100 %, with the normal place kept. The window came back
  maximized, and restored down it stood at (350, 120), 1150 x 720, as before it was maximized.
- **3. Dragged during the update** — pass, no freeze. The real pointer held the title bar and kept moving, 210 moves
  with no gap over 33 ms, from 13:39:40.639, two seconds before the press, until the script saw the app gone at 44.502.
  At 13:39: 100 % at 43.675, the file at 43.678, the old app gone at 44.419. So 100 % stood for 0.74 s; in the walk of
  0.10.27 that morning it was 1.14 s. The window came back at (350, 118), where the drag had it when the file was
  written.
- **4. Two windows, the update pressed in the second** — pass. Main at (260, 90), 1000 x 640, and the second at (760,
  380), 980 x 600: both came back with the same rects. The app's own layout file, which keeps the second window's place,
  held none for either window before the press. After the restart it held the second one's, written by the new app. That
  the old copy had saved it is reasoned from where the window came back.
  - The first press landed on the dialog's footer, which covered the button in the smaller window, and did nothing. The
    button was scrolled into view and pressed again.
- **5. The log** — pass. The old copy wrote 10, 10, 10 and 18 lines in the four runs, all INFO, and "could not save the
  window state" not once.

## Not covered

- A drag of the window's edge: the drag was on the title bar.
- The freeze that the fix avoids: the version that would risk it was never built, so run 3 shows that the fix does not
  freeze, not that the other would.
- A save that fails, and the two-second limit on the wait.
- A second monitor, another scaling than 100 %, and a minimized window.
- One run of each row, on one VM. Linux and macOS run the code they ran before.

## Cleanup

- The published 0.10.28 stays installed, with the hash it had that morning. The store and the WebView2 profile are
  restored and identical to the backup.
- The worktree, the built program, the backup and the scripts are deleted. Five updater folders stay in `%TEMP%`: one of
  that morning's update and one of each run.
- Nothing was committed, pushed, ticked or tagged on the VM.
