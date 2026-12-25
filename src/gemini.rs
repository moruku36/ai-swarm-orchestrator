use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Result;
use crate::adapter::{
    Adapter, Capabilities, Collected, FAST_POLL, Handle, SubmitError, TaskRequest, WorkerStatus,
};
use crate::manifest::{GEMINI_ADAPTER, MicroUsd, Usage};
use crate::worker::{Jobs, SYSTEM_PROMPT, failed, output_schema, prompt};

const AGENT: &str = "swarm-worker";

/// Runs the locally installed, already signed-in Antigravity CLI once per
/// attempt. It has no switch that removes every tool, so the worker is an agent
/// without tools, every permission is denied, and an answer during which a tool
/// was called all the same is refused. The CLI's own way to enforce a schema
/// needs a tool, so the agent is told the schema and the evidence gate checks it.
pub struct GeminiCli {
    model: String,
    settings: PathBuf,
    jobs: Jobs,
}

impl GeminiCli {
    pub fn new(program: &Path, model: &str) -> Result<Self> {
        let jobs = Jobs::new(program)?;
        let settings = jobs.dir().join("settings.json");
        std::fs::write(&settings, session_settings().to_string())?;
        Ok(Self {
            model: model.into(),
            settings,
            jobs,
        })
    }

    pub fn check_installed(&self) -> Result<()> {
        self.jobs.check_installed()
    }
}

impl Adapter for GeminiCli {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            name: GEMINI_ADAPTER,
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
        let message = json!({"event": "user", "message": {"content": prompt(&request)}});
        let (model, settings) = (&self.model, &self.settings);
        self.jobs.start(format!("{message}\n"), |command, work| {
            let agents = work.join(".agents").join("agents");
            std::fs::create_dir_all(&agents)?;
            std::fs::write(agents.join(format!("{AGENT}.md")), agent())?;
            // The text comes through stdin: it can be longer than a command line.
            command
                .args(["--input-format", "stream-json"])
                .args(["--output-format", "stream-json"])
                .args(["--model", model, "--agent", AGENT])
                .arg("--settings")
                .arg(settings)
                .args(["--no-server", "--disable-slash-commands"]);
            Ok(())
        })
    }

    fn status(&mut self, handle: Handle) -> WorkerStatus {
        self.jobs.status(handle)
    }

    fn collect(&mut self, handle: Handle) -> Collected {
        let (stdout, stderr) = self.jobs.output(handle);
        parse_events(&stdout, &stderr, &self.model)
    }

    fn cancel(&mut self, handle: Handle) {
        self.jobs.cancel(handle);
    }
}

/// Valid for one session; the owner's own settings stay as they are.
fn session_settings() -> Value {
    let actions = [
        "command",
        "read_file",
        "write_file",
        "read_url",
        "execute_url",
        "download_url",
        "mcp",
    ];
    json!({
        "permissions": {"deny": actions.map(|a| format!("{a}(*)"))},
        "toolPermission": "strict",
        // Not "auto", which approves some actions by itself.
        "agentMode": "",
        // Never buy more once the plan's quota is used up.
        "useG1Credits": false
    })
}

fn agent() -> String {
    format!(
        "---\nname: {AGENT}\ndescription: Answers from the given text only.\ntools: []\n\
         excludeDefaultComponents: true\nmainAgent: true\nsubagent: false\n---\n\n{SYSTEM_PROMPT}\n\n\
         Reply with one JSON object and nothing else: no Markdown, no text before or after it. \
         It must follow this JSON Schema:\n{}\n",
        output_schema()
    )
}

fn parse_events(stdout: &str, stderr: &str, model: &str) -> Collected {
    let events: Vec<Value> = stdout
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let named = |name: &'static str| {
        let events = events.iter().filter(move |e| e["event"] == json!(name));
        events.map(move |e| &e[name])
    };
    // The CLI names the model it was started with, and stops rather than use
    // another. It does not say which one answered.
    let models: Vec<String> = named("init")
        .filter_map(|init| Some(init["model"].as_str()?.to_string()))
        .collect();
    let tools: BTreeSet<&str> = named("step_update")
        .filter(|step| step["step_type"] == json!("tool") || !step["subagent_info"].is_null())
        .map(|step| step["tool_name"].as_str().unwrap_or("unnamed"))
        .collect();
    if !tools.is_empty() {
        // A tool can start work that the reported usage leaves out.
        let reason = format!("the Antigravity CLI used tools, which is not allowed: {tools:?}");
        return failed(&reason, None, models);
    }
    let Some(result) = named("result").next_back() else {
        // Usage stays unknown: the request may have been sent before the failure.
        let reason = format!("the Antigravity CLI returned no result: {stderr}");
        return failed(&reason, None, models);
    };
    let usage = parse_usage(result);
    if result["status"] != json!("SUCCESS") {
        let status = result["status"].as_str().unwrap_or("unknown");
        let detail = result["error"].as_str().unwrap_or_default();
        let reason = format!("the Antigravity CLI reported {status}: {detail}");
        return failed(&reason, usage, models);
    }
    if models != [model] {
        let reason = format!("expected model {model}, but the Antigravity CLI named {models:?}");
        return failed(&reason, usage, models);
    }
    match result["response"].as_str().map(without_fence) {
        Some(answer) if !answer.is_empty() => Collected {
            result: Ok(answer.into()),
            usage,
            models,
        },
        _ => failed("the Antigravity CLI returned no answer", usage, models),
    }
}

/// Models often put JSON in a Markdown code block, even when told not to.
fn without_fence(answer: &str) -> &str {
    let answer = answer.trim();
    let inner = answer
        .strip_prefix("```json")
        .or_else(|| answer.strip_prefix("```"))
        .and_then(|rest| rest.strip_suffix("```"));
    inner.unwrap_or(answer).trim()
}

/// None unless the count can be trusted: zero tokens for a turn that took place
/// is a missing count. The CLI reports no cost, since the owner's plan covers it.
fn parse_usage(result: &Value) -> Option<Usage> {
    let tokens = result["usage"]["total_tokens"].as_u64()?;
    let no_turn = result["num_turns"] == json!(0);
    (tokens > 0 || no_turn).then_some(Usage {
        tokens,
        external_calls: 1,
        paid: MicroUsd(0),
    })
}
