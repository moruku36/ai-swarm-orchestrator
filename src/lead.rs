//! A run led by an agent such as Dots. The lead decides what is investigated,
//! by whom and what the answer is. This module holds the rules its decisions
//! must pass: it can only use the sources, workers and budget the owner approved.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::manifest::{
    CLAUDE_ADAPTER, LOUNGE_ADAPTER, Lead, Manifest, TaskLimits, TaskSpec, Usage, all_unique,
    stages, valid_id,
};
use crate::state::{RunState, TaskState};
use crate::verifier::{self, WorkerOutput};

pub(crate) const MAX_ROLE_CHARS: usize = 200;
pub(crate) const MAX_OUTPUT_CHARS: usize = 2_000;

/// What the lead returns each time it is asked. Untrusted data, like any
/// worker output: it has no field for limits, models or permissions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case", deny_unknown_fields)]
pub enum Decision {
    Plan {
        reason: String,
        tasks: Vec<PlannedTask>,
    },
    Answer {
        #[serde(default)]
        reason: String,
        answer: WorkerOutput,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedTask {
    pub id: String,
    pub role: String,
    pub output: String,
    /// Absent: every source of the run.
    #[serde(default)]
    pub sources: Option<Vec<String>>,
    #[serde(default)]
    pub depends_on: Vec<String>,
}

/// What the lead is told besides the goal, the sources and accepted results.
#[derive(Debug, Clone, PartialEq)]
pub struct Brief {
    /// New worker tasks it may still ask for. Zero: it must answer now.
    pub room: u32,
    /// Plans it may still make, including this one.
    pub plans_left: u32,
    pub worker: String,
    pub worker_tokens: u64,
    /// Whether a worker checks the answer afterwards.
    pub checked: bool,
    /// Tasks without an accepted result, and why.
    pub rejected: Vec<(String, String)>,
}

impl Lead {
    /// The lead's n-th decision, counted from 1.
    pub fn turn(&self, n: usize, depends_on: Vec<String>) -> TaskSpec {
        TaskSpec {
            id: format!("{}-{n}", self.id),
            role: "lead".into(),
            depends_on,
            adapter: self.adapter.clone(),
            sources: None,
            output: "a plan for the workers or the final answer".into(),
            limits: self.turn_limits(),
            exclusive_resources: Vec::new(),
        }
    }

    /// An agent behind the lounge costs one request and reports nothing else.
    pub fn turn_limits(&self) -> TaskLimits {
        TaskLimits {
            max_external_calls: u64::from(self.adapter == LOUNGE_ADAPTER),
            ..TaskLimits::default()
        }
    }

    /// Reads the lead's answer against the sources, without having helped to
    /// write it.
    pub fn check_task(&self, turn: &str) -> Option<TaskSpec> {
        Some(TaskSpec {
            id: format!("{}-check", self.id),
            role: "independent checker who did not write the answer".into(),
            depends_on: vec![turn.into()],
            adapter: self.workers.adapter.clone(),
            sources: None,
            output: "a check of the final answer given as the dependency: one claim for each of \
                     its claims, starting with SUPPORTED, CONTRADICTED or NOT SHOWN and quoting \
                     the passage that decides it, then one claim starting with MISSED for each \
                     important point it leaves out"
                .into(),
            limits: self.final_check?,
            exclusive_resources: Vec::new(),
        })
    }

    /// Budget that workers may not use, so that the lead can always answer
    /// after them and the answer can be checked.
    pub fn reserve(&self, review_rounds: u32) -> Usage {
        let check = self.final_check.unwrap_or_default().as_usage();
        let once = self.turn_limits().as_usage().plus(check);
        (0..=review_rounds).fold(Usage::default(), |sum, _| sum.plus(once))
    }
}

impl RunState {
    /// How many more tasks the lead may ask for now.
    pub fn room(&self) -> u32 {
        let Some(lead) = &self.manifest.lead else {
            return 0;
        };
        if self.plans_left() == 0 {
            return 0;
        }
        let budget = &self.manifest.budget;
        let each = lead.workers.limits.as_usage();
        let mut total = self.exposure().plus(lead.reserve(budget.max_review_rounds));
        let left = lead.workers.max_tasks as usize - self.planned().count();
        let affordable = (0..left).take_while(|_| {
            total = total.plus(each);
            total.fits_within(budget.limit())
        });
        affordable.count() as u32
    }

    fn plans_left(&self) -> u32 {
        let made = self.turns.len().saturating_sub(1) as u32;
        let max = self.manifest.lead.as_ref().map_or(0, |l| l.max_plans);
        max.saturating_sub(made)
    }

    /// Worker tasks the lead has asked for so far.
    fn planned(&self) -> impl Iterator<Item = &TaskSpec> {
        self.specs
            .iter()
            .filter(|s| !self.turns.contains(&s.id) && self.check.as_ref() != Some(&s.id))
    }

    pub fn brief(&self) -> Option<Brief> {
        let lead = self.manifest.lead.as_ref()?;
        let rejected = self.planned().filter_map(|spec| {
            let task = &self.tasks[&spec.id];
            let reason = match (&task.block, task.state) {
                (_, TaskState::Accepted) => return None,
                (Some((_, reason)), _) => reason.clone(),
                (None, TaskState::Planned) => "not started, because an input is missing".into(),
                (None, _) => task.last_error.clone().unwrap_or_default(),
            };
            Some((spec.id.clone(), reason))
        });
        Some(Brief {
            room: self.room(),
            plans_left: self.plans_left(),
            worker: match (lead.workers.adapter.as_str(), &self.manifest.routing.model) {
                (CLAUDE_ADAPTER, Some(model)) => format!("Claude (`{model}`)"),
                (other, _) => other.into(),
            },
            worker_tokens: lead.workers.limits.max_tokens,
            checked: lead.final_check.is_some(),
            rejected: rejected.collect(),
        })
    }
}

/// Accepts a decision only if it stays inside the approved scope. The error
/// is sent back to the lead, so it says what would be allowed.
pub fn check(
    state: &RunState,
    snapshots: &BTreeMap<String, String>,
    dependencies: &BTreeMap<String, String>,
    text: &str,
) -> Result<Decision, String> {
    verifier::check_size(text)?;
    let decision: Decision = serde_json::from_str(text)
        .map_err(|e| format!("the file is not a decision in the required format: {e}"))?;
    match &decision {
        Decision::Answer { answer, .. } => {
            verifier::check_claims(&state.manifest.sources, snapshots, dependencies, answer)?;
        }
        Decision::Plan { tasks, .. } => check_plan(state, snapshots, tasks)?,
    }
    Ok(decision)
}

fn check_plan(
    state: &RunState,
    snapshots: &BTreeMap<String, String>,
    tasks: &[PlannedTask],
) -> Result<(), String> {
    let manifest = &state.manifest;
    let lead = manifest.lead.as_ref().ok_or("this run has no lead")?;
    let room = state.room();
    if room == 0 {
        return Err("no more worker tasks are available; give the final answer".into());
    }
    if !(1..=room as usize).contains(&tasks.len()) {
        return Err(format!(
            "the plan has {} tasks; it needs 1 to {room}",
            tasks.len()
        ));
    }
    let new: BTreeSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
    if new.len() != tasks.len() {
        return Err("two tasks have the same id".into());
    }
    let reserved = format!("{}-", lead.id);
    for t in tasks {
        let id = &t.id;
        // The id is only repeated once it is known to be harmless.
        if !valid_id(id) {
            return Err("a task id is not 1-64 characters of [A-Za-z0-9._-]".into());
        }
        if state.tasks.contains_key(id) || id.starts_with(&reserved) {
            return Err(format!("task '{id}': this id is taken; choose a new one"));
        }
        for (name, text, max) in [
            ("role", &t.role, MAX_ROLE_CHARS),
            ("output", &t.output, MAX_OUTPUT_CHARS),
        ] {
            if text.trim().is_empty() || text.chars().count() > max {
                return Err(format!("task '{id}': {name} needs 1 to {max} characters"));
            }
        }
        if let Some(sources) = &t.sources
            && !(all_unique(sources) && sources.iter().all(|s| manifest.sources.contains(s)))
        {
            return Err(format!(
                "task '{id}': sources must be exact source ids from the table, each once"
            ));
        }
        let known = |d: &String| {
            let accepted = |t: &crate::state::Task| t.state == TaskState::Accepted;
            new.contains(d.as_str())
                || (!state.turns.contains(d) && state.tasks.get(d).is_some_and(accepted))
        };
        if !all_unique(&t.depends_on) || !t.depends_on.iter().all(known) {
            return Err(format!(
                "task '{id}': depends_on may only name tasks of this plan or accepted earlier ones"
            ));
        }
        if t.sources.as_ref().is_some_and(Vec::is_empty) && t.depends_on.is_empty() {
            return Err(format!("task '{id}' has nothing to read"));
        }
    }
    let specs = specs(manifest, tasks);
    if stages(&specs).is_err() {
        return Err("the tasks depend on each other in a circle".into());
    }
    match specs.iter().find_map(|t| manifest.too_large(t, snapshots)) {
        Some(problem) => Err(format!("{problem}; give it fewer sources")),
        None => Ok(()),
    }
}

/// Adapter and limits come from the approved manifest, never from the plan.
pub fn specs(manifest: &Manifest, tasks: &[PlannedTask]) -> Vec<TaskSpec> {
    let Some(lead) = &manifest.lead else {
        return Vec::new();
    };
    let spec = |t: &PlannedTask| TaskSpec {
        id: t.id.clone(),
        role: t.role.clone(),
        depends_on: t.depends_on.clone(),
        adapter: lead.workers.adapter.clone(),
        sources: t.sources.clone(),
        output: t.output.clone(),
        limits: lead.workers.limits,
        exclusive_resources: Vec::new(),
    };
    tasks.iter().map(spec).collect()
}
