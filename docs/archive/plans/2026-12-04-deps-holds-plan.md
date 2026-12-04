# Plan: Dependabot #49 and #53 — hold Tauri at 2.12 and `notify` below 9; record #51 and #52

_Drafted 2026-12-04 against `origin/main` `c212395f` (local `main` four docs commits ahead, three once squashed).
Status: **done on 2026-12-04. Executed on the owner's go; change review closed (six passes, the last with no findings);
the owner ruled on the triage (three items fixed, five accepted); squashed to six commits and pushed on the owner's word
(`0be786e6`). What Dependabot opened afterwards is in `docs/plans/open-items.md` §BA.**_

## Why

- Two Dependabot pull requests are open and red, and neither can merge as it stands.
  - **#49, the cargo group** (head `5885c583`, opened 2026-11-26): it moves `notify` 8.2.0 → 9.0.0 and
    `notify-debouncer-full` 0.7 → 0.8, and rewrites the hold's pin in `crates/git-core/Cargo.toml`.
    `crates/git-core/src/watch.rs:220` does not compile against them (its CI, three OS: `E0277` and `E0061`). The rest
    of it: `tauri` 2.12.5 → 2.12.7, `tauri-build` 2.7.4 → 2.7.6, `tauri-plugin-opener` 2.7.2 → 2.7.3,
    `tauri-plugin-store` 2.5.0 → 2.5.1.
  - **#53, the npm group** (head `7c375fc0`, opened 2026-12-03, 14 updates): it moves `@tauri-apps/api` and
    `@tauri-apps/cli` 2.12.4 → 2.13.0 while the Rust `tauri` is 2.12.5. Its CI is red on Ubuntu, at the CLI pin check
    (`checks.yml:42-50`). Behind that: the Tauri CLI refuses a build whose crate and npm package differ in major or
    minor version, for `tauri` against `@tauri-apps/api` and for each plugin against its package (read in `tauri-cli`
    2.13.0, `crates/tauri-cli/src/info/plugins.rs` `mismatched()` and `build.rs:157-159`; not run).
- The owner ruled on 2026-12-04 that neither `notify` 9 nor Tauri 2.13 goes into this pass (D1, D2). Each gets its own
  plan.
- So Dependabot has to stop offering them. It then rebuilds the two groups with what can merge, and that is the next
  plan's input.
- #51 and #52 merged on 2026-12-04 and a Release dry run passed after them; none of it is recorded yet.

## What was read

All of it on 2026-12-04. Read from source, changelogs and registries; nothing was built or run unless a line says so.

**`notify` 9.0.0** (2026-11-21, after nine release candidates; tag `notify-9.0.0`):

- The changelog: "stop scanning every watch when a watched path is removed, renamed, or unwatched; the cost now depends
  on the size of its subtree" (#1094). In `notify/src/inotify.rs` the watched paths are also kept in an ordered set "so
  that removing a directory finds the watches below it without scanning every watch" (`:110-113`), and `remove_watch`
  takes its subtree from that set (`:1400-1427`).
- The message that 8.2.2 logged at Info, about 2 800 times per mass delete, is logged at trace level when the kernel had
  already removed the watch (`:1573-1581`).
- So the hold's reason reads as fixed. **Not measured.** §AV's row asks for a measurement before a version is taken.
- It needs `notify-debouncer-full` 0.8, whose `new_debouncer_opt` takes a `Config`, the handler and the cache (the
  upgrade guide, `docs/UPGRADING_V8_TO_V9.md`). That is #49's compile error. The full extent of the port is unknown
  until it builds.
- Behaviour changes that reach the app, from the upgrade guide: event paths keep the form of the watched path, and
  `watch.rs` classifies events by path; a file created and removed inside the debounce window now reports a removal; the
  macOS FSEvents backend changes; the minimum Rust is 1.91.
- The changelog lists a Windows fix for races at watch shutdown (#958). Whether it is the stop race that 8.2.2 fixed and
  the hold keeps is not checked.

**Tauri 2.13.0** (2026-11-28):

- `cargo update --dry-run` over the Tauri crates, run here on `main`: **82 packages move.** Among them `tauri` 2.13.0,
  `tauri-build` 2.8.0, `wry` 0.57.0 → 0.58.2, `tao` 0.37.1 → 0.38.0, `muda` 0.20.0 → 0.22.1, `webkit2gtk` 2.0.2 → 3.1.0,
  `gtk` 0.18.2 → 0.19.0, `tauri-plugin-dialog` 2.8.4 → 2.9.0 and `tauri-plugin-fs` 2.7.1 → 2.8.0. `tauri` cannot move
  alone: `tauri-plugin` 2.7.1 holds `tauri-utils` at 2.10.x (the same command with `--precise 2.13.0` fails on it).
- `tauri-plugin-dialog` 2.9.0 needs `tauri` ^2.13 (crates.io), and its npm package then has to be 2.9.0 too. #53 does
  not carry that.
- `tauri-cli` 2.13.0 locks `tauri-bundler` 2.11.0 and `tauri-macos-sign` 2.5.0 (its `Cargo.lock`). In bundler 2.11.0, on
  Linux:
  - **The tool cache has new folders.** linuxdeploy is looked up in `linuxdeploy-07333c6-x86_64/` and the AppImage
    plugin in `linuxdeploy-plugin-appimage-x86_64/` (`appimage/linuxdeploy.rs:246-281`). `release.yml`'s "Pin the
    AppImage tools" (`:237-254`) seeds both directly in the cache folder, which is where 2.10.4 looks (dry run
    47272588955 passed). With 2.11.0 the bundler would not find them and would download.
  - **The `.deb` and the `.rpm` gain a file.** Both now download a GStreamer plugin, `libgsttauriasset.so`, at bundle
    time and put it in the package (`debian.rs:89`, `rpm.rs:237`; the download is checked against a hash in the
    bundler's source, `gst_plugin.rs`). Neither call sits behind a setting. The AppImage takes it only with
    `bundleMediaFramework`, which is off here.
  - `release.yml:323` fails the Linux leg on any `Downloading` line in the bundle log. So both points above stop a
    release until the pin step is rewritten.
  - The app does not use that plugin: the runtime points GStreamer at it only under the `protocol-asset` Cargo feature
    (`crates/tauri/src/app.rs`, from `:2594`), and `src-tauri/Cargo.toml` enables no Tauri feature. Shipping an unused
    third-party library in two packages would be a ruling of its own.
  - A new `pacman` target is part of `targets: all`. Not on our path: `release.yml:117` builds `deb,rpm,appimage`.
- From `tauri` 2.13.0's changelog, what can reach this app (`src-tauri/src` uses no `gtk`, `webkit2gtk`, menu or tray
  API; searched): on macOS and Linux the page loads at `tauri://localhost/` where it was `tauri://localhost` (#16638),
  and whether anything stored per page address is affected is not checked; `gtk` 0.19 and `webkit2gtk` 3; the minimum
  Rust is 1.92, and 1.94 for `dialog` 2.9.0 (CI uses `stable`; this machine has 1.99.0).
- **Not read:** the changelogs of `wry` 0.58, `tao` 0.38 and `muda` 0.22; the NSIS template's changes;
  `tauri-macos-sign` 2.5.0. They belong to the Tauri 2.13 plan.

**Dependabot's `ignore`** (GitHub's options reference, and `dependabot-core`'s
`common/lib/dependabot/config/ignore_condition.rb` and `version.rb`):

- `dependency-name` takes `*` for zero or more characters. One entry may carry both `versions` and `update-types`.
- `version-update:semver-minor` ignores, counted from the version in the lock, everything from the next minor up to the
  next major: from 2.12.x, 2.13 and later 2.x; from 0.7.x, 0.8 and later 0.x. `version-update:semver-major` ignores
  everything from the next major: from 8.2.0, 9 and later.
- **A security update skips `update-types`:** for it, only an entry's `versions` count (`ignored_versions` returns
  `versions` alone when `security_updates_only`). So a hold by update type does not hold back a security fix; a hold by
  listed versions does. Read, not tested.

**Around it:**

- npm has `@tauri-apps/cli` 2.12.6 and `@tauri-apps/api` 2.12.5. So the rebuilt npm group will probably move the CLI
  within 2.12, and the pin check then asks for `release.yml`'s `tauri-cli` pin to move with it. That is the next plan's
  matter, and it brings a Release dry run with it.
- A push that changes `dependabot.yml` starts Dependabot's runs at once (it did after #38's merge, `open-items-done.md`
  §AV). Its weekly run is on Thursdays, going by #49 (2026-11-26) and #53 (2026-12-03).
- **What watches a held version for vulnerabilities:** Dependabot alerts, which come from the lock files whatever
  `ignore` says (GitHub's documented behaviour, not tested), and security updates, which are enabled on the repository
  (the API, 2026-12-04). 0 alerts are open. The release skill lists the open alerts and Dependabot PRs before every
  release (`.claude/skills/release/SKILL.md:82-88`). CI runs no audit of its own.
- **What watches a hold for going stale:** nothing. No trigger in the two rows has a date, the release skill does not
  read the `ignore` entries, and a hold by update type (D4) means no pull request tells of a new version. D8 closes
  that.

## Decisions

Ruled by the owner on 2026-12-04:

- **D1. `notify`: the hold stays for now, and is lifted afterwards in its own plan.** The option as ruled, in full:
  "keep now, lift next. Widen the ignore; do #53 with tauri 2.13.0 first; then a separate plan measures and takes notify
  9." D2 and D5 came after it and changed what goes before that plan. Not taken: lifting it in one plan with #53;
  keeping it with no follow-up.
- **D2. Tauri: held at 2.12 for this pass; 2.13 gets its own plan.** Not taken: 2.13 in one plan with #53; leaving both
  pull requests open until a 2.13.x.
- **D3. #51 (`cookie` 0.18.3) ships without a walk.** Reasoned, not run: its advisory needs private cookies, which the
  app does not use.
- **D4. Both holds are written by update type, not as a list of versions: (a).**
  - **(a) By update type.** The text is in step 2. One edit holds every Tauri minor and the `notify` major until the
    lifting plan removes the entry, and a security update still comes through. Cost: no pull request tells of 2.13.1 or
    of 2.14, and a Tauri plugin's minor release waits even if it would work with 2.12. Nothing needs the telling: the
    two lifting plans are the next work, and each has a row with a trigger.
  - Not taken: **(b) by listed versions,** as the `notify` entry does for 8.2.1 and 8.2.2. Each new version still shows
    up in a pull request. Cost: each one breaks its group again until one more edit, for six or more package names on
    the Tauri side, and a listed version is held back from a security update too.
- **D5. The order of what follows this plan: the pass over the rebuilt groups, then the `notify` 9 plan, then the Tauri
  2.13 plan.** Asked after review pass 4, because D1's option had put the Tauri work first and D2 then moved Tauri 2.13
  out of the pass. `notify` 9 first: it is the smaller job, and Tauri 2.13.0, six days old, gets time for a patch
  release. Not taken: Tauri 2.13 first; deciding after the pass.
- **D8. Two watches on the holds, so that neither goes stale unseen** (asked by the owner after review pass 5, and ruled
  then): the release skill reads every `ignore` entry against its row's trigger before a release, and each of the two
  rows gets a dated trigger, 2027-01-15, for the case that its lifting plan has not started. The first catches a stale
  hold when a release is cut. The second is for when no release is, and a date in a row is only a record: nothing reads
  the row on that day (review pass 6). Its reader is a note in the assistant's project memory, which every session on
  this repository loads; it names the two rows and the date, and a session opened on or after 2027-01-15 raises them
  with the owner. Its limit: it fires only when a session is opened here. Not taken: one of the two alone; neither.

Taken as obvious, for the owner to overturn:

- **D6. No walk and no Release dry run for this plan.** It changes `.github/dependabot.yml` and docs; nothing that
  builds or ships changes.
- **D7. The hold commit is `build(deps):`,** as the last hold commit has it (`d79d458e`, "build(deps): hold notify at
  8.2.0 over 8.2.2 too"). Review pass 1 raised that `dependabot.yml`'s comment keeps the `deps` scope for the bot's
  bumps; `build:` or `ci:` would be the other choice.

## Steps

CLAUDE.md's workflow applies: execution starts only on the owner's go, after the review loop, and the push is asked for
at that moment.

1. **Head check.** #49 is open at `5885c583` and #53 at `7c375fc0`. For the record only: nothing merges in this plan. If
   either has changed, the change is read and reported before step 2.
2. **The holds,** in `.github/dependabot.yml`. The cargo block's `ignore` becomes:

   ```yaml
       ignore:
         # notify 8.2.1 and 8.2.2 scan every watched path per deleted directory on
         # Linux (docs/archive/plans/2026-10-30-deps-36-37-38-plan.md, D10;
         # docs/archive/plans/2026-11-11-notify-8.2.2-plan.md); held at 8.2.0
         # until a release skips the scan or the scan is measured to be cheap.
         # 9.0.0 reads as skipping it, but watch.rs needs a port and the scan a
         # measurement: its own plan lifts the hold (open-items.md, section AV).
         # Until then the major is held too, and notify-debouncer-full 0.8 with
         # it, which needs notify 9.
         - dependency-name: notify
           versions: ["= 8.2.1", "= 8.2.2"]
           update-types: ["version-update:semver-major"]
         - dependency-name: notify-debouncer-full
           update-types: ["version-update:semver-minor"]
         # Tauri 2.13 waits for its own plan (open-items.md, section BA): it moves
         # the Linux WebKit and GTK bindings a major version, and release.yml's
         # AppImage tool pins and its no-download check need work first. Every
         # Tauri crate's minor updates wait with it; patches and security updates
         # still come.
         - dependency-name: "tauri*"
           update-types: ["version-update:semver-minor"]
   ```

   and the npm block gains, after its `groups`:

   ```yaml
       # Tauri 2.13 waits, as on the cargo side (open-items.md, section BA): the
       # Tauri CLI refuses a build whose npm packages and crates differ in minor
       # version.
       ignore:
         - dependency-name: "@tauri-apps/*"
           update-types: ["version-update:semver-minor"]
   ```

   - Verify: `python -c` with `yaml` (6.0.3 is installed) parses the file and prints the four entries with their fields;
     `git diff` shows only those two places changed.
   - **The watch (D8),** in `.claude/skills/release/SKILL.md`, step 1, between the gates' block (`:74-80`) and "Then the
     open Dependabot alerts and PRs" (`:82`), this text is added, so that "Before merging one" (`:90`) still follows the
     list of PRs it speaks of:

   ```markdown
      Then the holds. Every `ignore` entry in `.github/dependabot.yml` keeps a version back, and has a
      row in `docs/plans/open-items.md` that names its reopen trigger. Read each row's trigger against
      today: a trigger that has fired, or a date that has passed, goes to the owner before tagging.

      ~~~sh
      grep -n -A2 'dependency-name' "<repo>/.github/dependabot.yml"
      ~~~
   ```

     In the skill the inner block is fenced with three backticks, as its other blocks are; it shows with tildes here
     only because it sits inside a fence.
3. **The records.**
   - `docs/plans/open-items.md`, §AV, the row "`notify` is held at 8.2.0":
     - a bullet for 9.0.0 as read above, and D1's ruling;
     - **"Held in three places" becomes five:** the manifest pin `notify = "=8.2.0"` and the requirement
       `notify-debouncer-full = "0.7"` beside it (`crates/git-core/Cargo.toml:22-23`), the two `ignore` entries of step
       2, and `Cargo.lock`;
     - the bullet on the `ignore` entry says what it now holds: 8.2.1 and 8.2.2 by name, and every 9.x by update type,
       so a pull request still tells of a later 8.2.x and no longer of a 9.x;
     - the "Upstream" bullet keeps its text and gains a dated note: what it says of the 9.0 line (still making the pass,
       release candidates only) is superseded by the 9.0.0 bullet. The parked report is not touched;
     - **the reopen triggers are rewritten.** Fired, and struck with the date: "`notify` 9.0 stable" and "a Dependabot
       PR moving `notify` past 8.2.0" (#49). The first trigger, "a `notify` release whose removal of a watched directory
       no longer walks every watched path", stays with a note: 9.0.0 reads as that release, unmeasured, and the lifting
       plan's measurement settles it. What else stays: the lifting plan itself (D1), which comes after the pass over the
       rebuilt groups and before the Tauri 2.13 plan (D5); a Dependabot PR with a later 8.2.x (read its `inotify.rs`
       removal path, and add the version to `versions` if the pass is still there); the Windows race seen; and a new
       one, 2027-01-15, if the lifting plan has not started by then (D8). The last sentence becomes: lifting the hold is
       its own plan, measures first, and removes both `ignore` entries, the pin and the lock's hold together, with the
       port of `watch.rs`.
   - `docs/plans/open-items.md`, a new §BA "Added 2026-12-04 — Dependabot #49 and #53", after §AY and before "Order"
     (§AZ has only closed rows, so it is in the done file alone, and the header's list of letters stays as it is), two
     rows:
     - **Tauri is held at 2.12** (D2): what 2.13 needs, from "What was read"; where the hold is written (the two
       wildcard `ignore` entries); reopen: its own plan, after the pass over the rebuilt groups (after the `notify` 9
       plan, D5), or a security update that needs 2.13, or 2027-01-15 if that plan has not started by then (D8). Lifting
       it removes both entries.
     - **The rebuilt cargo and npm groups: to do**, their own plan, once Dependabot has rebuilt them; the CLI pin and
       its dry run as noted above.
   - The date's reader (D8): a note in the assistant's project memory, outside the repository, naming §AV's `notify`
     row, §BA's Tauri row and 2027-01-15. Written when the rows are.
   - `docs/plans/open-items-done.md`, a new §BA "Added 2026-12-04 — Dependabot #51 and #52, closed":
     - #51 merged as `31fae1dd`: `Cargo.lock` only, `cookie` 0.18.2 → 0.18.3 from crates.io, and `syn` 2.0.119 for
       `cssparser-macros`; it closed alert 11 (GHSA-8wcq-xq25-7fhm), which left no open alert; D3.
     - #52 merged as `c212395f`: `softprops/action-gh-release` 3.0.4 → 3.0.5, the pin `88b78393` on upstream's default
       branch at tag `v3.0.5`.
     - `main`'s CI on `c212395f`: run 47270005352, success on three OS.
     - The Release dry run after #52: run 47272588955, success; the `signing` gate approved through the API on the
       owner's word; the publish job ran the new pin; no draft release and no `dry-run-…` tag left.
4. **Commit, locally.** This plan first, when its review loop ends: `docs: the plan for the Dependabot holds`. Then
   three commits:
   - `build(deps): hold Tauri at 2.12 and notify below 9 in Dependabot`, the type and scope of the last hold commit
     (`d79d458e`, "build(deps): hold notify at 8.2.0 over 8.2.2 too");
   - `docs: the release skill reads Dependabot's holds before a release`;
   - `docs: #51 and #52 are recorded; the Tauri hold has its row`, with a body line for each of its three topics:

   ```text
   The notify row says what 9.0.0 changes and what holds it now.

   Tauri 2.13 is held for its own plan; the rebuilt groups are to do.

   #51, #52 and the dry run after them are in the done file.
   ```

5. **Change review loop** over step 4's diff, until a pass finds nothing. A finding that needs a decision goes to the
   owner at once. Every skipped finding and every limit proposed for acceptance is collected.
6. **Triage** of that list with the owner, one item at a time: fix it (back to step 5), defer it, or accept it
   (CLAUDE.md step 6).
7. **Package.** No squash: the plan, the hold, the skill's check and the records are four separate pieces of work, and
   the four docs commits before them were packaged when they were made.
8. **Push, on the owner's go at that moment.** `main` then carries the four docs commits of 2026-12-03 and 2026-12-04
   (each with a closed review loop), this plan and step 4's three commits.
   - **The push starts CI:** `ci.yml` skips a push only when it touches nothing but `docs/**` and `**/*.md`, and
     `.github/dependabot.yml` is neither. No code changes, so the run should match run 47270005352 on `c212395f`. A red
     leg goes to the owner; no test is re-run silently.
9. **After the push.** Expected within the hour: Dependabot closes or rewrites #49 and #53, and the groups come back
   without `notify` 9, `notify-debouncer-full` 0.8 or any Tauri 2.13 package.
   - Whatever opens is read, not merged. It is the next plan's input.
   - If neither pull request has moved after an hour, that goes to the owner, with the options: wait for Thursday's run,
     or comment `@dependabot recreate` on them (a public comment, so asked first).
   - A pull request that still carries a held package means an entry does not work as read. It goes to the owner; no
     entry is changed without a ruling.
10. **Close out.** The outcome of step 9 goes into §BA's rows, and this plan moves to `docs/archive/plans/`. That commit
    waits for the next push.

## Not in this plan

- The pass over the rebuilt groups: its own plan, written when they exist, because their versions may be newer than
  #49's and #53's.
- Lifting the `notify` hold (D1), and Tauri 2.13 (D2): one plan each.
- A release.

## Review record

- **Pass 1, 2026-12-04** (a reviewer agent, against the repository; it could not check the upstream claims): 6 findings:
  5 taken, 1 kept as it is (the scope, now D7).
  - The §AV row's reopen triggers and its "held in three places" would have gone stale, and the plan did not say how
    they are rewritten: step 3 now does.
  - The hold commit's `build(deps)` scope, which `dependabot.yml`'s comment keeps for bot bumps. Kept, as the last hold
    commit `d79d458e` has it: D7. The plan's own commit had no message: given.
  - No triage step and no package step: steps 6 and 7.
  - The push starts CI, which the plan did not say: step 8.
  - Where §BA goes in `open-items.md`: step 3.
  - "breaks two release steps" in the YAML comment could be read two ways: reworded.
  - Left as it is, for the owner: the comment at `crates/git-core/Cargo.toml:19-21` names "the ignore entry" and not the
    second one; it is not wrong, and the lifting plan edits it.
  - Checked and found right: the cited line numbers, the lock's versions, the YAML's indentation, and what the two
    wildcards match (nine direct crates and five npm packages, all Tauri's; none escapes).
- **Pass 2, 2026-12-04** (the same reviewer, the whole file again): 6 findings, all taken; pass 1's six confirmed
  resolved.
  - The records commit has three topics and had no body: its body lines are in step 4, and step 7 no longer says "one
    topic each".
  - The row's first trigger (a release without the pass) was left unaddressed, though 9.0.0 reads as meeting it: step 3
    keeps it with a note, for the lifting plan's measurement to settle.
  - "6 findings, all taken" overstated pass 1: corrected, and the scope ruling is now D7 under "Taken as obvious".
  - "next" in D1 read two ways beside "after the pass": D1 reworded, and the order of the two lifting plans is marked as
    not ruled.
  - A missing blank line before "Taken as obvious": added.
  - The row's "Upstream" bullet would go stale: step 3 gives it a dated note.
- **Pass 3, 2026-12-04** (the same reviewer, the whole file again): 3 findings, all taken; pass 2's six confirmed
  resolved.
  - D1's rewording had put new sentences about the order under "Ruled by the owner": D1 is back to what was ruled, and
    the order of the two lifting plans has its own "Not ruled" line.
  - Three lines over 120 characters: rewrapped.
  - The fenced blocks sat at column 0 inside numbered steps: indented.
- **Pass 4, 2026-12-04** (the same reviewer, the whole file again): 1 finding, taken; pass 3's three confirmed resolved.
  - D1 still carried the plan's own reading of "after the work on #53", and the order of the two lifting plans was
    stated as open though D1's option had named one. Put to the owner: D5. D1 now quotes the option in full; passes 2
    and 3 above describe wordings of D1 that this replaced. With the new D5, the two decisions taken as obvious are D6
    and D7, and the earlier entries name them so.
- **Pass 5, 2026-12-04** (the same reviewer, the whole file again): no findings; pass 4's confirmed resolved, and every
  decision number checked against what it points to. Left as they are, for the owner: the comment at
  `crates/git-core/Cargo.toml:19-21` (above); the first body line of the records commit is general; "Not in this plan"
  does not repeat D5's order; D5's "the smaller job" is reasoned, not measured.
- **After pass 5, 2026-12-04:** the owner asked when the ignore entries are checked for staleness and the held versions
  for vulnerabilities. The answer (the two "watches" bullets under "Around it") showed that nothing watches for
  staleness. D8 and its edits were added: the skill's text in step 2, the dated triggers in step 3, a third commit in
  step 4. The plan went back into review.
- **Pass 6, 2026-12-04** (the same reviewer, the whole file again): 4 findings, all taken.
  - D8 said the dated trigger catches a stale hold when no release is cut, but nothing reads a row on a date: D8 now
    says so, and names a reader (a project memory note, step 3) and its limit.
  - The skill's new text sat between the list of PRs and "Before merging one", which blurred what "one" is: it now goes
    before the alerts paragraph.
  - A citation of the skill's alerts step was one line short: `:82-88`.
  - The npm entry's comment named no row: it now cites §BA. The `notify-debouncer-full` entry stays under the `notify`
    comment, which cites §AV.
  - Left as it is, for the owner: 2027-01-15 is six weeks away and the Tauri plan comes third (D5), so the Tauri row's
    date may fire before its plan is due to start.
- **Pass 7, 2026-12-04** (the same reviewer, the whole file again): 2 findings, both layout, both taken; pass 6's four
  confirmed resolved. The first comment line of the npm block was indented deeper than the rest, and the bullet for the
  date's reader sat nested under §BA's rows: both set right.
- **Pass 8, 2026-12-04** (the same reviewer, the whole file again): no findings; pass 7's two confirmed resolved. Left
  as they are, for the owner: the reader of the date is a memory note that the repository cannot show; the Tauri row's
  date may fire before its plan is due (pass 6).
- **Executed, 2026-12-04,** on the owner's go: steps 1 to 4 as written, with the memory note of step 3.
- **Change review, 2026-12-04** (a second reviewer agent, read-only, on the diff and the files; it could not run git or
  parse the YAML, which were run beside it): six passes. Pass 1: no must-fix, 3 should-fix, 5 notes. The facts of #51's
  record were checked against the merge commit, crates.io and the API, and held; two sentences that stated the holds'
  effect before any push now say it is read, not tested. Pass 2: one note. Pass 3: one layout slip. Pass 4: nothing.
  Passes 5 and 6 read the triage fixes: three notes, then nothing.
- **Triage, 2026-12-04:** the owner ruled on eight items, taking the recommendation on each: three fixed, five accepted
  with no reopen trigger, all in `docs/plans/open-items-done.md` §BA. The three fixes mean the files differ from this
  plan in three places. The skill says an entry "is covered by a row", where step 2's block has "has a row". The YAML
  comment says Tauri 2.13 "moves the Linux WebKit bindings a major version and the GTK ones with them", where step 2's
  block has "the Linux WebKit and GTK bindings a major version". And the comment above the pin in
  `crates/git-core/Cargo.toml`, which this plan left alone, names both `ignore` entries; the pin and the requirement
  below it are now at `:23-24`.
- **Step 7 changed, 2026-12-04:** asked for the push, the owner had the commits squashed first. Eight became six: two of
  the four docs commits that came before this plan were merged, so the "four docs commits" of steps 7 and 8 are three;
  and the hold and the skill's check became one commit. The tree stayed the same but for line 3 of this plan, which
  cited a local hash that the squash removed. The six messages were reviewed in two passes: two findings and an optional
  line taken, then nothing.
- **Pushed, 2026-12-04,** on the owner's go at that moment: `c212395f..0be786e6`. CI run 47296342298: success on the
  three systems.
- **Step 9, 2026-12-04:** within three minutes Dependabot closed #49 and #53 and opened #54 (cargo) and #55 (npm),
  neither with a held package. Both are red for reasons of their own, which `docs/plans/open-items.md` §BA has. After
  it, the status line and these bullets were added, and the plan moved to `docs/archive/plans/`.
