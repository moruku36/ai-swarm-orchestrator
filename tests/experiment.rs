use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};
use swarm_orchestrator::experiment::{Experiment, Rubric, score};
use swarm_orchestrator::sha256_hex;
use swarm_orchestrator::verifier::WorkerOutput;

const PAPER: &str = "The system has five agents. It scores 38% on GAIA. Costs are high.";

fn arm(tasks: &[(&str, &[&str])]) -> Value {
    let mut m: Value = serde_json::from_str(include_str!("../examples/research-run.json")).unwrap();
    let source = m["sources"][0].clone();
    m["source_snapshots"] =
        json!([{"source": source, "path": "p.txt", "sha256": sha256_hex(PAPER.as_bytes())}]);
    m["tasks"] = tasks
        .iter()
        .map(|(id, deps)| {
            json!({"id": id, "role": "r", "depends_on": deps, "adapter": "mock", "output": "answer"})
        })
        .collect();
    m
}

fn rubric() -> Value {
    json!({"title": "t", "items": [
        {"id": "A", "topic": "x", "description": "five agents",
         "evidence": "The system has five agents.", "terms": [["five", "5"], ["agent"]]},
        {"id": "B", "topic": "y", "description": "GAIA score",
         "evidence": "scores 38%\non GAIA", "terms": [["gaia"], ["38%"]]}
    ]})
}

fn setup(change: impl Fn(&mut Value, &mut Value, &mut Value)) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut spec = json!({
        "schema_version": "experiment-1", "experiment_id": "e", "question": "q",
        "arms": [{"name": "solo", "manifest": "solo.json", "answer_task": "report"},
                 {"name": "team", "manifest": "team.json", "answer_task": "report"}],
        "repetitions": 2, "rubric": "rubric.json",
        "budget": {"max_external_calls": 0, "max_paid_usd": 0, "max_total_tokens": 0}
    });
    let mut team = arm(&[("read", &[]), ("report", &["read"])]);
    let mut facts = rubric();
    change(&mut spec, &mut team, &mut facts);
    for (name, value) in [
        ("e.json", &spec),
        ("solo.json", &arm(&[("report", &[])])),
        ("team.json", &team),
        ("rubric.json", &facts),
    ] {
        std::fs::write(dir.path().join(name), value.to_string()).unwrap();
    }
    std::fs::write(dir.path().join("p.txt"), PAPER).unwrap();
    dir
}

fn load_error(change: impl Fn(&mut Value, &mut Value, &mut Value)) -> String {
    let dir = setup(change);
    match Experiment::load(&dir.path().join("e.json")) {
        Ok(_) => panic!("accepted"),
        Err(e) => e.to_string(),
    }
}

fn swarm(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_swarm"))
        .current_dir(dir)
        .args(["--db", "e.db", "experiment"])
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn arms_that_differ_in_more_than_tasks_are_refused() {
    type Change = fn(&mut Value, &mut Value, &mut Value);
    let cases: &[(Change, &str)] = &[
        (|_, t, _| t["goal"] = json!("other"), "goal differs"),
        (
            |_, t, _| t["budget"]["max_runtime_seconds"] = json!(301),
            "budget differs",
        ),
        (
            |_, t, _| t["tasks"][1]["output"] = json!("easier"),
            "different output",
        ),
        (
            |s, _, _| s["arms"][1]["answer_task"] = json!("ghost"),
            "no task",
        ),
        (|s, _, _| s["repetitions"] = json!(6), "repetitions"),
        (
            |s, _, _| s["budget"]["max_paid_usd"] = json!(10.01),
            "budget must not exceed",
        ),
        (
            |_, _, r| r["items"][0]["evidence"] = json!("ten agents"),
            "evidence is not in the source",
        ),
        (
            |_, _, r| r["items"][0]["terms"] = json!([["five"], []]),
            "term group",
        ),
        (
            |_, _, r| r["items"][1]["id"] = json!("A"),
            "duplicate rubric",
        ),
    ];
    for (change, message) in cases {
        let error = load_error(change);
        assert!(error.contains(message), "{message}: {error}");
    }
}

#[test]
fn hash_covers_rubric_arms_and_caps() {
    let hash = |change: fn(&mut Value, &mut Value, &mut Value)| {
        let dir = setup(change);
        Experiment::load(&dir.path().join("e.json")).unwrap().hash
    };
    let original = hash(|_, _, _| {});
    assert_eq!(original, hash(|_, _, _| {}));
    assert_ne!(
        original,
        hash(|_, _, r| r["items"][0]["terms"] = json!([["five"]]))
    );
    assert_ne!(original, hash(|_, t, _| t["tasks"][0]["role"] = json!("z")));
    assert_ne!(
        original,
        hash(|s, _, _| s["budget"]["max_total_tokens"] = json!(1))
    );
}

#[test]
fn scoring_needs_every_group_in_one_claim() {
    let rubric: Rubric = serde_json::from_value(rubric()).unwrap();
    let met = |claims: Value| {
        let answer: WorkerOutput = serde_json::from_value(json!({"claims": claims})).unwrap();
        score(&rubric, &answer)
            .into_iter()
            .collect::<Vec<_>>()
            .join("")
    };
    let claim = |text: &str| json!({"text": text, "sources": []});
    // Oracle: both facts stated, in unusual typography.
    assert_eq!(
        met(json!([claim("FIVE\n Agents"), claim("38% on gaia")])),
        "AB"
    );
    // Negative controls: split across claims, only in a quote, or absent.
    assert_eq!(
        met(json!([claim("GAIA was used."), claim("It got 38%.")])),
        ""
    );
    assert_eq!(
        met(json!([{"text": "See the quote.", "sources": [], "quote": "five agents"}])),
        ""
    );
    assert_eq!(met(json!([])), "");
}

#[test]
fn mock_experiment_runs_all_arms_once_in_balanced_order() {
    let dir = setup(|_, _, _| {});
    let file = dir.path().join("e.json");
    let order: Vec<String> = Experiment::load(&file)
        .unwrap()
        .runs()
        .iter()
        .map(|r| r.manifest.run_id.clone())
        .collect();
    assert_eq!(order, ["e-solo-1", "e-team-1", "e-team-2", "e-solo-2"]);

    let first = swarm(dir.path(), &["run", "e.json", "--dry-run"]);
    let text = String::from_utf8(first.stdout).unwrap();
    assert_eq!(first.status.code(), Some(0), "{text}");
    assert!(text.contains("SIMULATED"));
    let again = swarm(dir.path(), &["run", "e.json", "--dry-run"]);
    assert_eq!(again.status.code(), Some(0));
    assert_eq!(text, String::from_utf8(again.stdout).unwrap());

    let report = swarm(dir.path(), &["report", "e.json", "--json"]);
    let report: Value = serde_json::from_slice(&report.stdout).unwrap();
    assert_eq!(report["runs"].as_array().unwrap().len(), 4);
    assert_eq!(report["arms"][1]["completed"], 2);

    let sheet = String::from_utf8(swarm(dir.path(), &["sheet", "e.json"]).stdout).unwrap();
    assert!(sheet.contains("## Answer 4"));
    for leak in ["solo", "team", "artifact:"] {
        assert!(!sheet.contains(leak), "sheet reveals '{leak}'");
    }
}

#[test]
fn live_flag_must_match_the_arms() {
    let dir = setup(|_, _, _| {});
    let args = ["run", "e.json", "--live", "--approve", "x"];
    assert_eq!(swarm(dir.path(), &args).status.code(), Some(1));
    assert!(!dir.path().join("e.db").exists());
}
