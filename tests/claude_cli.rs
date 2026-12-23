//! End-to-end tests of live mode with no network. This executable is also the
//! fake `claude`: when started with the CLI's flags it plays the scenario named
//! by the model, so the real process handling is exercised.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use swarm_orchestrator::sha256_hex;

const SOURCE: &str = "https://example.org/paper";
const PAPER: &str = "We propose a lead agent that directs four specialists.\n\
    Results were measured on three public benchmarks.";
const QUOTE: &str = "a lead agent that directs four specialists";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--output-format") {
        return fake_claude(&args);
    }
    if args.iter().any(|a| a == "--list") {
        return;
    }
    let tests: &[(&str, fn())] = &[
        ("live_run_completes_with_locked_down_cli", completes),
        ("live_run_needs_matching_approval", approval),
        ("changed_snapshot_is_refused", changed_snapshot),
        ("invented_quote_is_sent_back_once", invented_quote),
        ("call_cap_blocks_the_next_task", call_cap),
        ("provider_errors_fail_with_known_usage", provider_error),
        ("wrong_model_is_not_accepted", wrong_model),
        ("crash_without_usage_holds_the_reservation", crash),
        ("overspend_blocks", overspend),
        ("budget_stop_counts_every_token", budget_stop),
        ("missing_program_costs_nothing", missing_program),
        ("experiment_stops_at_its_total_cap", experiment_cap),
        (
            "experiment_stops_after_repeated_failures",
            experiment_failures,
        ),
        ("cancel_kills_the_process_and_holds_usage", cancel),
    ];
    std::thread::scope(|scope| {
        let running: Vec<_> = tests.iter().map(|(n, t)| (n, scope.spawn(t))).collect();
        let mut failed = false;
        for (name, handle) in running {
            let ok = handle.join().is_ok();
            println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
            failed |= !ok;
        }
        if failed {
            std::process::exit(1);
        }
    });
}

// --- Fake claude ---

fn value<'a>(args: &'a [String], flag: &str) -> &'a str {
    let i = args.iter().position(|a| a == flag);
    &args[i.unwrap_or_else(|| panic!("missing {flag}")) + 1]
}

fn fake_claude(args: &[String]) {
    let mut prompt = String::new();
    std::io::stdin().read_to_string(&mut prompt).unwrap();
    let model = value(args, "--model");
    let scenario = model.strip_prefix("claude-fake-").unwrap();

    // Anything that would weaken isolation makes the run fail.
    assert_eq!(value(args, "--tools"), "");
    assert_eq!(value(args, "--disallowedTools"), "mcp__*");
    assert_eq!(value(args, "--permission-mode"), "dontAsk");
    for flag in [
        "-p",
        "--strict-mcp-config",
        "--safe-mode",
        "--no-session-persistence",
    ] {
        assert!(args.iter().any(|a| a == flag), "missing {flag}");
    }
    assert_eq!(value(args, "--max-budget-usd"), "0.400000", "80% of 0.5");
    assert!(std::env::var("ANTHROPIC_API_KEY").is_err(), "key leaked");
    assert!(std::fs::read_dir(".").unwrap().next().is_none());
    assert!(prompt.contains(PAPER));

    let mut quote = QUOTE;
    let (mut cost, mut used_model) = (0.1, model.to_string());
    match scenario {
        "ok" => {}
        "misquote" if !prompt.contains("<feedback>") => {
            quote = "a sentence the paper never contains"
        }
        "misquote" => {}
        "error" => {
            println!(
                "{}",
                json!({"is_error": true, "subtype": "success", "result": "rate limited",
                       "total_cost_usd": 0, "modelUsage": {}, "usage": usage(0)})
            );
            std::process::exit(1);
        }
        "othermodel" => used_model = "claude-something-else".into(),
        "crash" => {
            eprintln!("boom");
            std::process::exit(1);
        }
        "overspend" => cost = 0.75,
        "budgetstop" => {
            // Like the real CLI, `usage` leaves out the last response.
            println!(
                "{}",
                json!({"is_error": true, "subtype": "error_max_budget_usd", "total_cost_usd": 0.6,
                       "usage": usage(100), "modelUsage": {used_model: {
                           "inputTokens": 100, "outputTokens": 500,
                           "cacheReadInputTokens": 0, "cacheCreationInputTokens": 50}}})
            );
            std::process::exit(1);
        }
        "slow" => std::thread::sleep(Duration::from_secs(60)),
        other => panic!("unknown scenario {other}"),
    }
    let mut claims = vec![json!({"text": "A lead directs.", "sources": [SOURCE], "quote": quote})];
    if let Some((_, rest)) = prompt.split_once("<dependency id=\"") {
        let id = rest.split('"').next().unwrap();
        claims.push(json!({"text": "Builds on earlier work.", "sources": [id]}));
    }
    println!(
        "{}",
        json!({
            "is_error": false, "subtype": "success", "result": "", "total_cost_usd": cost,
            "usage": usage(100), "modelUsage": {used_model: {}},
            "structured_output": {"claims": claims, "limitations": [], "open_questions": []}
        })
    );
}

fn usage(n: u64) -> Value {
    json!({"input_tokens": n, "output_tokens": n,
           "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0})
}

// --- Harness ---

struct Lab {
    dir: tempfile::TempDir,
}

impl Lab {
    fn new(scenario: &str, max_calls: u64) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let limits = json!({"max_tokens": 1000, "max_external_calls": 1, "max_paid_usd": 0.5});
        let task = |id: &str, deps: &[&str]| {
            json!({"id": id, "role": "researcher", "depends_on": deps,
                   "adapter": "claude-cli", "output": "claims", "limits": limits})
        };
        let manifest = json!({
            "schema_version": "0.3-proposal", "run_id": "live", "mode": "live",
            "goal": "test", "data_classification": "public", "sources": [SOURCE],
            "source_snapshots": [
                {"source": SOURCE, "path": "paper.txt", "sha256": sha256_hex(PAPER.as_bytes())}
            ],
            "budget": {
                "max_external_calls": max_calls, "max_paid_usd": 2, "max_total_tokens": 10000,
                "max_concurrent_workers": 2, "max_review_rounds": 1, "max_runtime_seconds": 300,
                "reservation_policy": "atomic_reservation_and_reconciliation",
                "unknown_usage": "hold_reservation"
            },
            "routing": {
                "allow_fallback": false, "adapters": ["claude-cli"],
                "model": format!("claude-fake-{scenario}"), "allow_external_side_effects": false,
                "mode": "deterministic_baseline_shadow_scoring", "replay_recorded_decisions": true
            },
            "tasks": [task("read", &[]), task("check", &["read"])],
            "approval": {"live_run": false, "publish": false, "change_permissions": false, "submit": false}
        });
        std::fs::write(dir.path().join("m.json"), manifest.to_string()).unwrap();
        std::fs::write(dir.path().join("paper.txt"), PAPER).unwrap();
        Self { dir }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn swarm(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_swarm"));
        c.current_dir(self.dir.path())
            .env("ANTHROPIC_API_KEY", "must-not-reach-the-child")
            .args(["--db", "l.db"])
            .args(args);
        c
    }

    fn hash(&self) -> String {
        let out = self.swarm(&["plan", "m.json", "--json"]).output().unwrap();
        let plan: Value = serde_json::from_slice(&out.stdout).unwrap();
        plan["scope_hash"].as_str().unwrap().into()
    }

    fn live(&self, program: &Path, hash: &str) -> Command {
        let mut c = self.swarm(&["run", "m.json", "--live", "--approve", hash, "--claude"]);
        c.arg(program);
        c
    }

    /// Runs with the fake CLI and returns the exit code and final report.
    fn run(&self) -> (i32, Value) {
        self.run_with(&std::env::current_exe().unwrap())
    }

    fn run_with(&self, program: &Path) -> (i32, Value) {
        let out = self.live(program, &self.hash()).output().unwrap();
        (out.status.code().unwrap(), self.report())
    }

    fn report(&self) -> Value {
        let out = self.swarm(&["report", "live", "--json"]).output().unwrap();
        serde_json::from_slice(&out.stdout).unwrap()
    }
}

// --- Tests ---

fn completes() {
    let lab = Lab::new("ok", 4);
    let (code, r) = lab.run();
    assert_eq!((code, &r["status"]), (0, &json!("completed")), "{r}");
    assert_eq!(r["simulated"], false);
    assert_eq!(
        r["usage"]["committed"],
        json!({"tokens": 400, "external_calls": 2, "paid_usd": 0.2})
    );
    assert_eq!(r["tasks"][0]["models"], json!(["claude-fake-ok"]));
    let text = lab.swarm(&["report", "live"]).output().unwrap().stdout;
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains(QUOTE) && !text.contains("SIMULATED"));
}

fn approval() {
    let lab = Lab::new("ok", 4);
    let me = std::env::current_exe().unwrap();
    let out = lab.live(&me, "0000").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let no_hash = lab.swarm(&["run", "m.json", "--live"]).output().unwrap();
    assert_eq!(no_hash.status.code(), Some(2));
    let dry = lab.swarm(&["run", "m.json", "--dry-run"]).output().unwrap();
    assert_eq!(dry.status.code(), Some(1));
    assert!(!lab.path("l.db").exists());

    // Raising a limit after approval invalidates the approved hash.
    let hash = lab.hash();
    let raised = std::fs::read_to_string(lab.path("m.json")).unwrap();
    let raised = raised.replace("\"max_external_calls\":4", "\"max_external_calls\":5");
    std::fs::write(lab.path("m.json"), raised).unwrap();
    assert_eq!(
        lab.live(&me, &hash).output().unwrap().status.code(),
        Some(1)
    );
    assert!(!lab.path("l.db").exists());
}

fn changed_snapshot() {
    let lab = Lab::new("ok", 4);
    std::fs::write(lab.path("paper.txt"), "different").unwrap();
    let me = std::env::current_exe().unwrap();
    let out = lab.live(&me, &lab.hash()).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("sha256"));
}

fn invented_quote() {
    let (code, r) = Lab::new("misquote", 4).run();
    assert_eq!(code, 0, "{r}");
    assert_eq!(r["tasks"][0]["attempts"], 2);
}

fn call_cap() {
    let (code, r) = Lab::new("ok", 1).run();
    assert_eq!((code, &r["status"]), (3, &json!("blocked")));
    assert_eq!(r["usage"]["committed"]["external_calls"], 1);
    assert_eq!(r["tasks"][1]["attempts"], 0);
}

fn provider_error() {
    let (code, r) = Lab::new("error", 4).run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    assert_eq!(r["tasks"][0]["attempts"], 1);
    assert!(
        r["tasks"][0]["note"]
            .as_str()
            .unwrap()
            .contains("rate limited")
    );
    assert_eq!(r["usage"]["committed"]["external_calls"], 1);
}

fn wrong_model() {
    let (code, r) = Lab::new("othermodel", 4).run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    assert!(
        r["tasks"][0]["note"]
            .as_str()
            .unwrap()
            .contains("expected model")
    );
}

fn crash() {
    let (code, r) = Lab::new("crash", 4).run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    assert_eq!(r["usage"]["held_unknown"]["paid_usd"], 0.5);
    assert_eq!(r["usage"]["held_unknown"]["external_calls"], 1);
}

fn overspend() {
    let (code, r) = Lab::new("overspend", 4).run();
    assert_eq!((code, &r["status"]), (3, &json!("blocked")));
    assert_eq!(r["usage"]["committed"]["paid_usd"], 0.75);
    assert_eq!(r["tasks"][1]["attempts"], 0);
}

fn budget_stop() {
    let (code, r) = Lab::new("budgetstop", 4).run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    assert_eq!(
        r["usage"]["committed"],
        json!({"tokens": 650, "external_calls": 1, "paid_usd": 0.6})
    );
    let note = r["tasks"][0]["note"].as_str().unwrap();
    assert!(note.contains("USD limit"));
}

/// Two identical arms of two calls each, costing 0.2 per run.
fn experiment(lab: &Lab, max_paid: f64) -> (i32, Value) {
    let spec = json!({
        "schema_version": "experiment-1", "experiment_id": "x", "question": "q",
        "arms": [{"name": "a", "manifest": "m.json", "answer_task": "check"},
                 {"name": "b", "manifest": "m.json", "answer_task": "check"}],
        "repetitions": 2, "rubric": "r.json",
        "budget": {"max_external_calls": 16, "max_paid_usd": max_paid, "max_total_tokens": 40000}
    });
    let rubric = json!({"title": "t", "items": [
        {"id": "lead", "topic": "t", "description": "d", "evidence": QUOTE, "terms": [["lead"]]}]});
    std::fs::write(lab.path("x.json"), spec.to_string()).unwrap();
    std::fs::write(lab.path("r.json"), rubric.to_string()).unwrap();
    let plan = lab
        .swarm(&["experiment", "plan", "x.json"])
        .output()
        .unwrap();
    let plan = String::from_utf8(plan.stdout).unwrap();
    let hash = plan.split("--approve ").nth(1).unwrap().trim();

    let run = |hash: &str| {
        let mut c = lab.swarm(&["experiment", "run", "x.json", "--live", "--approve", hash]);
        c.arg("--claude").arg(std::env::current_exe().unwrap());
        c.output().unwrap().status.code().unwrap()
    };
    assert_eq!(run("0000"), 1);
    assert!(!lab.path("l.db").exists());
    let code = run(hash);
    let out = lab
        .swarm(&["experiment", "report", "x.json", "--json"])
        .output()
        .unwrap();
    (code, serde_json::from_slice(&out.stdout).unwrap())
}

fn experiment_cap() {
    // A run may use 2.0, so with a cap of 2.3 the third cannot start after 0.4.
    let (code, r) = experiment(&Lab::new("ok", 4), 2.3);
    assert_eq!((code, r["runs"].as_array().unwrap().len()), (3, 2), "{r}");
    let (code, r) = experiment(&Lab::new("ok", 4), 3.0);
    assert_eq!((code, r["runs"].as_array().unwrap().len()), (0, 4), "{r}");
    assert_eq!(r["arms"][0]["score"]["median"], 1.0);
    assert_eq!(r["arms"][1]["paid_usd"]["median"], 0.2);
}

fn experiment_failures() {
    let (code, r) = experiment(&Lab::new("error", 4), 10.0);
    assert_eq!((code, r["runs"].as_array().unwrap().len()), (3, 2), "{r}");
    assert_eq!(r["arms"][0]["completed"], 0);
    assert_eq!(r["arms"][0]["score"]["median"], 0.0);
}

fn missing_program() {
    let (code, r) = Lab::new("ok", 4).run_with(Path::new("no-such-claude"));
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    assert_eq!(r["usage"]["committed"]["external_calls"], 0);
    assert_eq!(r["usage"]["held_unknown"]["external_calls"], 0);
}

fn cancel() {
    let lab = Lab::new("slow", 4);
    let start = Instant::now();
    let mut child = lab
        .live(&std::env::current_exe().unwrap(), &lab.hash())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    loop {
        let out = lab.swarm(&["status", "live"]).output().unwrap();
        if String::from_utf8_lossy(&out.stdout).contains("Running") {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(lab.swarm(&["cancel", "live"]).status().unwrap().success());
    assert_eq!(child.wait().unwrap().code(), Some(3));
    assert!(start.elapsed() < Duration::from_secs(40), "was not killed");
    let r = lab.report();
    assert_eq!(r["status"], "cancelled");
    assert_eq!(r["usage"]["held_unknown"]["external_calls"], 1);
}
