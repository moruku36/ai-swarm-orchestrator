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
            |_, t, _| {
                t["solo_first"] = t["tasks"][0].clone();
                t["solo_first"]["id"] = json!("solo");
            },
            "solo_first is not supported",
        ),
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

/// Adds two cases with one-item rubrics that replace the arms' own source.
fn with_cases(change: impl Fn(&mut Value)) -> tempfile::TempDir {
    let case = |name: &str, text: &str| {
        json!({"name": name, "rubric": format!("{name}.rubric.json"),
               "source": {"source": format!("doc:{name}"), "path": format!("{name}.txt"),
                          "sha256": sha256_hex(text.as_bytes())}})
    };
    let texts = [
        ("one", "Alpha is 1. Alpha is 2."),
        ("two", "Beta is 3. Beta is 4."),
    ];
    let dir = setup(|spec, _, _| {
        spec.as_object_mut().unwrap().remove("rubric");
        spec["cases"] = texts.iter().map(|(n, t)| case(n, t)).collect();
        change(spec);
    });
    for (name, text) in texts {
        let word = text.split(' ').next().unwrap();
        let rubric = json!({"title": "t", "items": [
            {"id": word, "topic": "x", "description": "d", "evidence": word, "terms": [[word]]}]});
        std::fs::write(dir.path().join(format!("{name}.txt")), text).unwrap();
        std::fs::write(
            dir.path().join(format!("{name}.rubric.json")),
            rubric.to_string(),
        )
        .unwrap();
    }
    dir
}

#[test]
fn cases_replace_the_source_and_are_reported_separately() {
    let dir = with_cases(|_| {});
    let experiment = Experiment::load(&dir.path().join("e.json")).unwrap();
    let runs = experiment.runs();
    let ids: Vec<_> = runs.iter().map(|r| r.manifest.run_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "e-one-solo-1",
            "e-one-team-1",
            "e-two-team-1",
            "e-two-solo-1",
            "e-one-team-2",
            "e-one-solo-2",
            "e-two-solo-2",
            "e-two-team-2"
        ]
    );
    assert_eq!(runs[2].manifest.sources, ["doc:two"]);
    assert_eq!(runs[2].snapshots, ["Beta is 3. Beta is 4."]);

    let out = swarm(dir.path(), &["run", "e.json", "--dry-run"]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("## Cases") && text.contains("| two Beta |"));
    let report = swarm(dir.path(), &["report", "e.json", "--json"]);
    let report: Value = serde_json::from_slice(&report.stdout).unwrap();
    assert_eq!(report["runs"][2]["case"], "two");
    assert_eq!(
        report["runs"][2]["unmatched"],
        report["runs"][2]["claims"].as_u64().unwrap()
            - report["runs"][2]["score"].as_u64().unwrap()
    );
    let sheet = String::from_utf8(swarm(dir.path(), &["sheet", "e.json"]).stdout).unwrap();
    let (first, second) = sheet.split_once("## Answer 5 (two)").unwrap();
    assert!(first.contains("] Alpha") && !first.contains("] Beta"));
    assert!(second.contains("] Beta") && !second.contains("] Alpha"));
}

#[test]
fn bad_cases_are_refused_before_anything_runs() {
    type Change = fn(&mut Value);
    let cases: &[(Change, &str)] = &[
        (|s| s["rubric"] = json!("rubric.json"), "either"),
        (|s| s["cases"] = json!([]), "either"),
        (
            |s| s["cases"][1]["source"]["sha256"] = json!("0".repeat(64)),
            "does not match its sha256",
        ),
        (
            |s| s["cases"][1]["rubric"] = json!("rubric.json"),
            "rubric length differs",
        ),
        (
            |s| s["cases"][1]["name"] = json!("one"),
            "duplicate case name",
        ),
        (|s| s["cases"][1]["name"] = json!("a b"), "not valid"),
        (
            |s| s["cases"][1]["rubric"] = json!("one.rubric.json"),
            "evidence is not in the source",
        ),
    ];
    for (change, message) in cases {
        let dir = with_cases(change);
        let error = match Experiment::load(&dir.path().join("e.json")) {
            Ok(_) => panic!("accepted: {message}"),
            Err(e) => e.to_string(),
        };
        assert!(error.contains(message), "{message}: {error}");
    }
}

#[test]
fn limitations_count_only_if_the_rubric_says_so() {
    let answer: WorkerOutput =
        serde_json::from_value(json!({"claims": [], "limitations": ["five agents"]})).unwrap();
    let mut value = rubric();
    let score_of = |v: &Value| score(&serde_json::from_value(v.clone()).unwrap(), &answer).len();
    assert_eq!(score_of(&value), 0);
    value["score_limitations"] = json!(true);
    assert_eq!(score_of(&value), 1);
}

/// Planted errors, each worded as a worker might. Every wording must meet its
/// own item and no other.
fn check_wordings(folder: &str, runs: usize, wordings: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("experiments")
        .join(folder);
    let experiment = Experiment::load(&dir.join("experiment.json")).unwrap();
    assert_eq!(experiment.runs().len(), runs);
    let mut seen = std::collections::BTreeSet::new();
    for line in wordings.lines() {
        let [case, id, text] = line.splitn(3, " | ").collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let file = std::fs::read_to_string(dir.join(format!("{case}.rubric.json"))).unwrap();
        let rubric: Rubric = serde_json::from_str(&file).unwrap();
        let answer: WorkerOutput =
            serde_json::from_value(json!({"claims": [{"text": text, "sources": []}]})).unwrap();
        let met: Vec<_> = score(&rubric, &answer).into_iter().collect();
        let expected: &[&str] = if id == "-" { &[] } else { &[id] };
        assert_eq!(met, expected, "{line}");
        if id != "-" {
            seen.insert(format!("{case} {id}"));
        }
    }
    assert_eq!(seen.len(), 30);
}

#[test]
fn error_finding_rubrics_tell_the_planted_errors_apart() {
    let wordings = include_str!("data/error-finding-wordings.txt");
    check_wordings("error-finding", 18, wordings);
}

#[test]
fn hard_task_rubrics_tell_the_planted_errors_apart() {
    check_wordings(
        "hard-tasks",
        9,
        include_str!("data/hard-tasks-wordings.txt"),
    );
}

#[test]
fn one_arm_is_enough_to_measure_difficulty() {
    let dir = setup(|spec, _, _| {
        spec["arms"].as_array_mut().unwrap().pop();
    });
    let out = swarm(dir.path(), &["run", "e.json", "--dry-run"]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("| solo | 2/2 |") && !text.contains("Paired"));
    let error = load_error(|spec, _, _| spec["arms"] = json!([]));
    assert!(error.contains("no arms"), "{error}");
}
