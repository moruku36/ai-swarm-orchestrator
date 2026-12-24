use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use crate::manifest::{Manifest, TaskSpec, Usage};

/// Append-only facts. Run state is always derived by replaying these, so an
/// event records decisions (route, versions, reservation), not just outcomes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    RunCreated {
        manifest: Box<Manifest>,
        scope_hash: String,
    },
    /// The owner allowed this exact scope to make live calls.
    RunApproved {
        scope_hash: String,
        actor: String,
    },
    /// The solo task gave no usable answer, so the team's tasks start.
    HandedToTeam {
        reason: String,
    },
    TaskReady {
        task: String,
    },
    TaskClaimed(Claim),
    LeaseRenewed {
        task: String,
        fence: u64,
        expires_at_ms: u64,
    },
    /// The worker stopped reporting. Its outcome and usage are unknown.
    LeaseExpired {
        task: String,
        fence: u64,
    },
    ResultSubmitted {
        task: String,
        fence: u64,
        artifact: String,
        usage: Option<Usage>,
        /// Models the provider says it used.
        #[serde(default)]
        models: Vec<String>,
    },
    /// Audit record of a receipt that was not applied.
    ReceiptRejected {
        task: String,
        fence: u64,
        reason: String,
    },
    TaskAccepted {
        task: String,
        artifact: String,
    },
    /// The lead's plan passed the rules. One event, so a plan is never accepted
    /// without its tasks and the lead's next turn.
    PlanAccepted {
        task: String,
        artifact: String,
        tasks: Vec<TaskSpec>,
        next: Box<TaskSpec>,
    },
    /// The lead gave the final answer, which `checks` then examine.
    AnswerAccepted {
        task: String,
        artifact: String,
        /// Older runs recorded one task or none, under the name `check`.
        #[serde(default, alias = "check", deserialize_with = "one_or_many")]
        checks: Vec<TaskSpec>,
    },
    RevisionRequested {
        task: String,
        reason: String,
    },
    TaskBlocked {
        task: String,
        kind: BlockKind,
        reason: String,
    },
    /// Automatic retry of a read-only attempt whose outcome was unknown.
    TaskRequeued {
        task: String,
    },
    BlockResolved {
        task: String,
        resolution: Resolution,
        actor: String,
        note: String,
    },
    AttemptFailed {
        task: String,
        fence: u64,
        reason: String,
        usage: Option<Usage>,
        /// The task blocks instead of failing, so the owner can have it retried.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        owner_decides: bool,
    },
    CancelRequested {
        actor: String,
        reason: String,
    },
    /// A task that had no attempt in flight.
    TaskCancelled {
        task: String,
    },
    /// The in-flight attempt is known to have ended after a cancel request.
    AttemptStopped {
        task: String,
        fence: u64,
        usage: Option<Usage>,
    },
}

fn one_or_many<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<TaskSpec>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Checks {
        Many(Vec<TaskSpec>),
        One(Option<Box<TaskSpec>>),
    }
    Ok(match Checks::deserialize(from)? {
        Checks::Many(tasks) => tasks,
        Checks::One(task) => task.map(|t| *t).into_iter().collect(),
    })
}

/// Permission to run one attempt. The fence increases with every claim in a
/// run, so results from an earlier holder can be told apart and refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub task: String,
    pub attempt: u32,
    pub fence: u64,
    pub worker: String,
    pub adapter: String,
    /// False when repeating the attempt could repeat an external effect.
    pub read_only: bool,
    pub expires_at_ms: u64,
    pub idempotency_key: String,
    pub reserved: Usage,
    pub resources: Vec<String>,
    pub scope_hash: String,
    /// Accepted artifact hash of each dependency at claim time.
    pub dependencies: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    /// An attempt may still be running or may have taken effect.
    AmbiguousOutcome,
    MissingEvidence,
    /// The lead's plan broke the rules, or its answer failed the evidence gate.
    InvalidDecision,
    Budget,
    UsageOverrun,
    /// The attempt ended without a result, and the run is worth keeping.
    AttemptFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Retry,
    ConfirmStopped,
}
