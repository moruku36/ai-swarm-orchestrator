//! Runs in which an agent plans the work and gives the answer, with mock workers.

use std::rc::Rc;

use serde_json::{Value, json};
use swarm_orchestrator::adapter::{Fault, MockAdapter};
use swarm_orchestrator::clock::ManualClock;
use swarm_orchestrator::event::{BlockKind, Event, Resolution};
use swarm_orchestrator::ledger::Ledger;
use swarm_orchestrator::manifest::Manifest;
use swarm_orchestrator::report::RunReport;
use swarm_orchestrator::scheduler::{Scheduler, Settled};
use swarm_orchestrator::sha256_hex;
use swarm_orchestrator::state::{RunState, RunStatus, TaskState};

const LEASE: u64 = 1_000;
const TEXTS: [(&str, &str); 2] = [
    ("doc:a", "The pilot covered forty wards in two cities."),
    ("doc:b", "The summary says that fifty wards took part."),
];
const COMPLETED: Settled = Settled::Status(RunStatus::Completed);
const BLOCKED: Settled = Settled::Status(RunStatus::Blocked);
const FAILED: Settled = Settled::Status(RunStatus::Failed);

fn value() -> Value {
    let snapshots = TEXTS
        .map(|(id, text)| json!({"source": id, "path": id, "sha256": sha256_hex(text.as_bytes())}));
    json!({
        "schema_version": "0.3-proposal", "run_id": "r", "mode": "dry_run",
        "goal": "test", "data_classification": "synthetic",
        "sources": ["doc:a", "doc:b"], "source_snapshots": snapshots,
        "budget": {
            "max_external_calls": 0, "max_paid_usd": 0, "max_total_tokens": 1000,
            "max_concurrent_workers": 2, "max_review_rounds": 1, "max_runtime_seconds": 300,
            "reservation_policy": "atomic_reservation_and_reconciliation",
            "unknown_usage": "hold_reservation"
        },
        "routing": {
            "allow_fallback": false, "adapters": ["mock"], "allow_external_side_effects": false,
            "mode": "deterministic_baseline_shadow_scoring", "replay_recorded_decisions": true
        },
        "lead": {
            "id": "lead", "adapter": "mock", "max_plans": 2,
            "workers": {"adapter": "mock", "max_tasks": 4, "limits": {"max_tokens": 100}},
            "final_check": {"max_tokens": 100}
        },
        "tasks": [],
        "approval": {"live_run": false, "publish": false, "change_permissions": false, "submit": false}
    })
}

fn with(changes: &[(&str, Value)]) -> Manifest {
    let mut m = value();
    for (pointer, new) in changes {
        *m.pointer_mut(pointer).unwrap() = new.clone();
    }
    Manifest::from_json(&m.to_string()).unwrap()
}

struct Lab {
    dir: tempfile::TempDir,
    clock: Rc<ManualClock>,
    ledger: Ledger,
}

impl Lab {
    fn empty() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let clock = Rc::new(ManualClock::new(1_000_000));
        let ledger = Ledger::open(&dir.path().join("t.db"), clock.clone()).unwrap();
        Self { dir, clock, ledger }
    }

    fn new(m: &Manifest) -> Self {
        let mut lab = Self::empty();
        let texts = TEXTS.map(|(_, text)| text.to_string());
        lab.ledger.create_run(m, &texts).unwrap();
        lab
    }

    fn adapter(&self) -> MockAdapter {
        MockAdapter::new(self.clock.clone(), 50)
    }

    fn drive(&mut self, adapter: &mut MockAdapter) -> Settled {
        let clock = self.clock.clone();
        Scheduler::new(&mut self.ledger, adapter, "r", "w", LEASE)
            .run(|d| clock.advance(d.as_millis() as u64))
            .unwrap()
    }

    fn state(&self) -> RunState {
        self.ledger.load("r").unwrap()
    }

    fn report(&self) -> String {
        RunReport::new(&self.ledger, "r").unwrap().markdown()
    }
}

fn plan(tasks: Value) -> String {
    json!({"decision": "plan", "reason": "because", "tasks": tasks}).to_string()
}

fn task(id: &str, depends_on: &[&str]) -> Value {
    json!({"id": id, "role": "reader", "output": "findings", "depends_on": depends_on})
}

fn answer(quote: &str) -> String {
    json!({"decision": "answer", "reason": "read it", "answer": {"claims": [
        {"text": "Forty or fifty?", "sources": ["doc:b"], "quote": quote}
    ]}})
    .to_string()
}

#[test]
fn the_lead_plans_then_answers_and_the_answer_is_checked() {
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = lab.adapter();
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    assert_eq!(
        adapter.dispatched(),
        ["lead-1", "read-1", "read-2", "lead-2", "lead-check"]
    );
    let state = lab.state();
    assert_eq!(state.answer.as_deref(), Some("lead-2"));
    let one = Some(vec!["doc:a".to_string()]);
    assert_eq!(state.spec("read-1").unwrap().sources, one);
    // The checker reads the answer and every source, not the workers' notes.
    let check = state.spec("lead-check").unwrap();
    assert_eq!(
        (&check.depends_on, &check.sources),
        (&vec!["lead-2".into()], &None)
    );

    let briefs = adapter.briefs();
    assert_eq!((briefs[0].room, briefs[0].plans_left), (4, 2));
    assert_eq!((briefs[1].room, briefs[1].plans_left), (2, 1));
    let report = lab.report();
    let position = |part| {
        report
            .find(part)
            .unwrap_or_else(|| panic!("{part}\n{report}"))
    };
    assert!(position("## Answer") < position("## Independent check"));
    assert!(position("## Independent check") < position("## Tasks"));
    assert!(position("- Decision: asked for read-1, read-2:") > position("## Tasks"));
}

#[test]
fn the_lead_may_answer_without_workers() {
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = lab.adapter().with_output("lead-1", 1, answer(TEXTS[1].1));
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    assert_eq!(adapter.dispatched(), ["lead-1", "lead-check"]);
}

#[test]
fn a_run_without_a_check_says_so() {
    let mut m = value();
    m["lead"].as_object_mut().unwrap().remove("final_check");
    let mut lab = Lab::new(&Manifest::from_json(&m.to_string()).unwrap());
    let mut adapter = lab.adapter();
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    assert!(lab.state().checks.is_empty());
    assert!(lab.report().contains("The answer is unchecked."));
}

#[test]
fn decisions_outside_the_approved_scope_start_nothing() {
    let mut other_source = task("a", &[]);
    other_source["sources"] = json!(["doc:c"]);
    let mut own_limits = task("a", &[]);
    own_limits["limits"] = json!({"max_tokens": 100_000});
    let mut nothing = task("a", &[]);
    nothing["sources"] = json!([]);
    let mut long = task("a", &[]);
    long["output"] = json!("x".repeat(2001));
    let mut blank = task("a", &[]);
    blank["role"] = json!(" ");
    let many: Vec<Value> = (0..5).map(|n| task(&format!("t{n}"), &[])).collect();
    for (output, message) in [
        (plan(json!([])), "needs 1 to 4"),
        (plan(json!(many)), "needs 1 to 4"),
        (plan(json!([task("a", &[]), task("a", &[])])), "same id"),
        (plan(json!([task("a b", &[])])), "task id is not"),
        (plan(json!([task("lead-1", &[])])), "this id is taken"),
        (plan(json!([task("lead-check", &[])])), "this id is taken"),
        (plan(json!([task("a", &["b"])])), "depends_on may only name"),
        (
            plan(json!([task("a", &["lead-1"])])),
            "depends_on may only name",
        ),
        (
            plan(json!([task("a", &["b"]), task("b", &["a"])])),
            "in a circle",
        ),
        (plan(json!([other_source])), "exact source ids"),
        (plan(json!([own_limits])), "unknown field `limits`"),
        (plan(json!([nothing])), "nothing to read"),
        (plan(json!([long])), "output needs 1 to 2000"),
        (plan(json!([blank])), "role needs 1 to 200"),
        (
            answer("The summary says that sixty wards took part."),
            "does not appear",
        ),
        ("{\"claims\": []}".into(), "required format"),
    ] {
        let mut lab = Lab::new(&with(&[]));
        let mut adapter = lab
            .adapter()
            .with_output("lead-1", 1, output.clone())
            .with_output("lead-1", 2, output);
        assert_eq!(lab.drive(&mut adapter), BLOCKED, "{message}");
        assert_eq!(adapter.dispatched(), ["lead-1", "lead-1"]);
        let (kind, reason) = lab.state().tasks["lead-1"].block.clone().unwrap();
        assert_eq!(kind, BlockKind::InvalidDecision);
        assert!(reason.contains(message), "{message}: {reason}");
    }
}

#[test]
fn a_decision_is_not_evidence_for_a_worker() {
    let again = plan(json!([task("a", &["lead-1"])]));
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = lab
        .adapter()
        .with_output("lead-2", 1, again.clone())
        .with_output("lead-2", 2, again);
    assert_eq!(lab.drive(&mut adapter), BLOCKED);
    let (_, reason) = lab.state().tasks["lead-2"].block.clone().unwrap();
    assert!(reason.contains("depends_on may only name"), "{reason}");
}

#[test]
fn a_corrected_plan_is_used() {
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = lab
        .adapter()
        .with_output("lead-1", 1, plan(json!([task("a", &["b"])])));
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    assert_eq!(lab.state().tasks["lead-1"].revisions, 1);
}

#[test]
fn a_task_too_large_for_a_worker_is_sent_back() {
    let small = with(&[
        ("/lead/workers/limits/max_tokens", json!(30)),
        ("/lead/final_check/max_tokens", json!(100)),
    ]);
    let mut lab = Lab::new(&small);
    // Both sources together need about 44 tokens, one of them 22.
    let mut adapter = lab
        .adapter()
        .with_output("lead-1", 1, plan(json!([task("a", &[])])));
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    let error = lab.state().tasks["lead-1"].last_error.clone().unwrap();
    assert!(error.contains("give it fewer sources"), "{error}");
}

#[test]
fn a_check_that_cannot_read_the_sources_is_refused_at_the_start() {
    let m = with(&[("/lead/final_check/max_tokens", json!(30))]);
    let texts = TEXTS.map(|(_, text)| text.to_string());
    let error = Lab::empty().ledger.create_run(&m, &texts).unwrap_err();
    assert!(error.to_string().contains("lead.final_check"), "{error}");
}

#[test]
fn the_lead_hears_about_missing_results_and_can_plan_again() {
    let mut lab = Lab::new(&with(&[]));
    let first = plan(json!([task("a", &[]), task("b", &[]), task("c", &["b"])]));
    let mut adapter = lab
        .adapter()
        .with_output("lead-1", 1, first)
        .with_fault("b", 1, Fault::NoEvidence)
        .with_fault("b", 2, Fault::NoEvidence)
        .with_output("lead-2", 1, plan(json!([task("d", &["a"])])));
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    assert_eq!(
        adapter.dispatched(),
        [
            "lead-1",
            "a",
            "b",
            "b",
            "lead-2",
            "d",
            "lead-3",
            "lead-check"
        ]
    );
    let briefs = adapter.briefs();
    let rejected: Vec<&str> = briefs[1]
        .rejected
        .iter()
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(rejected, ["b", "c"]);
    assert!(briefs[1].rejected[0].1.contains("cites no source"));
    assert!(briefs[1].rejected[1].1.contains("an input is missing"));
    // Both plans are used up, so the third turn can only answer.
    assert_eq!(briefs[2].room, 0);
    let last = lab.state().spec("lead-3").unwrap().depends_on.clone();
    assert_eq!(last, ["a", "b", "c", "d"]);
    assert!(
        lab.report()
            .contains("not started, because an input is missing")
    );
}

#[test]
fn a_task_may_not_build_on_a_rejected_result() {
    let mut lab = Lab::new(&with(&[]));
    let again = plan(json!([task("c", &["b"])]));
    let mut adapter = lab
        .adapter()
        .with_output("lead-1", 1, plan(json!([task("a", &[]), task("b", &[])])))
        .with_fault("b", 1, Fault::Fail)
        .with_output("lead-2", 1, again.clone())
        .with_output("lead-2", 2, again);
    assert_eq!(lab.drive(&mut adapter), BLOCKED);
    assert!(!adapter.dispatched().contains(&"c"));
}

#[test]
fn after_the_last_plan_only_an_answer_is_accepted() {
    let mut lab = Lab::new(&with(&[("/lead/max_plans", json!(1))]));
    let mut adapter = lab
        .adapter()
        .with_output("lead-2", 1, plan(json!([task("more", &[])])));
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    let state = lab.state();
    let error = state.tasks["lead-2"].last_error.as_ref().unwrap();
    assert!(error.contains("give the final answer"), "{error}");
    assert!(!state.tasks.contains_key("more"));
}

#[test]
fn an_outage_does_not_ask_the_lead_again() {
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = lab
        .adapter()
        .with_fault("read-1", 1, Fault::RefuseSubmit)
        .with_fault("read-2", 1, Fault::Fail);
    assert_eq!(lab.drive(&mut adapter), FAILED);
    assert_eq!(adapter.dispatched(), ["lead-1", "read-2"]);
}

#[test]
fn an_unknown_outcome_waits_for_the_owner() {
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = lab
        .adapter()
        .with_fault("read-1", 1, Fault::LoseContact)
        .with_fault("read-1", 2, Fault::LoseContact);
    assert_eq!(lab.drive(&mut adapter), BLOCKED);
    assert!(!adapter.dispatched().contains(&"lead-2"));
    let retry = |lab: &mut Lab, task: &str| {
        lab.ledger
            .resolve("r", task, Resolution::Retry, "owner", "ok")
    };
    retry(&mut lab, "read-1").unwrap();
    let mut adapter = lab.adapter();
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
}

#[test]
fn a_task_the_lead_has_moved_past_cannot_be_retried() {
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = (1..=2).fold(lab.adapter(), |a, n| {
        a.with_fault("read-1", n, Fault::NoEvidence)
    });
    let clock = lab.clock.clone();
    let mut other = Ledger::open(&lab.dir.path().join("t.db"), clock.clone()).unwrap();
    let mut refused = 0;
    let mut retry = || {
        let error = other
            .resolve("r", "read-1", Resolution::Retry, "owner", "ok")
            .unwrap_err();
        assert!(error.to_string().contains("moved on"), "{error}");
        refused += 1;
    };
    let viewer = Ledger::open(&lab.dir.path().join("t.db"), clock.clone()).unwrap();
    let settled = Scheduler::new(&mut lab.ledger, &mut adapter, "r", "w", LEASE)
        .run(|d| {
            // The lead is already thinking about the results without read-1.
            let tasks = viewer.load("r").unwrap().tasks;
            if tasks.get("lead-2").map(|t| t.state) == Some(TaskState::Running) {
                retry();
            }
            clock.advance(d.as_millis() as u64);
        })
        .unwrap();
    assert_eq!(settled, COMPLETED);
    retry();
    assert!(refused > 1);
    let state = lab.state();
    assert_eq!(state.tasks["read-1"].state, TaskState::Blocked);
    assert_eq!(state.status(), RunStatus::Completed);
}

#[test]
fn workers_cannot_use_up_what_the_lead_needs() {
    // Tokens of the lead are free here, so the check's share is what is kept:
    // two attempts at 100. That leaves 250 for workers, or two tasks.
    let mut lab = Lab::new(&with(&[("/budget/max_total_tokens", json!(450))]));
    let mut adapter = (1..=2).fold(lab.adapter(), |a, n| {
        a.with_fault("read-1", n, Fault::UnknownUsage)
            .with_fault("read-2", n, Fault::NoEvidence)
            .with_fault("lead-check", n, Fault::UnknownUsage)
    });
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    assert_eq!(adapter.briefs()[0].room, 2);
    // read-1 holds 100 and read-2 used 50, so its revision still fits.
    assert_eq!(lab.state().tasks["read-2"].attempts, 2);
    assert!(lab.state().exposure().tokens <= 450);

    // With 50 fewer it does not. The lead goes on without read-2.
    let mut lab = Lab::new(&with(&[("/budget/max_total_tokens", json!(400))]));
    let mut adapter = lab
        .adapter()
        .with_fault("read-1", 1, Fault::UnknownUsage)
        .with_fault("read-2", 1, Fault::NoEvidence);
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    let state = lab.state();
    let block = state.tasks["read-2"].block.as_ref().unwrap();
    assert_eq!(block.0, BlockKind::Budget);
    assert_eq!(state.tasks["lead-check"].state, TaskState::Accepted);
}

#[test]
fn a_check_that_gives_nothing_waits_for_the_owner() {
    for (fault, attempts, kind) in [
        (Fault::NoEvidence, 2, BlockKind::MissingEvidence),
        (Fault::Fail, 1, BlockKind::AttemptFailed),
    ] {
        let mut lab = Lab::new(&with(&[]));
        let mut adapter =
            (1..=attempts).fold(lab.adapter(), |a, n| a.with_fault("lead-check", n, fault));
        assert_eq!(lab.drive(&mut adapter), BLOCKED);
        let block = lab.state().tasks["lead-check"].block.clone().unwrap();
        assert_eq!(block.0, kind);
        let report = lab.report();
        assert!(report.contains("[simulated] lead-2 produced"));
        assert!(report.contains("The answer is unchecked."), "{report}");

        // The answer is not asked for again.
        let retry = Resolution::Retry;
        lab.ledger
            .resolve("r", "lead-check", retry, "owner", "try again")
            .unwrap();
        let mut adapter = lab.adapter();
        assert_eq!(lab.drive(&mut adapter), COMPLETED);
        assert_eq!(adapter.dispatched(), ["lead-check"]);
        assert!(!lab.report().contains("unchecked"));
    }
}

#[test]
fn the_owner_may_give_up_on_a_failed_check() {
    let mut lab = Lab::new(&with(&[]));
    let mut adapter = lab.adapter().with_fault("lead-check", 1, Fault::Fail);
    assert_eq!(lab.drive(&mut adapter), BLOCKED);
    lab.ledger.request_cancel("r", "owner", "enough").unwrap();
    let state = lab.state();
    assert_eq!(state.status(), RunStatus::Cancelled);
    assert!(lab.report().contains("[simulated] lead-2 produced"));
}

fn split(changes: &[(&str, Value)]) -> Manifest {
    let mut m = value();
    m["lead"]["check_tasks"] = json!(2);
    for (pointer, new) in changes {
        *m.pointer_mut(pointer).unwrap() = new.clone();
    }
    Manifest::from_json(&m.to_string()).unwrap()
}

#[test]
fn several_checks_share_the_sources() {
    let mut lab = Lab::new(&split(&[]));
    let mut adapter = lab.adapter();
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    let state = lab.state();
    assert_eq!(state.checks, ["lead-check-1", "lead-check-2"]);
    for (id, source) in [("lead-check-1", "doc:a"), ("lead-check-2", "doc:b")] {
        let spec = state.spec(id).unwrap();
        assert_eq!(spec.sources, Some(vec![source.to_string()]));
        assert_eq!(spec.depends_on, ["lead-2"]);
        // One checker also takes the claims that rest on workers' notes only.
        assert_eq!(spec.output.contains("`artifact:`"), id == "lead-check-1");
    }
    let report = lab.report();
    let (checks, tasks) = (
        report.find("## Independent check").unwrap(),
        report.find("## Tasks").unwrap(),
    );
    for id in ["lead-check-1", "lead-check-2"] {
        let produced = format!("[simulated] {id} produced");
        assert_eq!(report.matches(&produced).count(), 1, "{report}");
        assert!((checks..tasks).contains(&report.find(&produced).unwrap()));
    }
}

#[test]
fn one_failed_check_leaves_the_others_standing() {
    let mut lab = Lab::new(&split(&[]));
    let mut adapter = lab.adapter().with_fault("lead-check-1", 1, Fault::Fail);
    assert_eq!(lab.drive(&mut adapter), BLOCKED);
    assert_eq!(lab.state().tasks["lead-check-2"].state, TaskState::Accepted);
    let report = lab.report();
    assert!(report.contains("[simulated] lead-check-2 produced"));
    let missing = "`lead-check-1` is Blocked. Its part of the answer is unchecked.";
    assert!(report.contains(missing), "{report}");
}

#[test]
fn a_repeated_check_leaves_room_for_the_others() {
    // One worker at a time. Two workers hold or use 100 each, so 200 is left:
    // a first try of each check, but no second one before both have started.
    let mut lab = Lab::new(&split(&[
        ("/budget/max_concurrent_workers", json!(1)),
        ("/budget/max_total_tokens", json!(500)),
    ]));
    let mut adapter = (1..=2).fold(lab.adapter(), |a, n| {
        a.with_fault("read-1", n, Fault::UnknownUsage)
            .with_fault("read-2", n, Fault::UnknownUsage)
            .with_fault("lead-check-1", n, Fault::UnknownUsage)
    });
    let _ = lab.drive(&mut adapter);
    let state = lab.state();
    assert_eq!(state.tasks["lead-check-2"].state, TaskState::Accepted);
    assert!(state.exposure().tokens <= 500);
}

#[test]
fn split_checks_need_less_room_per_task() {
    // Each source takes 22 tokens to read twice, so both need more than 30.
    let limit = ("/lead/final_check/max_tokens", json!(30));
    let texts = TEXTS.map(|(_, text)| text.to_string());
    let whole = Lab::empty()
        .ledger
        .create_run(&with(std::slice::from_ref(&limit)), &texts);
    assert!(whole.is_err());
    Lab::empty()
        .ledger
        .create_run(&split(&[limit]), &texts)
        .unwrap();
}

#[test]
fn events_of_older_runs_still_replay() {
    let one = json!({"id": "x-check", "role": "r", "depends_on": ["x-1"], "adapter": "mock", "output": "o"});
    for (check, count) in [(one, 1), (Value::Null, 0)] {
        let old =
            json!({"type": "answer_accepted", "task": "x-1", "artifact": "a", "check": check});
        let Event::AnswerAccepted { checks, .. } = serde_json::from_value(old).unwrap() else {
            panic!()
        };
        assert_eq!(checks.len(), count);
    }
    let old = r#"{"type":"attempt_failed","task":"t","fence":1,"reason":"r","usage":null}"#;
    let event: Event = serde_json::from_str(old).unwrap();
    assert!(matches!(
        event,
        Event::AttemptFailed {
            owner_decides: false,
            ..
        }
    ));
    assert_eq!(serde_json::to_string(&event).unwrap(), old);
}

#[test]
fn the_number_of_checks_is_part_of_the_scope() {
    let hash = |m: &Manifest| m.scope_hash().unwrap();
    let mut one = value();
    one["lead"]["check_tasks"] = json!(1);
    let one = Manifest::from_json(&one.to_string()).unwrap();
    // Writing down the default keeps the hash of earlier manifests.
    assert_eq!(hash(&one), hash(&with(&[])));
    assert_ne!(hash(&split(&[])), hash(&one));

    let mut none = value();
    none["lead"].as_object_mut().unwrap().remove("final_check");
    for (mut m, n) in [(value(), 0), (value(), 3), (none, 2)] {
        m["lead"]["check_tasks"] = json!(n);
        let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
        assert!(error.contains("lead.check_tasks"), "{error}");
    }
}

#[test]
fn cancelling_stops_every_phase() {
    for stop_at in ["lead-1", "read-1", "lead-2", "lead-check"] {
        let mut lab = Lab::new(&with(&[]));
        let mut adapter = lab.adapter();
        let clock = lab.clock.clone();
        let mut other = Ledger::open(&lab.dir.path().join("t.db"), clock.clone()).unwrap();
        let settled = Scheduler::new(&mut lab.ledger, &mut adapter, "r", "w", LEASE)
            .run(|d| {
                let state = other.load("r").unwrap();
                let task = state.tasks.get(stop_at);
                if task.is_some_and(|t| t.state == TaskState::Running) {
                    other.request_cancel("r", "owner", "stop").unwrap();
                }
                clock.advance(d.as_millis() as u64);
            })
            .unwrap();
        assert_eq!(settled, Settled::Status(RunStatus::Cancelled), "{stop_at}");
        assert_eq!(
            adapter.dispatched().contains(&"lead-check"),
            stop_at == "lead-check"
        );
    }
}

/// Two plans, a rejected task and a corrected decision, so that every kind of
/// event is followed by a crash.
fn eventful(lab: &Lab) -> MockAdapter {
    (1..=3).fold(lab.adapter(), |a, n| {
        let bad = if n == 1 {
            task("d", &["b"])
        } else {
            task("d", &["a"])
        };
        a.with_output("lead-1", n, plan(json!([task("a", &[]), task("b", &[])])))
            .with_fault("b", n, Fault::NoEvidence)
            .with_output("lead-2", n, plan(json!([bad])))
    })
}

#[test]
fn a_led_run_survives_a_crash_at_every_event() {
    for manifest in [with(&[]), split(&[])] {
        crash_at_every_event(&manifest);
    }
}

fn crash_at_every_event(manifest: &Manifest) {
    let mut lab = Lab::new(manifest);
    let mut adapter = eventful(&lab);
    assert_eq!(lab.drive(&mut adapter), COMPLETED);
    let full = lab.ledger.events("r").unwrap().len();
    for keep in 1..=full {
        let mut crashed = Lab::empty();
        let path = |lab: &Lab| lab.dir.path().join("t.db");
        let conn = rusqlite::Connection::open(path(&crashed)).unwrap();
        conn.execute("ATTACH ?1 AS src", [path(&lab).to_str().unwrap()])
            .unwrap();
        let copy = "INSERT INTO events SELECT * FROM src.events WHERE seq <= ?1";
        conn.execute(copy, [keep as i64]).unwrap();
        conn.execute("INSERT INTO artifacts SELECT * FROM src.artifacts", [])
            .unwrap();
        let before = crashed.state();
        crashed.clock.advance(3_600_000);
        let mut adapter = eventful(&crashed);
        assert_eq!(crashed.drive(&mut adapter), COMPLETED, "after event {keep}");
        let after = crashed.state();
        // Accepted plans are replayed, not asked for again.
        for (id, task) in &before.tasks {
            if task.state == TaskState::Accepted {
                assert_eq!(&after.tasks[id], task);
                assert!(!adapter.dispatched().contains(&id.as_str()), "{id}");
            }
        }
        assert_eq!(after.turns, ["lead-1", "lead-2", "lead-3"]);
        let events = crashed.ledger.events("r").unwrap();
        let count = |f: fn(&Event) -> bool| events.iter().filter(|(_, e)| f(e)).count();
        assert_eq!(count(|e| matches!(e, Event::PlanAccepted { .. })), 2);
        assert_eq!(count(|e| matches!(e, Event::AnswerAccepted { .. })), 1);
    }
}

#[test]
fn manifests_with_a_lead_are_validated() {
    let mut live = value();
    live["mode"] = json!("live");
    live["budget"]["max_external_calls"] = json!(12);
    live["budget"]["max_paid_usd"] = json!(3);
    live["budget"]["max_total_tokens"] = json!(500_000);
    live["budget"]["max_runtime_seconds"] = json!(3 * 86_400);
    live["routing"]["adapters"] = json!(["agent-lounge", "claude-cli"]);
    live["routing"]["model"] = json!("claude-x");
    live["routing"]["lounge"] = json!({
        "repository": "https://example.org/l", "requester": "Swarm", "worker": "Dots",
        "timeout_hours": 24
    });
    let limits = json!({"max_tokens": 50_000, "max_external_calls": 1, "max_paid_usd": 0.4});
    live["lead"]["adapter"] = json!("agent-lounge");
    live["lead"]["workers"] = json!({"adapter": "claude-cli", "max_tasks": 4, "limits": limits});
    live["lead"]["final_check"] = limits;
    Manifest::from_json(&live.to_string()).unwrap();

    let one = json!({"id": "x", "role": "r", "depends_on": [], "adapter": "mock", "output": "o"});
    for (base, pointer, new, message) in [
        (value(), "/tasks", json!([one]), "must have empty tasks"),
        (
            value(),
            "/lead/max_plans",
            json!(0),
            "lead.max_plans must be 1-3",
        ),
        (
            value(),
            "/lead/max_plans",
            json!(4),
            "lead.max_plans must be 1-3",
        ),
        (
            value(),
            "/lead/workers/max_tasks",
            json!(9),
            "max_tasks must be 1-8",
        ),
        (value(), "/lead/id", json!("a b"), "lead.id must be"),
        (
            value(),
            "/lead/adapter",
            json!("agent-lounge"),
            "lead.adapter must be 'mock'",
        ),
        (
            value(),
            "/budget/max_total_tokens",
            json!(299),
            "cannot pay for",
        ),
        (
            live.clone(),
            "/lead/adapter",
            json!("claude-cli"),
            "lead.adapter must be 'agent-lounge'",
        ),
        (
            live.clone(),
            "/lead/workers/adapter",
            json!("agent-lounge"),
            "lead.workers.adapter",
        ),
        (
            live.clone(),
            "/lead/workers/limits/max_paid_usd",
            json!(0),
            "lead.workers: a live task",
        ),
        (
            live.clone(),
            "/lead/final_check/max_external_calls",
            json!(0),
            "lead.final_check: a live",
        ),
        (
            live.clone(),
            "/routing/adapters",
            json!(["claude-cli"]),
            "routing.adapters must be",
        ),
        (
            live.clone(),
            "/routing/lounge",
            Value::Null,
            "routing.lounge is required",
        ),
        (
            live.clone(),
            "/routing/model",
            Value::Null,
            "routing.model must be",
        ),
        (
            live.clone(),
            "/budget/max_external_calls",
            json!(5),
            "cannot pay for",
        ),
        (live, "/budget/max_paid_usd", json!(5.5), "at most 5"),
    ] {
        let mut m = base;
        *m.pointer_mut(pointer).unwrap() = new;
        let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
        assert!(error.contains(message), "{message}: {error}");
    }
}
