//! A run led by an agent such as Dots. The lead decides what is investigated,
//! by whom and what the answer is. This module holds the rules its decisions
//! must pass: it can only use the sources, workers and budget the owner approved.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::manifest::{
    CLAUDE_ADAPTER, GEMINI_ADAPTER, LOUNGE_ADAPTER, Lead, Manifest, TaskLimits, TaskSpec, Usage,
    all_unique, estimate_tokens, stages, valid_id,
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

    /// Tasks that read the lead's answer against the sources, without having
    /// helped to write it. Several tasks each get a part of the sources.
    pub fn checks(
        &self,
        turn: &str,
        sources: &[String],
        snapshots: &BTreeMap<String, String>,
    ) -> Vec<TaskSpec> {
        let Some(limits) = self.final_check else {
            return Vec::new();
        };
        let task = |id: String, sources, output: String| TaskSpec {
            id,
            role: "independent checker who did not write the answer".into(),
            depends_on: vec![turn.into()],
            adapter: self.workers.adapter.clone(),
            sources,
            output,
            limits,
            exclusive_resources: Vec::new(),
        };
        if self.check_tasks == 1 {
            let output = "a check of the final answer given as the dependency: one claim for each of \
                          its claims, starting with SUPPORTED, CONTRADICTED or NOT SHOWN and quoting \
                          the passage that decides it, then one claim starting with MISSED for each \
                          important point it leaves out";
            return vec![task(format!("{}-check", self.id), None, output.into())];
        }
        let parts = split(sources, snapshots, self.check_tasks as usize);
        let numbered = parts.into_iter().zip(1..);
        numbered
            .map(|(part, n)| {
                // Claims without a source of the run would otherwise be nobody's.
                let rest = if n == 1 {
                    " Also judge the claims that cite only `artifact:` ids."
                } else {
                    ""
                };
                let output = format!(
                    "a check of the final answer given as the dependency, for your sources only; \
                     other workers check the rest. Give one claim for each of its claims that cites \
                     a source you have, starting with SUPPORTED, CONTRADICTED or NOT SHOWN and \
                     quoting the passage that decides it. If that claim also cites other sources, \
                     judge only the part about yours.{rest} Then give at most three claims starting \
                     with MISSED, for the most important points of your sources that the answer \
                     leaves out. Use at most three sentences per claim"
                );
                task(format!("{}-check-{n}", self.id), Some(part), output)
            })
            .collect()
    }

    /// Budget that workers may not use, so that the lead can always answer
    /// after them and the answer can be checked. The revisions of the checks
    /// share the room of one check per round.
    pub fn reserve(&self, review_rounds: u32) -> Usage {
        let turns = (0..=review_rounds).map(|_| self.turn_limits());
        let checks = (0..self.check_tasks + review_rounds).filter_map(|_| self.final_check);
        turns
            .chain(checks)
            .fold(Usage::default(), |sum, l| sum.plus(l.as_usage()))
    }
}

/// Shares the sources out in parts of similar length, largest source first.
fn split(
    sources: &[String],
    snapshots: &BTreeMap<String, String>,
    parts: usize,
) -> Vec<Vec<String>> {
    let size = |s: &String| snapshots.get(s).map_or(0, |text| estimate_tokens(text));
    let mut largest_first: Vec<&String> = sources.iter().collect();
    largest_first.sort_by_key(|s| std::cmp::Reverse(size(s)));
    let mut shares = vec![(0, Vec::new()); parts];
    for source in largest_first {
        let least = shares
            .iter_mut()
            .min_by_key(|(tokens, part): &&mut (u64, Vec<String>)| (*tokens, part.len()));
        if let Some((tokens, part)) = least {
            *tokens += size(source);
            part.push(source.clone());
        }
    }
    shares.into_iter().map(|(_, part)| part).collect()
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
            .filter(|s| !self.turns.contains(&s.id) && !self.checks.contains(&s.id))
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
        let routing = &self.manifest.routing;
        Some(Brief {
            room: self.room(),
            plans_left: self.plans_left(),
            worker: match (
                lead.workers.adapter.as_str(),
                &routing.model,
                &routing.gemini_model,
            ) {
                (CLAUDE_ADAPTER, Some(model), _) => format!("Claude (`{model}`)"),
                (GEMINI_ADAPTER, _, Some(model)) => format!("Gemini (`{model}`)"),
                (other, ..) => other.into(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_sources_into_parts_of_similar_length() {
        let texts: BTreeMap<String, String> =
            [("a", 29), ("b", 57), ("c", 34), ("d", 32), ("e", 33)]
                .map(|(id, kilobytes)| (id.into(), "x".repeat(kilobytes * 1000)))
                .into();
        let sources: Vec<String> = texts.keys().cloned().collect();
        assert_eq!(
            split(&sources, &texts, 3),
            [vec!["b"], vec!["c", "a"], vec!["e", "d"]]
        );
        // Without text to measure, every part still gets a source.
        let parts = split(&sources, &BTreeMap::new(), 5);
        assert!(parts.iter().all(|p| p.len() == 1));
    }
}
