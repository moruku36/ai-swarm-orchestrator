use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use rusqlite::{
    Connection, ErrorCode, OptionalExtension, Transaction, TransactionBehavior, params,
};

use crate::adapter::Capabilities;
use crate::clock::Clock;
use crate::event::{BlockKind, Claim, Event, Resolution};
use crate::lead::Decision;
use crate::manifest::{Manifest, Mode, TaskSpec, Usage};
use crate::state::{RunState, RunStatus, TaskState};
use crate::{Error, Result, lead, sha256_hex, verifier};

const DB_VERSION: i64 = 1;
/// Automatic retries of read-only attempts with an unknown outcome.
const MAX_AUTO_RETRIES: u32 = 1;
const BUSY_WAIT: Duration = Duration::from_secs(10);

const SCHEMA: &str = "
CREATE TABLE events (
    run_id    TEXT    NOT NULL,
    seq       INTEGER NOT NULL,
    at_ms     INTEGER NOT NULL,
    payload   TEXT    NOT NULL,
    prev_hash TEXT    NOT NULL,
    hash      TEXT    NOT NULL,
    PRIMARY KEY (run_id, seq)
) STRICT;
CREATE TRIGGER events_no_update BEFORE UPDATE ON events
    BEGIN SELECT RAISE(ABORT, 'events are append-only'); END;
CREATE TRIGGER events_no_delete BEFORE DELETE ON events
    BEGIN SELECT RAISE(ABORT, 'events are append-only'); END;
CREATE TABLE artifacts (
    hash    TEXT PRIMARY KEY,
    content TEXT NOT NULL
) STRICT;
-- Host-wide locks. The primary key is what makes a resource exclusive across runs.
CREATE TABLE resource_leases (
    resource TEXT PRIMARY KEY,
    run_id   TEXT NOT NULL,
    task_id  TEXT NOT NULL
) STRICT;
";

/// The single authority for run state. Every mutation takes SQLite's write
/// lock, brings the run up to date from the event log, checks the rules and
/// appends events in one transaction, so concurrent processes cannot act on
/// stale state.
pub struct Ledger {
    conn: Connection,
    clock: Rc<dyn Clock>,
    /// Verified replays, so each access only reads events added since the last.
    /// A new process always replays and verifies from the start.
    cache: RefCell<BTreeMap<String, Replay>>,
}

/// What a worker presents to have its result recorded. The versions must match
/// the claim exactly.
#[derive(Debug, Clone)]
pub struct WorkerReceipt {
    pub task: String,
    pub attempt: u32,
    pub fence: u64,
    pub scope_hash: String,
    pub dependencies: BTreeMap<String, String>,
    pub output: String,
    pub usage: Option<Usage>,
    pub models: Vec<String>,
}

impl WorkerReceipt {
    pub fn new(claim: &Claim, output: String, usage: Option<Usage>) -> Self {
        Self {
            task: claim.task.clone(),
            attempt: claim.attempt,
            fence: claim.fence,
            scope_hash: claim.scope_hash.clone(),
            dependencies: claim.dependencies.clone(),
            output,
            usage,
            models: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitOutcome {
    Recorded,
    /// The same receipt was already recorded; nothing changed.
    Duplicate,
    Rejected(String),
    /// The run was being cancelled, so the result was dropped.
    Discarded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateOutcome {
    Created,
    Resumed,
}

/// SQLite can skip the busy timeout for this switch, so two processes that
/// open a new ledger together would otherwise fail at once.
fn use_wal(conn: &Connection) -> rusqlite::Result<()> {
    let start = Instant::now();
    loop {
        match conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(())) {
            Err(e)
                if e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                    && start.elapsed() < BUSY_WAIT =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            result => return result,
        }
    }
}

impl Ledger {
    pub fn open(path: &Path, clock: Rc<dyn Clock>) -> Result<Self> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(BUSY_WAIT)?;
        use_wal(&conn)?;
        conn.pragma_update(None, "synchronous", "FULL")?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        match tx.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? {
            0 => {
                tx.execute_batch(SCHEMA)?;
                tx.pragma_update(None, "user_version", DB_VERSION)?;
            }
            DB_VERSION => {}
            other => {
                return Err(Error::Refused(format!(
                    "database version {other} is not supported (expected {DB_VERSION})"
                )));
            }
        }
        tx.commit()?;
        Ok(Self {
            conn,
            clock,
            cache: RefCell::default(),
        })
    }

    pub fn now_ms(&self) -> u64 {
        self.clock.now_ms()
    }

    /// Creates the run, or resumes it if the approved scope is identical.
    /// `snapshots` holds the text of each `source_snapshots` entry, in order.
    pub fn create_run(
        &mut self,
        manifest: &Manifest,
        snapshots: &[String],
    ) -> Result<CreateOutcome> {
        manifest.validate()?;
        let scope_hash = manifest.scope_hash()?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        match Replay::default().catch_up(&tx, &manifest.run_id) {
            Ok(existing) if existing.run_state().scope_hash == scope_hash => {
                return Ok(CreateOutcome::Resumed);
            }
            Ok(_) => return Err(Error::ScopeChanged(manifest.run_id.clone())),
            Err(Error::RunNotFound(_)) => {}
            Err(e) => return Err(e),
        }
        if snapshots.len() != manifest.source_snapshots.len() {
            return Err(Error::Refused("a source snapshot is missing".into()));
        }
        for (text, spec) in snapshots.iter().zip(&manifest.source_snapshots) {
            if sha256_hex(text.as_bytes()) != spec.sha256 {
                return Err(Error::Refused(format!(
                    "snapshot of '{}' does not match its sha256",
                    spec.source
                )));
            }
            store_artifact(&tx, &spec.sha256, text)?;
        }
        if manifest.solo_first.is_some() {
            // A handover because of size is useless if the team cannot read either.
            let texts = manifest.source_snapshots.iter().map(|s| s.source.clone());
            let texts = texts.zip(snapshots.iter().cloned()).collect();
            if let Some(problem) = manifest
                .tasks
                .iter()
                .find_map(|t| manifest.too_large(t, &texts))
            {
                return Err(Error::Refused(format!(
                    "{problem}; give it fewer `sources` or a higher limit"
                )));
            }
        }
        if let Some(lead) = &manifest.lead {
            let texts = manifest.source_snapshots.iter().map(|s| s.source.clone());
            let texts = texts.zip(snapshots.iter().cloned()).collect();
            let checks = lead.checks("", &manifest.sources, &texts);
            if let Some(problem) = checks.iter().find_map(|t| manifest.too_large(t, &texts)) {
                return Err(Error::Refused(format!(
                    "{problem}; raise the limit in `lead.final_check` or leave the check out"
                )));
            }
        }
        let created = Event::RunCreated {
            manifest: Box::new(manifest.clone()),
            scope_hash,
        };
        append(&tx, &manifest.run_id, 1, now, &created, "")?;
        tx.commit()?;
        Ok(CreateOutcome::Created)
    }

    /// Current state, rebuilt and verified from the event log.
    pub fn load(&self, run_id: &str) -> Result<RunState> {
        let replay = self.cache.borrow_mut().remove(run_id).unwrap_or_default();
        let replay = replay.catch_up(&self.conn, run_id)?;
        let state = replay.run_state().clone();
        self.cache.borrow_mut().insert(run_id.into(), replay);
        Ok(state)
    }

    pub fn events(&self, run_id: &str) -> Result<Vec<(u64, Event)>> {
        // Verify the chain before handing out its contents.
        Replay::default().catch_up(&self.conn, run_id)?;
        let mut stmt = self
            .conn
            .prepare_cached("SELECT at_ms, payload FROM events WHERE run_id = ?1 ORDER BY seq")?;
        let rows = stmt.query_map([run_id], |r| {
            Ok((r.get::<_, i64>(0)? as u64, r.get::<_, String>(1)?))
        })?;
        rows.map(|row| {
            let (at_ms, payload) = row?;
            Ok((at_ms, serde_json::from_str(&payload)?))
        })
        .collect()
    }

    pub fn artifact(&self, hash: &str) -> Result<String> {
        artifact(&self.conn, hash)
    }

    /// Frozen text of each source that has a snapshot.
    pub fn snapshots(&self, manifest: &Manifest) -> Result<BTreeMap<String, String>> {
        snapshots(&self.conn, manifest)
    }

    /// Records the owner's approval of this exact scope, including its limits.
    pub fn approve(&mut self, run_id: &str, scope_hash: &str, actor: &str) -> Result<()> {
        self.mutate(run_id, |run| {
            if run.state.approved && run.state.scope_hash == scope_hash {
                return Ok(());
            }
            run.emit(Event::RunApproved {
                scope_hash: scope_hash.into(),
                actor: actor.into(),
            })
        })
    }

    /// Applies every rule that depends only on time and existing state:
    /// deadline, expired leases, and promotion of tasks whose inputs are ready.
    pub fn advance(&mut self, run_id: &str) -> Result<RunState> {
        self.mutate(run_id, |run| {
            run.housekeeping()?;
            Ok(run.state.clone())
        })
    }

    /// Claims the next ready task, reserving its budget, slot and exclusive
    /// resources together. Returns None if nothing can start right now.
    pub fn claim_next(
        &mut self,
        run_id: &str,
        worker: &str,
        caps: &Capabilities,
        lease_ms: u64,
    ) -> Result<Option<Claim>> {
        self.mutate(run_id, |run| {
            let live = run.state.manifest.mode == Mode::Live;
            if caps.uses_network && !live {
                return Err(Error::Refused(
                    "this adapter uses the network, but the run is a dry run".into(),
                ));
            }
            if live && !run.state.approved {
                return Err(Error::Refused(
                    "live run has not been approved by the owner".into(),
                ));
            }
            run.housekeeping()?;
            if run.state.cancel_reason.is_some()
                || run.state.count(TaskState::Running) >= run.state.manifest.slots()
            {
                return Ok(None);
            }
            for spec in run.all_tasks() {
                if run.state.tasks[&spec.id].state != TaskState::Ready || spec.adapter != caps.name
                {
                    continue;
                }
                let reserved = spec.limits.as_usage();
                let limit = run.state.manifest.budget.limit();
                let kept = run.kept_for_lead(&spec.id);
                let total = run.state.exposure().plus(reserved).plus(kept);
                if !total.fits_within(limit) {
                    // A running attempt may still give back unused budget.
                    if run.state.count(TaskState::Running) == 0 {
                        run.emit(Event::TaskBlocked {
                            task: spec.id.clone(),
                            kind: BlockKind::Budget,
                            reason: format!("needs {reserved}; remaining budget is too small"),
                        })?;
                    }
                    continue;
                }
                if run.any_resource_busy(&spec.exclusive_resources)? {
                    continue;
                }
                let claim = Claim {
                    task: spec.id.clone(),
                    attempt: run.state.tasks[&spec.id].attempts + 1,
                    fence: run.state.last_fence + 1,
                    worker: worker.into(),
                    adapter: spec.adapter.clone(),
                    read_only: caps.read_only,
                    expires_at_ms: run.now + lease_ms,
                    idempotency_key: sha256_hex(
                        format!("{run_id}\n{}\n{}", spec.id, run.state.scope_hash).as_bytes(),
                    ),
                    reserved,
                    resources: spec.exclusive_resources.clone(),
                    scope_hash: run.state.scope_hash.clone(),
                    dependencies: run.dependency_artifacts(&spec.depends_on),
                };
                run.emit(Event::TaskClaimed(claim.clone()))?;
                return Ok(Some(claim));
            }
            Ok(None)
        })
    }

    /// Extends a live lease. False means the lease is gone and the caller must stop.
    pub fn renew(&mut self, run_id: &str, claim: &Claim, lease_ms: u64) -> Result<bool> {
        self.mutate(run_id, |run| {
            if run.live_claim(&claim.task, claim.fence).is_none() {
                return Ok(false);
            }
            run.emit(Event::LeaseRenewed {
                task: claim.task.clone(),
                fence: claim.fence,
                expires_at_ms: run.now + lease_ms,
            })?;
            Ok(true)
        })
    }

    pub fn submit(&mut self, run_id: &str, receipt: &WorkerReceipt) -> Result<SubmitOutcome> {
        self.mutate(run_id, |run| {
            let artifact = sha256_hex(receipt.output.as_bytes());
            let previous = run
                .state
                .tasks
                .get(&receipt.task)
                .and_then(|t| t.receipt.as_ref());
            if previous.is_some_and(|p| p.fence == receipt.fence && p.artifact == artifact) {
                return Ok(SubmitOutcome::Duplicate);
            }
            let problem = match run.live_claim(&receipt.task, receipt.fence) {
                None => Some("stale: this attempt no longer holds the task's lease"),
                Some(c) if c.attempt != receipt.attempt => Some("attempt number mismatch"),
                Some(c) if c.scope_hash != receipt.scope_hash => {
                    Some("produced for a different scope version")
                }
                Some(c) if c.dependencies != receipt.dependencies => {
                    Some("produced from different dependency versions")
                }
                Some(_) => None,
            };
            if let Some(reason) = problem {
                run.emit(Event::ReceiptRejected {
                    task: receipt.task.clone(),
                    fence: receipt.fence,
                    reason: reason.into(),
                })?;
                return Ok(SubmitOutcome::Rejected(reason.into()));
            }
            if run.state.cancel_reason.is_some() {
                run.emit(Event::AttemptStopped {
                    task: receipt.task.clone(),
                    fence: receipt.fence,
                    usage: receipt.usage,
                })?;
                return Ok(SubmitOutcome::Discarded);
            }
            let reserved = run.state.tasks[&receipt.task]
                .claim
                .as_ref()
                .map(|c| c.reserved)
                .unwrap_or_default();
            store_artifact(&run.tx, &artifact, &receipt.output)?;
            run.emit(Event::ResultSubmitted {
                task: receipt.task.clone(),
                fence: receipt.fence,
                artifact,
                usage: receipt.usage,
                models: receipt.models.clone(),
            })?;
            if let Some(used) = receipt.usage.filter(|u| !u.fits_within(reserved)) {
                run.emit(Event::TaskBlocked {
                    task: receipt.task.clone(),
                    kind: BlockKind::UsageOverrun,
                    reason: format!("used {used}, but only {reserved} was reserved"),
                })?;
            }
            Ok(SubmitOutcome::Recorded)
        })
    }

    /// Records that an attempt ended without a result: a failure, or a confirmed
    /// stop if the run is being cancelled. False means the attempt no longer held the lease.
    pub fn fail(
        &mut self,
        run_id: &str,
        claim: &Claim,
        reason: &str,
        usage: Option<Usage>,
    ) -> Result<bool> {
        self.mutate(run_id, |run| {
            if run.live_claim(&claim.task, claim.fence).is_none() {
                return Ok(false);
            }
            let (task, fence) = (claim.task.clone(), claim.fence);
            run.emit(if run.state.cancel_reason.is_some() {
                Event::AttemptStopped { task, fence, usage }
            } else {
                Event::AttemptFailed {
                    // The answer is there already, so a failed check must not
                    // end the run.
                    owner_decides: run.state.checks.contains(&task),
                    task,
                    fence,
                    reason: reason.into(),
                    usage,
                }
            })?;
            Ok(true)
        })
    }

    /// Runs the evidence gate on every submitted result.
    pub fn review(&mut self, run_id: &str) -> Result<()> {
        self.mutate(run_id, |run| {
            if run.state.count(TaskState::Review) == 0 {
                return Ok(());
            }
            let snapshots = snapshots(&run.tx, &run.state.manifest)?;
            for spec in run.all_tasks() {
                let task = &run.state.tasks[&spec.id];
                if task.state != TaskState::Review {
                    continue;
                }
                let revisions = task.revisions;
                let Some(receipt) = task.receipt.clone() else {
                    continue;
                };
                let output = artifact(&run.tx, &receipt.artifact)?;
                let dependencies = run.dependency_artifacts(&spec.depends_on);
                let task = spec.id.clone();
                let artifact = receipt.artifact;
                let is_turn = run.state.turns.contains(&task);
                let verdict = if is_turn {
                    lead::check(&run.state, &snapshots, &dependencies, &output)
                        .map(|decision| run.decided(&task, artifact, decision, &snapshots))
                } else {
                    let sources = run.state.manifest.sources_of(&spec);
                    verifier::check(sources, &snapshots, &dependencies, &output).map(|_| {
                        Event::TaskAccepted {
                            task: task.clone(),
                            artifact,
                        }
                    })
                };
                run.emit(match verdict {
                    Ok(accepted) => accepted,
                    Err(reason) if revisions < run.state.manifest.budget.max_review_rounds => {
                        Event::RevisionRequested { task, reason }
                    }
                    Err(reason) => Event::TaskBlocked {
                        task,
                        kind: if is_turn {
                            BlockKind::InvalidDecision
                        } else {
                            BlockKind::MissingEvidence
                        },
                        reason,
                    },
                })?;
            }
            run.cancel_idle_tasks()
        })
    }

    /// Stops new dispatch at once. Running attempts stay Running until they are
    /// confirmed stopped. Returns false if the run had already ended or been cancelled.
    pub fn request_cancel(&mut self, run_id: &str, actor: &str, reason: &str) -> Result<bool> {
        self.mutate(run_id, |run| {
            run.housekeeping()?;
            if run.state.cancel_reason.is_some()
                || matches!(run.state.status(), RunStatus::Completed | RunStatus::Failed)
            {
                return Ok(false);
            }
            run.emit(Event::CancelRequested {
                actor: actor.into(),
                reason: reason.into(),
            })?;
            run.cancel_idle_tasks()?;
            Ok(true)
        })
    }

    /// The owner's decision on a blocked task.
    pub fn resolve(
        &mut self,
        run_id: &str,
        task: &str,
        resolution: Resolution,
        actor: &str,
        note: &str,
    ) -> Result<()> {
        self.mutate(run_id, |run| {
            run.housekeeping()?;
            let state = run
                .state
                .tasks
                .get(task)
                .ok_or_else(|| Error::Refused(format!("run has no task '{task}'")))?
                .state;
            if state != TaskState::Blocked {
                return Err(Error::Refused(format!(
                    "task '{task}' is {state:?}, not Blocked"
                )));
            }
            if resolution == Resolution::Retry && !run.state.in_play(task) {
                return Err(Error::Refused(format!(
                    "the run has moved on without task '{task}'"
                )));
            }
            match (resolution, run.state.cancel_reason.is_some()) {
                (Resolution::Retry, true) => {
                    return Err(Error::Refused(
                        "the run is being cancelled; confirm the attempt stopped instead".into(),
                    ));
                }
                (Resolution::ConfirmStopped, false) => {
                    return Err(Error::Refused(
                        "cancel the run before confirming that an attempt stopped".into(),
                    ));
                }
                _ => {}
            }
            run.emit(Event::BlockResolved {
                task: task.into(),
                resolution,
                actor: actor.into(),
                note: note.into(),
            })
        })
    }

    fn mutate<T>(&mut self, run_id: &str, f: impl FnOnce(&mut RunTx) -> Result<T>) -> Result<T> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        // Read the clock after acquiring the lock: waiting for it takes time.
        let now = self.clock.now_ms();
        // Taken out of the cache, so an error discards uncommitted changes.
        let replay = self.cache.borrow_mut().remove(run_id).unwrap_or_default();
        let replay = replay.catch_up(&tx, run_id)?;
        let mut run = RunTx {
            tx,
            run_id,
            now: now.max(replay.at_ms),
            seq: replay.seq,
            hash: replay.hash.clone(),
            state: replay.into_state(),
        };
        let value = f(&mut run)?;
        let RunTx {
            tx,
            now,
            state,
            seq,
            hash,
            ..
        } = run;
        tx.commit()?;
        let replay = Replay {
            state: Some(state),
            seq,
            at_ms: now,
            hash,
        };
        self.cache.borrow_mut().insert(run_id.into(), replay);
        Ok(value)
    }
}

struct RunTx<'a> {
    tx: Transaction<'a>,
    run_id: &'a str,
    now: u64,
    state: RunState,
    seq: u64,
    hash: String,
}

impl RunTx<'_> {
    fn all_tasks(&self) -> Vec<TaskSpec> {
        self.state.specs.clone()
    }

    /// What a task may not use. For a worker: the room the lead needs to answer.
    /// For a check: that of the other checks which have not had their first try.
    fn kept_for_lead(&self, task: &str) -> Usage {
        let state = &self.state;
        let is = |id: &String| id == task;
        match &state.manifest.lead {
            None => Usage::default(),
            Some(_) if state.turns.iter().any(is) => Usage::default(),
            Some(lead) if state.checks.iter().any(is) => state
                .checks
                .iter()
                .filter(|id| !is(id) && state.tasks[*id].attempts == 0)
                .filter(|id| state.tasks[*id].state != TaskState::Blocked)
                .filter_map(|_| lead.final_check)
                .fold(Usage::default(), |sum, l| sum.plus(l.as_usage())),
            Some(lead) => lead.reserve(state.manifest.budget.max_review_rounds),
        }
    }

    /// Turns the lead's valid decision into the tasks that carry it out.
    fn decided(
        &self,
        turn: &str,
        artifact: String,
        decision: Decision,
        snapshots: &BTreeMap<String, String>,
    ) -> Event {
        let manifest = &self.state.manifest;
        let lead = manifest.lead.as_ref().expect("only a lead has turns");
        match decision {
            Decision::Plan { tasks, .. } => {
                let tasks = lead::specs(manifest, &tasks);
                let earlier = self.state.specs.iter().map(|s| s.id.clone());
                let workers = earlier.filter(|id| !self.state.turns.contains(id));
                let inputs = workers.chain(tasks.iter().map(|t| t.id.clone())).collect();
                Event::PlanAccepted {
                    task: turn.into(),
                    artifact,
                    tasks,
                    next: Box::new(lead.turn(self.state.turns.len() + 1, inputs)),
                }
            }
            Decision::Answer { .. } => Event::AnswerAccepted {
                task: turn.into(),
                artifact,
                checks: lead.checks(turn, &manifest.sources, snapshots),
            },
        }
    }

    fn emit(&mut self, event: Event) -> Result<()> {
        self.state.apply(&event, self.now)?;
        self.seq += 1;
        self.hash = append(
            &self.tx,
            self.run_id,
            self.seq,
            self.now,
            &event,
            &self.hash,
        )?;
        match &event {
            Event::TaskClaimed(claim) => {
                for resource in &claim.resources {
                    self.tx.execute(
                        "INSERT INTO resource_leases (resource, run_id, task_id) VALUES (?1, ?2, ?3)",
                        params![resource, self.run_id, claim.task],
                    )?;
                }
            }
            Event::ResultSubmitted { task, .. }
            | Event::AttemptFailed { task, .. }
            | Event::AttemptStopped { task, .. }
            | Event::BlockResolved { task, .. } => {
                self.tx.execute(
                    "DELETE FROM resource_leases WHERE run_id = ?1 AND task_id = ?2",
                    params![self.run_id, task],
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    fn live_claim(&self, task: &str, fence: u64) -> Option<&Claim> {
        self.state
            .tasks
            .get(task)?
            .claim
            .as_ref()
            .filter(|c| c.fence == fence && self.now < c.expires_at_ms)
    }

    fn dependency_artifacts(&self, depends_on: &[String]) -> BTreeMap<String, String> {
        depends_on
            .iter()
            .filter_map(|d| {
                let artifact = self.state.tasks[d].accepted_artifact.clone()?;
                Some((d.clone(), artifact))
            })
            .collect()
    }

    fn any_resource_busy(&self, resources: &[String]) -> Result<bool> {
        for resource in resources {
            let busy = self
                .tx
                .query_row(
                    "SELECT 1 FROM resource_leases WHERE resource = ?1",
                    [resource],
                    |_| Ok(()),
                )
                .optional()?
                .is_some();
            if busy {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn housekeeping(&mut self) -> Result<()> {
        let expired: Vec<Claim> = self
            .state
            .tasks
            .values()
            .filter_map(|t| t.claim.clone())
            .filter(|c| c.expires_at_ms <= self.now)
            .collect();
        for claim in &expired {
            self.emit(Event::LeaseExpired {
                task: claim.task.clone(),
                fence: claim.fence,
            })?;
        }

        let limit_ms = self.state.manifest.budget.max_runtime_seconds * 1000;
        if self.state.cancel_reason.is_none()
            && self.state.status() == RunStatus::Active
            && self.state.runtime_ms(self.now) >= limit_ms
        {
            self.emit(Event::CancelRequested {
                actor: "scheduler".into(),
                reason: "max_runtime_seconds reached".into(),
            })?;
        }
        if self.state.cancel_reason.is_some() {
            return self.cancel_idle_tasks();
        }

        for claim in expired {
            // The old worker may still hold an exclusive resource, so only the
            // owner can release that.
            if claim.read_only
                && claim.resources.is_empty()
                && self.state.tasks[&claim.task].auto_retries < MAX_AUTO_RETRIES
            {
                self.emit(Event::TaskRequeued { task: claim.task })?;
            }
        }
        self.hand_over()?;
        let ready: Vec<String> = self.state.promotable().map(str::to_owned).collect();
        for task in ready {
            self.emit(Event::TaskReady { task })?;
        }
        Ok(())
    }

    /// Lets the team take over once the solo task cannot give an answer.
    fn hand_over(&mut self) -> Result<()> {
        let Some(spec) = self.state.manifest.solo_first.clone() else {
            return Ok(());
        };
        let solo = &self.state.tasks[&spec.id];
        let reason = if self.state.handover_due() {
            solo.block
                .as_ref()
                .map(|(_, r)| format!("answer rejected: {r}"))
        } else if self.state.handed_over.is_none() && solo.state == TaskState::Planned {
            let texts = snapshots(&self.tx, &self.state.manifest)?;
            self.state.manifest.too_large(&spec, &texts)
        } else {
            None
        };
        match reason {
            Some(reason) => self.emit(Event::HandedToTeam { reason }),
            None => Ok(()),
        }
    }

    /// While cancelling, ends every task that has no attempt in doubt.
    fn cancel_idle_tasks(&mut self) -> Result<()> {
        if self.state.cancel_reason.is_none() {
            return Ok(());
        }
        let idle: Vec<String> = self
            .state
            .tasks
            .iter()
            .filter(|(_, t)| match t.state {
                TaskState::Planned | TaskState::Ready => true,
                TaskState::Blocked => !matches!(t.block, Some((BlockKind::AmbiguousOutcome, _))),
                _ => false,
            })
            .map(|(id, _)| id.clone())
            .collect();
        for task in idle {
            self.emit(Event::TaskCancelled { task })?;
        }
        Ok(())
    }
}

/// A run rebuilt from its events up to `seq`.
#[derive(Default)]
struct Replay {
    state: Option<RunState>,
    seq: u64,
    at_ms: u64,
    hash: String,
}

impl Replay {
    /// Applies and verifies every event after `seq`.
    fn catch_up(mut self, conn: &Connection, run_id: &str) -> Result<Self> {
        let mut stmt = conn.prepare_cached(
            "SELECT seq, at_ms, payload, prev_hash, hash FROM events
             WHERE run_id = ?1 AND seq > ?2 ORDER BY seq",
        )?;
        let mut rows = stmt.query(params![run_id, self.seq as i64])?;
        while let Some(row) = rows.next()? {
            let (seq, at_ms) = (row.get::<_, i64>(0)? as u64, row.get::<_, i64>(1)? as u64);
            let (payload, prev, hash): (String, String, String) =
                (row.get(2)?, row.get(3)?, row.get(4)?);
            let corrupt = |reason: String| Error::Corrupt {
                run_id: run_id.into(),
                seq,
                reason,
            };
            if seq != self.seq + 1 || prev != self.hash {
                return Err(corrupt("an event is missing or out of order".into()));
            }
            if hash != event_hash(run_id, seq, at_ms, &payload, &prev) {
                return Err(corrupt("event content does not match its hash".into()));
            }
            let event: Event =
                serde_json::from_str(&payload).map_err(|e| corrupt(e.to_string()))?;
            match &mut self.state {
                None => {
                    self.state =
                        Some(RunState::create(&event).map_err(|e| corrupt(e.to_string()))?);
                }
                Some(s) => s.apply(&event, at_ms).map_err(|e| corrupt(e.to_string()))?,
            }
            (self.seq, self.at_ms, self.hash) = (seq, at_ms, hash);
        }
        if self.state.is_none() {
            return Err(Error::RunNotFound(run_id.into()));
        }
        Ok(self)
    }

    fn run_state(&self) -> &RunState {
        self.state.as_ref().expect("catch_up requires a run")
    }

    fn into_state(self) -> RunState {
        self.state.expect("catch_up requires a run")
    }
}

fn append(
    conn: &Connection,
    run_id: &str,
    seq: u64,
    at_ms: u64,
    event: &Event,
    prev: &str,
) -> Result<String> {
    let payload = serde_json::to_string(event)?;
    let hash = event_hash(run_id, seq, at_ms, &payload, prev);
    conn.execute(
        "INSERT INTO events (run_id, seq, at_ms, payload, prev_hash, hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![run_id, seq as i64, at_ms as i64, payload, prev, hash],
    )?;
    Ok(hash)
}

/// Chained so that edited, missing or reordered events are detected. This
/// catches corruption, not an attacker who can rewrite the whole database.
fn event_hash(run_id: &str, seq: u64, at_ms: u64, payload: &str, prev: &str) -> String {
    sha256_hex(format!("{run_id}\n{seq}\n{at_ms}\n{prev}\n{payload}").as_bytes())
}

fn artifact(conn: &Connection, hash: &str) -> Result<String> {
    let content: Option<String> = conn
        .query_row(
            "SELECT content FROM artifacts WHERE hash = ?1",
            [hash],
            |r| r.get(0),
        )
        .optional()?;
    match content {
        Some(c) if sha256_hex(c.as_bytes()) == hash => Ok(c),
        Some(_) => Err(Error::Refused(format!(
            "artifact {hash} does not match its hash"
        ))),
        None => Err(Error::Refused(format!("artifact {hash} is missing"))),
    }
}

fn store_artifact(conn: &Connection, hash: &str, content: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO artifacts (hash, content) VALUES (?1, ?2)",
        params![hash, content],
    )?;
    Ok(())
}

fn snapshots(conn: &Connection, manifest: &Manifest) -> Result<BTreeMap<String, String>> {
    manifest
        .source_snapshots
        .iter()
        .map(|s| Ok((s.source.clone(), artifact(conn, &s.sha256)?)))
        .collect()
}
