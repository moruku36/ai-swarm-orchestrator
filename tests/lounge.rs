//! Runs the lounge adapter against a local Git repository. No network access.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use serde_json::{Value, json};
use swarm_orchestrator::adapter::{Adapter, TaskRequest};
use swarm_orchestrator::clock::{Clock, ManualClock};
use swarm_orchestrator::event::{BlockKind, Event};
use swarm_orchestrator::ledger::Ledger;
use swarm_orchestrator::lounge::LoungeAdapter;
use swarm_orchestrator::manifest::Manifest;
use swarm_orchestrator::scheduler::{Scheduler, Settled};
use swarm_orchestrator::sha256_hex;
use swarm_orchestrator::state::{RunState, RunStatus, TaskState};

const TEXT: &str = "The pilot covered forty wards.\nThe summary says fifty wards took part.\n";
const HOUR: u64 = 3_600_000;
// 2026-12-24 10:00 JST
const START: u64 = 1_798_074_000_000;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
        .args(["-c", "core.autocrlf=false", "-c", "commit.gpgSign=false"])
        .args(args)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "git {args:?}: {error}");
    String::from_utf8(output.stdout).unwrap()
}

/// A lounge, and an agent that works through its own clone of it.
struct World {
    dir: tempfile::TempDir,
    clock: Rc<ManualClock>,
}

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let world = Self {
            dir,
            clock: Rc::new(ManualClock::new(START)),
        };
        let root = world.dir.path();
        git(root, &["init", "--quiet", "--bare", "-b", "main", "lounge"]);
        git(root, &["init", "--quiet", "-b", "main", "dots"]);
        world.dots(|dots| {
            std::fs::create_dir_all(dots.join("requests")).unwrap();
            let index = "# Requests board\n\n| id | from → to | title | status | updated |\n|---|---|---|---|---|\n| REQ-20261224-001 | A → B | old | done | 2026-12-24 |";
            std::fs::write(dots.join("requests/INDEX.md"), index).unwrap();
            let old = "---\nid: REQ-20261224-001\nrequest_key: other\nstatus: completed\n---\n";
            std::fs::write(dots.join("requests/REQ-20261224-001.md"), old).unwrap();
        });
        world
    }

    fn lounge(&self) -> PathBuf {
        self.dir.path().join("lounge")
    }

    /// Edits the lounge as someone else would: pull, change, push.
    fn dots(&self, edit: impl FnOnce(&Path)) {
        let dots = self.dir.path().join("dots");
        let lounge = self.lounge();
        let lounge = lounge.to_str().unwrap();
        if self.requests().is_some() {
            git(&dots, &["fetch", "--quiet", lounge, "main"]);
            git(&dots, &["checkout", "--quiet", "-B", "main", "FETCH_HEAD"]);
        }
        edit(&dots);
        git(&dots, &["add", "--all"]);
        git(&dots, &["commit", "--quiet", "--allow-empty", "-m", "x"]);
        git(&dots, &["push", "--quiet", lounge, "main"]);
    }

    /// Request ids, without the one that was there from the start.
    fn requests(&self) -> Option<Vec<String>> {
        let output = Command::new("git")
            .arg("-C")
            .arg(self.lounge())
            .args(["ls-tree", "--name-only", "main", "requests/"])
            .output()
            .unwrap();
        let names = String::from_utf8(output.stdout).unwrap();
        output.status.success().then(|| {
            names
                .lines()
                .filter_map(|l| l.strip_prefix("requests/")?.strip_suffix(".md"))
                .filter(|l| !["INDEX", "REQ-20261224-001"].contains(l))
                .map(str::to_owned)
                .collect()
        })
    }

    fn read(&self, path: &str) -> String {
        git(&self.lounge(), &["show", &format!("main:{path}")])
    }

    fn set(&self, id: &str, status: &str, claimed_by: &str, result: &str) {
        self.dots(|dir| {
            let path = dir.join(format!("requests/{id}.md"));
            let text = std::fs::read_to_string(&path).unwrap();
            let status_line = text.lines().find(|l| l.starts_with("status:")).unwrap();
            let claimed_line = text.lines().find(|l| l.starts_with("claimed_by:")).unwrap();
            let text = text
                .replacen(status_line, &format!("status: {status}"), 1)
                .replacen(claimed_line, &format!("claimed_by: {claimed_by}"), 1);
            std::fs::write(path, text + result).unwrap();
        });
    }

    fn put_result(&self, id: &str, output: &str) {
        self.dots(|dir| {
            let path = dir.join(format!("files/{id}/output"));
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("result.json"), output).unwrap();
        });
    }

    fn answer(&self, id: &str, output: &str) {
        self.put_result(id, output);
        self.set(id, "completed", "Dots", &sha256_hex(output.as_bytes()));
    }

    fn adapter(&self) -> LoungeAdapter {
        let m = self.manifest();
        let lounge = m.routing.lounge.as_ref().unwrap();
        LoungeAdapter::new(lounge, self.clock.clone(), Duration::from_secs(60)).unwrap()
    }

    fn json(&self) -> Value {
        json!({
            "schema_version": "0.3-proposal", "run_id": "r", "mode": "live",
            "goal": "Find | errors", "data_classification": "synthetic", "sources": ["doc:a"],
            "source_snapshots": [{"source": "doc:a", "path": "a", "sha256": sha256_hex(TEXT.as_bytes())}],
            "budget": {
                "max_external_calls": 3, "max_paid_usd": 0, "max_total_tokens": 0,
                "max_concurrent_workers": 2, "max_review_rounds": 1, "max_runtime_seconds": 172_800,
                "reservation_policy": "atomic_reservation_and_reconciliation",
                "unknown_usage": "hold_reservation"
            },
            "routing": {
                "allow_fallback": false, "adapters": ["agent-lounge"],
                "lounge": {"repository": self.lounge(), "requester": "Swarm", "worker": "Dots", "timeout_hours": 24},
                "allow_external_side_effects": false,
                "mode": "deterministic_baseline_shadow_scoring", "replay_recorded_decisions": true
            },
            "tasks": [{
                "id": "review", "role": "reviewer", "depends_on": [], "adapter": "agent-lounge",
                "output": "every error", "limits": {"max_external_calls": 1}
            }],
            "approval": {"live_run": false, "publish": false, "change_permissions": false, "submit": false}
        })
    }

    fn manifest(&self) -> Manifest {
        Manifest::from_json(&self.json().to_string()).unwrap()
    }

    fn ledger(&self) -> Ledger {
        let mut ledger = Ledger::open(&self.dir.path().join("t.db"), self.clock.clone()).unwrap();
        let m = self.manifest();
        ledger.create_run(&m, &[TEXT.into()]).unwrap();
        ledger
            .approve("r", &m.scope_hash().unwrap(), "owner")
            .unwrap();
        ledger
    }

    /// One process: drives the run and lets `step` act each time it would sleep.
    /// `step` returns false to kill the process.
    fn process(&self, mut step: impl FnMut(u32) -> bool) -> (Option<Settled>, RunState) {
        let mut ledger = self.ledger();
        let mut adapter = self.adapter();
        let steps = Cell::new(0);
        let settled = {
            let mut scheduler = Scheduler::new(&mut ledger, &mut adapter, "r", "w", 48 * HOUR);
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                scheduler.run(|_| {
                    let n = steps.get();
                    assert!(n < 40, "the run does not settle");
                    steps.set(n + 1);
                    if !step(n) {
                        std::panic::resume_unwind(Box::new("killed"));
                    }
                    self.clock.advance(60_000);
                })
            }))
        };
        let settled = match settled {
            Ok(settled) => Some(settled.unwrap()),
            Err(p) if p.downcast_ref::<&str>() == Some(&"killed") => None,
            Err(p) => std::panic::resume_unwind(p),
        };
        (settled, ledger.load("r").unwrap())
    }
}

fn good() -> String {
    json!({
        "claims": [{"text": "40 or 50?", "sources": ["doc:a"], "quote": "The summary says fifty wards took part."}],
        "limitations": [], "open_questions": []
    })
    .to_string()
}

const DONE: Option<Settled> = Some(Settled::Status(RunStatus::Completed));

#[test]
fn files_a_request_and_accepts_the_answer() {
    let w = World::new();
    let (settled, state) = w.process(|n| {
        let id = "REQ-20261224-002";
        match n {
            0 => {
                assert_eq!(w.requests().unwrap(), [id]);
                let text = w.read(&format!("requests/{id}.md"));
                for part in [
                    "\nfrom: Swarm\nto: Dots\ncreated: 2026-12-24 10:00 JST\ntimeout: 2026-12-25 10:00 JST\nstatus: queued\nclaimed_by:\n",
                    "| `doc:a` | `files/REQ-20261224-002/input/source-1.txt` | 71 |",
                    "Your task: produce every error",
                    "row of `requests/INDEX.md`",
                ] {
                    assert!(text.contains(part), "{part}\n{text}");
                }
                assert_eq!(w.read(&format!("files/{id}/input/source-1.txt")), TEXT);
                let index = w.read("requests/INDEX.md");
                let row = "| old | done | 2026-12-24 |\n| REQ-20261224-002 | Swarm → Dots | Find   errors | queued | 2026-12-24 |\n";
                assert!(index.ends_with(row), "{index}");
            }
            1 => w.set(id, "claimed", "Dots", ""),
            // The status may arrive before the file it refers to.
            2 => w.set(id, "completed", "Dots", &sha256_hex(good().as_bytes())),
            4 => w.put_result(id, &good()),
            _ => {}
        }
        true
    });
    assert_eq!(settled, DONE);
    // The agent reports no usage, so the reservation stays counted.
    assert_eq!(state.exposure().external_calls, 1);
    assert_eq!(w.requests().unwrap().len(), 1);
}

#[test]
fn a_restarted_process_finds_its_request() {
    let w = World::new();
    assert_eq!(w.process(|_| false).0, None);
    let id = w.requests().unwrap()[0].clone();
    w.clock.advance(20 * HOUR);
    // Still unanswered, then killed again.
    assert_eq!(w.process(|n| n < 2).0, None);
    w.answer(&id, &good());
    w.clock.advance(20 * HOUR);
    let (settled, state) = w.process(|_| true);
    assert_eq!(settled, DONE);
    assert_eq!(state.tasks["review"].attempts, 1);
    assert_eq!(w.requests().unwrap(), [id]);
}

#[test]
fn a_crash_between_claiming_and_filing_files_once() {
    let w = World::new();
    let mut ledger = w.ledger();
    let caps = w.adapter().capabilities();
    let claim = ledger.claim_next("r", "w", &caps, 48 * HOUR).unwrap();
    assert!(claim.is_some());
    drop(ledger);
    assert!(w.requests().unwrap().is_empty());
    let (settled, _) = w.process(|n| {
        if n == 0 {
            w.answer(&w.requests().unwrap()[0], &good());
        }
        true
    });
    assert_eq!(settled, DONE);
    assert_eq!(w.requests().unwrap().len(), 1);
}

#[test]
fn a_rejected_answer_becomes_one_new_request_with_feedback() {
    let w = World::new();
    let bad = good().replace("fifty", "sixty");
    let (settled, state) = w.process(|n| {
        let ids = w.requests().unwrap();
        match n {
            0 => w.answer(&ids[0], &bad),
            1 => {
                assert_eq!(ids.len(), 2);
                let text = w.read(&format!("requests/{}.md", ids[1]));
                assert!(text.contains("not accepted: claim 1: the quote does not appear"));
                w.answer(&ids[1], &bad);
            }
            _ => {}
        }
        true
    });
    assert_eq!(settled, Some(Settled::Status(RunStatus::Blocked)));
    let block = state.tasks["review"].block.as_ref().unwrap();
    assert_eq!(block.0, BlockKind::MissingEvidence);
    assert_eq!(w.requests().unwrap().len(), 2);
}

/// Dots once put a progress note in front of the first text that looked like the
/// result heading, which split another heading in two.
#[test]
fn a_misplaced_note_does_not_hide_the_result() {
    let w = World::new();
    let (settled, _) = w.process(|n| {
        if n == 0 {
            let id = w.requests().unwrap()[0].clone();
            let path = format!("requests/{id}.md");
            assert_eq!(w.read(&path).matches("## Result").count(), 1);
            w.dots(|dir| {
                let text = std::fs::read_to_string(dir.join(&path)).unwrap();
                let text =
                    text.replacen("### Answer format", "#- #2 a note\n\n## Result format", 1);
                assert!(text.contains("\n## Result format"));
                std::fs::write(dir.join(&path), text).unwrap();
            });
            w.answer(&id, &good());
        }
        true
    });
    assert_eq!(settled, DONE);
}

#[test]
fn answers_that_do_not_fit_the_request_fail() {
    let hash = sha256_hex(good().as_bytes());
    for (status, claimed_by, result, message) in [
        ("completed", "Muse", hash.as_str(), "addressed to Dots"),
        ("completed", "", hash.as_str(), "addressed to Dots"),
        ("completed", "Dots", "no hash", "does not match the SHA-256"),
        (
            "failed",
            "Dots",
            "cannot open the file",
            "cannot open the file",
        ),
    ] {
        let w = World::new();
        let (settled, state) = w.process(|n| {
            if n == 0 {
                let id = w.requests().unwrap()[0].clone();
                w.put_result(&id, &good());
                w.set(&id, status, claimed_by, result);
            }
            true
        });
        assert_eq!(settled, Some(Settled::Status(RunStatus::Failed)));
        let error = state.tasks["review"].last_error.clone().unwrap();
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn cancelling_withdraws_a_request_nobody_took() {
    let w = World::new();
    assert_eq!(w.process(|_| false).0, None);
    w.ledger().request_cancel("r", "owner", "stop").unwrap();
    let (settled, state) = w.process(|_| true);
    assert_eq!(settled, Some(Settled::Status(RunStatus::Cancelled)));
    assert_eq!(state.exposure().external_calls, 0);
    let id = &w.requests().unwrap()[0];
    let text = w.read(&format!("requests/{id}.md"));
    assert!(text.contains("\nstatus: cancelled\n") && text.contains("cancelled before"));
    let index = w.read("requests/INDEX.md");
    assert!(index.contains("| Find   errors | cancelled |"), "{index}");
}

#[test]
fn cancelling_leaves_a_request_that_was_taken() {
    let w = World::new();
    assert_eq!(w.process(|_| false).0, None);
    let id = w.requests().unwrap()[0].clone();
    w.set(&id, "running", "Dots", "");
    let taken = w.read(&format!("requests/{id}.md"));
    w.ledger().request_cancel("r", "owner", "stop").unwrap();
    // Returns instead of waiting for days, and changes nothing.
    let (settled, state) = w.process(|_| true);
    assert_eq!(settled, Some(Settled::Status(RunStatus::Cancelling)));
    assert_eq!(state.tasks["review"].state, TaskState::Running);
    assert_eq!(w.read(&format!("requests/{id}.md")), taken);
    // A late answer ends the run but is not used.
    w.answer(&id, &good());
    let (settled, state) = w.process(|_| true);
    assert_eq!(settled, Some(Settled::Status(RunStatus::Cancelled)));
    assert_eq!(state.tasks["review"].accepted_artifact, None);
}

#[test]
fn a_cancelled_run_never_files_a_request() {
    let w = World::new();
    let mut ledger = w.ledger();
    let caps = w.adapter().capabilities();
    ledger.claim_next("r", "w", &caps, 48 * HOUR).unwrap();
    ledger.request_cancel("r", "owner", "stop").unwrap();
    drop(ledger);
    let (settled, _) = w.process(|_| true);
    assert_eq!(settled, Some(Settled::Status(RunStatus::Cancelling)));
    assert!(w.requests().unwrap().is_empty());
}

#[test]
fn an_unanswered_request_ends_with_the_run_time() {
    let w = World::new();
    assert_eq!(w.process(|_| false).0, None);
    let id = w.requests().unwrap()[0].clone();
    w.set(&id, "running", "Dots", "");
    w.clock.advance(49 * HOUR);
    let (settled, state) = w.process(|_| true);
    // Whether the agent is still working is unknown, so the owner decides.
    assert_eq!(settled, Some(Settled::Status(RunStatus::Blocked)));
    let block = state.tasks["review"].block.as_ref().unwrap();
    assert_eq!(block.0, BlockKind::AmbiguousOutcome);
    assert_eq!(w.requests().unwrap().len(), 1);
}

#[test]
fn a_lost_connection_or_lost_race_does_not_duplicate_work() {
    let w = World::new();
    // The first push is refused, as when someone else pushes first.
    let hook = w.lounge().join("hooks/update");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(
        &hook,
        "#!/bin/sh\nif [ ! -f refused ]; then touch refused; exit 1; fi\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let away = w.dir.path().join("away");
    let (settled, state) = w.process(|n| {
        match n {
            0 => {
                assert!(w.lounge().join("refused").exists());
                assert_eq!(w.requests().unwrap().len(), 1);
                std::fs::rename(w.lounge(), &away).unwrap();
            }
            3 => {
                std::fs::rename(&away, w.lounge()).unwrap();
                w.answer(&w.requests().unwrap()[0], &good());
            }
            _ => {}
        }
        true
    });
    assert_eq!(settled, DONE);
    assert_eq!(state.tasks["review"].attempts, 1);
    assert_eq!(w.requests().unwrap().len(), 1);
}

#[test]
fn two_processes_file_one_request() {
    let w = World::new();
    // Both cloned the lounge before either filed anything.
    let (mut first, mut second) = (w.adapter(), w.adapter());
    let request = || TaskRequest {
        goal: "g".into(),
        sources: vec!["doc:a".into()],
        task: w.manifest().tasks[0].clone(),
        attempt: 1,
        dependencies: Default::default(),
        dependency_outputs: Default::default(),
        snapshots: [("doc:a".to_string(), TEXT.to_string())].into(),
        feedback: None,
        lead: None,
    };
    let key = sha256_hex(b"key");
    first.submit(request(), &key).unwrap();
    second.submit(request(), &key).unwrap();
    assert_eq!(w.requests().unwrap().len(), 1);
}

#[test]
fn waiting_adds_no_events() {
    let w = World::new();
    w.process(|n| n < 10);
    w.clock.advance(30 * HOUR);
    w.process(|n| n < 10);
    let events = w.ledger().events("r").unwrap();
    assert!(
        !events
            .iter()
            .any(|(_, e)| matches!(e, Event::LeaseRenewed { .. }))
    );
}

#[test]
fn an_unreachable_lounge_is_refused_at_once() {
    let w = World::new();
    let mut config = w.manifest().routing.lounge.unwrap();
    config.repository = w.dir.path().join("missing").to_str().unwrap().into();
    let error = LoungeAdapter::new(&config, w.clock.clone(), Duration::ZERO)
        .err()
        .unwrap();
    assert!(
        error.to_string().contains("cannot read and write"),
        "{error}"
    );
}

#[test]
fn manifests_cannot_claim_limits_the_lounge_does_not_have() {
    let w = World::new();
    assert!(w.clock.now_ms() == START);
    for (pointer, value, message) in [
        (
            "/budget/max_paid_usd",
            json!(1),
            "cannot limit tokens or USD",
        ),
        (
            "/budget/max_total_tokens",
            json!(9),
            "cannot limit tokens or USD",
        ),
        ("/budget/max_external_calls", json!(13), "must be 1-12"),
        (
            "/budget/max_runtime_seconds",
            json!(604_801),
            "must be 1-604800",
        ),
        (
            "/tasks/0/limits/max_external_calls",
            json!(2),
            "needs max_external_calls 1",
        ),
        ("/routing/lounge", json!(null), "routing.lounge is required"),
        ("/routing/lounge/timeout_hours", json!(49), "timeout_hours"),
        (
            "/routing/lounge/worker",
            json!("Dots\nstatus: completed"),
            "plain names",
        ),
        (
            "/routing/lounge/repository",
            json!("https://t@h/r"),
            "without credentials",
        ),
        ("/source_snapshots", json!([]), "needs an entry"),
        ("/data_classification", json!("private"), "public"),
    ] {
        let mut m = w.json();
        *m.pointer_mut(pointer).unwrap() = value;
        let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
        assert!(error.contains(message), "{pointer}: {error}");
    }
}
