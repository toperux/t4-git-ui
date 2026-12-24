# CLAUDE.md

## Workflow for every change

Follow these steps in order. Don't skip a step, and don't merge two steps into one.

Records (a walk record, an open-items row) and edits to a doc or instruction file whose exact text the owner has
approved skip steps 2 and 3. Every other step applies.

1. **Prompt.** The owner says what needs to happen or be implemented.
2. **Plan.** Write a plan in `docs/plans/YYYY-MM-DD-<name>-plan.md` for the owner to review and refine.
3. **Plan review loop.** Review the plan against the code, fix what the review finds, and review again. Repeat until
   a pass finds no issues.
   - When a finding needs a decision, ask the owner at once, not at the end of the loop, so the next pass reviews
     the answer.
   - Any change to the plan means another review pass: a fix, an answer to a question, or an edit by the owner.
4. **Execute, only on the owner's go.** A final plan is not a go. Ask first, and never start on your own. Commit
   the work locally.
5. **Change review loop.** Review the changes, fix the findings, and review again. Repeat until a pass finds no
   issues.
   - When a finding needs a decision, ask the owner at once, as in step 3.
   - Collect every finding that was skipped, and every limit to propose for acceptance. At the end of the loop,
     show the list to the owner.
6. **Triage, one item at a time with the owner.** For each item the owner decides one of:
   - **Fix it.** It goes through another fix → review loop (step 5).
   - **Defer it.** A row in `docs/plans/open-items.md`, in the section it belongs to or a new dated section
     (*Added YYYY-MM-DD — …*), with a reopen trigger.
   - **Accept it.** With a reopen trigger, it's an open accepted item: `docs/plans/open-items.md` §Q (*Accepted
     limits*). With none, it's a closed accepted item kept for reference: `docs/plans/open-items-done.md`, in the
     section it came from or a new dated section.
7. **Package.** Only once the review-fix loops are done, squash related commits into logical ones for the push or
   PR.
   - Rehearse the squash in a throwaway worktree first, and check that the final tree is identical before moving
     the branch.
   - **Never push, open a PR, tag or release on your own.** Each needs the owner's word at that moment; a go on the
     task is not that word. Don't offer a push or ask for one: say how many commits are unpushed, and wait. The one
     exception is a release (the release skill): it asks once, and that go covers its bump commit, its push of `main`,
     its tag once CI is green, and the approval of its signing gate.

**Who reviews.** Each pass of a review loop (steps 3 and 5) is read by a reader who did not write the work.

## Decisions

The owner makes every decision: review rulings, skipped findings, accepted limits, deferrals and plan changes. A
reviewer's "leave it" or "fine as is" is a recommendation to put to the owner, not a decision. Ask with a
recommendation; never rule alone. The one exception is a review item with an obvious answer: take the recommendation,
record it as taken, and list it in the next report so the owner can overturn it. Still ask on a real tradeoff, on
equally viable options, on any behaviour change, accepted limit or deferral, and when unsure whether the answer is
obvious.

Explain each decision so it can be made without digging, even by someone who has been away from the work:

- **What it is.** The problem in plain words: what the user sees, or what breaks, and when. Don't just cite a
  finding number, a function or a file.
- **Why it's being asked now.** What triggered it, and what depends on the answer.
- **The options.** For each, what changes, what it costs, and what it risks.
- **What's known and what isn't.** Say what was measured and what is only reasoned or assumed. An unverified
  claim must not read as a fact.
- **The recommendation, and why.**

Be concise, but never drop a detail that could lead to a wrong choice: a side effect, an unmeasured case, a
platform difference, a cost that only shows later. Spell out every term and shorthand, such as check letters,
commit hashes and internal names. When a question depends on earlier context, restate that context in a
sentence; don't assume it is remembered.

## Commit messages

- **Summary line:** `type: summary` or `type(scope): summary`, a plain sentence with no full stop at the end. Aim for 72
  characters; never go over 100.
  - `feat:` and `fix:` say what changed for someone using the app, not which code changed.
  - Other types (`docs:`, `test:`, `ci:`, `build:`, `perf:`, `refactor:`, `style:`, `chore:`) just say what changed.
  - After the colon, start lowercase unless the first word is a name, an acronym or a code identifier.
  - A release commit is `Bump the version to x.y.z` (the release skill).
- **Body:**
  - None, if the summary line says it all.
  - Otherwise 1–2 lines.
  - A squashed commit, a release commit, or a commit with several topics gets a body line for every topic (the summary
    line covers the whole commit; none if the summary says it all), at most 72 characters each, with a blank line
    between topics and no bullets.
  - Wrap lines at 72 characters.
- **No AI attribution:** no `Co-Authored-By: Claude` trailer, no `Claude-Session:` line, or any other AI attribution
  line.
- Dependabot's own commits (`<type>(deps…): Bump …`) and GitHub's merge commits (`Merge pull request #N …`) are exempt.
