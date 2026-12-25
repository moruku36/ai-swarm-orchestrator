use std::fmt::Write;

use serde::Serialize;

use crate::Result;
use crate::lead::Decision;
use crate::ledger::Ledger;
use crate::manifest::{Lead, Lounge, Manifest, Mode, Usage, stages};
use crate::state::{RunState, RunStatus, TaskState};
use crate::verifier::WorkerOutput;

const SIMULATED: &str =
    "SIMULATED: mock workers only. No source was read and no claim below is a research result.";
const LOUNGE: &str = "Written by an agent reached through the Agent Lounge. Every quote was found in the \
stored source text, but whether the source supports the claim was not checked. Anyone who can push \
to the lounge could have written it. Review it before relying on it. Tokens and cost are not \
reported by the agent.";

const LED: &str = "Planned and answered by an agent reached through the Agent Lounge, with worker tasks \
done by Claude. Every quote was found in the stored source text, but whether the source supports \
the claim was not checked by the program. Anyone who can push to the lounge could have written \
the agent's part. Review it before relying on it. The agent reports no tokens or cost; USD \
figures cover the workers only and are estimates by the Claude CLI, not a bill.";

const LED_GEMINI: &str = "Planned and answered by an agent reached through the Agent Lounge, with worker \
tasks done by Gemini. Every quote was found in the stored source text, but whether the source \
supports the claim was not checked by the program. Anyone who can push to the lounge could have \
written the agent's part. Review it before relying on it. The agent reports no tokens or cost, and \
Gemini reports tokens but no cost.";

#[derive(Debug, Serialize)]
pub struct PlanReport {
    pub run_id: String,
    pub mode: Mode,
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex_effort: Option<String>,
    #[serde(skip)]
    destinations: Vec<String>,
    pub lounge: Option<Lounge>,
    pub scope_hash: String,
    /// Decides the tasks while the run goes on, so there are no stages.
    pub lead: Option<Lead>,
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
                if manifest.lead.is_some() {
                    "The budget cannot pay for every plan and task allowed; the lead will be \
                     offered fewer tasks."
                } else {
                    "One attempt of every task may exceed the budget; later tasks could block."
                }
                .into(),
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
            gemini_model: manifest.routing.gemini_model.clone(),
            codex_model: manifest.routing.codex_model.clone(),
            codex_effort: manifest.routing.codex_effort.clone(),
            destinations: manifest.routing.destinations(),
            lounge: manifest.routing.lounge.clone(),
            scope_hash: manifest.scope_hash()?,
            lead: manifest.lead.clone(),
            solo_first: manifest.solo_first.as_ref().map(|t| t.id.clone()),
            stages: stages(&manifest.tasks)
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
            if self.lead.is_some() {
                "at most, before revisions"
            } else if self.solo_first.is_some() {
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
        }
        if self.mode == Mode::Live {
            for destination in &self.destinations {
                let _ = writeln!(out, "Model:  {destination}");
            }
        }
        if let Some(l) = &self.lead {
            let leader = self.lounge.as_ref().map_or("the mock lead", |a| &a.worker);
            let _ = writeln!(
                out,
                "Lead:   {leader} plans the work, at most {} times, and gives the answer\n\
                 Work:   up to {} tasks by {}, each at most {}\n\
                 Check:  {}",
                l.max_plans,
                l.workers.max_tasks,
                l.workers.adapter,
                l.workers.limits.as_usage(),
                match l.final_check {
                    Some(limits) if l.check_tasks == 1 => format!(
                        "{} checks the answer, at most {}",
                        l.workers.adapter,
                        limits.as_usage()
                    ),
                    Some(limits) => format!(
                        "{} tasks by {} check the answer, each against its part of the sources \
                         and at most {}",
                        l.check_tasks,
                        l.workers.adapter,
                        limits.as_usage()
                    ),
                    None => "none; nobody checks the answer against the sources".into(),
                }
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
    /// Planned and answered by a lead.
    pub led: bool,
    /// Who wrote this and what was not checked.
    #[serde(skip)]
    origin: String,
    /// The task whose output is the answer to the goal, once a lead gave it.
    pub answer_task: Option<String>,
    /// The tasks that check that answer.
    pub check_tasks: Vec<String>,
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
    /// For a decision of the lead: its reason and the tasks it asked for.
    pub decision: Option<String>,
    pub output: Option<WorkerOutput>,
}

fn origin(manifest: &Manifest) -> String {
    let routing = &manifest.routing;
    let gemini = routing.gemini_model.is_some();
    if manifest.mode == Mode::DryRun {
        SIMULATED.into()
    } else if manifest.lead.is_some() {
        if gemini { LED_GEMINI } else { LED }.into()
    } else if routing.lounge.is_some() {
        LOUNGE.into()
    } else {
        worked(
            routing.model.is_some(),
            gemini,
            routing.codex_model.is_some(),
        )
    }
}

/// The note on a report whose tasks were done by the installed CLIs.
fn worked(claude: bool, gemini: bool, codex: bool) -> String {
    let no_cost = match (gemini, codex) {
        (false, false) => "",
        (true, false) => " Gemini reports tokens but no cost.",
        (false, true) => " Codex reports tokens but no cost.",
        (true, true) => " Gemini and Codex report tokens but no cost.",
    };
    let several = [claude, gemini, codex].iter().filter(|used| **used).count() > 1;
    let authors = if several { "AI models" } else { "an AI model" };
    let usd = match (claude, several) {
        (false, _) => "",
        (true, false) => " USD figures are estimates by the Claude CLI, not a bill.",
        (true, true) => {
            " USD figures cover Claude only and are estimates by the Claude CLI, not a bill."
        }
    };
    format!(
        "Written by {authors}. Every quote was found in the stored source text, but whether the \
         source supports the claim was not checked. Review it before relying on it.{usd}{no_cost}"
    )
}

impl RunReport {
    pub fn new(ledger: &Ledger, run_id: &str) -> Result<Self> {
        let state: RunState = ledger.load(run_id)?;
        let mut tasks = Vec::new();
        for spec in &state.specs {
            let t = &state.tasks[&spec.id];
            let mut decision = None;
            let output = match &t.accepted_artifact {
                Some(hash) if state.turns.contains(&spec.id) => {
                    match serde_json::from_str(&ledger.artifact(hash)?)? {
                        Decision::Plan { reason, tasks } => {
                            let ids: Vec<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
                            decision = Some(format!("asked for {}: {reason}", ids.join(", ")));
                            None
                        }
                        Decision::Answer { reason, answer } => {
                            decision = Some(format!("gave the answer: {reason}"));
                            Some(answer)
                        }
                    }
                }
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
                        Some(
                            if state.manifest.lead.is_some() {
                                "not started, because an input is missing"
                            } else {
                                "not needed"
                            }
                            .into(),
                        )
                    }
                    None => t.last_error.clone(),
                },
                artifact: t.accepted_artifact.clone(),
                models: t.receipt.as_ref().map_or(Vec::new(), |r| r.models.clone()),
                decision,
                output,
            });
        }
        Ok(Self {
            run_id: run_id.into(),
            status: state.status(),
            simulated: state.manifest.mode == Mode::DryRun,
            via_lounge: state.manifest.routing.lounge.is_some(),
            led: state.manifest.lead.is_some(),
            origin: origin(&state.manifest),
            answer_task: state.answer.clone(),
            check_tasks: state.checks.clone(),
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
            if let Some(text) = t.note.as_ref().or(t.decision.as_ref()) {
                let _ = write!(out, "  {}", clean(text));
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
            self.origin,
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
            "- Events: {}\n- Rejected receipts: {}\n",
            self.events, self.rejected_receipts
        );
        if self.led {
            self.write_answer(&mut out);
        }
        let _ = write!(
            out,
            "\n## Usage\n\n| | |\n|---|---|\n| Limit | {} |\n| Used | {} |\n| Reserved | {} |\n| Held, usage unknown | {} |\n\n## Tasks\n",
            self.usage.limit, self.usage.committed, self.usage.reserved, self.usage.held_unknown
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
            if let Some(decision) = &t.decision {
                let _ = writeln!(out, "- Decision: {}", clean(decision));
            }
            let shown_above =
                self.answer_task.as_ref() == Some(&t.id) || self.check_tasks.contains(&t.id);
            if let Some(output) = t.output.as_ref().filter(|_| !shown_above) {
                write_output(&mut out, output);
            }
        }
        out
    }

    /// The answer and its checks come first; the tasks show how it was reached.
    fn write_answer(&self, out: &mut String) {
        let answer = self
            .tasks
            .iter()
            .find(|t| Some(&t.id) == self.answer_task.as_ref());
        out.push_str("\n## Answer\n\n");
        match answer.and_then(|t| t.output.as_ref()) {
            Some(answer) => write_output(out, answer),
            None => out.push_str("The lead has not given an answer.\n"),
        }
        out.push_str("\n## Independent check of the answer\n\n");
        if self.answer_task.is_none() {
            out.push_str("There is nothing to check yet.\n");
        } else if self.check_tasks.is_empty() {
            out.push_str("Not part of this run. The answer is unchecked.\n");
        }
        for id in &self.check_tasks {
            let Some(t) = self.tasks.iter().find(|t| t.id == *id) else {
                continue;
            };
            if let Some(check) = &t.output {
                write_output(out, check);
            } else if self.check_tasks.len() == 1 {
                let _ = writeln!(out, "Not finished: {:?}. The answer is unchecked.", t.state);
            } else {
                let _ = writeln!(
                    out,
                    "- Not finished: `{id}` is {:?}. Its part of the answer is unchecked.",
                    t.state
                );
            }
        }
    }
}

fn write_output(out: &mut String, output: &WorkerOutput) {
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
