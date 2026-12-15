# The Linux soak before v0.10.28 — 2026-12-14

The soak that `docs/plans/open-items.md` §BF asks for before the next release, in its row *Linux: the WebKit web process
died once in a walk, with no trace*: the owner's ruling of 2026-12-05, taken up on 2026-12-14 before v0.10.28. It ran on
the Linux VM on a release build of `origin/main` at `5007e35750e0548a5ac6fce922d27cc898c5fd90`, the code v0.10.28 has
but for its version files. The loss it looks for is in `docs/archive/walks/2026-12-05-deps-54-55-walk.md`: *The web
process died once*, and the comparison of 20 runs on each build after it. Times are UTC. Each figure is the Linux VM's
account, passed on as text; none was run again to check it.

**The outcome: 850 runs in two hours, and no loss.** The same web process from the launch to the end, and no core from
the app. That is not proof that the fault is gone: it showed once in 25 runs on 2026-12-05, on a debug build, and this
soak differs from that day in the ways listed below, the build and the way a wheel step is sent first among them.

What went wrong on the way, worst first:

- **A crash report left the VM.** The first proof that cores are kept, a `sleep 300` killed with SIGSEGV at 20:17, was
  picked up by the system's automatic error reporting and sent to the Ubuntu Error Tracker between 20:17:27 and
  20:18:35. The server answered 504, so whether it kept the report is not known. It was a report of `sleep` (apport's
  fields), not of the app, with no core file in it. The VM deleted the report and its upload marker; the owner then
  turned automatic reporting off at the VM, and it stayed off through the soak. The request had asked for a crash to
  prove the cores, with no check of that setting first.
- **The first attempt at the runs did not move the grid:** 0 after 70 steps down, at 20:54:03, and the loop stopped as
  it was built to. On this WebKitWebDriver a wheel action reaches the page only when the actions are released: a POST of
  the action alone gave no wheel event, and a POST followed by a DELETE of the actions gave one step of 600 px each time
  (measured). Each step became that pair, the grid was put back to 0, and the count began again at run 1.

## The build

- A scratch clone at `5007e357`, after a `git fetch origin`; the real checkout was not touched.
- Node 24.21.0, tauri-cli 2.13.0, rustc 1.99.0, WebKitGTK 2.52.6 (`libwebkit2gtk-4.1-0` 2.52.6-0ubuntu0.26.04.2). In the
  lock: tauri 2.13.0, wry 0.58.2, tao 0.38.0.
- `npm ci`, exit 0. `npm run tauri -- build --no-bundle` with two cargo jobs and the build folder on disk: exit 0 in 362
  s, done at 20:41:10.

## How cores were kept

- The kernel's core pattern hands a core to apport, Ubuntu's crash handler. `coredumpctl` and `systemd-coredump` are not
  installed, and nothing was installed for the soak.
- With `ulimit -c unlimited`, apport keeps the core under `/var/lib/apport/coredump/` and writes a crash file under
  `/var/crash/`.
- **The proof that counts, at 20:43, with automatic reporting off:** a `sleep 300` killed with SIGSEGV. Its core was
  kept (2 039 808 bytes), the crash file named the signal and the executable, nothing was queued for upload, and gdb
  read the core ("Program terminated with signal SIGSEGV", with a backtrace).
- The app was started from a shell with `ulimit -c unlimited`, and the limits of its web process read "Max core file
  size unlimited".
- A loss would have been read from the crash file, the core, apport's log and gdb. None was needed.

## The setup

- As the comparison of 2026-12-05: Xvfb 1600 x 1000 with openbox (downloaded again, with the owner's go at the VM),
  tauri-driver and WebKitWebDriver in a D-Bus session of their own, `GDK_BACKEND=x11`, and a new scratch home folder. A
  window of 1280 x 800.
- Fixtures: `work`; `bx`, with one line of `a.txt` made 400 characters long; `by-big`, 1500 commits from
  `perf-repo.mjs`, with one unstaged edit; `hl`, nine files that each give a diff. Four tabs seeded in `layout.json`
  (`work`, `hl`, `bx`, `by-big`), `work` active.
- Launched at 20:43:52. From 20:44:07 to 20:44:54, a scripted replay of the rows that ran before the loss of 2026-12-05,
  rebuilt from that record, as the scripts of that day are gone: History and Changes with the dock toggled; the sidebar
  and the dock hidden and shown; four rounds of separator drags; the nine files of `hl` clicked in Changes; the icon
  count; `a.txt` of `bx` in Changes with 60 wheel steps; then `by-big` in History. Then idle until 20:53:55, ten minutes
  after the launch.

## The runs

- **A run:** in `by-big`, History, 70 wheel steps of 600 px down and then 70 up, each step sent and released and 50 ms
  before the next; the grid's `scrollTop` read after each half. A run took about 8.4 s (8229 to 8847 ms, median 8377).
- **850 runs, from 20:54:56 to 22:54:50, and every one read 38650 at the bottom and 0 at the top.** 38650 is the maximum
  (a scroll height of 39026 less a client height of 376). The request named about 480 runs at 15 s each; those were done
  at 22:02:54, and the runs went on to fill the two hours.
- **No loss.** The web process had the same pid at the launch, after every block of ten runs and at the end; the network
  process lived throughout; a WebDriver call answered with the page's title at all 85 checks.
- **Memory of the web process** (VmRSS, kB): 312 308 at the launch, 336 396 before run 1, 387 672 after run 10, 395 560
  after run 100, 407 508 after run 400, 422 568 after run 850; 387 672 to 425 856 over the blocks, and 400 024 just
  after the end. So about 51 MB came in the first ten runs and about 35 MB more from run 10 to run 850; the VM's reading
  is a slow drift with no sign of growth without bound. Free memory on the VM: 4661 to 4724 MB.
- **Logs.** The driver's log, which carries the app's stderr: 28 lines, none from the app and none about a web process.
  The app's own log: 50 lines, all INFO, the last at 20:44:49, so nothing was logged during the runs. No new crash file
  and no core from the app.

## What differs from 2026-12-05

- **A release build.** The loss and the comparison of that day were on debug builds.
- **How a wheel step is sent.** Here each step was sent and then released. Whether that day's script released its
  actions is not known, so the input the page saw may differ.
- **The replay before the runs is approximate:** no pixel or recorder readings and no dialogs, the edge presses of one
  row done as drags, and the wheel steps in `bx`'s diff, sent before the release was found, moved it only a small way
  (to 1200 of 36740).
- **One app,** where the comparison ran two side by side. The grid's maximum is 38650 where that day had 38624: `by-big`
  has an unstaged edit here, which adds a row.

## Not covered

- A debug build, and the input path of 2026-12-05 if it differed.
- A real wheel or a trackpad: every step came from the WebDriver.
- The bundled packages (`.deb`, `.rpm`, AppImage): the build was `--no-bundle`.
- Wayland, and a desktop session: the soak ran under Xvfb.

## Cleanup

- The app quit by its own command at 22:55:12; Xvfb, openbox, the two drivers and the app's processes all stopped.
- The real store folders, backed up as a guard, are identical to the copies and were never used.
- Deleted: the scratch clone, the unpacked openbox, the scratch home folder, the scripts, the logs, the fixtures and the
  build folder on disk.
- Left on the VM: the two cores of `sleep` from the proofs, which belong to root, for the owner to delete; and automatic
  error reporting off, as the owner set it.
- The checkout is clean. Nothing was committed, pushed or commented.
