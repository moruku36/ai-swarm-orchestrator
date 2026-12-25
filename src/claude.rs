use std::path::Path;

use serde_json::{Value, json};

use crate::Result;
use crate::adapter::{
    Adapter, Capabilities, Collected, FAST_POLL, Handle, SubmitError, TaskRequest, WorkerStatus,
};
use crate::manifest::{CLAUDE_ADAPTER, MicroUsd, Usage};
use crate::worker::{Jobs, SYSTEM_PROMPT, failed, inherited, output_schema, prompt};

/// The CLI may pass its own cap by one response, so it is told to stop earlier
/// than the amount reserved.
const CLI_BUDGET_PERCENT: u64 = 80;
const MAX_OUTPUT_TOKENS: &str = "16000";
const BUDGET_REACHED: &str = "error_max_budget_usd";
const ENV: &[&str] = &["CLAUDE_CONFIG_DIR", "CLAUDE_CODE_GIT_BASH_PATH"];

/// Runs the locally installed, already signed-in Claude Code CLI once per
/// attempt, with every tool disabled.
pub struct ClaudeCli {
    model: String,
    jobs: Jobs,
}

impl ClaudeCli {
    pub fn new(program: &Path, model: &str) -> Result<Self> {
        Ok(Self {
            model: model.into(),
            jobs: Jobs::new(program)?,
        })
    }

    pub fn check_installed(&self) -> Result<()> {
        self.jobs.check_installed()
    }
}

impl Adapter for ClaudeCli {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            name: CLAUDE_ADAPTER,
            // Without tools an attempt changes nothing; repeating it only costs usage.
            read_only: true,
            uses_network: true,
            resumable: false,
            poll: FAST_POLL,
        }
    }

    fn submit(
        &mut self,
        request: TaskRequest,
        _key: &str,
    ) -> std::result::Result<Handle, SubmitError> {
        let budget = request.task.limits.max_paid.0 * CLI_BUDGET_PERCENT / 100;
        let model = &self.model;
        self.jobs.start(prompt(&request), |command, _| {
            command
                .args(["-p", "--output-format", "json", "--model", model])
                .args(["--tools", "", "--disallowedTools", "mcp__*"])
                .args(["--strict-mcp-config", "--safe-mode"])
                .args([
                    "--disable-slash-commands",
                    "--no-session-persistence",
                    "--permission-mode",
                    "dontAsk",
                    "--permission-prompts",
                    "none",
                ])
                .args(["--max-budget-usd", &format!("{:.6}", budget as f64 / 1e6)])
                .args(["--json-schema", &output_schema().to_string()])
                .args(["--system-prompt", SYSTEM_PROMPT])
                .envs(inherited(ENV))
                .env("CLAUDE_CODE_MAX_OUTPUT_TOKENS", MAX_OUTPUT_TOKENS)
                .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1");
            Ok(())
        })
    }

    fn status(&mut self, handle: Handle) -> WorkerStatus {
        self.jobs.status(handle)
    }

    fn collect(&mut self, handle: Handle) -> Collected {
        let (stdout, stderr) = self.jobs.output(handle);
        parse_result(&stdout, &stderr, &self.model)
    }

    fn cancel(&mut self, handle: Handle) {
        self.jobs.cancel(handle);
    }
}

fn parse_result(stdout: &str, stderr: &str, model: &str) -> Collected {
    let Ok(v) = serde_json::from_str::<Value>(stdout.trim()) else {
        // Usage stays unknown: the request may have been sent before the failure.
        return failed(
            &format!("claude returned no JSON result: {stderr}"),
            None,
            Vec::new(),
        );
    };
    let usage = parse_usage(&v);
    let models: Vec<String> = v["modelUsage"]
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    if v["subtype"] == json!(BUDGET_REACHED) {
        let reason = "claude stopped at the task's USD limit before finishing";
        return failed(reason, usage, models);
    }
    if v["is_error"] != json!(false) || v["subtype"] != json!("success") {
        let subtype = v["subtype"].as_str().unwrap_or("unknown");
        let detail = v["result"].as_str().unwrap_or_default();
        return failed(
            &format!("claude reported an error ({subtype}): {detail}"),
            usage,
            models,
        );
    }
    if !models.iter().any(|m| m.starts_with(model)) {
        let reason = format!("expected model {model}, but claude reported {models:?}");
        return failed(&reason, usage, models);
    }
    match v.get("structured_output") {
        Some(output) if output.is_object() => Collected {
            result: Ok(output.to_string()),
            usage,
            models,
        },
        _ => failed("claude returned no structured output", usage, models),
    }
}

/// None unless every figure is present: a partial count is not a known count.
fn parse_usage(v: &Value) -> Option<Usage> {
    let usd = v["total_cost_usd"].as_f64().filter(|c| *c >= 0.0)?;
    Some(Usage {
        tokens: count_tokens(v)?,
        external_calls: 1,
        paid: MicroUsd((usd * 1e6).ceil() as u64),
    })
}

fn count_tokens(v: &Value) -> Option<u64> {
    let sum = |usage: &Value, keys: [&str; 4]| {
        keys.iter()
            .try_fold(0u64, |total, k| total.checked_add(usage[*k].as_u64()?))
    };
    let per_model = v["modelUsage"]
        .as_object()
        .filter(|models| !models.is_empty())
        .and_then(|models| {
            models.values().try_fold(0u64, |total, m| {
                total.checked_add(sum(
                    m,
                    [
                        "inputTokens",
                        "outputTokens",
                        "cacheReadInputTokens",
                        "cacheCreationInputTokens",
                    ],
                )?)
            })
        });
    // `usage` omits the response that crossed the budget; `modelUsage` has it.
    if per_model.is_some() || v["subtype"] == json!(BUDGET_REACHED) {
        return per_model;
    }
    sum(
        &v["usage"],
        [
            "input_tokens",
            "output_tokens",
            "cache_creation_input_tokens",
            "cache_read_input_tokens",
        ],
    )
}
