use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{Error, Result, sha256_hex};

pub const SCHEMA_VERSION: &str = "0.3-proposal";
const MAX_TASKS: usize = 64;
const MAX_WORKERS: u32 = 2;
const MAX_REVIEW_ROUNDS: u32 = 1;
const MAX_PLANS: u32 = 3;
const MAX_LED_TASKS: u32 = 8;
// Ceilings for the live pilot. A manifest may only ask for less.
const LIVE_MAX_CALLS: u64 = 12;
const LIVE_MAX_PAID: MicroUsd = MicroUsd(5_000_000);
const MAX_RUNTIME: u64 = 86_400;
const LOUNGE_MAX_RUNTIME: u64 = 7 * 86_400;
/// One call can count its input twice, because the structured answer may take a
/// second turn. Seen in a live run.
const READS_PER_CALL: u64 = 2;
pub const MOCK_ADAPTER: &str = "mock";
pub const CLAUDE_ADAPTER: &str = "claude-cli";
pub const GEMINI_ADAPTER: &str = "antigravity-cli";
pub const CODEX_ADAPTER: &str = "codex-cli";
/// Codex can go higher, but then starts further agents or does not end by itself.
const CODEX_EFFORTS: &[&str] = &["low", "medium", "high", "xhigh", "max"];
pub const LOUNGE_ADAPTER: &str = "agent-lounge";

// Every struct rejects unknown fields: a misspelled limit must fail loudly
// instead of silently removing a safety cap.

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: String,
    pub run_id: String,
    pub mode: Mode,
    pub goal: String,
    pub data_classification: DataClassification,
    pub sources: Vec<String>,
    /// Local frozen copies of sources. Workers read these, never the network.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_snapshots: Vec<SourceSnapshot>,
    pub budget: Budget,
    pub routing: Routing,
    /// One worker that tries the whole goal first. `tasks` is then a team that
    /// starts only if its answer fails the evidence gate or its sources are too
    /// large for it. If its answer is accepted, the run is complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solo_first: Option<TaskSpec>,
    /// An agent that plans the work and gives the answer. `tasks` is then empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead: Option<Lead>,
    pub tasks: Vec<TaskSpec>,
    pub approval: Approval,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topology: Option<Topology>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gates: Option<Gates>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_memory: Option<EvidenceMemory>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSnapshot {
    /// Must equal an entry in `sources`.
    pub source: String,
    /// UTF-8 text file, relative to the manifest.
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    DryRun,
    Live,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataClassification {
    Public,
    Synthetic,
    Internal,
    Private,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub max_external_calls: u64,
    #[serde(rename = "max_paid_usd")]
    pub max_paid: MicroUsd,
    /// Absent means zero, so a task that asks for tokens is refused.
    #[serde(default)]
    pub max_total_tokens: u64,
    pub max_concurrent_workers: u32,
    pub max_review_rounds: u32,
    pub max_runtime_seconds: u64,
    pub reservation_policy: ReservationPolicy,
    pub unknown_usage: UnknownUsage,
}

impl Budget {
    pub fn limit(&self) -> Usage {
        Usage {
            tokens: self.max_total_tokens,
            external_calls: self.max_external_calls,
            paid: self.max_paid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReservationPolicy {
    AtomicReservationAndReconciliation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnknownUsage {
    HoldReservation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Routing {
    pub allow_fallback: bool,
    pub adapters: Vec<String>,
    /// Exact Claude model ID. Required for the `claude-cli` adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Exact Gemini model ID with its effort, as listed by `agy models`.
    /// Required for the `antigravity-cli` adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gemini_model: Option<String>,
    /// Exact OpenAI model ID and how much it thinks. Both are required for the
    /// `codex-cli` adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_effort: Option<String>,
    /// Where requests are filed. Required for the `agent-lounge` adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lounge: Option<Lounge>,
    pub allow_external_side_effects: bool,
    pub mode: RoutingMode,
    pub replay_recorded_decisions: bool,
}

impl Routing {
    /// Each model of a live run, and who receives the text sent to it.
    pub fn destinations(&self) -> Vec<String> {
        let to = |model: &String, company: &str| {
            format!("{model} (LIVE: sends task text and source snapshots to {company})")
        };
        let claude = self.model.iter().map(|m| to(m, "Anthropic"));
        claude
            .chain(self.gemini_model.iter().map(|m| to(m, "Google")))
            .chain(self.codex_model.iter().map(|m| {
                let effort = self.codex_effort.as_deref().unwrap_or("no");
                to(&format!("{m}, {effort} effort"), "OpenAI")
            }))
            .collect()
    }
}

/// A Git repository through which agents without an API exchange requests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lounge {
    pub repository: String,
    /// Signs the requests.
    pub requester: String,
    /// The agent asked to do the work, e.g. `Dots`.
    pub worker: String,
    /// Deadline written into each request.
    pub timeout_hours: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutingMode {
    DeterministicBaselineShadowScoring,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskSpec {
    pub id: String,
    pub role: String,
    pub depends_on: Vec<String>,
    pub adapter: String,
    /// The part of the run's sources this task may read and cite. Absent: all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
    pub output: String,
    /// Upper bound reserved before each attempt is dispatched.
    #[serde(default)]
    pub limits: TaskLimits,
    /// Host-wide exclusive resources, e.g. `gpu:strata`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclusive_resources: Vec<String>,
}

/// The approved room for an agent that decides the tasks itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lead {
    /// Its decisions become tasks `<id>-1`, `<id>-2` and so on.
    pub id: String,
    pub adapter: String,
    /// How often it may ask for work before it must answer.
    pub max_plans: u32,
    pub workers: Workers,
    /// Limits of each task that checks the final answer. Absent: no check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_check: Option<TaskLimits>,
    /// How many tasks share that check, each reading its part of the sources.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub check_tasks: u32,
}

fn one() -> u32 {
    1
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workers {
    pub adapter: String,
    /// Over all plans together.
    pub max_tasks: u32,
    /// For each attempt of each task.
    pub limits: TaskLimits,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskLimits {
    #[serde(default)]
    pub max_tokens: u64,
    #[serde(default)]
    pub max_external_calls: u64,
    #[serde(default, rename = "max_paid_usd")]
    pub max_paid: MicroUsd,
}

impl TaskLimits {
    pub fn as_usage(&self) -> Usage {
        Usage {
            tokens: self.max_tokens,
            external_calls: self.max_external_calls,
            paid: self.max_paid,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    pub live_run: bool,
    pub publish: bool,
    pub change_permissions: bool,
    pub submit: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topology {
    pub requested: String,
    pub task_type: String,
    pub fallback: String,
    pub max_specialist_slots: u32,
    pub peer_board: String,
    pub replan_scope: String,
    pub dynamic_proposals: DynamicProposals,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DynamicProposals {
    pub enabled_in_simulation: bool,
    pub max_accepted_changes: u32,
    pub authority: String,
    pub replan_scope: String,
    pub requires_expected_graph_and_knowledge_versions: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gates {
    pub independent_rubric: bool,
    pub immutable_source_versions: bool,
    pub structured_state: bool,
    pub evidence_required: bool,
    pub hidden_acceptance_tests: String,
    pub require_exact_attempt_rubric_source_dependency_versions: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceMemory {
    pub source_of_truth: String,
    pub search: String,
    pub approval_from_search: bool,
}

/// Money in millionths of a US dollar, so budget arithmetic is exact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct MicroUsd(pub u64);

impl Serialize for MicroUsd {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_f64(self.0 as f64 / 1e6)
    }
}

impl<'de> Deserialize<'de> for MicroUsd {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let usd = f64::deserialize(d)?;
        // Above 1e9 USD an f64 can no longer represent every micro-dollar.
        if !(0.0..=1e9).contains(&usd) {
            return Err(serde::de::Error::custom(
                "USD amount must be between 0 and 1e9",
            ));
        }
        Ok(Self((usd * 1e6).round() as u64))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub tokens: u64,
    pub external_calls: u64,
    #[serde(rename = "paid_usd")]
    pub paid: MicroUsd,
}

impl Usage {
    pub fn plus(self, o: Self) -> Self {
        Self {
            tokens: self.tokens.saturating_add(o.tokens),
            external_calls: self.external_calls.saturating_add(o.external_calls),
            paid: MicroUsd(self.paid.0.saturating_add(o.paid.0)),
        }
    }

    pub fn minus(self, o: Self) -> Self {
        Self {
            tokens: self.tokens.saturating_sub(o.tokens),
            external_calls: self.external_calls.saturating_sub(o.external_calls),
            paid: MicroUsd(self.paid.0.saturating_sub(o.paid.0)),
        }
    }

    pub fn fits_within(self, limit: Self) -> bool {
        self.tokens <= limit.tokens
            && self.external_calls <= limit.external_calls
            && self.paid <= limit.paid
    }
}

impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} tokens, {} external calls, ${:.6}",
            self.tokens,
            self.external_calls,
            self.paid.0 as f64 / 1e6
        )
    }
}

impl Manifest {
    pub fn from_json(text: &str) -> Result<Self> {
        let manifest: Self =
            serde_json::from_str(text).map_err(|e| Error::InvalidManifest(vec![e.to_string()]))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Hash of the typed content; formatting and key order do not matter.
    pub fn scope_hash(&self) -> Result<String> {
        Ok(sha256_hex(serde_json::to_string(self)?.as_bytes()))
    }

    pub fn task(&self, id: &str) -> Option<&TaskSpec> {
        self.all_tasks().find(|t| t.id == id)
    }

    /// The solo task, if any, followed by the team's tasks.
    pub fn all_tasks(&self) -> impl Iterator<Item = &TaskSpec> {
        self.solo_first.iter().chain(&self.tasks)
    }

    pub fn sources_of<'a>(&'a self, task: &'a TaskSpec) -> &'a [String] {
        task.sources.as_deref().unwrap_or(&self.sources)
    }

    /// Why a task's sources cannot fit its token limit, or None if they can.
    pub fn too_large(
        &self,
        task: &TaskSpec,
        snapshots: &BTreeMap<String, String>,
    ) -> Option<String> {
        let sources = self.sources_of(task).iter();
        let texts = sources.filter_map(|s| snapshots.get(s));
        let need = READS_PER_CALL * texts.map(|t| estimate_tokens(t)).sum::<u64>();
        let limit = task.limits.max_tokens;
        (need > limit).then(|| {
            format!(
                "reading the sources takes about {need} tokens, but task '{}' is limited to {limit}",
                task.id
            )
        })
    }

    pub fn slots(&self) -> usize {
        let specialist = self
            .topology
            .as_ref()
            .map_or(u32::MAX, |t| t.max_specialist_slots);
        self.budget.max_concurrent_workers.min(specialist) as usize
    }

    /// Worst case for one attempt of every task. A solo task that hands over
    /// has also used its revisions.
    pub fn planned_usage(&self) -> Usage {
        if let Some(lead) = &self.lead {
            let turns = (0..=lead.max_plans).map(|_| lead.turn_limits());
            let workers = (0..lead.workers.max_tasks).map(|_| lead.workers.limits);
            return turns
                .chain(workers)
                .chain((0..lead.check_tasks).filter_map(|_| lead.final_check))
                .fold(Usage::default(), |sum, l| sum.plus(l.as_usage()));
        }
        let solo = self.solo_first.iter();
        let solo = solo.flat_map(|t| (0..=self.budget.max_review_rounds).map(move |_| t));
        solo.chain(&self.tasks)
            .fold(Usage::default(), |sum, t| sum.plus(t.limits.as_usage()))
    }

    /// The installed CLIs that do the work of a live run.
    fn local_adapters(&self) -> Vec<&'static str> {
        let used = |name: &str| match &self.lead {
            Some(lead) => lead.workers.adapter == name,
            None => self.all_tasks().any(|t| t.adapter == name),
        };
        let mut adapters = vec![CLAUDE_ADAPTER, GEMINI_ADAPTER, CODEX_ADAPTER];
        if adapters.iter().any(|a| used(a)) {
            adapters.retain(|a| used(a));
        } else {
            adapters.truncate(1);
        }
        adapters
    }

    /// Only the Claude CLI reports a cost. A USD limit on the tasks of another
    /// one would suggest a control that does not exist.
    fn require_models(&self, adapters: &[&str], require: &mut impl FnMut(bool, String)) {
        let b = &self.budget;
        let r = &self.routing;
        if adapters.contains(&CLAUDE_ADAPTER) {
            require(
                b.max_paid.0 > 0 && b.max_paid <= LIVE_MAX_PAID,
                format!(
                    "budget.max_paid_usd must be above 0 and at most {} in a live run",
                    LIVE_MAX_PAID.0 / 1_000_000
                ),
            );
            require(
                r.model
                    .as_ref()
                    .is_some_and(|m| m.starts_with("claude-") && valid_id(m)),
                "routing.model must be an exact Claude model ID in a live run".into(),
            );
        } else {
            require(
                b.max_paid.0 == 0,
                format!(
                    "budget.max_paid_usd must be 0: only the {CLAUDE_ADAPTER} adapter can limit USD"
                ),
            );
            require(
                r.model.is_none(),
                "routing.model is only for the claude-cli adapter".into(),
            );
        }
        if adapters.contains(&GEMINI_ADAPTER) {
            // An orchestrator is several models that share the work.
            let single = |m: &String| m.starts_with("gemini-") && !m.contains("orchestrator");
            require(
                r.gemini_model
                    .as_ref()
                    .is_some_and(|m| single(m) && valid_id(m)),
                "routing.gemini_model must be the exact ID of one Gemini model, \
                 e.g. gemini-4-carbon-high"
                    .into(),
            );
        }
        if adapters.contains(&CODEX_ADAPTER) {
            require(
                r.codex_model
                    .as_ref()
                    .is_some_and(|m| m.starts_with("gpt-") && valid_id(m)),
                "routing.codex_model must be an exact OpenAI model ID, e.g. gpt-6.3-astra".into(),
            );
            require(
                r.codex_effort
                    .as_ref()
                    .is_some_and(|e| CODEX_EFFORTS.contains(&e.as_str())),
                format!(
                    "routing.codex_effort must be one of: {}",
                    CODEX_EFFORTS.join(", ")
                ),
            );
        }
        require(
            b.max_total_tokens > 0,
            "budget.max_total_tokens is required in a live run".into(),
        );
        let lead = self.lead.iter().flat_map(|l| {
            let limits = [
                ("lead.final_check", l.final_check.as_ref()),
                ("lead.workers", Some(&l.workers.limits)),
            ];
            let limits = limits.into_iter();
            limits.filter_map(|(name, limits)| Some((name.into(), &l.workers.adapter, limits?)))
        });
        let tasks = self.all_tasks();
        let tasks = tasks.map(|t| (format!("task '{}'", t.id), &t.adapter, &t.limits));
        for (name, adapter, l) in tasks.chain(lead) {
            let (paid, needs) = if adapter == CLAUDE_ADAPTER {
                (l.max_paid.0 > 0, "token and USD limits")
            } else {
                (l.max_paid.0 == 0, "a token limit and no USD limit")
            };
            require(
                l.max_external_calls == 1 && l.max_tokens > 0 && paid,
                format!("{name}: a live task needs max_external_calls 1 and {needs}"),
            );
        }
    }

    /// Agents reached through the lounge do not report tokens or cost, so only
    /// the number of requests can be limited. A token or USD limit would
    /// suggest a control that does not exist.
    fn require_lounge(&self, require: &mut impl FnMut(bool, String)) {
        let b = &self.budget;
        require(
            b.max_total_tokens == 0 && b.max_paid.0 == 0,
            "the agent-lounge adapter cannot limit tokens or USD; set both budgets to 0".into(),
        );
        for t in self.all_tasks() {
            let one_request = Usage {
                external_calls: 1,
                ..Usage::default()
            };
            require(
                t.limits.as_usage() == one_request,
                format!(
                    "task '{}': an agent-lounge task needs max_external_calls 1 and no other limit",
                    t.id
                ),
            );
        }
        require(
            self.routing.model.is_none(),
            "routing.model cannot be chosen through the agent-lounge adapter".into(),
        );
        require(
            self.solo_first.is_none(),
            "solo_first is not supported by the agent-lounge adapter".into(),
        );
    }

    fn require_mailbox(&self, require: &mut impl FnMut(bool, String)) {
        let Some(lounge) = &self.routing.lounge else {
            require(false, "routing.lounge is required".into());
            return;
        };
        require(
            crate::lounge::valid_repository(&lounge.repository),
            "routing.lounge.repository must be an HTTPS or SSH address without credentials".into(),
        );
        for name in [&lounge.requester, &lounge.worker] {
            let plain = |c: char| c.is_alphanumeric() || " _-".contains(c);
            require(
                (1..=32).contains(&name.chars().count())
                    && name.trim() == name
                    && name.chars().all(plain),
                "routing.lounge: requester and worker must be plain names".into(),
            );
        }
        require(
            lounge.timeout_hours >= 1
                && lounge.timeout_hours.saturating_mul(3600) <= self.budget.max_runtime_seconds,
            "routing.lounge.timeout_hours must be at least 1 and end within max_runtime_seconds"
                .into(),
        );
    }

    fn require_lead(&self, lead: &Lead, require: &mut impl FnMut(bool, String)) {
        // Not Codex: the worker also checks the answer of the lead, and a check
        // should come from another company than the answer.
        let (planner, workers) = match self.mode {
            Mode::DryRun => (MOCK_ADAPTER, &[MOCK_ADAPTER][..]),
            Mode::Live => (LOUNGE_ADAPTER, &[CLAUDE_ADAPTER, GEMINI_ADAPTER][..]),
        };
        require(
            lead.adapter == planner && workers.contains(&lead.workers.adapter.as_str()),
            format!(
                "lead.adapter must be '{planner}' and lead.workers.adapter '{}' in this mode",
                workers.join("' or '")
            ),
        );
        require(
            valid_id(&lead.id) && lead.id.len() <= 32,
            "lead.id must be 1-32 characters of [A-Za-z0-9._-]".into(),
        );
        require(
            (1..=MAX_PLANS).contains(&lead.max_plans),
            format!("lead.max_plans must be 1-{MAX_PLANS}"),
        );
        require(
            (1..=MAX_LED_TASKS).contains(&lead.workers.max_tasks),
            format!("lead.workers.max_tasks must be 1-{MAX_LED_TASKS}"),
        );
        require(
            self.tasks.is_empty() && self.solo_first.is_none(),
            "a run with a lead must have empty tasks and no solo_first; the lead decides".into(),
        );
        let parts = if lead.final_check.is_some() {
            self.sources.len()
        } else {
            1
        };
        require(
            (1..=parts).contains(&(lead.check_tasks as usize)),
            "lead.check_tasks must be 1, or up to the number of sources with a final_check".into(),
        );
        let least = lead.reserve(self.budget.max_review_rounds);
        let least = least.plus(lead.turn_limits().as_usage());
        let least = least.plus(lead.workers.limits.as_usage());
        require(
            least.fits_within(self.budget.limit()),
            format!(
                "the budget cannot pay for a plan, one worker, the answer and its check: {least}"
            ),
        );
    }

    /// Reports every problem at once rather than stopping at the first.
    pub fn validate(&self) -> Result<()> {
        let mut problems = Vec::new();
        let mut require = |ok: bool, message: String| {
            if !ok {
                problems.push(message);
            }
        };

        require(
            self.schema_version == SCHEMA_VERSION,
            format!("schema_version must be '{SCHEMA_VERSION}'"),
        );
        require(
            valid_id(&self.run_id),
            "run_id must be 1-64 characters of [A-Za-z0-9._-]".into(),
        );
        require(!self.goal.trim().is_empty(), "goal is empty".into());
        require(!self.sources.is_empty(), "sources is empty".into());

        require(
            matches!(
                self.data_classification,
                DataClassification::Public | DataClassification::Synthetic
            ),
            "data_classification must be 'public' or 'synthetic'".into(),
        );
        let b = &self.budget;
        let r = &self.routing;
        let adapters: Vec<&str> = match self.mode {
            Mode::DryRun => {
                require(
                    b.max_external_calls == 0,
                    "budget.max_external_calls must be 0 in a dry run".into(),
                );
                require(
                    b.max_paid.0 == 0,
                    "budget.max_paid_usd must be 0 in a dry run".into(),
                );
                vec![MOCK_ADAPTER]
            }
            Mode::Live => {
                require(
                    (1..=LIVE_MAX_CALLS).contains(&b.max_external_calls),
                    format!("budget.max_external_calls must be 1-{LIVE_MAX_CALLS} in a live run"),
                );
                for s in &self.sources {
                    require(
                        self.source_snapshots.iter().any(|f| f.source == *s),
                        format!("source '{s}' needs an entry in source_snapshots"),
                    );
                }
                let local = self.local_adapters();
                if self.lead.is_some() {
                    self.require_models(&local, &mut require);
                    self.require_mailbox(&mut require);
                    [vec![LOUNGE_ADAPTER], local].concat()
                } else if r.adapters == [LOUNGE_ADAPTER] {
                    self.require_lounge(&mut require);
                    self.require_mailbox(&mut require);
                    vec![LOUNGE_ADAPTER]
                } else {
                    self.require_models(&local, &mut require);
                    local
                }
            }
        };
        let uses_lounge = adapters.contains(&LOUNGE_ADAPTER);
        if let Some(lead) = &self.lead {
            self.require_lead(lead, &mut require);
        }
        for f in &self.source_snapshots {
            require(
                self.sources.contains(&f.source),
                format!("snapshot of '{}' is not listed in sources", f.source),
            );
        }
        require(
            (1..=MAX_WORKERS).contains(&b.max_concurrent_workers),
            format!("budget.max_concurrent_workers must be 1-{MAX_WORKERS}"),
        );
        require(
            b.max_review_rounds <= MAX_REVIEW_ROUNDS,
            format!("budget.max_review_rounds must be at most {MAX_REVIEW_ROUNDS}"),
        );
        // An agent that reads its mailbox a few times a day needs longer.
        let max_runtime = if uses_lounge {
            LOUNGE_MAX_RUNTIME
        } else {
            MAX_RUNTIME
        };
        require(
            (1..=max_runtime).contains(&b.max_runtime_seconds),
            format!("budget.max_runtime_seconds must be 1-{max_runtime}"),
        );
        require(
            r.gemini_model.is_none() || adapters.contains(&GEMINI_ADAPTER),
            format!("routing.gemini_model is only for the {GEMINI_ADAPTER} adapter"),
        );
        require(
            (r.codex_model.is_none() && r.codex_effort.is_none())
                || adapters.contains(&CODEX_ADAPTER),
            format!(
                "routing.codex_model and codex_effort are only for the {CODEX_ADAPTER} adapter"
            ),
        );
        require(
            r.lounge.is_none() || uses_lounge,
            "routing.lounge is only for the agent-lounge adapter".into(),
        );
        require(
            !r.allow_fallback,
            "routing.allow_fallback must be false".into(),
        );
        require(
            !r.allow_external_side_effects,
            "routing.allow_external_side_effects must be false".into(),
        );
        require(
            r.replay_recorded_decisions,
            "routing.replay_recorded_decisions must be true".into(),
        );
        require(
            r.adapters == adapters,
            format!("routing.adapters must be {adapters:?} in this mode"),
        );
        let a = &self.approval;
        require(
            !(a.live_run || a.publish || a.change_permissions || a.submit),
            "every approval must be false: a manifest cannot grant permissions".into(),
        );
        if let Some(t) = &self.topology {
            require(
                t.max_specialist_slots >= 1,
                "topology.max_specialist_slots must be at least 1".into(),
            );
        }
        if let Some(g) = &self.gates {
            require(
                g.independent_rubric
                    && g.immutable_source_versions
                    && g.structured_state
                    && g.evidence_required
                    && g.require_exact_attempt_rubric_source_dependency_versions,
                "gates cannot be disabled".into(),
            );
        }
        if let Some(m) = &self.evidence_memory {
            require(
                !m.approval_from_search,
                "evidence_memory.approval_from_search must be false".into(),
            );
        }

        require(
            self.lead.is_some() || (1..=MAX_TASKS).contains(&self.tasks.len()),
            format!("tasks must contain 1-{MAX_TASKS} entries"),
        );
        let ids: BTreeSet<&str> = self.tasks.iter().map(|t| t.id.as_str()).collect();
        let solo_id = self.solo_first.as_ref().map(|t| t.id.as_str());
        require(
            ids.len() == self.tasks.len() && solo_id.is_none_or(|id| !ids.contains(id)),
            "duplicate task id".into(),
        );
        require(
            self.solo_first
                .as_ref()
                .is_none_or(|t| t.depends_on.is_empty()),
            "solo_first cannot depend on other tasks".into(),
        );
        for t in self.all_tasks() {
            let id = &t.id;
            require(
                valid_id(id),
                format!("task '{id}': id must be 1-64 characters of [A-Za-z0-9._-]"),
            );
            require(
                r.adapters.contains(&t.adapter),
                format!(
                    "task '{id}': adapter '{}' is not in routing.adapters",
                    t.adapter
                ),
            );
            for d in &t.depends_on {
                require(
                    ids.contains(d.as_str()),
                    format!("task '{id}': unknown dependency '{d}'"),
                );
            }
            if let Some(sources) = &t.sources {
                require(
                    !sources.is_empty()
                        && all_unique(sources)
                        && sources.iter().all(|s| self.sources.contains(s)),
                    format!("task '{id}': sources must be a non-empty part of the run's sources"),
                );
            }
            require(
                all_unique(&t.depends_on),
                format!("task '{id}': duplicate dependency"),
            );
            require(
                all_unique(&t.exclusive_resources)
                    && t.exclusive_resources.iter().all(|r| !r.trim().is_empty()),
                format!("task '{id}': exclusive_resources must be unique and non-empty"),
            );
            require(
                t.limits.as_usage().fits_within(b.limit()),
                format!("task '{id}': limits exceed the run budget"),
            );
        }
        // Unknown dependencies also stop the sort, so only report real cycles.
        let deps_known = self
            .tasks
            .iter()
            .all(|t| t.depends_on.iter().all(|d| ids.contains(d.as_str())));
        if deps_known && let Err(stuck) = stages(&self.tasks) {
            require(
                false,
                format!("dependency cycle involving: {}", stuck.join(", ")),
            );
        }

        if problems.is_empty() {
            Ok(())
        } else {
            Err(Error::InvalidManifest(problems))
        }
    }
}

/// Tasks grouped by dependency depth. Dependencies outside `tasks` count as
/// done. Errors name the tasks on or behind a cycle.
pub fn stages(tasks: &[TaskSpec]) -> std::result::Result<Vec<Vec<String>>, Vec<String>> {
    let mut pending: BTreeSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
    let mut stages = Vec::new();
    while !pending.is_empty() {
        let stage: Vec<String> = tasks
            .iter()
            .filter(|t| pending.contains(t.id.as_str()))
            .filter(|t| t.depends_on.iter().all(|d| !pending.contains(d.as_str())))
            .map(|t| t.id.clone())
            .collect();
        if stage.is_empty() {
            return Err(pending.iter().map(|k| k.to_string()).collect());
        }
        for id in &stage {
            pending.remove(id.as_str());
        }
        stages.push(stage);
    }
    Ok(stages)
}

/// Rough on purpose: about four ASCII characters or one other character each.
pub(crate) fn estimate_tokens(text: &str) -> u64 {
    let ascii = text.bytes().filter(u8::is_ascii).count() as u64;
    ascii.div_ceil(4) + text.chars().filter(|c| !c.is_ascii()).count() as u64
}

pub(crate) fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

pub(crate) fn all_unique(items: &[String]) -> bool {
    items.iter().collect::<BTreeSet<_>>().len() == items.len()
}
