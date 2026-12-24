use std::fmt::Write;

use serde::Serialize;

use crate::Result;
use crate::ledger::Ledger;
use crate::manifest::{Lounge, Manifest, Mode, Usage};
use crate::state::{RunState, RunStatus, TaskState};
use crate::verifier::WorkerOutput;

const SIMULATED: &str =
    "SIMULATED: mock workers only. No source was read and no claim below is a research result.";
const LIVE: &str = "Written by an AI model. Every quote was found in the stored source text, but whether \
the source supports the claim was not checked. Review it before relying on it. USD figures are \
estimates by the Claude CLI, not a bill.";
const LOUNGE: &str = "Written by an agent reached through the Agent Lounge. Every quote was found in the \
stored source text, but whether the source supports the claim was not checked. Anyone who can push \
to the lounge could have written it. Review it before relying on it. Tokens and cost are not \
reported by the agent.";

#[derive(Debug, Serialize)]
pub struct PlanReport {
    pub run_id: String,
    pub mode: Mode,
    pub model: Option<String>,
    pub lounge: Option<Lounge>,
    pub scope_hash: String,
    /// Tried before the stages, which run only if it hands over.
    pub solo_first: Option<String>,
    pub stages: Vec<Vec<String>>,
    pub concurrent_slots: usize,
    pub budget_limit: Usage,
    pub planned_usage: Usage,
    pub warnings: Vec<String>,
}

impl PlanReport {
    pub fn new(manifest: &Manifest) -> Result<Self> {
        let planned = manifest.planned_usage();
        let limit = manifest.budget.limit();
        let mut warnings = Vec::new();
        if !planned.fits_within(limit) {
            warnings.push(
                "One attempt of every task may exceed the budget; later tasks could block.".into(),
            );
        }
        if manifest
            .topology
            .as_ref()
            .is_some_and(|t| t.dynamic_proposals.enabled_in_simulation)
        {
            warnings.push(
                "Dynamic team proposals are not implemented yet; none will be accepted.".into(),
            );
        }
        Ok(Self {
            run_id: manifest.run_id.clone(),
            mode: manifest.mode,
            model: manifest.routing.model.clone(),
            lounge: manifest.routing.lounge.clone(),
            scope_hash: manifest.scope_hash()?,
            solo_first: manifest.solo_first.as_ref().map(|t| t.id.clone()),
            stages: manifest
                .stages()
                .map_err(|t| crate::Error::InvalidManifest(vec![format!("cycle: {t:?}")]))?,
            concurrent_slots: manifest.slots(),
            budget_limit: limit,
            planned_usage: planned,
            warnings,
        })
    }

    pub fn text(&self) -> String {
        let mut out = format!(
            "Run:    {}\nScope:  {}\nSlots:  {}\nBudget: {}\nPlan:   {} ({})\n",
            self.run_id,
            self.scope_hash,
            self.concurrent_slots,
            self.budget_limit,
            self.planned_usage,
            if self.solo_first.is_some() {
                "at most, if the team takes over"
            } else {
                "one attempt per task"
            }
        );
        if let Some(l) = &self.lounge {
            let _ = writeln!(
                out,
                "Agent:  {} (LIVE: pushes task text and source snapshots to {})",
                l.worker, l.repository
            );
        } else if self.mode == Mode::Live {
            let _ = writeln!(
                out,
                "Model:  {} (LIVE: sends task text and source snapshots to Anthropic)",
                self.model.as_deref().unwrap_or("none")
            );
        }
        if let Some(id) = &self.solo_first {
            let _ = writeln!(
                out,
                "First:  {id}, alone. The stages below run only if its answer fails the \
                 evidence gate or its sources are too large"
            );
        }
        for (i, stage) in self.stages.iter().enumerate() {
            let _ = writeln!(out, "Stage {}: {}", i + 1, stage.join(", "));
        }
        for w in &self.warnings {
            let _ = writeln!(out, "Warning: {w}");
        }
        if self.mode == Mode::Live {
            let _ = writeln!(
                out,
                "To approve this scope and budget, run with: --live --approve {}",
                self.scope_hash
            );
        }
        out
    }
}

#[derive(Debug, Serialize)]
pub struct RunReport {
    pub run_id: String,
    pub status: RunStatus,
    pub simulated: bool,
    /// Answered by an agent reached through the Agent Lounge.
    pub via_lounge: bool,
    pub goal: String,
    pub scope_hash: String,
    pub cancel_reason: Option<String>,
    /// Why the solo task handed over to the team, if it did.
    pub handed_over: Option<String>,
    pub usage: UsageReport,
    pub rejected_receipts: u32,
    pub events: usize,
    pub tasks: Vec<TaskReport>,
}

#[derive(Debug, Serialize)]
pub struct UsageReport {
    pub limit: Usage,
    pub committed: Usage,
    pub reserved: Usage,
    /// Reservations kept because real usage is unknown.
    pub held_unknown: Usage,
}

#[derive(Debug, Serialize)]
pub struct TaskReport {
    pub id: String,
    pub role: String,
    pub state: TaskState,
    pub attempts: u32,
    pub note: Option<String>,
    pub artifact: Option<String>,
    pub models: Vec<String>,
    pub output: Option<WorkerOutput>,
}

impl RunReport {
    pub fn new(ledger: &Ledger, run_id: &str) -> Result<Self> {
        let state: RunState = ledger.load(run_id)?;
        let mut tasks = Vec::new();
        for spec in state.manifest.all_tasks() {
            let t = &state.tasks[&spec.id];
            let output = match &t.accepted_artifact {
                Some(hash) => Some(serde_json::from_str(&ledger.artifact(hash)?)?),
                None => None,
            };
            let lease_expired = t
                .claim
                .as_ref()
                .is_some_and(|c| c.expires_at_ms <= ledger.now_ms());
            tasks.push(TaskReport {
                id: spec.id.clone(),
                role: spec.role.clone(),
                state: t.state,
                attempts: t.attempts,
                note: match &t.block {
                    Some((_, reason)) => Some(reason.clone()),
                    None if lease_expired => {
                        Some("lease expired; run again to continue".to_string())
                    }
                    None if t.state == TaskState::Accepted => None,
                    None if t.state == TaskState::Planned
                        && state.status() == RunStatus::Completed =>
                    {
                        Some("not needed".into())
                    }
                    None => t.last_error.clone(),
                },
                artifact: t.accepted_artifact.clone(),
                models: t.receipt.as_ref().map_or(Vec::new(), |r| r.models.clone()),
                output,
            });
        }
        Ok(Self {
            run_id: run_id.into(),
            status: state.status(),
            simulated: state.manifest.mode == Mode::DryRun,
            via_lounge: state.manifest.routing.lounge.is_some(),
            goal: state.manifest.goal.clone(),
            scope_hash: state.scope_hash.clone(),
            cancel_reason: state.cancel_reason.clone(),
            handed_over: state.handed_over.clone(),
            usage: UsageReport {
                limit: state.manifest.budget.limit(),
                committed: state.committed,
                reserved: state.reserved(),
                held_unknown: state.held(),
            },
            rejected_receipts: state.rejected_receipts,
            events: ledger.events(run_id)?.len(),
            tasks,
        })
    }

    pub fn status_text(&self) -> String {
        let mut out = format!(
            "Run {}: {:?} ({})\n",
            self.run_id,
            self.status,
            if self.simulated { "simulated" } else { "live" }
        );
        if let Some(reason) = &self.cancel_reason {
            let _ = writeln!(out, "Cancelled because: {}", clean(reason));
        }
        if let Some(reason) = &self.handed_over {
            let _ = writeln!(out, "Handed over to the team: {}", clean(reason));
        }
        for t in &self.tasks {
            let _ = write!(
                out,
                "  {:<16} {:<10} attempts={}",
                t.id,
                format!("{:?}", t.state),
                t.attempts
            );
            if let Some(note) = &t.note {
                let _ = write!(out, "  {}", clean(note));
            }
            out.push('\n');
        }
        let _ = writeln!(out, "Used: {}", self.usage.committed);
        if self.usage.reserved != Usage::default() {
            let _ = writeln!(out, "Reserved: {}", self.usage.reserved);
        }
        if self.usage.held_unknown != Usage::default() {
            let _ = writeln!(out, "Held (usage unknown): {}", self.usage.held_unknown);
        }
        out
    }

    pub fn markdown(&self) -> String {
        let mut out = format!(
            "# Run report: {}\n\n> {}\n\n- Status: {:?}\n- Goal: {}\n- Scope hash: `{}`\n",
            self.run_id,
            if self.simulated {
                SIMULATED
            } else if self.via_lounge {
                LOUNGE
            } else {
                LIVE
            },
            self.status,
            clean(&self.goal),
            self.scope_hash
        );
        if let Some(reason) = &self.cancel_reason {
            let _ = writeln!(out, "- Cancelled because: {}", clean(reason));
        }
        if let Some(reason) = &self.handed_over {
            let _ = writeln!(out, "- Handed over to the team: {}", clean(reason));
        }
        let _ = write!(
            out,
            "- Events: {}\n- Rejected receipts: {}\n\n## Usage\n\n| | |\n|---|---|\n| Limit | {} |\n| Used | {} |\n| Reserved | {} |\n| Held, usage unknown | {} |\n\n## Tasks\n",
            self.events,
            self.rejected_receipts,
            self.usage.limit,
            self.usage.committed,
            self.usage.reserved,
            self.usage.held_unknown
        );
        for t in &self.tasks {
            let _ = write!(
                out,
                "\n### {} ({})\n\n- State: {:?}, attempts: {}\n",
                t.id,
                clean(&t.role),
                t.state,
                t.attempts
            );
            if let Some(note) = &t.note {
                let _ = writeln!(out, "- Note: {}", clean(note));
            }
            if let Some(hash) = &t.artifact {
                let _ = writeln!(out, "- Artifact: `{hash}`");
            }
            if !t.models.is_empty() {
                let _ = writeln!(out, "- Models: {}", clean(&t.models.join(", ")));
            }
            let Some(output) = &t.output else {
                continue;
            };
            for claim in &output.claims {
                let sources: Vec<String> = claim.sources.iter().map(|s| clean(s)).collect();
                let _ = writeln!(
                    out,
                    "- Claim (unverified): {} [{}]",
                    clean(&claim.text),
                    sources.join("; ")
                );
                if let Some(quote) = &claim.quote {
                    let _ = writeln!(out, "  - Quote: \"{}\"", clean(quote));
                }
            }
            for l in &output.limitations {
                let _ = writeln!(out, "- Limitation: {}", clean(l));
            }
            for q in &output.open_questions {
                let _ = writeln!(out, "- Open question: {}", clean(q));
            }
        }
        out
    }
}

/// Worker text is untrusted: keep it on one line and drop control characters,
/// so it cannot forge report structure or send terminal escape codes.
pub(crate) fn clean(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// Also keeps the text inside one Markdown table cell.
pub(crate) fn clean_cell(text: &str) -> String {
    clean(text).replace('|', "\\|")
}
