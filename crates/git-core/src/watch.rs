//! Filesystem watcher: debounced (250 ms) change notifications for the
//! working directory and the parts of `.git` that affect status / refs.
//!
//! Events are classified into [`ChangeKind`]s. `.git/objects`, `*.lock`
//! files under `.git` and paths ignored by the repo (checked with
//! `is_path_ignored` at debounce time, so `node_modules`/`target` churn never
//! triggers a refresh) are dropped. Watch-thread errors / overflow set
//! `rescan`.
//!
//! No file-id cache ([`NoCache`], roadmap §A P4): seeding the recommended one
//! stats every file under the workdir on `watch()` — ignored directories
//! included — which is seconds on a large tree and held up the open path. Its
//! only job is pairing a rename into one event; without it a rename arrives as
//! remove + create, which classify to the same kinds.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use git2::Repository;
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{new_debouncer_opt, Config, DebounceEventResult, Debouncer, NoCache};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::repo::normalize_workdir_string;
use crate::{GitError, RepoHandle};

pub const DEBOUNCE: Duration = Duration::from_millis(250);

/// How long after an operation ends its writes of a kind *it declared* keep
/// being dropped. The event is stamped when the watch thread sees it, which
/// can be a moment after the write that produced it — and after a fast op has
/// already returned. Other kinds pass, so a file written the moment a stage or
/// a commit ends is still reported.
///
/// Ceiling: a foreign write of a declared kind inside these 50 ms is still
/// lost — all of it for the ops that declare every kind. Accepted; the
/// alternative is a second status scan after every operation (review row Q12,
/// `docs/archive/plans/2026-09-12-consolidated-findings.md`).
const SUPPRESS_GRACE: Duration = Duration::from_millis(50);

/// Watcher suppression state.
#[derive(Debug, Clone)]
enum Suppress {
    /// One of our own operations is running: drop everything.
    Running,
    /// An operation ended at `ended`. Events last seen before it are the
    /// writes it made, flushed by the debouncer after it returned, and are
    /// dropped whatever their kind; for [`SUPPRESS_GRACE`] past it only the
    /// `kinds` that operation declared are.
    Until {
        ended: Instant,
        kinds: Vec<ChangeKind>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeKind {
    Workdir,
    Index,
    Refs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoChange {
    /// Distinct kinds, in first-seen order.
    pub kinds: Vec<ChangeKind>,
    /// The watcher lost events (overflow / error); refresh everything.
    pub rescan: bool,
}

/// Stops watching when dropped.
pub struct Watcher {
    debouncer: Option<Debouncer<RecommendedWatcher, NoCache>>,
    suppress: Arc<Mutex<Suppress>>,
}

fn normalized(path: &Path) -> PathBuf {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    PathBuf::from(normalize_workdir_string(
        canonical.to_string_lossy().into_owned(),
    ))
}

/// A write of a kind the op declared, seen within [`SUPPRESS_GRACE`] of its
/// end, is taken as the op's own. On its own so the rule is tested with
/// chosen times: through the file system, the test raced the OS's event
/// delivery against those 50 ms, and a slow CI runner lost the race.
fn own_write_in_grace(
    time: Instant,
    ended: Instant,
    kind: ChangeKind,
    declared: &[ChangeKind],
) -> bool {
    time < ended + SUPPRESS_GRACE && declared.contains(&kind)
}

fn classify(
    path: &Path,
    workdir: &Path,
    git_dirs: &[PathBuf],
    repo: &Repository,
) -> Option<ChangeKind> {
    if let Some(rel) = git_dirs.iter().find_map(|d| path.strip_prefix(d).ok()) {
        // git's builtin fsmonitor daemon writes a cookie under `fsmonitor--daemon/`
        // (the repository's, a submodule's, a linked worktree's) on every query:
        // read as a change it would start a scan, which queries again — a loop.
        // Only under the git directory: a folder above it may carry the name.
        if rel
            .components()
            .any(|c| c.as_os_str() == "fsmonitor--daemon")
        {
            return None;
        }
        if rel.extension().is_some_and(|e| e == "lock") {
            return None;
        }
        let first = rel.components().next()?.as_os_str().to_string_lossy();
        return match &*first {
            "objects" => None,
            "index" => Some(ChangeKind::Index),
            _ => Some(ChangeKind::Refs),
        };
    }
    if let Ok(rel) = path.strip_prefix(workdir) {
        if !rel.as_os_str().is_empty() && repo.is_path_ignored(rel).unwrap_or(false) {
            return None;
        }
        // The submodule list lives in the workdir; the sidebar reads it with the
        // refs, so a hand edit has to reach that path too (status runs on every kind).
        // The app's own rewrites (a discard, a conflict side) run with the watcher
        // suppressed and add `Refs` themselves (`kinds_for` in src-tauri's stage.rs).
        if rel == Path::new(".gitmodules") {
            return Some(ChangeKind::Refs);
        }
    }
    Some(ChangeKind::Workdir)
}

impl Watcher {
    /// Starts watching `handle`'s working directory, plus its git dir and
    /// common dir when those live elsewhere: a linked worktree keeps `HEAD`
    /// and `index` under `.git/worktrees/<name>` but shares `refs/`,
    /// `packed-refs` and `objects/` with the main repository. `on_change`
    /// runs on the debouncer thread.
    pub fn start(
        handle: &RepoHandle,
        on_change: impl Fn(RepoChange) + Send + 'static,
    ) -> Result<Watcher, GitError> {
        let repo = handle.open_private()?;
        let workdir = normalized(&handle.path);
        let mut git_dirs = vec![normalized(&handle.git_dir)];
        let common = normalized(repo.commondir());
        if !git_dirs.contains(&common) {
            git_dirs.push(common);
        }
        let suppress = Arc::new(Mutex::new(Suppress::Until {
            ended: Instant::now(),
            kinds: Vec::new(),
        }));
        let flag = Arc::clone(&suppress);
        let (wd, gd) = (workdir.clone(), git_dirs.clone());

        let handler = move |result: DebounceEventResult| {
            let (ended, suppressed_kinds) = match &*flag.lock() {
                Suppress::Running => return,
                Suppress::Until { ended, kinds } => (*ended, kinds.clone()),
            };
            let mut change = RepoChange {
                kinds: Vec::new(),
                rescan: false,
            };
            match result {
                Ok(events) => {
                    for ev in &events {
                        // inotify reports opens and reads too; nothing changed. Left in,
                        // `is_path_ignored` reading `.gitignore` right here would report
                        // `.gitignore` as edited on the next round — and so would every
                        // file an editor opens. The debouncer's default configuration
                        // does not ask for these events; the test stays for one that does.
                        if ev.kind.is_access() {
                            continue;
                        }
                        // `time` is when the merged event was last seen: a path
                        // written during the op and again after it survives.
                        if ev.time < ended {
                            continue;
                        }
                        // A rescan has no path and so no kind; inside the grace
                        // it passes — rare, and the refresh is the safe side.
                        if ev.need_rescan() {
                            change.rescan = true;
                        }
                        for p in &ev.paths {
                            if let Some(kind) = classify(p, &wd, &gd, &repo) {
                                if own_write_in_grace(ev.time, ended, kind, &suppressed_kinds) {
                                    continue;
                                }
                                if !change.kinds.contains(&kind) {
                                    change.kinds.push(kind);
                                }
                            }
                        }
                    }
                }
                Err(errors) => {
                    for e in &errors {
                        tracing::warn!(error = %e, "watch error");
                    }
                    change.rescan = true;
                }
            }
            if change.rescan || !change.kinds.is_empty() {
                on_change(change);
            }
        };

        let mut debouncer = new_debouncer_opt::<_, RecommendedWatcher, NoCache>(
            Config::default().with_timeout(DEBOUNCE),
            handler,
            NoCache::new(),
        )
        .map_err(notify_err)?;
        debouncer
            .watch(&workdir, RecursiveMode::Recursive)
            .map_err(notify_err)?;
        for dir in &git_dirs {
            if dir.strip_prefix(&workdir).is_err() {
                debouncer
                    .watch(dir, RecursiveMode::Recursive)
                    .map_err(notify_err)?;
            }
        }
        tracing::debug!(workdir = %workdir.display(), "watcher started");
        Ok(Watcher {
            debouncer: Some(debouncer),
            suppress,
        })
    }

    /// While suppressed, events are dropped (used during our own mutations;
    /// the caller emits one synthetic change afterwards). Un-suppressing keeps
    /// dropping the events the operation itself produced: the debouncer only
    /// flushes them [`DEBOUNCE`] after the last write, long after a short op
    /// has returned. `kinds` are the ones that operation writes — for
    /// [`SUPPRESS_GRACE`] past the un-suppress only those are dropped, so a
    /// foreign write of any other kind in that window is kept. Ignored when
    /// `on`.
    pub fn set_suppressed(&self, on: bool, kinds: &[ChangeKind]) {
        *self.suppress.lock() = if on {
            Suppress::Running
        } else {
            Suppress::Until {
                ended: Instant::now(),
                kinds: kinds.to_vec(),
            }
        };
    }

    pub fn stop(mut self) {
        if let Some(d) = self.debouncer.take() {
            d.stop_nonblocking();
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        if let Some(d) = self.debouncer.take() {
            d.stop_nonblocking();
        }
    }
}

fn notify_err(e: notify::Error) -> GitError {
    match e.kind {
        notify::ErrorKind::Io(io) => GitError::Io(io),
        other => GitError::Io(std::io::Error::other(format!("{other:?}"))),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Instant;

    use super::*;
    use crate::test_util::TempRepo;

    fn start(t: &TempRepo) -> (Watcher, mpsc::Receiver<RepoChange>) {
        let handle = RepoHandle::open(t.path()).expect("open");
        let (tx, rx) = mpsc::channel();
        let w = Watcher::start(&handle, move |c| {
            let _ = tx.send(c);
        })
        .expect("watcher");
        // The setup's events can come late, on macOS later than a quiet window
        // covers (CI: the commit's ref write, after this function's 500 ms had
        // passed). The OS is taken to report events in the order they were
        // made, and `TempRepo::commit` writes its files, then the index, then
        // its refs. So: the index written again, awaited as `Index`, after
        // which no workdir event of the commit is still to come (nothing before
        // the commit touches the index); then a marker in the workdir, whose
        // `Workdir` report is then its own (a late Windows event on a committed
        // file or on a directory aside) and comes after everything the setup
        // made.
        let await_kind = |kind: ChangeKind| loop {
            let c = rx
                .recv_timeout(Duration::from_secs(10))
                .unwrap_or_else(|_| panic!("no {kind:?} report for the marker"));
            if c.kinds.contains(&kind) {
                break;
            }
        };
        let index = t.repo.path().join("index");
        std::fs::write(&index, std::fs::read(&index).unwrap()).unwrap();
        await_kind(ChangeKind::Index);
        t.write("watch-sync", "");
        await_kind(ChangeKind::Workdir);
        // The markers' own stragglers.
        while rx.recv_timeout(Duration::from_millis(500)).is_ok() {}
        (w, rx)
    }

    /// All kinds received within `window`.
    fn kinds_within(rx: &mpsc::Receiver<RepoChange>, window: Duration) -> Vec<ChangeKind> {
        let deadline = Instant::now() + window;
        let mut kinds = Vec::new();
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            match rx.recv_timeout(left) {
                Ok(c) => {
                    for k in c.kinds {
                        if !kinds.contains(&k) {
                            kinds.push(k);
                        }
                    }
                }
                Err(_) => break,
            }
        }
        kinds
    }

    /// Without `Refs`: a second guard behind `start`'s markers. On a loaded
    /// macOS runner FSEvents has delivered the setup commit's ref write late
    /// (CI, 2026-09-12 and -14), into a workdir test's window. Ref
    /// classification is `commit_reports_refs_and_index`'s to check.
    fn without_setup_refs(mut kinds: Vec<ChangeKind>) -> Vec<ChangeKind> {
        kinds.retain(|k| *k != ChangeKind::Refs);
        kinds
    }

    #[test]
    fn workdir_edit_is_reported() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (_w, rx) = start(&t);
        t.write("a.txt", "b");
        // Every change until a second of quiet, not just the first: a late setup
        // event may come first.
        let changes: Vec<RepoChange> =
            std::iter::from_fn(|| rx.recv_timeout(Duration::from_secs(1)).ok()).collect();
        let mut kinds = without_setup_refs(changes.iter().flat_map(|c| c.kinds.clone()).collect());
        // Distinct kinds, as `kinds_within` counts them: one edit split across
        // two debounce windows is still one workdir change.
        kinds.dedup();
        assert_eq!(kinds, vec![ChangeKind::Workdir], "{changes:?}");
        assert!(changes.iter().all(|c| !c.rescan), "{changes:?}");
    }

    #[test]
    fn rename_is_reported() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (_w, rx) = start(&t);
        // Without a file-id cache the rename arrives as remove + create; both
        // sides are workdir paths, so the refresh is the same one.
        std::fs::rename(t.path().join("a.txt"), t.path().join("b.txt")).unwrap();
        let kinds = kinds_within(&rx, Duration::from_millis(1200));
        assert_eq!(without_setup_refs(kinds), vec![ChangeKind::Workdir]);
    }

    #[test]
    fn commit_reports_refs_and_index() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (_w, rx) = start(&t);
        t.commit(&[("a.txt", "b")], "second");
        let kinds = kinds_within(&rx, Duration::from_millis(1200));
        assert!(kinds.contains(&ChangeKind::Refs), "{kinds:?}");
        assert!(kinds.contains(&ChangeKind::Index), "{kinds:?}");
    }

    #[test]
    fn a_gitmodules_edit_reports_refs() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (_w, rx) = start(&t);
        t.write(".gitmodules", "[submodule \"x\"]\n\tpath = x\n");
        let kinds = kinds_within(&rx, Duration::from_millis(1200));
        assert!(kinds.contains(&ChangeKind::Refs), "{kinds:?}");
    }

    #[test]
    fn ignored_dir_and_lock_files_are_silent() {
        let t = TempRepo::new();
        t.commit(&[(".gitignore", "ignored/\n")], "init");
        let (_w, rx) = start(&t);
        t.write("ignored/x.txt", "x");
        t.write("ignored/deep/y.txt", "y");
        std::fs::write(t.repo.path().join("index.lock"), b"").unwrap();
        std::fs::write(t.repo.path().join("objects/zz"), b"").unwrap();
        let got = rx.recv_timeout(Duration::from_millis(600));
        assert!(got.is_err(), "unexpected change: {got:?}");
    }

    #[test]
    fn fsmonitor_daemon_cookies_are_silent() {
        let t = TempRepo::new();
        let gd = t.repo.path().to_path_buf();
        let wd = t.path().to_path_buf();
        let dirs = [gd.clone()];
        for cookie in [
            gd.join("fsmonitor--daemon/cookies/1234-0"),
            gd.join("modules/sub/fsmonitor--daemon/cookies/1234-1"),
            gd.join("worktrees/wt/fsmonitor--daemon/cookies/1234-2"),
        ] {
            assert_eq!(classify(&cookie, &wd, &dirs, &t.repo), None, "{cookie:?}");
        }
        // Everything else under the git directory still reads as it did.
        assert_eq!(
            classify(&gd.join("refs/heads/x"), &wd, &dirs, &t.repo),
            Some(ChangeKind::Refs)
        );
    }

    /// The rule looks under the git directory only: a repository that lives in
    /// a folder of that name still gets its events.
    #[test]
    fn a_repo_in_a_folder_named_fsmonitor_daemon_still_gets_events() {
        let tmp = tempfile::tempdir().unwrap();
        let wd = tmp.path().join("fsmonitor--daemon");
        let repo = Repository::init(&wd).unwrap();
        let gd = repo.path().to_path_buf();
        let dirs = [gd.clone()];
        assert_eq!(
            classify(&wd.join("a.txt"), &wd, &dirs, &repo),
            Some(ChangeKind::Workdir)
        );
        assert_eq!(
            classify(&gd.join("refs/heads/x"), &wd, &dirs, &repo),
            Some(ChangeKind::Refs)
        );
        assert_eq!(
            classify(&gd.join("fsmonitor--daemon/cookies/1"), &wd, &dirs, &repo),
            None
        );
        // A nested `.git` (an old-style submodule) is not one of `dirs`: libgit2's
        // built-in `.git` ignore drops it.
        for p in [
            wd.join("sub/.git/fsmonitor--daemon/cookies/1"),
            wd.join("sub/.git/index"),
        ] {
            assert_eq!(classify(&p, &wd, &dirs, &repo), None, "{p:?}");
        }
        assert_eq!(
            classify(&wd.join("sub/x.txt"), &wd, &dirs, &repo),
            Some(ChangeKind::Workdir)
        );
    }

    #[test]
    fn suppressed_drops_events_and_stop_is_clean() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (w, rx) = start(&t);
        w.set_suppressed(true, &[]);
        t.write("a.txt", "b");
        let got = rx.recv_timeout(Duration::from_millis(600));
        assert!(got.is_err(), "unexpected change: {got:?}");
        w.set_suppressed(false, &[ChangeKind::Workdir]);
        std::thread::sleep(SUPPRESS_GRACE);
        t.write("a.txt", "c");
        assert!(rx.recv_timeout(Duration::from_secs(1)).is_ok());
        w.stop();
    }

    /// The hook case: a commit declares `Index` + `Refs`, and a file written
    /// the moment it ends has to reach the screen without a Refresh.
    #[test]
    fn a_kind_the_op_did_not_declare_is_reported_inside_the_grace() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (w, rx) = start(&t);
        w.set_suppressed(true, &[]);
        w.set_suppressed(false, &[ChangeKind::Index]);
        t.write("a.txt", "b");
        let kinds = kinds_within(&rx, Duration::from_millis(1200));
        assert!(kinds.contains(&ChangeKind::Workdir), "{kinds:?}");
    }

    #[test]
    fn a_declared_kind_is_dropped_inside_the_grace() {
        let ended = Instant::now();
        let declared = [ChangeKind::Workdir];
        let at = |ms| ended + Duration::from_millis(ms);
        assert!(
            own_write_in_grace(at(10), ended, ChangeKind::Workdir, &declared),
            "the op's own write"
        );
        assert!(
            !own_write_in_grace(at(10), ended, ChangeKind::Index, &declared),
            "a kind it did not declare"
        );
        assert!(
            !own_write_in_grace(at(60), ended, ChangeKind::Workdir, &declared),
            "past the grace"
        );
    }

    #[test]
    fn a_write_made_during_the_op_stays_dropped_after_unsuppressing() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (w, rx) = start(&t);
        w.set_suppressed(true, &[]);
        t.write("a.txt", "b");
        // The op returns at once; the debouncer only flushes it ~250 ms later.
        w.set_suppressed(false, &[ChangeKind::Workdir]);
        assert!(
            rx.recv_timeout(Duration::from_secs(1)).is_err(),
            "our own write must not come back as a change"
        );
    }

    /// A write from inside the op is dropped by its stamp, not by its kind —
    /// the pause puts the stamp safely before the un-suppress.
    #[test]
    fn a_write_made_during_the_op_is_dropped_whatever_the_op_declared() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (w, rx) = start(&t);
        w.set_suppressed(true, &[]);
        t.write("a.txt", "b");
        std::thread::sleep(Duration::from_millis(100));
        w.set_suppressed(false, &[ChangeKind::Index]);
        assert!(
            rx.recv_timeout(Duration::from_secs(1)).is_err(),
            "our own write must not come back as a change"
        );
    }

    #[test]
    fn an_external_write_after_the_op_is_reported() {
        let t = TempRepo::new();
        t.commit(&[("a.txt", "a")], "init");
        let (w, rx) = start(&t);
        w.set_suppressed(true, &[]);
        w.set_suppressed(false, &[ChangeKind::Workdir]);
        std::thread::sleep(Duration::from_millis(200));
        t.write("a.txt", "b");
        assert!(rx.recv_timeout(Duration::from_secs(1)).is_ok());
    }
}
