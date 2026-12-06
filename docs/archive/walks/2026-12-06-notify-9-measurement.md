# `notify` 9.0.0 against 8.2.0 on a mass delete — measurement, 2026-12-06

Step 1 of `docs/archive/plans/2026-12-06-notify-9-plan.md`. A standalone program, built with `notify` 8.2.0 (what the
app ships), with 9.0.0 in two set-ups, and with 8.2.2 as a control, watches a directory tree recursively the way the app
does, deletes the tree, and measures what the watcher's two threads spend on it and how long the next change takes to
arrive. It ran on the Linux VM, in a scratch directory on `/tmp`; nothing in the repository was touched. **Result:**
9.0.0 is inside the owner's pass mark (D1 of the plan) in every cell, in both set-ups: its watcher thread used less CPU
time than 8.2.0's in all eight cells, where the mark allows twice as much. The control holds: on the paced delete of 30
000 directories 8.2.2's watcher thread used 51.3 times 8.2.0's CPU time.

## Setup

- Kernel 7.0.0-44-generic, 8 CPUs, 7377 MB of memory (5074 MB available). Load average 0.44 at the start of the first
  round's runs and 0.79 at their end; 0.44 and 0.74 for the second round.
- The trees were on **tmpfs** (`/tmp`), not on a disk.
- rustc 1.99.0 (b940084d7 2026-09-28), `cargo build --release`. 9.0.0 needs 1.91.
- inotify limits, the VM's defaults: `max_user_watches` 65536, `max_queued_events` 16384, `max_user_instances` 128.
  Never changed.
- Four cargo projects with the same `src/main.rs` (compared with `cmp`, and by its sha256 against the copy it was sent
  from), the set-up chosen by cargo features in each manifest:
  - **8.2.0:** `notify` 8.2.0 with `notify-debouncer-full` 0.7.0, the baseline;
  - **9-app:** 9.0.0 with 0.8.0, set up as the port sets up the app: `Config::default().with_timeout(250 ms)`,
    `NoCache`. In this set-up the kernel is asked for change events only;
  - **9-wide:** the same with `with_notify_config(notify::Config::default())`, which asks the kernel for the events
    8.2.0 asks for (opens too, and closes after a write). In the measurement only;
  - **8.2.2:** 8.2.2 with 0.7.0, the control.
- In each round the runs went in turn through 8.2.0, 9-app and 9-wide; the 8.2.2 runs came last.
- The locks, in both rounds: `notify` 8.2.0, 8.2.2, 9.0.0 and 9.0.0; `notify-debouncer-full` 0.7.0, 0.7.0, 0.8.0 and
  0.8.0; `notify-types` 2.3.1 in all four.
- A recursive watch on the root, a 250 ms debounce, the logger capped at Info: as in `crates/git-core/src/watch.rs` and
  as in November.

## A run

The tree, the probe and the thread's clock are those of `docs/archive/walks/2026-11-11-notify-8.2.2-measurement.md`; the
tree builder `mktree.py` is that record's, unchanged. A fresh root holds only `top`; 1000 packages give 10 000
directories, 3000 give 30 000. What differs from November's program:

- **Two ways of deleting.** *At once* is November's: `rm -rf <root>/top`. *Paced* deletes the package directories 25 at
  a time (`std::fs::remove_dir_all`), and starts the next 25 when the watcher thread's CPU time has grown by less than
  0.2 ms over 30 ms, so that the kernel's queue does not overflow during the delete.
- **Watcher CPU** is the on-CPU time of the thread `notify-rs inoti…`, read when that thread's CPU time has not grown by
  1 ms for 5 s. In all 62 runs it equalled the value read when the probe arrived. In an at-once run it counts from the
  return of the call that sets up the watch, as in November. In a paced run of the second round it counts from the start
  of the delete (below).
- **Debouncer CPU** is the same reading for the thread `notify-rs debou…`. New.
- **Probe latency** is as in November: from the end of the delete to the first batch that names a probe file, one new
  probe a second. The program gives up after 300 s (November: 120 s); no run came near.
- **Second round only:** a paced run first waits until the watcher thread has been idle for 300 ms, and then for four
  debounce delays, and records the events and rescan events seen so far as *set-up events* and *set-up rescans*. Only
  then does it start the CPU count and the delete.
- **Events** are the debounced events handed to the program's handler, not inotify's own. Their counts, and the counts
  of rescan events, are not comparable between set-ups that ask the kernel for different events.

In all 62 runs the delete succeeded, no error batch arrived, and the program's standard error was empty.

## The pass mark and the control rule

The owner's ruling on D1 (2026-12-06), for 9.0.0 in both set-ups, at both sizes and both ways of deleting, on medians of
three runs against 8.2.0's of the same day:

- the watcher thread's CPU time at most twice 8.2.0's;
- the debouncer thread's CPU time at most twice 8.2.0's, or 8.2.0's plus 100 ms, whichever is larger;
- the probe latency at most 8.2.0's plus 1 s.

The control rule (the plan's step 1): on the paced delete of 30 000 directories, 8.2.2's watcher thread must use at
least three times 8.2.0's CPU time. Otherwise the paced runs do not show the cost they are there to show.

## Set A: the tree deleted at once

Times in ms. 18 runs, in the order run. In the three run tables *Watch* is the time the call that sets up the watch
took, *Probe* the probe latency, *Probes* the probes written, *Watcher* and *Debouncer* the two threads' CPU times,
*Rescans* the rescan events.

| Run | Watch | `rm` | Probe | Probes | Watcher | Debouncer | Events | Rescans | Info lines |
|---|---|---|---|---|---|---|---|---|---|
| 8.2.0, 10 000, 1 | 171 | 127 | 1252 | 2 | 493 | 24 | 10241 | 1 | 0 |
| 9-app, 10 000, 1 | 134 | 134 | 310 | 1 | 110 | 0 | 2 | 0 | 0 |
| 9-wide, 10 000, 1 | 137 | 127 | 312 | 1 | 202 | 0 | 6 | 1 | 0 |
| 8.2.0, 10 000, 2 | 102 | 125 | 1261 | 2 | 562 | 22 | 10230 | 1 | 0 |
| 9-app, 10 000, 2 | 95 | 129 | 252 | 1 | 106 | 0 | 2 | 0 | 0 |
| 9-wide, 10 000, 2 | 138 | 128 | 310 | 1 | 205 | 0 | 6 | 1 | 0 |
| 8.2.0, 10 000, 3 | 107 | 213 | 1255 | 2 | 527 | 19 | 10255 | 1 | 0 |
| 9-app, 10 000, 3 | 95 | 125 | 252 | 1 | 105 | 0 | 2 | 0 | 0 |
| 9-wide, 10 000, 3 | 104 | 128 | 311 | 1 | 202 | 0 | 6 | 1 | 0 |
| 8.2.0, 30 000, 1 | 487 | 404 | 1312 | 2 | 758 | 54 | 16648 | 2 | 0 |
| 9-app, 30 000, 1 | 646 | 374 | 271 | 1 | 340 | 1 | 545 | 0 | 0 |
| 9-wide, 30 000, 1 | 415 | 384 | 1256 | 2 | 494 | 21 | 15255 | 1 | 0 |
| 8.2.0, 30 000, 2 | 351 | 359 | 1261 | 2 | 540 | 39 | 16653 | 2 | 0 |
| 9-app, 30 000, 2 | 309 | 362 | 267 | 1 | 340 | 1 | 541 | 0 | 0 |
| 9-wide, 30 000, 2 | 518 | 388 | 1255 | 2 | 496 | 23 | 17544 | 1 | 0 |
| 8.2.0, 30 000, 3 | 504 | 362 | 1268 | 2 | 672 | 40 | 16637 | 2 | 0 |
| 9-app, 30 000, 3 | 408 | 389 | 304 | 1 | 360 | 1 | 1023 | 0 | 0 |
| 9-wide, 30 000, 3 | 337 | 385 | 327 | 1 | 484 | 23 | 17348 | 1 | 0 |

Medians:

| Set-up | Directories | `rm` | Probe latency | Watcher CPU | Debouncer CPU |
|---|---|---|---|---|---|
| 8.2.0 | 10 000 | 127 | 1255 | 527 | 22 |
| 9-app | 10 000 | 129 | 252 | 106 | 0 |
| 9-wide | 10 000 | 128 | 311 | 202 | 0 |
| 8.2.0 | 30 000 | 362 | 1268 | 672 | 40 |
| 9-app | 30 000 | 374 | 271 | 340 | 1 |
| 9-wide | 30 000 | 385 | 1255 | 494 | 23 |

## Set P, first round: paced, not used for the mark

The first program started the CPU count and the delete as soon as the watch was set up. Every paced run of 8.2.0 and of
8.2.2 at 30 000 directories had one rescan event, at 25 packages a batch and again at 10, and the request to the VM had
said that a paced run with a rescan event does not count. So this round left 8.2.0 without a counting run at 30 000, and
the control without one. The 24 runs, in the order run; a run repeated at 10 a batch follows the run it repeats.

| Run | Batch | Watch | Delete | Probe | Watcher | Debouncer | Events | Rescans | Info lines |
|---|---|---|---|---|---|---|---|---|---|
| 8.2.0, 10 000, 1 | 25 | 99 | 2384 | 277 | 1015 | 23 | 10811 | 0 | 0 |
| 9-app, 10 000, 1 | 25 | 96 | 1592 | 288 | 134 | 1 | 852 | 0 | 0 |
| 9-wide, 10 000, 1 | 25 | 154 | 1646 | 305 | 220 | 11 | 9106 | 0 | 0 |
| 8.2.0, 10 000, 2 | 25 | 98 | 2426 | 274 | 1025 | 28 | 10813 | 0 | 0 |
| 9-app, 10 000, 2 | 25 | 91 | 1580 | 300 | 133 | 1 | 852 | 0 | 0 |
| 9-wide, 10 000, 2 | 25 | 99 | 1632 | 257 | 212 | 10 | 8921 | 0 | 0 |
| 8.2.0, 10 000, 3 | 25 | 103 | 2379 | 278 | 995 | 24 | 10814 | 0 | 0 |
| 9-app, 10 000, 3 | 25 | 125 | 1580 | 301 | 132 | 1 | 852 | 0 | 0 |
| 9-wide, 10 000, 3 | 25 | 98 | 1629 | 258 | 205 | 9 | 8899 | 0 | 0 |
| 8.2.0, 30 000, 1 | 25 | 324 | 6652 | 305 | 2540 | 49 | 19268 | 1 | 0 |
| 8.2.0, 30 000, 1 | 10 | 325 | 11829 | 272 | 1609 | 60 | 19319 | 1 | 0 |
| 9-app, 30 000, 1 | 25 | 316 | 4805 | 273 | 425 | 5 | 2827 | 0 | 0 |
| 9-wide, 30 000, 1 | 25 | 322 | 4932 | 297 | 689 | 31 | 31106 | 0 | 0 |
| 8.2.0, 30 000, 2 | 25 | 330 | 6575 | 273 | 2470 | 55 | 19264 | 1 | 0 |
| 8.2.0, 30 000, 2 | 10 | 393 | 11904 | 295 | 1687 | 70 | 19324 | 1 | 0 |
| 9-app, 30 000, 2 | 25 | 325 | 4831 | 312 | 465 | 6 | 2852 | 0 | 0 |
| 9-wide, 30 000, 2 | 25 | 348 | 4997 | 296 | 744 | 34 | 31316 | 0 | 0 |
| 8.2.0, 30 000, 3 | 25 | 319 | 6602 | 252 | 2509 | 60 | 19245 | 1 | 0 |
| 8.2.0, 30 000, 3 | 10 | 321 | 12369 | 264 | 2136 | 51 | 19319 | 1 | 0 |
| 9-app, 30 000, 3 | 25 | 309 | 4863 | 277 | 478 | 6 | 2827 | 0 | 0 |
| 9-wide, 30 000, 3 | 25 | 349 | 5017 | 280 | 769 | 39 | 31085 | 0 | 0 |
| 8.2.2, 10 000, 1 | 25 | 153 | 10535 | 284 | 9146 | 33 | 10850 | 0 | 10001 |
| 8.2.2, 30 000, 1 | 25 | 356 | 118098 | 312 | 113773 | 107 | 19320 | 1 | 30001 |
| 8.2.2, 30 000, 1 | 10 | 356 | 116593 | 259 | 106210 | 102 | 19324 | 1 | 30001 |

Every run wrote one probe. The watcher CPU of this round includes the handling of the watch's own set-up events, so it
is not the figure the mark is about ("from the start of the delete"). It is kept here because it was run.

## Set P, second round: paced, set-up counted apart

The second program differs from the first by the wait after the watch is set up and by the two set-up columns (above).
All 20 runs were at 25 packages a batch (40 batches at 10 000 directories, 120 at 30 000); every run wrote one probe. In
all 20, the rescan events equal the set-up rescans: no rescan event came during a delete, and no run was repeated.

| Run | Watch | Delete | Probe | Watcher | Debouncer | Set-up events | Set-up rescans | Events | Rescans | Info lines |
|---|---|---|---|---|---|---|---|---|---|---|
| 8.2.0, 10 000, 1 | 110 | 2094 | 289 | 724 | 7 | 10001 | 0 | 10881 | 0 | 0 |
| 9-app, 10 000, 1 | 98 | 1606 | 274 | 140 | 2 | 0 | 0 | 827 | 0 | 0 |
| 9-wide, 10 000, 1 | 107 | 1609 | 270 | 182 | 2 | 10002 | 0 | 10832 | 0 | 0 |
| 8.2.0, 10 000, 2 | 133 | 2072 | 283 | 710 | 6 | 10001 | 0 | 10881 | 0 | 0 |
| 9-app, 10 000, 2 | 100 | 1614 | 267 | 143 | 2 | 0 | 0 | 827 | 0 | 0 |
| 9-wide, 10 000, 2 | 108 | 1616 | 263 | 188 | 2 | 10002 | 0 | 10832 | 0 | 0 |
| 8.2.0, 10 000, 3 | 106 | 2074 | 251 | 724 | 7 | 10001 | 0 | 10862 | 0 | 0 |
| 9-app, 10 000, 3 | 99 | 1610 | 270 | 140 | 1 | 0 | 0 | 827 | 0 | 0 |
| 9-wide, 10 000, 3 | 106 | 1614 | 265 | 187 | 2 | 10002 | 0 | 10832 | 0 | 0 |
| 8.2.0, 30 000, 1 | 380 | 6298 | 287 | 2229 | 15 | 16385 | 1 | 19265 | 1 | 0 |
| 9-app, 30 000, 1 | 321 | 4816 | 262 | 444 | 6 | 0 | 0 | 2827 | 0 | 0 |
| 9-wide, 30 000, 1 | 348 | 4843 | 295 | 605 | 6 | 30002 | 0 | 32857 | 0 | 0 |
| 8.2.0, 30 000, 2 | 374 | 6297 | 293 | 2245 | 16 | 16385 | 1 | 19265 | 1 | 0 |
| 9-app, 30 000, 2 | 326 | 4823 | 255 | 444 | 6 | 0 | 0 | 2827 | 0 | 0 |
| 9-wide, 30 000, 2 | 372 | 4843 | 296 | 586 | 6 | 30002 | 0 | 32857 | 0 | 0 |
| 8.2.0, 30 000, 3 | 327 | 6277 | 303 | 2239 | 15 | 16385 | 1 | 19268 | 1 | 0 |
| 9-app, 30 000, 3 | 330 | 4842 | 299 | 442 | 6 | 0 | 0 | 2852 | 0 | 0 |
| 9-wide, 30 000, 3 | 344 | 4817 | 260 | 583 | 6 | 30002 | 0 | 32832 | 0 | 0 |
| 8.2.2, 10 000, 1 | 116 | 10268 | 312 | 8905 | 10 | 10001 | 0 | 10931 | 0 | 10001 |
| 8.2.2, 30 000, 1 | 329 | 119120 | 285 | 114951 | 62 | 16385 | 1 | 19290 | 1 | 30001 |

Medians:

| Set-up | Directories | Delete | Probe latency | Watcher CPU | Debouncer CPU |
|---|---|---|---|---|---|
| 8.2.0 | 10 000 | 2074 | 283 | 724 | 7 |
| 9-app | 10 000 | 1610 | 270 | 140 | 2 |
| 9-wide | 10 000 | 1614 | 265 | 187 | 2 |
| 8.2.0 | 30 000 | 6297 | 293 | 2239 | 15 |
| 9-app | 30 000 | 4823 | 262 | 444 | 6 |
| 9-wide | 30 000 | 4843 | 295 | 586 | 6 |

Every Info line, in both rounds, was 8.2.2's "unable to remove watch descriptor from inoti…" (the logger kept the first
44 characters). 8.2.0 and 9.0.0 logged nothing.

## Against the mark

Medians in ms; the paced rows are the second round's. The marks come from 8.2.0's medians above.

| Delete, directories | Set-up | Watcher CPU | Mark | Debouncer CPU | Mark | Probe latency | Mark | Inside |
|---|---|---|---|---|---|---|---|---|
| at once, 10 000 | 9-app | 106 | 1054 | 0 | 122 | 252 | 2255 | yes |
| at once, 10 000 | 9-wide | 202 | 1054 | 0 | 122 | 311 | 2255 | yes |
| at once, 30 000 | 9-app | 340 | 1344 | 1 | 140 | 271 | 2268 | yes |
| at once, 30 000 | 9-wide | 494 | 1344 | 23 | 140 | 1255 | 2268 | yes |
| paced, 10 000 | 9-app | 140 | 1448 | 2 | 107 | 270 | 1283 | yes |
| paced, 10 000 | 9-wide | 187 | 1448 | 2 | 107 | 265 | 1283 | yes |
| paced, 30 000 | 9-app | 444 | 4478 | 6 | 115 | 262 | 1293 | yes |
| paced, 30 000 | 9-wide | 586 | 4478 | 6 | 115 | 295 | 1293 | yes |

- **The mark: met in all eight cells.**
- **The control: met.** On the paced delete of 30 000 directories 8.2.2's watcher thread used 114951 ms against 8.2.0's
  median of 2239 ms, 51.3 times as much (one run, as planned). At 10 000: 8905 ms against 724 ms, 12.3 times.
- **The first round's paced runs, had they counted,** are inside the same marks worked from that round's own 8.2.0 runs:
  at 10 000 directories 133 ms (9-app) and 212 ms (9-wide) against 1015 ms for 8.2.0; at 30 000, 465 ms and 744 ms
  against 2470 to 2540 ms at 25 a batch.

## What was measured

- **9.0.0's watcher thread used less CPU time than 8.2.0's in every cell,** in both set-ups: about a fifth to about a
  half of it as the app will run it (9-app), and about a quarter to about three quarters with the wider event set
  (9-wide).
- **9.0.0 logged nothing** in its 36 runs. 8.2.2 logged one Info line per directory in each of its five runs (10 001 at
  10 000 directories, 30 001 at 30 000).
- **8.2.2 on a paced delete:** 8.9 to 9.1 s of watcher CPU at 10 000 directories and 106 to 115 s at 30 000 (five runs
  over the two rounds; the first round's three include the handling of the set-up events, and only the second round
  shows that no rescan event came during the delete). The delete itself, which waits for the watcher, took 10 s and
  about two minutes. November's record extrapolated one to two minutes at 30 000 for a delete that does not overflow.
- **9-app never had a rescan event,** in any of its 18 runs: not at once, not paced. Its probe arrived 0.25 to 0.31 s
  after the delete in every run.
- **8.2.0 and 9-wide had a rescan event in every at-once run** (8.2.0: one at 10 000 directories, two at 30 000; 9-wide:
  one at either size). 8.2.0 needed a second probe in all six of those runs, 9-wide in two of its three at 30 000.
- **The watch's own set-up produces events in 8.2.0, 8.2.2 and 9-wide, one per directory:** 10 001 set-up events at 10
  000 directories (10 002 for 9-wide). At 30 000, 9-wide delivered 30 002 with no rescan event; 8.2.0 and 8.2.2
  delivered 16 385, one more than the kernel's queue holds, with one rescan event, in all four of their runs. 9-app had
  no set-up events.
- **The debouncer thread** used at most 70 ms in any run of 8.2.0 or 9.0.0, and 9.0.0's median was at or below 8.2.0's
  in every cell.

## What is reasoned, not measured

- **Why 8.2.0 and 8.2.2 overflow while the watch is set up at 30 000 directories.** 8.2.0 asks the kernel for opens
  (read from its source: `OPEN` is in the mask it puts on every watch), and setting up a recursive watch walks the tree,
  which opens every directory. The count of 16 385 with one rescan event fits a queue of 16 384 that filled before the
  thread read it. Which kernel events these are was not looked at, and 8.2.2's source was not read for this: it shows
  the same counts.
- **8.2.0's two rescan events in the at-once runs at 30 000 directories** are probably one from the set-up and one from
  the delete. The second round shows the set-up's one; the at-once runs do not tell the two apart.
- **Why 9-wide gets all 30 002 set-up events through** where 8.2.0 does not, under the same event set: not looked at.
- **Why 8.2.0 costs more than 9.0.0 on the paced delete** (2.2 s against 0.4 to 0.6 s at 30 000 directories): not looked
  at. The measurement asked only whether 9.0.0 costs more.
- **The event counts of 9.0.0 were not explained.** 9-app handed over 2 events in each at-once run at 10 000 directories
  and 541 to 1023 at 30 000, 827 to 852 and 2827 to 2852 when paced; 9-wide 6 at once at 10 000 and 15 255 to 17 544 at
  30 000. So these runs show that the watcher stays cheap and that the next change arrives; they do not show what the
  app is told about the delete itself. That is the plan's walk row with the 10 000-directory tree, in the app.
- **The program's waits did not run into their caps** (60 s for the set-up wait of the second round, 10 minutes a batch
  in either): no delete took 10 minutes, and the second round's 18 runs other than the control took about 3 minutes
  together. The program does not report the waits themselves.
- **For the app** the set-up that counts is 9-app. 9-wide is there to compare the removal under 8.2.0's load; nothing in
  the port turns it on.
- **What the runs do not cover:** one VM and one kernel; tmpfs, not ext4; no app around the watcher; a root that holds
  only the tree, so fewer watched paths than a repository with its `.git` and sources beside it; three runs per cell,
  and one per size for the control in each round; Linux only (the plan's walks cover Windows and macOS).

## Where the runs differ from the plan's step 1 as the owner approved it

The plan's step 1 was edited after the runs to say what was run. As reviewed and approved it read differently in three
places:

- **One `src/main.rs` for the four projects,** the constructor call chosen by the cargo features `v9` and `wide`, where
  the plan said the same file except the constructor call.
- **Paced by the watcher thread's idleness,** 25 packages a batch, where the plan said a pause after every 50 and a
  longer pause on a repeat. A fixed pause cannot keep 8.2.2, the control, from overflowing: it needs about 4 ms per
  directory at 30 000.
- **Two rounds of Set P,** and in the second the rule for a counting paced run is "no rescan event during the delete",
  where the plan and the first request said "no rescan event". The set-up rescan of 8.2.0 and 8.2.2 at 30 000
  directories happens before the delete starts and before the CPU count starts.

These three were chosen while the measurement ran, not by the owner, and were reported to the owner with the result.
They change how the runs were made, not the pass mark.

## Not run

- Nothing the two requests asked for was skipped. No run was repeated for an error.
- No run with `fs.inotify.max_queued_events` raised (it needs `sudo`; the paced runs stand in for it).

## Clean up

The scratch directory, with the four projects, their `target` directories, `mktree.py` and every tree, deleted after
each round; `max_queued_events` still 16384; no `notify-bench` process left; the VM's checkout untouched. The VM session
keeps its raw run logs in its own scratch folder.

## The program

`Cargo.toml` of the 8.2.0 project. The 8.2.2 project has `notify = "=8.2.2"`. The 9-app project has `default = ["v9"]`,
`notify = "=9.0.0"` and `notify-debouncer-full = "=0.8.0"`; the 9-wide project is the 9-app one with
`default = ["v9", "wide"]`.

```toml
[package]
name = "notify-bench"
version = "0.0.0"
edition = "2021"
publish = false

[features]
v9 = []
wide = []
default = []

[dependencies]
notify = "=8.2.0"
notify-debouncer-full = "0.7"
log = "0.4"
```

`src/main.rs` of the second round (sha256 `1d190b6fb5ca65674af4e107d39d20be00742f034d9e4d6d49581568929afeb0`). The first
round's (sha256 `f97caecc1fbbc208d3584a504956eed92072a88cb7ac492e9f87a6667fce2d8b`) is this file without the block that
follows `let watch_ms` up to `let cpu_before`, and without `rescans_setup` and `events_setup` in the output. Usage:
`notify-bench <root> top <label> at-once` or `notify-bench <root> top <label> paced 25`.

```rust
// Measures how far a recursive notify watch falls behind a mass delete.
// usage: notify-bench <root> <top-dir-name> <label> <at-once|paced> [batch]
//   <root> holds only <top-dir-name>, the tree to delete. Prints one JSON line.
//   at-once: `rm -rf` of the tree (November's run).
//   paced:   the tree's package directories are deleted <batch> at a time, and the next
//            batch waits until the watcher thread has gone idle, so the kernel's queue
//            never overflows.
// The same file builds against notify 8.2.x + debouncer 0.7 (no feature), and against
// notify 9 + debouncer 0.8 with the feature "v9"; "wide" adds 8.2.0's event set.
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{new_debouncer_opt, DebounceEventHandler, DebounceEventResult, Debouncer, NoCache};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const DEBOUNCE: Duration = Duration::from_millis(250); // the app's, crates/git-core/src/watch.rs
const LIMIT: Duration = Duration::from_secs(300);
const STILL: Duration = Duration::from_secs(5);

static LOGS: OnceLock<Mutex<BTreeMap<String, u64>>> = OnceLock::new();
static EVENTS: AtomicU64 = AtomicU64::new(0);
static RESCANS: AtomicU64 = AtomicU64::new(0);
static ERR_BATCHES: AtomicU64 = AtomicU64::new(0);
static T0: OnceLock<Instant> = OnceLock::new();
// Milliseconds since T0 at which the first probe batch arrived, plus one (0 = not yet).
static PROBE_AT: AtomicU64 = AtomicU64::new(0);

struct Counter;
impl log::Log for Counter {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        let text = r.args().to_string();
        let head: String = text.chars().take(44).collect();
        let key = format!("{} {}", r.level(), head);
        *LOGS.get().unwrap().lock().unwrap().entry(key).or_insert(0) += 1;
    }
    fn flush(&self) {}
}

fn ms_since_t0() -> u64 {
    T0.get().unwrap().elapsed().as_millis() as u64
}

/// On-CPU nanoseconds of the thread whose name starts with `prefix` (Linux cuts names to 15 bytes).
fn thread_cpu_ns(prefix: &str) -> Option<u64> {
    for entry in std::fs::read_dir("/proc/self/task").ok()? {
        let dir = entry.ok()?.path();
        let comm = std::fs::read_to_string(dir.join("comm")).unwrap_or_default();
        if comm.trim().starts_with(prefix) {
            let stat = std::fs::read_to_string(dir.join("schedstat")).ok()?;
            return stat.split_whitespace().next()?.parse().ok();
        }
    }
    None
}
const WATCHER: &str = "notify-rs inoti";
const DEBOUNCER: &str = "notify-rs debou";

/// Waits until the watcher thread's CPU time has grown by less than `slack_ns` over `window`;
/// gives up after `cap`. Returns the milliseconds waited.
fn wait_idle(window: Duration, slack_ns: u64, cap: Duration) -> u128 {
    let t = Instant::now();
    let step = (window / 5).max(Duration::from_millis(5));
    let mut mark = (Instant::now(), thread_cpu_ns(WATCHER));
    while t.elapsed() < cap {
        std::thread::sleep(step);
        let now = thread_cpu_ns(WATCHER);
        let grew = match (mark.1, now) {
            (Some(a), Some(b)) => b.saturating_sub(a) >= slack_ns,
            _ => false,
        };
        if grew {
            mark = (Instant::now(), now);
        } else if mark.0.elapsed() >= window {
            break;
        }
    }
    t.elapsed().as_millis()
}

fn sysctl(name: &str) -> String {
    std::fs::read_to_string(format!("/proc/sys/fs/inotify/{name}"))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "?".into())
}

#[cfg(not(feature = "v9"))]
fn make<F: DebounceEventHandler>(handler: F) -> Debouncer<RecommendedWatcher, NoCache> {
    new_debouncer_opt::<_, RecommendedWatcher, NoCache>(DEBOUNCE, None, handler, NoCache::new(), notify::Config::default())
        .expect("debouncer")
}
#[cfg(all(feature = "v9", not(feature = "wide")))]
fn make<F: DebounceEventHandler>(handler: F) -> Debouncer<RecommendedWatcher, NoCache> {
    let config = notify_debouncer_full::Config::default().with_timeout(DEBOUNCE);
    new_debouncer_opt::<_, RecommendedWatcher, NoCache>(config, handler, NoCache::new()).expect("debouncer")
}
#[cfg(all(feature = "v9", feature = "wide"))]
fn make<F: DebounceEventHandler>(handler: F) -> Debouncer<RecommendedWatcher, NoCache> {
    let config = notify_debouncer_full::Config::default()
        .with_timeout(DEBOUNCE)
        .with_notify_config(notify::Config::default());
    new_debouncer_opt::<_, RecommendedWatcher, NoCache>(config, handler, NoCache::new()).expect("debouncer")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(&args[1]);
    let top = root.join(&args[2]);
    let label = args.get(3).cloned().unwrap_or_default();
    let mode = args.get(4).cloned().unwrap_or_else(|| "at-once".into());
    let batch: usize = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(25);

    LOGS.set(Mutex::new(BTreeMap::new())).ok();
    log::set_logger(&Counter).unwrap();
    log::set_max_level(log::LevelFilter::Info);
    T0.set(Instant::now()).ok();

    let handler = move |result: DebounceEventResult| match result {
        Ok(events) => {
            EVENTS.fetch_add(events.len() as u64, Ordering::Relaxed);
            for ev in &events {
                if ev.need_rescan() {
                    RESCANS.fetch_add(1, Ordering::Relaxed);
                }
                let probe = ev.paths.iter().any(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("probe-"))
                });
                if probe {
                    let _ = PROBE_AT.compare_exchange(0, ms_since_t0() + 1, Ordering::SeqCst, Ordering::SeqCst);
                }
            }
        }
        Err(_) => {
            ERR_BATCHES.fetch_add(1, Ordering::Relaxed);
        }
    };

    let mut debouncer = make(handler);
    let w0 = Instant::now();
    debouncer.watch(&root, RecursiveMode::Recursive).expect("watch");
    let watch_ms = w0.elapsed().as_millis();
    // Paced runs first let the watch's own set-up events drain (8.2.x queues an open event for
    // every directory it walks, which can overflow the kernel's queue before the delete starts),
    // so that the rescans and the CPU time counted from here on belong to the delete.
    let (mut rescans_setup, mut events_setup) = (0u64, 0u64);
    if mode == "paced" {
        wait_idle(Duration::from_millis(300), 200_000, Duration::from_secs(60));
        std::thread::sleep(DEBOUNCE * 4);
        rescans_setup = RESCANS.load(Ordering::Relaxed);
        events_setup = EVENTS.load(Ordering::Relaxed);
    }
    let cpu_before = thread_cpu_ns(WATCHER);
    let deb_before = thread_cpu_ns(DEBOUNCER);

    let r0 = Instant::now();
    let mut batches = 0u64;
    let rm_ok = if mode == "paced" {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(&top)
            .expect("read top")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        dirs.sort();
        let mut ok = true;
        for chunk in dirs.chunks(batch) {
            for d in chunk {
                ok &= std::fs::remove_dir_all(d).is_ok();
            }
            batches += 1;
            // The next batch waits for the watcher: idle for 30 ms, at most 10 minutes.
            wait_idle(Duration::from_millis(30), 200_000, Duration::from_secs(600));
        }
        ok & std::fs::remove_dir_all(&top).is_ok()
    } else {
        std::process::Command::new("rm").arg("-rf").arg(&top).status().expect("rm").success()
    };
    let rm_ms = r0.elapsed().as_millis();
    let rm_done = ms_since_t0();

    // One new probe file a second, in the root itself, until a batch names one.
    let mut probes = 0u64;
    let p0 = Instant::now();
    while PROBE_AT.load(Ordering::SeqCst) == 0 && p0.elapsed() < LIMIT {
        let _ = std::fs::write(root.join(format!("probe-{probes}")), b"x");
        probes += 1;
        let tick = Instant::now();
        while tick.elapsed() < Duration::from_secs(1) && PROBE_AT.load(Ordering::SeqCst) == 0 {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    let at = PROBE_AT.load(Ordering::SeqCst);
    let cpu_at_probe = thread_cpu_ns(WATCHER);
    // Until the watcher thread's CPU time has not grown (by 1 ms) for 5 s.
    let settle_ms = wait_idle(STILL, 1_000_000, LIMIT);
    let cpu_still = thread_cpu_ns(WATCHER);
    let deb_still = thread_cpu_ns(DEBOUNCER);

    let logs = LOGS.get().unwrap().lock().unwrap();
    let logs_json: Vec<String> = logs.iter().map(|(k, v)| format!("{:?}:{}", k, v)).collect();
    let delta = |a: Option<u64>, b: Option<u64>| match (a, b) {
        (Some(a), Some(b)) => (b.saturating_sub(a) / 1_000_000).to_string(),
        _ => "null".into(),
    };
    println!(
        "{{\"label\":{:?},\"mode\":{:?},\"batch\":{},\"batches\":{},\"rm_ok\":{},\"watch_ms\":{},\"rm_ms\":{},\
\"probe_latency_ms\":{},\"probes_written\":{},\"cpu_ms_to_probe\":{},\"cpu_ms_still\":{},\"debouncer_cpu_ms_still\":{},\
\"settle_ms\":{},\"events\":{},\"rescans\":{},\"rescans_setup\":{},\"events_setup\":{},\"err_batches\":{},\"max_queued_events\":{:?},\"max_user_watches\":{:?},\
\"logs\":{{{}}}}}",
        label,
        mode,
        batch,
        batches,
        rm_ok,
        watch_ms,
        rm_ms,
        if at == 0 { "\">300000\"".to_string() } else { (at - 1).saturating_sub(rm_done).to_string() },
        probes,
        delta(cpu_before, cpu_at_probe),
        delta(cpu_before, cpu_still),
        delta(deb_before, deb_still),
        settle_ms,
        EVENTS.load(Ordering::Relaxed),
        RESCANS.load(Ordering::Relaxed),
        rescans_setup,
        events_setup,
        ERR_BATCHES.load(Ordering::Relaxed),
        sysctl("max_queued_events"),
        sysctl("max_user_watches"),
        logs_json.join(","),
    );
}
```
