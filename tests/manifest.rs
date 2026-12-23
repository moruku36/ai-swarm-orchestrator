use serde_json::{Value, json};
use swarm_orchestrator::manifest::Manifest;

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
    let stages = m.stages().unwrap();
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
        ("/mode", json!("live"), "mode"),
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
