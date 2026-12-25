use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use crate::adapter::{
    Adapter, Capabilities, Collected, FAST_POLL, Handle, SubmitError, TaskRequest, WorkerStatus,
};
use crate::manifest::{CODEX_ADAPTER, MicroUsd, Usage};
use crate::worker::{Jobs, SYSTEM_PROMPT, failed, inherited, output_schema, prompt};
use crate::{Error, Result};

const ENV: &[&str] = &["CODEX_HOME"];
const CHATGPT_LOGIN: &str = "Logged in using ChatGPT";

/// Whatever gives the model a tool. By default it gets a shell and every app
/// connected to the owner's ChatGPT account, such as mail. The CLI refuses to
/// start if it does not know one of these names.
const DISABLED: &[&str] = &[
    "apps",
    "browser_use",
    "browser_use_external",
    "code_mode_host",
    "computer_use",
    "goals",
    "hooks",
    "image_generation",
    "in_app_browser",
    "memories",
    "multi_agent",
    "multi_agent_v2",
    "plugins",
    "remote_plugin",
    "shell_snapshot",
    "shell_tool",
    "skill_search",
    "sleep_tool",
    "tool_suggest",
    "unified_exec",
    "view_image",
    "workspace_dependencies",
];
const CONFIG: &[&str] = &[
    "web_search=\"disabled\"",
    "agents.enabled=false",
    "skills.include_instructions=false",
    "skills.bundled.enabled=false",
    "project_doc_max_bytes=0",
    "include_environment_context=false",
    "include_permissions_instructions=false",
    "include_collaboration_mode_instructions=false",
    "include_apps_instructions=false",
];

/// Runs the locally installed Codex CLI, signed in with ChatGPT, once per
/// attempt. Some models are still offered a way to run code, but the part that
/// would run it is disabled, so such a call fails. An answer during which
/// anything else than thinking and writing took place is refused.
pub struct CodexCli {
    program: PathBuf,
    model: String,
    effort: String,
    instructions: PathBuf,
    schema: PathBuf,
    jobs: Jobs,
}

impl CodexCli {
    pub fn new(program: &Path, model: &str, effort: &str) -> Result<Self> {
        let jobs = Jobs::new(program)?;
        let instructions = jobs.dir().join("instructions.md");
        let schema = jobs.dir().join("schema.json");
        std::fs::write(&instructions, SYSTEM_PROMPT)?;
        std::fs::write(&schema, strict_schema().to_string())?;
        Ok(Self {
            program: program.into(),
            model: model.into(),
            effort: effort.into(),
            instructions,
            schema,
            jobs,
        })
    }

    /// Fails unless the CLI is installed and uses a ChatGPT plan. With an API
    /// key every call would be billed, and the CLI does not report the cost.
    /// Sends no task text.
    pub fn check_ready(&self) -> Result<()> {
        let script = self.program.extension().is_some_and(|e| {
            let e = e.to_ascii_lowercase();
            e == "cmd" || e == "bat" || e == "ps1"
        });
        if script {
            // Stopping the script would leave the real program running.
            return Err(Error::Refused(format!(
                "{} is a script that starts Codex; pass the codex.exe it starts to --codex",
                self.program.display()
            )));
        }
        self.jobs.check_installed()?;
        let output = Command::new(&self.program)
            .args(["login", "status"])
            .output()?;
        // The CLI writes this to stderr. Neither text is repeated in the error,
        // because it can contain part of a key.
        let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).contains(CHATGPT_LOGIN);
        if said(&output.stdout) || said(&output.stderr) {
            return Ok(());
        }
        Err(Error::Refused(
            "the Codex CLI is not signed in with ChatGPT; run `codex login`".into(),
        ))
    }
}

impl Adapter for CodexCli {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            name: CODEX_ADAPTER,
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
        // A JSON string is also a TOML string.
        let set = |key: &str, value: &str| format!("{key}={}", json!(value));
        let instructions = set(
            "model_instructions_file",
            &self.instructions.to_string_lossy(),
        );
        let effort = set("model_reasoning_effort", &self.effort);
        let (model, schema) = (&self.model, &self.schema);
        self.jobs.start(prompt(&request), |command, _| {
            command
                .args(["exec", "--json", "--ephemeral", "--skip-git-repo-check"])
                .args(["--ignore-user-config", "--ignore-rules", "--strict-config"])
                .args(["--sandbox", "read-only", "--model", model])
                .args(DISABLED.iter().flat_map(|name| ["--disable", name]))
                .args(CONFIG.iter().flat_map(|setting| ["-c", setting]))
                .args(["-c", &instructions, "-c", &effort])
                .arg("--output-schema")
                .arg(schema)
                // The text comes through stdin: it can be longer than a command line.
                .arg("-")
                .envs(inherited(ENV));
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

/// OpenAI accepts a schema only if every property is required, so a claim
/// without a quote has null there.
fn strict_schema() -> Value {
    let mut schema = output_schema();
    let claim = &mut schema["properties"]["claims"]["items"];
    claim["required"] = json!(["text", "sources", "quote"]);
    claim["properties"]["quote"]["type"] = json!(["string", "null"]);
    schema
}

fn parse_events(stdout: &str, stderr: &str, model: &str) -> Collected {
    let events: Vec<Value> = stdout
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let last = |kind: &str| events.iter().rfind(|e| e["type"] == json!(kind));
    // The CLI does not name a model, so this is the one it was told to use.
    let models = || match last("turn.started") {
        Some(_) => vec![model.to_string()],
        None => Vec::new(),
    };
    let items = || events.iter().map(|e| &e["item"]).filter(|i| !i.is_null());
    let other = items()
        .filter_map(|item| item["type"].as_str())
        .find(|kind| !["agent_message", "reasoning", "error"].contains(kind));
    if let Some(kind) = other {
        // A tool can start work that the reported usage leaves out.
        let reason = format!("the Codex CLI used a tool, which is not allowed: {kind}");
        return failed(&reason, None, models());
    }
    if let Some(failure) = last("turn.failed") {
        let detail = failure["error"]["message"].as_str().unwrap_or("no reason");
        // The CLI gives no usage for a failed turn, so it stays unknown.
        let reason = format!("the Codex CLI reported a failure: {detail}");
        return failed(&reason, None, models());
    }
    let Some(done) = last("turn.completed") else {
        let reason = format!("the Codex CLI did not finish: {stderr}");
        return failed(&reason, None, models());
    };
    let usage = parse_usage(&done["usage"]);
    let answer = items()
        .filter(|item| item["type"] == json!("agent_message"))
        .filter_map(|item| item["text"].as_str())
        .next_back();
    match answer {
        Some(answer) if !answer.trim().is_empty() => Collected {
            result: Ok(answer.into()),
            usage,
            models: models(),
        },
        _ => failed("the Codex CLI returned no answer", usage, models()),
    }
}

/// None unless both counts are present and the turn used any. Cached input is
/// part of the input, and reasoning is part of the output. The CLI reports no
/// cost, since the owner's plan covers it.
fn parse_usage(usage: &Value) -> Option<Usage> {
    let input = usage["input_tokens"].as_u64()?;
    let tokens = input.checked_add(usage["output_tokens"].as_u64()?)?;
    (tokens > 0).then_some(Usage {
        tokens,
        external_calls: 1,
        paid: MicroUsd(0),
    })
}
