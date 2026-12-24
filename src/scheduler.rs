use std::collections::BTreeMap;
use std::time::Duration;

use crate::adapter::{Adapter, Handle, SubmitError, TaskRequest, WorkerStatus};
use crate::event::Claim;
use crate::ledger::{Ledger, WorkerReceipt};
use crate::state::{RunState, RunStatus, TaskState};
use crate::{Error, Result};

pub const DEFAULT_LEASE_MS: u64 = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settled {
    /// The run ended, or needs a decision from the owner.
    Status(RunStatus),
    /// Ready work is waiting for an exclusive resource held by another run.
    WaitingForResource,
}

/// Drives one run in this process. All decisions live in the ledger, so the
/// scheduler can be killed at any point and another one can continue.
pub struct Scheduler<'a, A: Adapter> {
    ledger: &'a mut Ledger,
    adapter: &'a mut A,
    run_id: String,
    worker: String,
    lease_ms: u64,
    in_flight: BTreeMap<u64, InFlight>,
}

struct InFlight {
    claim: Claim,
    handle: Handle,
    stop_sent: bool,
}

impl<'a, A: Adapter> Scheduler<'a, A> {
    pub fn new(
        ledger: &'a mut Ledger,
        adapter: &'a mut A,
        run_id: &str,
        worker: &str,
        lease_ms: u64,
    ) -> Self {
        Self {
            ledger,
            adapter,
            run_id: run_id.into(),
            worker: worker.into(),
            lease_ms,
            in_flight: BTreeMap::new(),
        }
    }

    /// One pass: poll workers, verify results, then dispatch what is ready.
    pub fn tick(&mut self) -> Result<RunState> {
        let state = self.ledger.advance(&self.run_id)?;
        self.adopt(&state)?;
        for fence in self.in_flight.keys().copied().collect::<Vec<_>>() {
            self.poll(fence, &state)?;
        }
        self.ledger.review(&self.run_id)?;
        let caps = self.adapter.capabilities();
        while let Some(claim) =
            self.ledger
                .claim_next(&self.run_id, &self.worker, &caps, self.lease_ms)?
        {
            self.dispatch(claim)?;
        }
        self.ledger.load(&self.run_id)
    }

    /// Ticks until the run ends or cannot continue without outside help.
    pub fn run(&mut self, mut sleep: impl FnMut(Duration)) -> Result<Settled> {
        let caps = self.adapter.capabilities();
        let mut stopping = false;
        loop {
            let state = self.tick()?;
            let status = state.status();
            let running = state.count(TaskState::Running) > 0;
            match status {
                RunStatus::Active if !running && state.count(TaskState::Ready) > 0 => {
                    return Ok(Settled::WaitingForResource);
                }
                RunStatus::Active => {}
                // One more pass shows whether the stop worked. Work that outlives
                // this process is not worth waiting for.
                RunStatus::Cancelling if running && !(stopping && caps.resumable) => {
                    stopping = true;
                }
                done => return Ok(Settled::Status(done)),
            }
            sleep(caps.poll);
        }
    }

    /// Takes over attempts that an earlier process left running, if the
    /// adapter can find them again.
    fn adopt(&mut self, state: &RunState) -> Result<()> {
        let caps = self.adapter.capabilities();
        if !caps.resumable {
            return Ok(());
        }
        let orphans = state.tasks.values().filter_map(|t| t.claim.clone());
        for claim in orphans.filter(|c| c.adapter == caps.name) {
            if self.in_flight.contains_key(&claim.fence) {
                continue;
            }
            match self.adapter.find(claim.attempt, &claim.idempotency_key) {
                Some(handle) => self.track(claim, handle),
                None if state.cancel_reason.is_none() => self.dispatch(claim)?,
                None => {}
            }
        }
        Ok(())
    }

    fn track(&mut self, claim: Claim, handle: Handle) {
        let entry = InFlight {
            claim,
            handle,
            stop_sent: false,
        };
        self.in_flight.insert(entry.claim.fence, entry);
    }

    fn dispatch(&mut self, claim: Claim) -> Result<()> {
        let state = self.ledger.load(&self.run_id)?;
        let spec = state
            .manifest
            .task(&claim.task)
            .ok_or_else(|| Error::Refused(format!("claimed unknown task '{}'", claim.task)))?;
        let sources = state.manifest.sources_of(spec);
        let mut snapshots = self.ledger.snapshots(&state.manifest)?;
        snapshots.retain(|source, _| sources.contains(source));
        let request = TaskRequest {
            goal: state.manifest.goal.clone(),
            sources: sources.to_vec(),
            task: spec.clone(),
            attempt: claim.attempt,
            dependencies: claim.dependencies.clone(),
            dependency_outputs: claim
                .dependencies
                .iter()
                .map(|(task, hash)| Ok((task.clone(), self.ledger.artifact(hash)?)))
                .collect::<Result<_>>()?,
            snapshots,
            feedback: state.tasks[&claim.task].last_error.clone(),
        };
        match self.adapter.submit(request, &claim.idempotency_key) {
            Ok(handle) => self.track(claim, handle),
            Err(SubmitError::NotStarted(reason)) => {
                self.ledger
                    .fail(&self.run_id, &claim, &reason, Some(Default::default()))?;
            }
            // Never resend blindly: `adopt` looks for it if the adapter can,
            // otherwise the lease runs out and the outcome is unknown.
            Err(SubmitError::Ambiguous(_)) => {}
        }
        Ok(())
    }

    fn poll(&mut self, fence: u64, state: &RunState) -> Result<()> {
        let Some(job) = self.in_flight.get_mut(&fence) else {
            return Ok(());
        };
        let current = state.tasks[&job.claim.task]
            .claim
            .as_ref()
            .filter(|c| c.fence == fence);
        let status = self.adapter.status(job.handle);
        if status == WorkerStatus::Running
            && !job.stop_sent
            && (current.is_none() || state.cancel_reason.is_some())
        {
            self.adapter.cancel(job.handle);
            job.stop_sent = true;
        }
        match status {
            WorkerStatus::Running => {
                // Work that outlives this process has one lease for its whole time.
                if let Some(c) = current.filter(|_| !self.adapter.capabilities().resumable) {
                    let remaining = c.expires_at_ms.saturating_sub(self.ledger.now_ms());
                    if remaining < self.lease_ms / 2 {
                        self.ledger.renew(&self.run_id, &job.claim, self.lease_ms)?;
                    }
                }
                return Ok(());
            }
            WorkerStatus::Unknown => return Ok(()),
            WorkerStatus::Finished => {
                let collected = self.adapter.collect(job.handle);
                match collected.result {
                    Ok(output) => {
                        let receipt = WorkerReceipt {
                            models: collected.models,
                            ..WorkerReceipt::new(&job.claim, output, collected.usage)
                        };
                        self.ledger.submit(&self.run_id, &receipt)?;
                    }
                    Err(reason) => {
                        self.ledger
                            .fail(&self.run_id, &job.claim, &reason, collected.usage)?;
                    }
                }
            }
            WorkerStatus::Cancelled => {
                let usage = self.adapter.collect(job.handle).usage;
                self.ledger
                    .fail(&self.run_id, &job.claim, "worker stopped", usage)?;
            }
        }
        self.in_flight.remove(&fence);
        Ok(())
    }
}
