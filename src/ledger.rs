use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::adapter::Capabilities;
use crate::clock::Clock;
use crate::event::{BlockKind, Claim, Event, Resolution};
use crate::manifest::{Manifest, Usage};
use crate::state::{RunState, RunStatus, TaskState};
use crate::{Error, Result, sha256_hex, verifier};

const DB_VERSION: i64 = 1;
/// Automatic retries of read-only attempts with an unknown outcome.
const MAX_AUTO_RETRIES: u32 = 1;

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
/// lock, replays the run, checks the rules and appends events in one
/// transaction, so concurrent processes cannot act on stale state.
pub struct Ledger {
    conn: Connection,
    clock: Rc<dyn Clock>,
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

impl Ledger {
    pub fn open(path: &Path, clock: Rc<dyn Clock>) -> Result<Self> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(10))?;
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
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
        Ok(Self { conn, clock })
    }

    pub fn now_ms(&self) -> u64 {
        self.clock.now_ms()
    }

    /// Creates the run, or resumes it if the approved scope is identical.
    pub fn create_run(&mut self, manifest: &Manifest) -> Result<CreateOutcome> {
        manifest.validate()?;
        let scope_hash = manifest.scope_hash()?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        match load(&tx, &manifest.run_id) {
            Ok(existing) if existing.state.scope_hash == scope_hash => {
                return Ok(CreateOutcome::Resumed);
            }
            Ok(_) => return Err(Error::ScopeChanged(manifest.run_id.clone())),
            Err(Error::RunNotFound(_)) => {}
            Err(e) => return Err(e),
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
        Ok(load(&self.conn, run_id)?.state)
    }

    pub fn events(&self, run_id: &str) -> Result<Vec<(u64, Event)>> {
        Ok(load(&self.conn, run_id)?.events)
    }

    pub fn artifact(&self, hash: &str) -> Result<String> {
        artifact(&self.conn, hash)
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
        if caps.uses_network {
            return Err(Error::Refused(
                "adapters that use the network are disabled in M1".into(),
            ));
        }
        self.mutate(run_id, |run| {
            run.housekeeping()?;
            if run.state.cancel_reason.is_some()
                || run.state.count(TaskState::Running) >= run.state.manifest.slots()
            {
                return Ok(None);
            }
            for spec in run.state.manifest.tasks.clone() {
                if run.state.tasks[&spec.id].state != TaskState::Ready || spec.adapter != caps.name
                {
                    continue;
                }
                let reserved = spec.limits.as_usage();
                let limit = run.state.manifest.budget.limit();
                if !run.state.exposure().plus(reserved).fits_within(limit) {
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
            run.tx.execute(
                "INSERT OR IGNORE INTO artifacts (hash, content) VALUES (?1, ?2)",
                params![artifact, receipt.output],
            )?;
            run.emit(Event::ResultSubmitted {
                task: receipt.task.clone(),
                fence: receipt.fence,
                artifact,
                usage: receipt.usage,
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
            for spec in run.state.manifest.tasks.clone() {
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
                run.emit(
                    match verifier::check(&run.state.manifest, &dependencies, &output) {
                        Ok(_) => Event::TaskAccepted {
                            task,
                            artifact: receipt.artifact,
                        },
                        Err(reason) if revisions < run.state.manifest.budget.max_review_rounds => {
                            Event::RevisionRequested { task, reason }
                        }
                        Err(reason) => Event::TaskBlocked {
                            task,
                            kind: BlockKind::MissingEvidence,
                            reason,
                        },
                    },
                )?;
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
        let loaded = load(&tx, run_id)?;
        let mut run = RunTx {
            tx,
            run_id,
            now: now.max(loaded.last_at_ms),
            state: loaded.state,
            seq: loaded.last_seq,
            hash: loaded.last_hash,
        };
        let value = f(&mut run)?;
        run.tx.commit()?;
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
        let ready: Vec<String> = self.state.promotable().map(str::to_owned).collect();
        for task in ready {
            self.emit(Event::TaskReady { task })?;
        }
        Ok(())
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

struct Loaded {
    state: RunState,
    events: Vec<(u64, Event)>,
    last_seq: u64,
    last_at_ms: u64,
    last_hash: String,
}

fn load(conn: &Connection, run_id: &str) -> Result<Loaded> {
    let mut stmt = conn.prepare_cached(
        "SELECT seq, at_ms, payload, prev_hash, hash FROM events WHERE run_id = ?1 ORDER BY seq",
    )?;
    let mut rows = stmt.query([run_id])?;
    let mut state: Option<RunState> = None;
    let mut events = Vec::new();
    let (mut last_seq, mut last_at_ms, mut last_hash) = (0, 0, String::new());
    while let Some(row) = rows.next()? {
        let (seq, at_ms) = (row.get::<_, i64>(0)? as u64, row.get::<_, i64>(1)? as u64);
        let (payload, prev, hash): (String, String, String) =
            (row.get(2)?, row.get(3)?, row.get(4)?);
        let corrupt = |reason: String| Error::Corrupt {
            run_id: run_id.into(),
            seq,
            reason,
        };
        if seq != last_seq + 1 || prev != last_hash {
            return Err(corrupt("an event is missing or out of order".into()));
        }
        if hash != event_hash(run_id, seq, at_ms, &payload, &prev) {
            return Err(corrupt("event content does not match its hash".into()));
        }
        let event: Event = serde_json::from_str(&payload).map_err(|e| corrupt(e.to_string()))?;
        match &mut state {
            None => state = Some(RunState::create(&event).map_err(|e| corrupt(e.to_string()))?),
            Some(s) => s.apply(&event, at_ms).map_err(|e| corrupt(e.to_string()))?,
        }
        events.push((at_ms, event));
        (last_seq, last_at_ms, last_hash) = (seq, at_ms, hash);
    }
    Ok(Loaded {
        state: state.ok_or_else(|| Error::RunNotFound(run_id.into()))?,
        events,
        last_seq,
        last_at_ms,
        last_hash,
    })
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
