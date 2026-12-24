use std::collections::BTreeMap;

use serde::Serialize;

use crate::event::{BlockKind, Claim, Event, Resolution};
use crate::manifest::{Manifest, TaskSpec, Usage};
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Planned,
    Ready,
    Running,
    Review,
    Blocked,
    Accepted,
    Failed,
    Cancelled,
}

impl TaskState {
    pub fn can_become(self, next: Self) -> bool {
        use TaskState::*;
        match self {
            Planned => matches!(next, Ready | Cancelled),
            Ready => matches!(next, Running | Blocked | Cancelled),
            Running => matches!(next, Review | Blocked | Failed | Cancelled),
            Review => matches!(next, Accepted | Ready | Blocked),
            Blocked => matches!(next, Ready | Cancelled),
            Accepted | Failed | Cancelled => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Active,
    /// Nothing can proceed until the owner resolves a blocked task.
    Blocked,
    /// Cancellation requested, but some attempt is not confirmed stopped.
    Cancelling,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Receipt {
    pub fence: u64,
    pub artifact: String,
    pub models: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Task {
    pub state: TaskState,
    pub attempts: u32,
    pub revisions: u32,
    pub auto_retries: u32,
    /// Present exactly while Running.
    pub claim: Option<Claim>,
    /// Exclusive resources, kept through an ambiguous outcome because the old
    /// worker may still be using them.
    pub resources: Vec<String>,
    pub receipt: Option<Receipt>,
    pub accepted_artifact: Option<String>,
    pub block: Option<(BlockKind, String)>,
    pub last_error: Option<String>,
}

/// A reservation whose real usage is unknown. It keeps counting against the cap.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hold {
    pub task: String,
    pub fence: u64,
    pub reserved: Usage,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunState {
    pub manifest: Manifest,
    pub scope_hash: String,
    pub approved: bool,
    /// Every task so far. A lead adds tasks while the run goes on.
    pub specs: Vec<TaskSpec>,
    pub tasks: BTreeMap<String, Task>,
    /// The lead's decisions, oldest first. The last one is current.
    pub turns: Vec<String>,
    /// The turn that gave the final answer.
    pub answer: Option<String>,
    /// The tasks that check the final answer.
    pub checks: Vec<String>,
    pub cancel_reason: Option<String>,
    /// Why the solo task handed over to the team, if it did.
    pub handed_over: Option<String>,
    pub committed: Usage,
    pub holds: Vec<Hold>,
    pub last_fence: u64,
    pub rejected_receipts: u32,
    /// Time with at least one attempt running, excluding the current stretch.
    active_ms: u64,
    active_since_ms: Option<u64>,
}

impl RunState {
    pub fn create(first: &Event) -> Result<Self> {
        let Event::RunCreated {
            manifest,
            scope_hash,
        } = first
        else {
            return Err(Error::Refused("first event is not run_created".into()));
        };
        if manifest.scope_hash()? != *scope_hash {
            return Err(Error::Refused("scope hash does not match manifest".into()));
        }
        let first_turn = manifest.lead.as_ref().map(|l| l.turn(1, Vec::new()));
        let mut state = Self {
            manifest: (**manifest).clone(),
            scope_hash: scope_hash.clone(),
            approved: false,
            specs: Vec::new(),
            tasks: BTreeMap::new(),
            turns: first_turn.iter().map(|t| t.id.clone()).collect(),
            answer: None,
            checks: Vec::new(),
            cancel_reason: None,
            handed_over: None,
            committed: Usage::default(),
            holds: Vec::new(),
            last_fence: 0,
            rejected_receipts: 0,
            active_ms: 0,
            active_since_ms: None,
        };
        for spec in manifest.all_tasks().cloned().chain(first_turn) {
            state.add(spec)?;
        }
        Ok(state)
    }

    fn add(&mut self, spec: TaskSpec) -> Result<()> {
        let task = Task {
            state: TaskState::Planned,
            attempts: 0,
            revisions: 0,
            auto_retries: 0,
            claim: None,
            resources: Vec::new(),
            receipt: None,
            accepted_artifact: None,
            block: None,
            last_error: None,
        };
        if self.tasks.insert(spec.id.clone(), task).is_some() {
            return Err(illegal(&spec.id, "task exists already"));
        }
        self.specs.push(spec);
        Ok(())
    }

    pub fn spec(&self, id: &str) -> Option<&TaskSpec> {
        self.specs.iter().find(|t| t.id == id)
    }

    pub fn apply(&mut self, event: &Event, at_ms: u64) -> Result<()> {
        let mut stopped_at = at_ms;
        match event {
            Event::RunCreated { .. } => {
                return Err(Error::Refused("run_created appears twice".into()));
            }
            Event::RunApproved { scope_hash, .. } => {
                if *scope_hash != self.scope_hash {
                    return Err(Error::Refused("approval is for a different scope".into()));
                }
                self.approved = true;
            }
            Event::TaskReady { task } | Event::TaskCancelled { task } => {
                let to = if matches!(event, Event::TaskReady { .. }) {
                    TaskState::Ready
                } else {
                    TaskState::Cancelled
                };
                if to == TaskState::Ready && !self.in_play(task) {
                    return Err(illegal(task, "its phase of the run is not active"));
                }
                self.move_to(task, to)?;
            }
            Event::HandedToTeam { reason } => {
                let solo = self.solo().map(|t| t.state);
                if self.handed_over.is_some()
                    || !(self.handover_due() || solo == Some(TaskState::Planned))
                {
                    return Err(Error::Refused("nothing to hand over to a team".into()));
                }
                self.handed_over = Some(reason.clone());
            }
            Event::TaskClaimed(claim) => {
                if claim.fence != self.last_fence + 1 {
                    return Err(illegal(&claim.task, "fence is not the next in sequence"));
                }
                self.last_fence = claim.fence;
                let t = self.move_to(&claim.task, TaskState::Running)?;
                t.attempts = claim.attempt;
                t.resources = claim.resources.clone();
                t.claim = Some(claim.clone());
            }
            Event::LeaseRenewed {
                task,
                fence,
                expires_at_ms,
            } => {
                self.running(task, *fence)?.expires_at_ms = *expires_at_ms;
            }
            Event::LeaseExpired { task, fence } => {
                let claim = self.running(task, *fence)?.clone();
                // A dead process must not consume runtime until someone notices.
                stopped_at = at_ms.min(claim.expires_at_ms);
                self.settle(&claim, None);
                let t = self.move_to(task, TaskState::Blocked)?;
                t.block = Some((
                    BlockKind::AmbiguousOutcome,
                    "lease expired; the attempt's outcome is unknown".into(),
                ));
            }
            Event::ResultSubmitted {
                task,
                fence,
                artifact,
                usage,
                models,
            } => {
                let claim = self.running(task, *fence)?.clone();
                self.settle(&claim, *usage);
                let t = self.move_to(task, TaskState::Review)?;
                t.resources.clear();
                t.receipt = Some(Receipt {
                    fence: *fence,
                    artifact: artifact.clone(),
                    models: models.clone(),
                });
            }
            Event::ReceiptRejected { .. } => self.rejected_receipts += 1,
            Event::TaskAccepted { task, artifact } => self.accept(task, artifact)?,
            Event::PlanAccepted {
                task,
                artifact,
                tasks,
                next,
            } => {
                self.accept_turn(task, artifact)?;
                for spec in tasks {
                    self.add(spec.clone())?;
                }
                self.turns.push(next.id.clone());
                self.add((**next).clone())?;
            }
            Event::AnswerAccepted {
                task,
                artifact,
                checks,
            } => {
                self.accept_turn(task, artifact)?;
                self.answer = Some(task.clone());
                for spec in checks {
                    self.checks.push(spec.id.clone());
                    self.add(spec.clone())?;
                }
            }
            Event::RevisionRequested { task, reason } => {
                let t = self.move_to(task, TaskState::Ready)?;
                t.revisions += 1;
                t.last_error = Some(reason.clone());
            }
            Event::TaskBlocked { task, kind, reason } => {
                self.move_to(task, TaskState::Blocked)?.block = Some((*kind, reason.clone()));
            }
            Event::TaskRequeued { task } => {
                self.move_to(task, TaskState::Ready)?.auto_retries += 1;
            }
            Event::BlockResolved {
                task, resolution, ..
            } => {
                let to = match resolution {
                    Resolution::Retry => TaskState::Ready,
                    Resolution::ConfirmStopped => TaskState::Cancelled,
                };
                self.move_to(task, to)?.resources.clear();
                // Real usage stays unknown, so charge the full reservation.
                let (mine, rest) = std::mem::take(&mut self.holds)
                    .into_iter()
                    .partition(|h| h.task == *task);
                self.holds = rest;
                self.committed = mine
                    .iter()
                    .fold(self.committed, |sum, h: &Hold| sum.plus(h.reserved));
            }
            Event::AttemptFailed {
                task,
                fence,
                reason,
                usage,
                owner_decides,
            } => {
                let claim = self.running(task, *fence)?.clone();
                self.settle(&claim, *usage);
                let t = if *owner_decides {
                    let t = self.move_to(task, TaskState::Blocked)?;
                    t.block = Some((BlockKind::AttemptFailed, reason.clone()));
                    t
                } else {
                    self.move_to(task, TaskState::Failed)?
                };
                t.resources.clear();
                t.last_error = Some(reason.clone());
            }
            Event::AttemptStopped { task, fence, usage } => {
                let claim = self.running(task, *fence)?.clone();
                self.settle(&claim, *usage);
                self.move_to(task, TaskState::Cancelled)?.resources.clear();
            }
            Event::CancelRequested { reason, .. } => {
                if self.cancel_reason.is_some() {
                    return Err(Error::Refused("run cancelled twice".into()));
                }
                self.cancel_reason = Some(reason.clone());
            }
        }

        match (self.active_since_ms, self.count(TaskState::Running)) {
            (None, 1..) => self.active_since_ms = Some(at_ms),
            (Some(since), 0) => {
                self.active_ms += stopped_at.saturating_sub(since);
                self.active_since_ms = None;
            }
            _ => {}
        }
        Ok(())
    }

    pub fn status(&self) -> RunStatus {
        use TaskState::*;
        let in_play = || self.tasks.iter().filter(|(id, _)| self.in_play(id));
        let any = |s| in_play().any(|(_, t)| t.state == s);
        if in_play().all(|(_, t)| t.state == Accepted) {
            RunStatus::Completed
        } else if self.cancel_reason.is_some() {
            if self
                .tasks
                .values()
                .all(|t| matches!(t.state, Accepted | Failed | Cancelled))
            {
                RunStatus::Cancelled
            } else {
                RunStatus::Cancelling
            }
        } else if any(Ready)
            || any(Running)
            || any(Review)
            || self.promotable().next().is_some()
            || self.handover_due()
        {
            RunStatus::Active
        } else if any(Blocked) {
            RunStatus::Blocked
        } else {
            RunStatus::Failed
        }
    }

    pub fn count(&self, state: TaskState) -> usize {
        self.tasks.values().filter(|t| t.state == state).count()
    }

    fn solo(&self) -> Option<&Task> {
        self.manifest
            .solo_first
            .as_ref()
            .map(|spec| &self.tasks[&spec.id])
    }

    /// Whether a task belongs to the phase that decides the run: the solo task
    /// until it hands over, then the team. With a lead: its current turn and the
    /// tasks that turn waits for, and in the end the answer and its checks.
    /// Otherwise every task.
    pub fn in_play(&self, id: &str) -> bool {
        if let Some(answer) = &self.answer {
            return id == answer || self.checks.iter().any(|c| c == id);
        }
        if let Some(turn) = self.turns.last() {
            let waiting = self.tasks[turn].state == TaskState::Planned;
            return id == turn || (waiting && !self.turns.iter().any(|t| t == id));
        }
        match &self.manifest.solo_first {
            Some(solo) => (solo.id == id) == self.handed_over.is_none(),
            None => true,
        }
    }

    /// The solo answer failed the evidence gate for good. Other failures do not
    /// count: a team would meet the same outage, unknown outcome or empty budget.
    pub fn handover_due(&self) -> bool {
        self.handed_over.is_none()
            && self
                .solo()
                .is_some_and(|t| matches!(t.block, Some((BlockKind::MissingEvidence, _))))
    }

    /// Planned tasks in play whose inputs are ready.
    pub fn promotable(&self) -> impl Iterator<Item = &str> {
        self.specs
            .iter()
            .filter(|spec| {
                self.in_play(&spec.id)
                    && self.tasks[&spec.id].state == TaskState::Planned
                    && if self.turns.contains(&spec.id) {
                        self.turn_ready(spec)
                    } else {
                        let accepted = |d| self.tasks[d].state == TaskState::Accepted;
                        spec.depends_on.iter().all(accepted)
                    }
            })
            .map(|spec| spec.id.as_str())
    }

    /// The lead also hears about tasks that gave nothing usable, so it can plan
    /// around them. If every single one failed outright, something other than
    /// the plan is broken, and asking the lead again would not help.
    fn turn_ready(&self, turn: &TaskSpec) -> bool {
        let useful = |d: &String| {
            matches!(
                self.tasks[d].state,
                TaskState::Accepted | TaskState::Blocked
            )
        };
        turn.depends_on.iter().all(|d| self.settled(d))
            && (turn.depends_on.is_empty() || turn.depends_on.iter().any(useful))
    }

    /// Whether a planned task has come to its end, with or without a result.
    /// An attempt that may still be running, or that overspent, needs the owner.
    fn settled(&self, id: &str) -> bool {
        let task = &self.tasks[id];
        match task.state {
            TaskState::Accepted | TaskState::Failed | TaskState::Cancelled => true,
            TaskState::Blocked => matches!(
                task.block,
                Some((BlockKind::MissingEvidence | BlockKind::Budget, _))
            ),
            TaskState::Planned => self.spec(id).is_some_and(|spec| {
                let lost =
                    |d: &String| self.tasks[d].state != TaskState::Accepted && self.settled(d);
                spec.depends_on.iter().any(lost)
            }),
            TaskState::Ready | TaskState::Running | TaskState::Review => false,
        }
    }

    /// Reserved by attempts that are running now.
    pub fn reserved(&self) -> Usage {
        self.tasks
            .values()
            .filter_map(|t| t.claim.as_ref())
            .fold(Usage::default(), |sum, c| sum.plus(c.reserved))
    }

    pub fn held(&self) -> Usage {
        self.holds
            .iter()
            .fold(Usage::default(), |sum, h| sum.plus(h.reserved))
    }

    /// Everything that counts against the cap.
    pub fn exposure(&self) -> Usage {
        self.committed.plus(self.reserved()).plus(self.held())
    }

    pub fn runtime_ms(&self, now_ms: u64) -> u64 {
        self.active_ms
            + self
                .active_since_ms
                .map_or(0, |since| now_ms.saturating_sub(since))
    }

    fn task_mut(&mut self, id: &str) -> Result<&mut Task> {
        self.tasks
            .get_mut(id)
            .ok_or_else(|| illegal(id, "unknown task"))
    }

    fn accept(&mut self, id: &str, artifact: &str) -> Result<()> {
        let t = self.move_to(id, TaskState::Accepted)?;
        if t.receipt.as_ref().map(|r| r.artifact.as_str()) != Some(artifact) {
            return Err(illegal(id, "accepted artifact was never submitted"));
        }
        t.accepted_artifact = Some(artifact.into());
        Ok(())
    }

    fn accept_turn(&mut self, id: &str, artifact: &str) -> Result<()> {
        if self.answer.is_some() || self.turns.last().map(String::as_str) != Some(id) {
            return Err(illegal(id, "not the lead's current turn"));
        }
        self.accept(id, artifact)
    }

    fn running(&mut self, id: &str, fence: u64) -> Result<&mut Claim> {
        self.task_mut(id)?
            .claim
            .as_mut()
            .filter(|c| c.fence == fence)
            .ok_or_else(|| illegal(id, "not running under this fence"))
    }

    fn move_to(&mut self, id: &str, to: TaskState) -> Result<&mut Task> {
        let t = self.task_mut(id)?;
        if !t.state.can_become(to) {
            return Err(illegal(id, &format!("{:?} -> {to:?}", t.state)));
        }
        t.state = to;
        t.claim = None;
        t.block = None;
        Ok(t)
    }

    fn settle(&mut self, claim: &Claim, usage: Option<Usage>) {
        match usage {
            Some(actual) => self.committed = self.committed.plus(actual),
            None => self.holds.push(Hold {
                task: claim.task.clone(),
                fence: claim.fence,
                reserved: claim.reserved,
            }),
        }
    }
}

fn illegal(task: &str, reason: &str) -> Error {
    Error::IllegalTransition {
        task: task.into(),
        reason: reason.into(),
    }
}
