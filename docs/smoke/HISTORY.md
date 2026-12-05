# History of the smoke docs

## From `smoke-cdp.md`, moved 2026-12-05

The opening sentence:

> How the 2026-09-05/06 walks of `smoke-test.md` and `smoke-test-post-v1.md` were driven from a script instead of by
> hand.

*Driving it without Playwright*, the first sentence:

> `docs/smoke/cdp.mjs` is a dependency-free CDP driver, used for the 2026-09-15 pane-resize and toast/toolbar walks.

Before `--clickat`, `--dragto` and `--dragpath`:

> Three more gestures, added for the 2026-09-16 walk:

Before `--tag` and `--shot`:

> Two more steps, added for the 2026-10-01 BK re-walk (`docs/archive/walks/2026-10-01-group-bk-walk.md`):

Before `--dragtest`, `--edgegrab`, `--wheel`, `--sclick`, `--fling` and `CDP_EXACT`:

> Five more steps and one more way to pick a window, added for the 2026-11-11 and 2026-11-13 dependency walks
> (`docs/archive/walks/2026-11-11-deps-41-42-walk.md`, `docs/archive/walks/2026-11-13-deps-npm-walk.md`):

Before `--hover`:

> One more step, added 2026-11-30 for a reproduction that needs the pointer resting on a list:

*A local build, isolated from the installed app*, after the launch commands:

> Group AU was walked this way on 2026-09-14 against a local `tauri build --no-bundle` while 0.10.1 stayed installed.

The same section, the end of the store-folder paragraph:

> Group AZ was walked that way on 2026-09-19.

*Pulling the network for the app alone*:

> That is how group AC's failed-check and failed-install boxes were walked on 2026-09-24, with no admin rights and no
> firewall rule.

*Inside Windows Sandbox (a clean machine)*, the first sentence:

> Group BF was walked this way on 2026-09-24.

The last paragraph, its second sentence:

> The Linux-only steps before that were walked by hand on a WebKitGTK build under WSLg — see the "Not walked" section of
> `docs/archive/walks/2026-09-05-full-rewalk.md`.

## From `smoke-linux.md`, moved 2026-12-05

The end of the opening paragraph:

> Adapted from the sibling app's drive-app skill.

The second paragraph:

> Proven 2026-09-26 on Ubuntu (GNOME, Wayland host) against 0.10.12. The run opened `work` through the folder picker,
> right-clicked a grid row, double-clicked the working-tree row, staged a hunk, answered a Discard hunk box both ways,
> wrote the signing config and quit through the app.

*Prerequisites*, after the install commands:

> The 26.04 name is the one this doc was first written with, on that host; the 24.04 name is from the WSL re-walk
> (`docs/archive/walks/2026-09-27-pr18-linux-rewalk.md`).

Before *A window manager: openbox*:

> The group AZ walk's findings (`docs/archive/walks/2026-09-26-group-az-linux-walk.md`) are the app's own, not the
> harness's: both were reproduced without WebDriver. The second one, the restore hang, was ruled the harness's on
> 2026-10-06 (above).

## From `smoke-test.md`, moved 2026-12-05

The opening paragraph, its second sentence:

> Accepted on Windows 2026-09-01, walked end to end since.

The paragraph on the ticks, as it stood:

> **The ticks are the record.** A ticked step was walked and passed in the last walk of it (the 2026-09-01 hand walk,
> the 2026-09-05 CDP re-walks, the WSLg walk for the Linux-only steps). An unticked step was never walked here (native
> pickers, an editor, another machine, a large repo) or its code changed after its last walk and it needs a retest — the
> dated `docs/archive/walks/2026-09-05-*` files say which. Untick a step when a change touches what it checks; tick it
> again after the walk.

## From `smoke-test-post-v1.md`, moved 2026-12-05

The opening paragraph, in its sentence on the ticks:

> The ticks are the record, as in the main doc: ticked = walked and passed in its last walk (the 2026-09-05 CDP walks;
> G2 under WSLg)
