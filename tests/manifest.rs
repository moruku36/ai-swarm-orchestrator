use serde_json::{Value, json};
use swarm_orchestrator::manifest::{Manifest, stages};

const EXAMPLE: &str = include_str!("../examples/research-run.json");

/// Loads the example with one value replaced at a JSON pointer.
fn with(pointer: &str, value: Value) -> Result<Manifest, String> {
    let mut m: Value = serde_json::from_str(EXAMPLE).unwrap();
    *m.pointer_mut(pointer).expect("pointer exists") = value;
    Manifest::from_json(&m.to_string()).map_err(|e| e.to_string())
}

#[test]
fn example_is_valid() {
    let m = Manifest::from_json(EXAMPLE).unwrap();
    let stages = stages(&m.tasks).unwrap();
    assert_eq!(
        stages,
        [
            vec!["scope"],
            vec!["method", "evaluation"],
            vec!["verify"],
            vec!["report"]
        ]
    );
}

#[test]
fn scope_hash_ignores_formatting_only() {
    let compact: Value = serde_json::from_str(EXAMPLE).unwrap();
    let a = Manifest::from_json(EXAMPLE).unwrap().scope_hash().unwrap();
    let b = Manifest::from_json(&compact.to_string()).unwrap();
    assert_eq!(a, b.scope_hash().unwrap());
    let c = with("/goal", json!("something else")).unwrap();
    assert_ne!(a, c.scope_hash().unwrap());
}

#[test]
fn closed_gates_stay_closed() {
    for (pointer, value, message) in [
        ("/mode", json!("live"), "live run"),
        ("/approval/live_run", json!(true), "approval"),
        ("/approval/submit", json!(true), "approval"),
        ("/budget/max_external_calls", json!(1), "max_external_calls"),
        ("/budget/max_paid_usd", json!(0.01), "max_paid_usd"),
        ("/budget/max_paid_usd", json!(-1), "USD"),
        (
            "/budget/max_concurrent_workers",
            json!(3),
            "max_concurrent_workers",
        ),
        ("/budget/max_review_rounds", json!(2), "max_review_rounds"),
        ("/routing/allow_fallback", json!(true), "allow_fallback"),
        (
            "/routing/allow_external_side_effects",
            json!(true),
            "side_effects",
        ),
        ("/routing/adapters", json!(["mock", "openai"]), "adapters"),
        ("/routing/adapters", json!(["claude-cli"]), "adapters"),
        ("/data_classification", json!("private"), "classification"),
        ("/gates/evidence_required", json!(false), "gates"),
        (
            "/evidence_memory/approval_from_search",
            json!(true),
            "approval_from_search",
        ),
        ("/run_id", json!("../escape"), "run_id"),
    ] {
        let error = with(pointer, value).unwrap_err();
        assert!(error.contains(message), "{pointer}: {error}");
    }
}

#[test]
fn bad_graphs_are_rejected() {
    for (pointer, value, message) in [
        ("/tasks/0/depends_on", json!(["report"]), "cycle"),
        ("/tasks/0/depends_on", json!(["scope"]), "cycle"),
        (
            "/tasks/1/depends_on",
            json!(["ghost"]),
            "unknown dependency",
        ),
        (
            "/tasks/1/depends_on",
            json!(["scope", "scope"]),
            "duplicate dependency",
        ),
        ("/tasks/1/id", json!("scope"), "duplicate task id"),
        ("/tasks/1/adapter", json!("other"), "adapter 'other'"),
        ("/tasks", json!([]), "1-64"),
    ] {
        let error = with(pointer, value).unwrap_err();
        assert!(error.contains(message), "{pointer}: {error}");
    }
}

#[test]
fn unknown_fields_and_unbudgeted_tokens_are_rejected() {
    let mut m: Value = serde_json::from_str(EXAMPLE).unwrap();
    m["budget"]["max_total_token"] = json!(5);
    assert!(Manifest::from_json(&m.to_string()).is_err());

    let mut m: Value = serde_json::from_str(EXAMPLE).unwrap();
    m["tasks"][0]["limits"] = json!({"max_tokens": 1});
    let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
    assert!(error.contains("limits exceed"), "{error}");
}

fn live() -> Value {
    let mut m: Value = serde_json::from_str(EXAMPLE).unwrap();
    let source = m["sources"][0].clone();
    m["mode"] = json!("live");
    m["source_snapshots"] = json!([{"source": source, "path": "p.txt", "sha256": "00"}]);
    m["routing"]["adapters"] = json!(["claude-cli"]);
    m["routing"]["model"] = json!("claude-sonnet-5-6");
    m["budget"]["max_external_calls"] = json!(5);
    m["budget"]["max_paid_usd"] = json!(2);
    m["budget"]["max_total_tokens"] = json!(1000);
    for t in m["tasks"].as_array_mut().unwrap() {
        t["adapter"] = json!("claude-cli");
        t["limits"] = json!({"max_tokens": 100, "max_external_calls": 1, "max_paid_usd": 0.4});
    }
    m
}

#[test]
fn live_mode_needs_model_snapshots_and_tight_limits() {
    Manifest::from_json(&live().to_string()).unwrap();
    for (pointer, value, message) in [
        ("/routing/model", json!(null), "routing.model"),
        ("/routing/model", json!("sonnet"), "routing.model"),
        ("/routing/adapters", json!(["mock"]), "adapters"),
        ("/source_snapshots", json!([]), "source_snapshots"),
        (
            "/budget/max_external_calls",
            json!(13),
            "max_external_calls",
        ),
        ("/budget/max_external_calls", json!(0), "max_external_calls"),
        ("/budget/max_paid_usd", json!(5.01), "max_paid_usd"),
        ("/budget/max_paid_usd", json!(0), "max_paid_usd"),
        ("/tasks/0/limits/max_external_calls", json!(0), "live task"),
        ("/tasks/0/limits/max_paid_usd", json!(0), "live task"),
        ("/tasks/0/limits/max_paid_usd", json!(3), "limits exceed"),
        ("/data_classification", json!("private"), "classification"),
        ("/approval/live_run", json!(true), "approval"),
        ("/routing/allow_fallback", json!(true), "allow_fallback"),
    ] {
        let mut m = live();
        *m.pointer_mut(pointer).unwrap() = value;
        let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
        assert!(error.contains(message), "{pointer}: {error}");
    }
}

#[test]
fn opus_and_gemini_can_be_chosen() {
    let mut m = live();
    m["routing"]["model"] = json!("claude-opus-5-6");
    Manifest::from_json(&m.to_string()).unwrap();

    // Gemini does one of the tasks.
    m["routing"]["adapters"] = json!(["claude-cli", "antigravity-cli"]);
    m["routing"]["gemini_model"] = json!("gemini-4-carbon-high");
    m["tasks"][0]["adapter"] = json!("antigravity-cli");
    m["tasks"][0]["limits"] = json!({"max_tokens": 100, "max_external_calls": 1});
    Manifest::from_json(&m.to_string()).unwrap();
    for (pointer, value, message) in [
        ("/routing/gemini_model", json!(null), "gemini_model"),
        ("/routing/gemini_model", json!("carbon"), "gemini_model"),
        (
            "/routing/gemini_model",
            json!("gemini-pro-orchestrator"),
            "gemini_model",
        ),
        ("/routing/adapters", json!(["claude-cli"]), "adapters"),
        ("/tasks/0/limits/max_paid_usd", json!(0.1), "no USD limit"),
        ("/tasks/0/limits/max_tokens", json!(0), "token limit"),
        ("/tasks/0/adapter", json!("claude-cli"), "only for"),
    ] {
        let mut m = m.clone();
        m.pointer_mut(pointer.rsplit_once('/').unwrap().0).unwrap()
            [pointer.rsplit_once('/').unwrap().1] = value;
        let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
        assert!(error.contains(message), "{pointer}: {error}");
    }

    // Gemini alone: there is no cost to limit, and no Claude model to name.
    m["routing"]["adapters"] = json!(["antigravity-cli"]);
    for t in m["tasks"].as_array_mut().unwrap() {
        t["adapter"] = json!("antigravity-cli");
        t["limits"] = json!({"max_tokens": 100, "max_external_calls": 1});
    }
    let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
    assert!(error.contains("max_paid_usd must be 0") && error.contains("routing.model"));
    m["budget"]["max_paid_usd"] = json!(0);
    m["routing"].as_object_mut().unwrap().remove("model");
    Manifest::from_json(&m.to_string()).unwrap();
}

#[test]
fn codex_needs_a_model_an_effort_and_no_usd_limit() {
    let mut m = live();
    m["routing"]["adapters"] = json!(["claude-cli", "codex-cli"]);
    m["routing"]["codex_model"] = json!("gpt-6.3-astra");
    m["routing"]["codex_effort"] = json!("high");
    m["tasks"][0]["adapter"] = json!("codex-cli");
    m["tasks"][0]["limits"] = json!({"max_tokens": 100, "max_external_calls": 1});
    let hash = |m: &Value| {
        let m = Manifest::from_json(&m.to_string()).unwrap();
        m.scope_hash().unwrap()
    };
    let approved = hash(&m);
    for (pointer, key, value, message) in [
        ("/routing", "codex_model", json!(null), "codex_model"),
        ("/routing", "codex_model", json!("astra"), "codex_model"),
        ("/routing", "codex_effort", json!(null), "codex_effort"),
        // This one starts further agents.
        ("/routing", "codex_effort", json!("ultra"), "codex_effort"),
        ("/tasks/0", "adapter", json!("claude-cli"), "only for"),
        (
            "/tasks/0/limits",
            "max_paid_usd",
            json!(0.1),
            "no USD limit",
        ),
    ] {
        let mut m = m.clone();
        m.pointer_mut(pointer).unwrap()[key] = value;
        let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
        assert!(error.contains(message), "{pointer}/{key}: {error}");
    }
    // Approval covers how much the model thinks.
    m["routing"]["codex_effort"] = json!("low");
    assert_ne!(hash(&m), approved);
}

#[test]
fn solo_first_and_task_sources_are_validated() {
    let solo_example = include_str!("../examples/solo-first.json");
    let original: Value = serde_json::from_str(solo_example).unwrap();
    Manifest::from_json(solo_example).unwrap();
    for (pointer, value, message) in [
        ("/solo_first/id", json!("report"), "duplicate task id"),
        ("/solo_first/depends_on", json!(["scope"]), "cannot depend"),
        ("/solo_first/adapter", json!("claude-cli"), "adapter"),
        ("/solo_first/limits/max_tokens", json!(9_999_999), "exceed"),
        ("/tasks/3/depends_on", json!(["solo"]), "unknown dependency"),
        ("/tasks/1/sources", json!([]), "sources must be"),
        ("/tasks/1/sources", json!(["https://x"]), "sources must be"),
    ] {
        let mut m = original.clone();
        *m.pointer_mut(pointer).expect(pointer) = value;
        let error = Manifest::from_json(&m.to_string()).unwrap_err().to_string();
        assert!(error.contains(message), "{pointer}: {error}");
    }
    let changed = |pointer: &str, value: Value| {
        let mut m = original.clone();
        *m.pointer_mut(pointer).unwrap() = value;
        let m = Manifest::from_json(&m.to_string()).unwrap();
        m.scope_hash().unwrap()
    };
    // Approval covers the solo task too.
    assert_ne!(
        changed("/solo_first/output", json!("other")),
        changed("/goal", original["goal"].clone())
    );
}

#[test]
fn handover_trial_is_too_large_for_one_worker_only() {
    let dir = std::path::Path::new("experiments/handover-trial");
    let json = std::fs::read_to_string(dir.join("run.json")).unwrap();
    let m = Manifest::from_json(&json).unwrap();
    let mut texts = std::collections::BTreeMap::new();
    for s in &m.source_snapshots {
        let text = std::fs::read_to_string(dir.join(&s.path)).unwrap();
        assert_eq!(swarm_orchestrator::sha256_hex(text.as_bytes()), s.sha256);
        texts.insert(s.source.clone(), text);
    }
    let solo = m.solo_first.as_ref().unwrap();
    assert!(m.too_large(solo, &texts).is_some());
    for task in &m.tasks {
        assert_eq!(m.too_large(task, &texts), None, "{}", task.id);
    }
}
