//! End-to-end tests of live mode with no network. This executable is also the
//! fake `claude`, `agy` and `codex`: when started with a CLI's flags it plays the
//! scenario named by the model, so the real process handling is exercised.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use swarm_orchestrator::claude::ClaudeCli;
use swarm_orchestrator::clock::SystemClock;
use swarm_orchestrator::gemini::GeminiCli;
use swarm_orchestrator::ledger::Ledger;
use swarm_orchestrator::lounge::LoungeAdapter;
use swarm_orchestrator::manifest::Manifest;
use swarm_orchestrator::report::RunReport;
use swarm_orchestrator::scheduler::{DEFAULT_LEASE_MS, Scheduler, Settled};
use swarm_orchestrator::sha256_hex;
use swarm_orchestrator::state::RunStatus;

const SOURCE: &str = "https://example.org/paper";
const PAPER: &str = "We propose a lead agent that directs four specialists.\n\
    Results were measured on three public benchmarks.";
const QUOTE: &str = "a lead agent that directs four specialists";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "exec" || a == "login") {
        return fake_codex(&args);
    }
    if args.iter().any(|a| a == "--input-format") {
        return fake_agy(&args);
    }
    if args.iter().any(|a| a == "--output-format") {
        return fake_claude(&args);
    }
    if args.iter().any(|a| a == "--list" || a == "--version") {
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
        ("dots_leads_and_claude_works", dots_leads),
        (
            "led_run_needs_claude_before_it_asks_dots",
            led_without_claude,
        ),
        ("gemini_works_without_tools", gemini_works),
        ("gemini_that_used_a_tool_is_refused", gemini_tool),
        ("gemini_answer_in_a_code_block_is_read", gemini_fence),
        ("gemini_empty_answer_fails", gemini_empty),
        ("gemini_answer_without_json_is_sent_back", gemini_prose),
        ("gemini_errors_fail_with_known_usage", gemini_error),
        (
            "gemini_without_a_result_holds_the_reservation",
            gemini_crash,
        ),
        ("gemini_passing_its_token_limit_blocks", gemini_overspend),
        ("claude_and_gemini_share_a_run", claude_and_gemini),
        ("dots_can_lead_gemini", dots_leads_gemini),
        (
            "a_missing_gemini_is_noticed_before_claude_works",
            missing_gemini,
        ),
        ("codex_works_without_tools", codex_works),
        ("codex_that_used_a_tool_is_refused", codex_tool),
        ("codex_failure_holds_the_reservation", codex_failure),
        ("codex_without_a_result_holds_the_reservation", codex_crash),
        ("codex_empty_answer_fails", codex_empty),
        ("codex_passing_its_token_limit_blocks", codex_overspend),
        ("codex_needs_a_chatgpt_login", codex_api_key),
        ("codex_script_is_refused", codex_script),
        ("three_companies_share_a_run", three_companies),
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

// --- Fake agy ---

fn fake_agy(args: &[String]) {
    let mut line = String::new();
    std::io::stdin().read_to_string(&mut line).unwrap();
    let message: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(message["event"], "user");
    let prompt = message["message"]["content"].as_str().unwrap();
    assert!(prompt.contains(PAPER));

    // Anything that would weaken isolation makes the run fail.
    let read = |path: &str| std::fs::read_to_string(path).unwrap();
    let settings: Value = serde_json::from_str(&read(value(args, "--settings"))).unwrap();
    let denied = settings["permissions"]["deny"].as_array().unwrap();
    for action in ["command(*)", "read_file(*)", "write_file(*)", "mcp(*)"] {
        assert!(denied.contains(&json!(action)), "{action} is not denied");
    }
    assert_eq!(settings["toolPermission"], "strict");
    assert_eq!(settings["useG1Credits"], false);
    let agent = read(&format!(".agents/agents/{}.md", value(args, "--agent")));
    assert!(agent.contains("\ntools: []\n") && agent.contains("You have no tools"));
    assert!(!args.iter().any(|a| a.contains("skip-permissions")));
    assert!(std::env::var("GEMINI_API_KEY").is_err(), "key leaked");
    // The real CLI enforces a schema through a tool, which this agent lacks.
    assert!(!args.iter().any(|a| a == "--json-schema"));
    let schema = agent.lines().find(|l| l.starts_with('{')).unwrap();
    let schema: Value = serde_json::from_str(schema).unwrap();
    assert!(schema["properties"]["claims"].is_object());

    let model = value(args, "--model");
    let step = |step: Value| println!("{}", json!({"event": "step_update", "step_update": step}));
    let result = |status: &str, tokens: u64, more: Value| {
        let mut result = json!({"status": status, "num_turns": 1,
            "usage": {"input_tokens": tokens, "output_tokens": 0, "total_tokens": tokens}});
        let fields = result.as_object_mut().unwrap();
        fields.extend(more.as_object().unwrap().clone());
        println!("{}", json!({"event": "result", "result": result}));
    };
    let tools = ["run_command", "search_web"];
    println!(
        "{}",
        json!({"event": "init", "init": {"model": model, "tools": tools}})
    );
    let mut tokens = 300;
    match model.strip_prefix("gemini-fake-").unwrap() {
        "ok" => {}
        "tool" => step(json!({"step_type": "tool", "tool_name": "search_web", "state": "DONE"})),
        "error" => {
            result("ERROR", 40, json!({"error": "quota used up"}));
            std::process::exit(1);
        }
        "crash" => {
            eprintln!("boom");
            std::process::exit(1);
        }
        "overspend" => tokens = 1500,
        "fence" | "empty" => {}
        // Plain text first; JSON once the gate has said what was wrong.
        "prose" if !prompt.contains("<feedback>") => {
            return result(
                "SUCCESS",
                300,
                json!({"response": "### Claims\n\n1. A lead directs."}),
            );
        }
        "prose" => {}
        other => panic!("unknown scenario {other}"),
    }
    step(json!({"step_type": "agent_response", "state": "DONE"}));
    let mut claims = vec![json!({"text": "A lead directs.", "sources": [SOURCE], "quote": QUOTE})];
    if let Some((_, rest)) = prompt.split_once("<dependency id=\"") {
        let id = rest.split('"').next().unwrap();
        claims.push(json!({"text": "Builds on earlier work.", "sources": [id]}));
    }
    let answer = json!({"claims": claims, "limitations": [], "open_questions": []});
    let answer = match model {
        "gemini-fake-fence" => format!("```json\n{answer}\n```\n"),
        "gemini-fake-empty" => String::new(),
        _ => format!("{answer}\n"),
    };
    result("SUCCESS", tokens, json!({"response": answer}));
}

// --- Fake codex ---

fn fake_codex(args: &[String]) {
    if args[1] == "login" {
        assert_eq!(args[2], "status");
        // Like the real CLI, on stderr.
        return match std::env::var("FAKE_CODEX_LOGIN") {
            Ok(login) => eprintln!("{login}"),
            Err(_) => eprintln!("Logged in using ChatGPT"),
        };
    }
    let mut prompt = String::new();
    std::io::stdin().read_to_string(&mut prompt).unwrap();
    assert!(prompt.contains(PAPER));

    // Anything that would weaken isolation makes the run fail.
    let all = |flag: &str| -> Vec<&str> {
        let pairs = args.windows(2).filter(|pair| pair[0] == flag);
        pairs.map(|pair| pair[1].as_str()).collect()
    };
    for flag in [
        "--json",
        "--ephemeral",
        "--ignore-user-config",
        "--strict-config",
    ] {
        assert!(args.iter().any(|a| a == flag), "missing {flag}");
    }
    assert_eq!(value(args, "--sandbox"), "read-only");
    for tool in ["shell_tool", "unified_exec", "apps", "code_mode_host"] {
        assert!(all("--disable").contains(&tool), "{tool} is not disabled");
    }
    let config = all("-c");
    for setting in ["web_search=\"disabled\"", "agents.enabled=false"] {
        assert!(config.contains(&setting), "missing {setting}");
    }
    assert!(config.contains(&"model_reasoning_effort=\"high\""));
    let instructions = config
        .iter()
        .find_map(|c| c.strip_prefix("model_instructions_file="));
    let instructions: String = serde_json::from_str(instructions.unwrap()).unwrap();
    let instructions = std::fs::read_to_string(instructions).unwrap();
    assert!(instructions.contains("You have no tools"));
    assert!(std::env::var("OPENAI_API_KEY").is_err(), "key leaked");
    assert!(std::env::var("CODEX_API_KEY").is_err(), "key leaked");
    assert!(std::fs::read_dir(".").unwrap().next().is_none());
    // OpenAI refuses a schema with an optional property.
    let schema = std::fs::read_to_string(value(args, "--output-schema")).unwrap();
    let schema: Value = serde_json::from_str(&schema).unwrap();
    let claim = &schema["properties"]["claims"]["items"];
    for name in claim["properties"].as_object().unwrap().keys() {
        assert!(claim["required"].as_array().unwrap().contains(&json!(name)));
    }

    let item = |item: Value| println!("{}", json!({"type": "item.completed", "item": item}));
    println!("{}", json!({"type": "thread.started", "thread_id": "t"}));
    // The real CLI warns about the part that was disabled on purpose.
    item(json!({"type": "error", "message": "Code Mode is unavailable"}));
    println!("{}", json!({"type": "turn.started"}));
    let mut input = 250;
    let scenario = value(args, "--model").strip_prefix("gpt-fake-").unwrap();
    match scenario {
        "ok" | "empty" => {}
        "tool" => item(json!({"type": "command_execution", "command": "ls"})),
        "failure" => {
            println!(
                "{}",
                json!({"type": "turn.failed", "error": {"message": "usage limit reached"}})
            );
            std::process::exit(1);
        }
        "crash" => {
            eprintln!("boom");
            std::process::exit(1);
        }
        "overspend" => input = 1500,
        other => panic!("unknown scenario {other}"),
    }
    item(json!({"type": "reasoning", "text": "thinking"}));
    let mut claims = vec![json!({"text": "A lead directs.", "sources": [SOURCE], "quote": QUOTE})];
    for part in prompt.split("<dependency id=\"").skip(1) {
        let id = part.split('"').next().unwrap();
        claims.push(json!({"text": "Builds on earlier work.", "sources": [id], "quote": null}));
    }
    let answer = json!({"claims": claims, "limitations": [], "open_questions": []});
    // Only the last message is the answer.
    item(json!({"type": "agent_message", "text": "Let me read the source."}));
    let text = match scenario {
        "empty" => String::new(),
        _ => answer.to_string(),
    };
    item(json!({"type": "agent_message", "text": text}));
    println!(
        "{}",
        json!({"type": "turn.completed", "usage": {"input_tokens": input,
            "cached_input_tokens": 200, "output_tokens": 50, "reasoning_output_tokens": 30}})
    );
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
            .env("GEMINI_API_KEY", "must-not-reach-the-child")
            .env("OPENAI_API_KEY", "must-not-reach-the-child")
            .env("CODEX_API_KEY", "must-not-reach-the-child")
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
        c.arg(program)
            .arg("--gemini")
            .arg(std::env::current_exe().unwrap())
            .arg("--codex")
            .arg(std::env::current_exe().unwrap());
        c
    }

    fn edit(&self, change: impl FnOnce(&mut Value)) {
        let text = std::fs::read_to_string(self.path("m.json")).unwrap();
        let mut m: Value = serde_json::from_str(&text).unwrap();
        change(&mut m);
        std::fs::write(self.path("m.json"), m.to_string()).unwrap();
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

// --- Dots leads, Claude works ---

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

/// Turns the lab's manifest into one led by Dots, with an empty lounge.
fn led_lab() -> Lab {
    let lab = Lab::new("ok", 8);
    for args in [
        &["init", "--quiet", "--bare", "-b", "main", "lounge"][..],
        &["init", "--quiet", "-b", "main", "dots"],
    ] {
        git(lab.dir.path(), args);
    }
    let dots = lab.path("dots");
    std::fs::create_dir(dots.join("requests")).unwrap();
    std::fs::write(dots.join("requests/INDEX.md"), "# Board\n").unwrap();
    push(&lab);

    let text = std::fs::read_to_string(lab.path("m.json")).unwrap();
    let mut m: Value = serde_json::from_str(&text).unwrap();
    let limits = m["tasks"][0]["limits"].clone();
    m["tasks"] = json!([]);
    m["budget"]["max_paid_usd"] = json!(3);
    m["budget"]["max_runtime_seconds"] = json!(7200);
    m["routing"]["adapters"] = json!(["agent-lounge", "claude-cli"]);
    m["routing"]["lounge"] = json!({
        "repository": lab.path("lounge"), "requester": "Swarm", "worker": "Dots",
        "timeout_hours": 1
    });
    m["lead"] = json!({
        "id": "dots", "adapter": "agent-lounge", "max_plans": 1,
        "workers": {"adapter": "claude-cli", "max_tasks": 2, "limits": limits},
        "final_check": limits
    });
    std::fs::write(lab.path("m.json"), m.to_string()).unwrap();
    lab
}

fn push(lab: &Lab) {
    let dots = lab.path("dots");
    git(&dots, &["add", "--all"]);
    git(&dots, &["commit", "--quiet", "-m", "x"]);
    let lounge = lab.path("lounge");
    git(
        &dots,
        &["push", "--quiet", lounge.to_str().unwrap(), "main"],
    );
}

/// Answers every open request, as Dots would, and returns their texts.
fn play_dots(lab: &Lab, seen: &mut Vec<String>) {
    let dots = lab.path("dots");
    let lounge = lab.path("lounge");
    git(
        &dots,
        &["fetch", "--quiet", lounge.to_str().unwrap(), "main"],
    );
    git(&dots, &["checkout", "--quiet", "-B", "main", "FETCH_HEAD"]);
    let mut open = Vec::new();
    for entry in std::fs::read_dir(dots.join("requests")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        if text.contains("\nstatus: queued\n") {
            open.push((path, text));
        }
    }
    let Some((path, text)) = open.pop() else {
        return;
    };
    let decision = if seen.is_empty() {
        json!({"decision": "plan", "reason": "one reader is enough", "tasks": [
            {"id": "read", "role": "reader", "output": "who directs whom", "sources": [SOURCE]}
        ]})
    } else {
        json!({"decision": "answer", "reason": "the reader is right", "answer": {"claims": [
            {"text": "A lead directs four.", "sources": [SOURCE], "quote": QUOTE}
        ]}})
    };
    let output = dots.join(format!(
        "files/{}/output",
        path.file_stem().unwrap().to_str().unwrap()
    ));
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(output.join("result.json"), decision.to_string()).unwrap();
    let done = text.replace(
        "\nstatus: queued\nclaimed_by:",
        "\nstatus: completed\nclaimed_by: Dots",
    ) + &sha256_hex(decision.to_string().as_bytes());
    std::fs::write(path, done).unwrap();
    push(lab);
    seen.push(text);
}

fn dots_leads() {
    let lab = led_lab();
    let plan = lab.swarm(&["plan", "m.json"]).output().unwrap();
    let plan = String::from_utf8(plan.stdout).unwrap();
    assert!(plan.contains("Lead:   Dots plans the work, at most 1 times"));
    assert!(plan.contains("Agent:  Dots (LIVE") && plan.contains("Model:  claude-fake-ok (LIVE"));

    let text = std::fs::read_to_string(lab.path("m.json")).unwrap();
    let m = Manifest::from_json(&text).unwrap();
    let clock = Rc::new(SystemClock);
    let mut ledger = Ledger::open(&lab.path("l.db"), clock.clone()).unwrap();
    ledger.create_run(&m, &[PAPER.into()]).unwrap();
    let hash = m.scope_hash().unwrap();
    ledger.approve("live", &hash, "owner").unwrap();
    let lounge = m.routing.lounge.as_ref().unwrap();
    let mut dots = LoungeAdapter::new(lounge, clock, Duration::from_millis(50)).unwrap();
    let mut claude = ClaudeCli::new(&std::env::current_exe().unwrap(), "claude-fake-ok").unwrap();
    claude.check_installed().unwrap();
    let start = Instant::now();
    let mut seen = Vec::new();
    let settled = Scheduler::new(&mut ledger, &mut dots, "live", "w", 7_200_000)
        .with(&mut claude, DEFAULT_LEASE_MS)
        .run(|pause| {
            assert!(start.elapsed() < Duration::from_secs(50), "does not settle");
            play_dots(&lab, &mut seen);
            std::thread::sleep(pause);
        })
        .unwrap();
    assert_eq!(settled, Settled::Status(RunStatus::Completed));

    let [first, second] = &seen[..] else {
        panic!("{} requests", seen.len());
    };
    for part in [
        "`role` has at most 200 characters and `output` at most 2000.",
        "same fixed format: claims",
        "You lead this research.",
        "up to 2 worker tasks",
        "Claude (`claude-fake-ok`)",
        "\"decision\": \"plan\"",
        "\"decision\": \"answer\"",
    ] {
        assert!(first.contains(part), "{part}\n{first}");
    }
    assert!(second.contains("give the final answer now"));
    assert!(second.contains("input/result-of-read.json") && second.contains("`artifact:"));
    assert!(!second.contains("\"decision\": \"plan\""), "{second}");

    let report = RunReport::new(&ledger, "live").unwrap();
    let states: Vec<&str> = report.tasks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(states, ["dots-1", "read", "dots-2", "dots-check"]);
    assert_eq!(report.tasks[1].models, ["claude-fake-ok"]);
    // Two calls of known cost, two requests of unknown use.
    assert_eq!(report.usage.committed.external_calls, 2);
    assert_eq!(report.usage.committed.paid.0, 200_000);
    assert_eq!(report.usage.held_unknown.external_calls, 2);
    let markdown = report.markdown();
    assert!(markdown.contains("Planned and answered by an agent"));
    assert!(markdown.contains("Claim (unverified): A lead directs four."));
}

fn led_without_claude() {
    let lab = led_lab();
    let out = lab.live(Path::new("no-such-claude"), &lab.hash()).output();
    let out = out.unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("cannot start no-such-claude"));
    assert!(!lab.path("l.db").exists());
    let index = git(&lab.path("lounge"), &["show", "main:requests/INDEX.md"]);
    assert_eq!(index, "# Board\n");
}

// --- Gemini works ---

/// The usual two tasks, both done by Gemini.
fn gemini_lab(scenario: &str) -> Lab {
    let lab = Lab::new("unused", 4);
    lab.edit(|m| {
        m["budget"]["max_paid_usd"] = json!(0);
        m["routing"]["adapters"] = json!(["antigravity-cli"]);
        m["routing"]["gemini_model"] = json!(format!("gemini-fake-{scenario}"));
        m["routing"].as_object_mut().unwrap().remove("model");
        for task in m["tasks"].as_array_mut().unwrap() {
            task["adapter"] = json!("antigravity-cli");
            task["limits"] = json!({"max_tokens": 1000, "max_external_calls": 1});
        }
    });
    lab
}

fn gemini_works() {
    let lab = gemini_lab("ok");
    let plan = lab.swarm(&["plan", "m.json"]).output().unwrap();
    let plan = String::from_utf8(plan.stdout).unwrap();
    assert!(plan.contains("Model:  gemini-fake-ok (LIVE") && plan.contains("to Google"));
    let (code, r) = lab.run();
    assert_eq!((code, &r["status"]), (0, &json!("completed")), "{r}");
    assert_eq!(
        r["usage"]["committed"],
        json!({"tokens": 600, "external_calls": 2, "paid_usd": 0.0})
    );
    assert_eq!(r["tasks"][0]["models"], json!(["gemini-fake-ok"]));
    let text = lab.swarm(&["report", "live"]).output().unwrap().stdout;
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("Gemini reports tokens but no cost"));
}

fn gemini_tool() {
    let (code, r) = gemini_lab("tool").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    let note = r["tasks"][0]["note"].as_str().unwrap();
    assert!(note.contains("search_web"));
    // What the tool set off is not known, so the whole reservation stays.
    assert_eq!(r["usage"]["held_unknown"]["tokens"], 1000);
}

fn gemini_fence() {
    let (code, r) = gemini_lab("fence").run();
    assert_eq!((code, &r["status"]), (0, &json!("completed")), "{r}");
}

fn gemini_empty() {
    let (code, r) = gemini_lab("empty").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    let note = r["tasks"][0]["note"].as_str().unwrap();
    assert!(note.contains("returned no answer"));
    assert_eq!(r["usage"]["committed"]["tokens"], 300);
}

/// The evidence gate sends back an answer that is not the requested JSON.
fn gemini_prose() {
    let (code, r) = gemini_lab("prose").run();
    assert_eq!((code, &r["status"]), (0, &json!("completed")), "{r}");
    assert_eq!(r["tasks"][0]["attempts"], 2);
}

fn gemini_error() {
    let (code, r) = gemini_lab("error").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    let note = r["tasks"][0]["note"].as_str().unwrap();
    assert!(note.contains("quota used up"));
    assert_eq!(r["usage"]["committed"]["tokens"], 40);
}

fn gemini_crash() {
    let (code, r) = gemini_lab("crash").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    assert!(r["tasks"][0]["note"].as_str().unwrap().contains("boom"));
    assert_eq!(r["usage"]["held_unknown"]["tokens"], 1000);
}

fn gemini_overspend() {
    let (code, r) = gemini_lab("overspend").run();
    assert_eq!((code, &r["status"]), (3, &json!("blocked")));
    assert_eq!(r["usage"]["committed"]["tokens"], 1500);
    assert_eq!(r["tasks"][1]["attempts"], 0);
}

/// Claude reads and Gemini checks.
fn mixed_lab() -> Lab {
    let lab = Lab::new("ok", 4);
    lab.edit(|m| {
        m["routing"]["adapters"] = json!(["claude-cli", "antigravity-cli"]);
        m["routing"]["gemini_model"] = json!("gemini-fake-ok");
        m["tasks"][1]["adapter"] = json!("antigravity-cli");
        m["tasks"][1]["limits"] = json!({"max_tokens": 1000, "max_external_calls": 1});
    });
    lab
}

fn claude_and_gemini() {
    let (code, r) = mixed_lab().run();
    assert_eq!((code, &r["status"]), (0, &json!("completed")), "{r}");
    assert_eq!(r["tasks"][0]["models"], json!(["claude-fake-ok"]));
    assert_eq!(r["tasks"][1]["models"], json!(["gemini-fake-ok"]));
    assert_eq!(
        r["usage"]["committed"],
        json!({"tokens": 500, "external_calls": 2, "paid_usd": 0.1})
    );
}

fn missing_gemini() {
    let lab = mixed_lab();
    let me = std::env::current_exe().unwrap();
    let mut run = lab.swarm(&["run", "m.json", "--live", "--approve", &lab.hash()]);
    run.arg("--claude").arg(me);
    let out = run.args(["--gemini", "no-such-agy"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no-such-agy"));
    assert!(!lab.path("l.db").exists());
}

fn dots_leads_gemini() {
    let lab = led_lab();
    lab.edit(|m| {
        let limits = json!({"max_tokens": 1000, "max_external_calls": 1});
        m["budget"]["max_paid_usd"] = json!(0);
        m["routing"]["adapters"] = json!(["agent-lounge", "antigravity-cli"]);
        m["routing"]["gemini_model"] = json!("gemini-fake-ok");
        m["routing"].as_object_mut().unwrap().remove("model");
        m["lead"]["workers"]["adapter"] = json!("antigravity-cli");
        m["lead"]["workers"]["limits"] = limits.clone();
        m["lead"]["final_check"] = limits;
    });
    let text = std::fs::read_to_string(lab.path("m.json")).unwrap();
    let m = Manifest::from_json(&text).unwrap();
    let clock = Rc::new(SystemClock);
    let mut ledger = Ledger::open(&lab.path("l.db"), clock.clone()).unwrap();
    ledger.create_run(&m, &[PAPER.into()]).unwrap();
    ledger
        .approve("live", &m.scope_hash().unwrap(), "owner")
        .unwrap();
    let lounge = m.routing.lounge.as_ref().unwrap();
    let mut dots = LoungeAdapter::new(lounge, clock, Duration::from_millis(50)).unwrap();
    let mut gemini = GeminiCli::new(&std::env::current_exe().unwrap(), "gemini-fake-ok").unwrap();
    let start = Instant::now();
    let mut seen = Vec::new();
    let settled = Scheduler::new(&mut ledger, &mut dots, "live", "w", 7_200_000)
        .with(&mut gemini, DEFAULT_LEASE_MS)
        .run(|pause| {
            assert!(start.elapsed() < Duration::from_secs(60), "stuck");
            play_dots(&lab, &mut seen);
            std::thread::sleep(pause);
        })
        .unwrap();
    assert_eq!(settled, Settled::Status(RunStatus::Completed));
    assert!(seen[0].contains("Gemini (`gemini-fake-ok`)"));
    let report = RunReport::new(&ledger, "live").unwrap().markdown();
    assert!(report.contains("tasks done by Gemini"));
}

// --- Codex works ---

const TOKENS_ONLY: &str = r#"{"max_tokens": 1000, "max_external_calls": 1}"#;

/// The usual two tasks, both done by Codex.
fn codex_lab(scenario: &str) -> Lab {
    let lab = Lab::new("unused", 4);
    lab.edit(|m| {
        m["budget"]["max_paid_usd"] = json!(0);
        m["routing"]["adapters"] = json!(["codex-cli"]);
        m["routing"]["codex_model"] = json!(format!("gpt-fake-{scenario}"));
        m["routing"]["codex_effort"] = json!("high");
        m["routing"].as_object_mut().unwrap().remove("model");
        for task in m["tasks"].as_array_mut().unwrap() {
            task["adapter"] = json!("codex-cli");
            task["limits"] = serde_json::from_str(TOKENS_ONLY).unwrap();
        }
    });
    lab
}

fn codex_works() {
    let lab = codex_lab("ok");
    let plan = lab.swarm(&["plan", "m.json"]).output().unwrap();
    let plan = String::from_utf8(plan.stdout).unwrap();
    assert!(plan.contains("Model:  gpt-fake-ok, high effort (LIVE") && plan.contains("to OpenAI"));
    let (code, r) = lab.run();
    assert_eq!((code, &r["status"]), (0, &json!("completed")), "{r}");
    // Cached input and reasoning are not counted a second time.
    assert_eq!(
        r["usage"]["committed"],
        json!({"tokens": 600, "external_calls": 2, "paid_usd": 0.0})
    );
    assert_eq!(r["tasks"][0]["models"], json!(["gpt-fake-ok"]));
    let text = lab.swarm(&["report", "live"]).output().unwrap().stdout;
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("Codex reports tokens but no cost") && !text.contains("Claude"));
}

fn codex_tool() {
    let (code, r) = codex_lab("tool").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    let note = r["tasks"][0]["note"].as_str().unwrap();
    assert!(note.contains("command_execution"));
    assert_eq!(r["usage"]["held_unknown"]["tokens"], 1000);
}

fn codex_failure() {
    let (code, r) = codex_lab("failure").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    let note = r["tasks"][0]["note"].as_str().unwrap();
    assert!(note.contains("usage limit reached"));
    assert_eq!(r["usage"]["held_unknown"]["tokens"], 1000);
}

fn codex_crash() {
    let (code, r) = codex_lab("crash").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    assert!(r["tasks"][0]["note"].as_str().unwrap().contains("boom"));
    assert_eq!(r["usage"]["held_unknown"]["tokens"], 1000);
}

fn codex_empty() {
    let (code, r) = codex_lab("empty").run();
    assert_eq!((code, &r["status"]), (3, &json!("failed")));
    let note = r["tasks"][0]["note"].as_str().unwrap();
    assert!(note.contains("returned no answer"));
    assert_eq!(r["usage"]["committed"]["tokens"], 300);
}

fn codex_overspend() {
    let (code, r) = codex_lab("overspend").run();
    assert_eq!((code, &r["status"]), (3, &json!("blocked")));
    assert_eq!(r["usage"]["committed"]["tokens"], 1550);
    assert_eq!(r["tasks"][1]["attempts"], 0);
}

/// Calls paid for with an API key would cost money that is not reported.
fn codex_api_key() {
    let lab = codex_lab("ok");
    let mut run = lab.live(&std::env::current_exe().unwrap(), &lab.hash());
    run.env(
        "FAKE_CODEX_LOGIN",
        "Logged in using an API key - sk-secret-part",
    );
    let out = run.output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("not signed in with ChatGPT") && !error.contains("secret"));
    assert!(!lab.path("l.db").exists());
}

fn codex_script() {
    let lab = codex_lab("ok");
    let mut run = lab.swarm(&["run", "m.json", "--live", "--approve", &lab.hash()]);
    let out = run.args(["--codex", "codex.cmd"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("codex.exe"));
    assert!(!lab.path("l.db").exists());
}

/// Claude reads, Gemini checks, and Codex checks both.
fn three_companies() {
    let lab = mixed_lab();
    lab.edit(|m| {
        m["routing"]["adapters"] = json!(["claude-cli", "antigravity-cli", "codex-cli"]);
        m["routing"]["codex_model"] = json!("gpt-fake-ok");
        m["routing"]["codex_effort"] = json!("high");
        let mut third = m["tasks"][1].clone();
        third["id"] = json!("third");
        third["depends_on"] = json!(["read", "check"]);
        third["adapter"] = json!("codex-cli");
        m["tasks"].as_array_mut().unwrap().push(third);
    });
    let (code, r) = lab.run();
    assert_eq!((code, &r["status"]), (0, &json!("completed")), "{r}");
    assert_eq!(r["tasks"][2]["models"], json!(["gpt-fake-ok"]));
    assert_eq!(
        r["usage"]["committed"],
        json!({"tokens": 800, "external_calls": 3, "paid_usd": 0.1})
    );
    let text = lab.swarm(&["report", "live"]).output().unwrap().stdout;
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("USD figures cover Claude only"));
    assert!(text.contains("Gemini and Codex report tokens but no cost"));
}
