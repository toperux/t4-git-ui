# docs/

What lives where. A plan is archived once every open row it holds is carried by `plans/open-items.md`; the archive is
the record, not a backlog. A parked plan may be archived with its open work still in it, as long as an `open-items.md`
row points to that work and says when to reopen it.

```
reflow.mjs         node docs/reflow.mjs <file> <from> <to>: rewraps one paragraph at 120 (below)
design/            style guide + design canvases (token source of truth; see design/style-guide.md)
plans/
  open-items.md          the one live list: deferred features, verification owed, roadmap, to-revisit rows
  open-items-done.md     its done / closed rows, same § letters
  open-items-history.md  what the two lists said about their own past, and notes of rows that moved
smoke/
  smoke-test.md            v1 regression walkthrough, ticked as walked
  smoke-test-post-v1.md    post-v1 feature groups, ticked as walked
  smoke-cdp.md             driving the installed app over CDP instead of by hand
  smoke-linux.md           the same on Linux: WebKitGTK over WebDriver, Xvfb, xdialog.sh
  HISTORY.md               what the four smoke docs said about past walks
  cdp.mjs                  the CDP driver (Windows), steps in argv order; see smoke-cdp.md
  wd.mjs                   the WebDriver driver (Linux); see smoke-linux.md
  fixtures/                smoke-fixtures.ps1 (builds C:\tmp\t4), smoke-fixtures.sh, smoke-launch.ps1, smoke-dialog.ps1, smoke-picker.ps1, smoke-close.ps1, xdialog.sh, xclose.py, direct.sh, ad7-*.sh, ba-fixture.sh, bd-fixture.sh, bd2-fixture.sh, bq-fixture.sh, bv-fixture.sh, irebase-fixture.sh, linked-fixture.sh, dogfood-fixture.sh, throttle-proxy.mjs, perf-repo.mjs, sandbox/ (Windows Sandbox scripts)
archive/
  plans/     executed plans and their review records (v1 plan, interactive rebase, Files/blame/history,
             CI alignment, the 2026-09-12 consolidated findings, review2-A–D, the 2026-09-20 review
             findings and their fix plan, the 2026-09-25 update and staging fixes), and parked ones (the
             2026-10-13 commit-message rewrite)
  reviews/   dated whole-codebase reviews, 2026-09-01 … 09-06
  walks/     dated smoke-walk records and the findings they produced
```

**Line width.** New and edited prose wraps at 120 characters: `node docs/reflow.mjs <file> <from> <to>` rewraps
one paragraph in place and refuses a range that is not one. A code span that doesn't fit runs past 120 rather
than being split; tables are exempt. Older files wrap at about 100 and aren't rewrapped just for width.
