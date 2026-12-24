use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const RUN: &str = "public-paper-pilot-001";

fn swarm(db: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_swarm"));
    c.current_dir(env!("CARGO_MANIFEST_DIR"))
        .arg("--db")
        .arg(db)
        .args(args);
    c
}

fn output(db: &Path, args: &[&str]) -> (Option<i32>, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = swarm(db, args).output().unwrap();
    let text = String::from_utf8_lossy(&stdout) + String::from_utf8_lossy(&stderr);
    (status.code(), text.into_owned())
}

fn wait_for(db: &Path, needle: &str) {
    let start = Instant::now();
    while !output(db, &["status", RUN]).1.contains(needle) {
        assert!(start.elapsed() < Duration::from_secs(20), "no '{needle}'");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn live_runs_and_missing_ledgers_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("s.db");
    let (code, text) = output(&db, &["run", "examples/research-run.json"]);
    assert_eq!(code, Some(2), "{text}");
    assert!(text.contains("--dry-run"));
    assert_eq!(output(&db, &["status", RUN]).0, Some(1));
    assert_eq!(
        output(&db, &["plan", "examples/research-run.json"]).0,
        Some(0)
    );
    assert!(!db.exists());
}

#[test]
fn killed_run_continues_in_a_new_process() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("s.db");
    let args = ["run", "examples/research-run.json", "--dry-run"];
    let mut child = swarm(&db, &args)
        .args(["--mock-delay-ms", "1000"])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    wait_for(&db, "method           Running");
    child.kill().unwrap();
    child.wait().unwrap();

    let (code, text) = output(&db, &args);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("scope            Accepted   attempts=1"));
    assert!(text.contains("method           Accepted   attempts=2"));
    let (_, report) = output(&db, &["report", RUN]);
    assert!(report.contains("SIMULATED"));
}

#[test]
fn cancel_from_another_process_stops_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("s.db");
    let mut child = swarm(&db, &["run", "examples/research-run.json", "--dry-run"])
        .args(["--mock-delay-ms", "60000"])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    wait_for(&db, "Running");
    let (code, text) = output(&db, &["cancel", RUN, "--reason", "test"]);
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(child.wait().unwrap().code(), Some(3));
    assert!(
        output(&db, &["status", RUN])
            .1
            .contains("Cancelled (simulated)")
    );
}

#[test]
fn solo_first_example_runs_one_worker_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("s.db");
    let file = "examples/solo-first.json";
    let (code, plan) = output(&db, &["plan", file]);
    assert_eq!(code, Some(0), "{plan}");
    assert!(plan.contains("First:  solo, alone.") && !plan.contains("may exceed"));
    let (code, text) = output(&db, &["run", file, "--dry-run"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("solo             Accepted   attempts=1"));
    assert!(text.contains("report           Planned    attempts=0  not needed"));
}

#[test]
fn led_example_plans_answers_and_checks() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("s.db");
    let file = "examples/dots-led.json";
    let (code, plan) = output(&db, &["plan", file]);
    assert_eq!(code, Some(0), "{plan}");
    assert!(plan.contains("the mock lead plans the work, at most 2 times"));
    assert!(plan.contains("Work:   up to 5 tasks by mock") && !plan.contains("Warning"));
    let (code, text) = output(&db, &["run", file, "--dry-run"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("dots-1           Accepted   attempts=1  asked for read-1, read-2"));
    assert!(text.contains("dots-2           Accepted   attempts=1  gave the answer"));
    assert!(text.contains("dots-check       Accepted   attempts=1"));
}
