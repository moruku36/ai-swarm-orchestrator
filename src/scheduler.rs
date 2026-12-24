use std::collections::BTreeMap;
use std::time::Duration;

use crate::adapter::{Adapter, FAST_POLL, Handle, SubmitError, TaskRequest, WorkerStatus};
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

/// An adapter, and how long a claim lasts before it must be renewed.
struct Route<'a> {
    adapter: &'a mut dyn Adapter,
    lease_ms: u64,
}

/// Drives one run in this process. All decisions live in the ledger, so the
/// scheduler can be killed at any point and another one can continue.
pub struct Scheduler<'a> {
    ledger: &'a mut Ledger,
    routes: Vec<Route<'a>>,
    run_id: String,
    worker: String,
    in_flight: BTreeMap<u64, InFlight>,
}

struct InFlight {
    claim: Claim,
    /// Index into `routes`.
    route: usize,
    handle: Handle,
    stop_sent: bool,
}

impl<'a> Scheduler<'a> {
    pub fn new(
        ledger: &'a mut Ledger,
        adapter: &'a mut dyn Adapter,
        run_id: &str,
        worker: &str,
        lease_ms: u64,
    ) -> Self {
        Self {
            ledger,
            routes: vec![Route { adapter, lease_ms }],
            run_id: run_id.into(),
            worker: worker.into(),
            in_flight: BTreeMap::new(),
        }
    }

    /// Adds another adapter, for runs in which several kinds of worker take part.
    pub fn with(mut self, adapter: &'a mut dyn Adapter, lease_ms: u64) -> Self {
        self.routes.push(Route { adapter, lease_ms });
        self
    }

    /// One pass: poll workers, verify results, then dispatch what is ready.
    pub fn tick(&mut self) -> Result<RunState> {
        let state = self.ledger.advance(&self.run_id)?;
        self.adopt(&state)?;
        for fence in self.in_flight.keys().copied().collect::<Vec<_>>() {
            self.poll(fence, &state)?;
        }
        self.ledger.review(&self.run_id)?;
        for route in 0..self.routes.len() {
            let caps = self.routes[route].adapter.capabilities();
            let lease_ms = self.routes[route].lease_ms;
            while let Some(claim) =
                self.ledger
                    .claim_next(&self.run_id, &self.worker, &caps, lease_ms)?
            {
                self.dispatch(route, claim)?;
            }
        }
        self.ledger.load(&self.run_id)
    }

    /// Ticks until the run ends or cannot continue without outside help.
    pub fn run(&mut self, mut sleep: impl FnMut(Duration)) -> Result<Settled> {
        let caps: Vec<_> = self
            .routes
            .iter()
            .map(|r| r.adapter.capabilities())
            .collect();
        let mut stopping = false;
        loop {
            let state = self.tick()?;
            let status = state.status();
            let running = state.count(TaskState::Running) > 0;
            let in_use = |name: &str| {
                let mut claims = state.tasks.values().filter_map(|t| t.claim.as_ref());
                claims.any(|c| c.adapter == name)
            };
            match status {
                RunStatus::Active if !running && state.count(TaskState::Ready) > 0 => {
                    return Ok(Settled::WaitingForResource);
                }
                RunStatus::Active => {}
                // One more pass shows whether the stop worked. Work that outlives
                // this process is not worth waiting for.
                RunStatus::Cancelling
                    if running
                        && !(stopping && !caps.iter().any(|c| !c.resumable && in_use(c.name))) =>
                {
                    stopping = true;
                }
                done => return Ok(Settled::Status(done)),
            }
            // As often as the quickest kind of worker still running is worth asking.
            let used = caps.iter().filter(|c| in_use(c.name)).map(|c| c.poll);
            let any = caps.iter().map(|c| c.poll).min();
            sleep(used.min().or(any).unwrap_or(FAST_POLL));
        }
    }

    /// Takes over attempts that an earlier process left running, if the
    /// adapter can find them again.
    fn adopt(&mut self, state: &RunState) -> Result<()> {
        for route in 0..self.routes.len() {
            let caps = self.routes[route].adapter.capabilities();
            if !caps.resumable {
                continue;
            }
            let orphans = state.tasks.values().filter_map(|t| t.claim.clone());
            for claim in orphans.filter(|c| c.adapter == caps.name) {
                if self.in_flight.contains_key(&claim.fence) {
                    continue;
                }
                let adapter = &mut self.routes[route].adapter;
                match adapter.find(claim.attempt, &claim.idempotency_key) {
                    Some(handle) => self.track(route, claim, handle),
                    None if state.cancel_reason.is_none() => self.dispatch(route, claim)?,
                    None => {}
                }
            }
        }
        Ok(())
    }

    fn track(&mut self, route: usize, claim: Claim, handle: Handle) {
        let entry = InFlight {
            claim,
            route,
            handle,
            stop_sent: false,
        };
        self.in_flight.insert(entry.claim.fence, entry);
    }

    fn dispatch(&mut self, route: usize, claim: Claim) -> Result<()> {
        let state = self.ledger.load(&self.run_id)?;
        let spec = state
            .spec(&claim.task)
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
            lead: state.brief().filter(|_| state.turns.contains(&spec.id)),
        };
        let adapter = &mut self.routes[route].adapter;
        match adapter.submit(request, &claim.idempotency_key) {
            Ok(handle) => self.track(route, claim, handle),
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
        let Route { adapter, lease_ms } = &mut self.routes[job.route];
        let status = adapter.status(job.handle);
        if status == WorkerStatus::Running
            && !job.stop_sent
            && (current.is_none() || state.cancel_reason.is_some())
        {
            adapter.cancel(job.handle);
            job.stop_sent = true;
        }
        match status {
            WorkerStatus::Running => {
                // Work that outlives this process has one lease for its whole time.
                if let Some(c) = current.filter(|_| !adapter.capabilities().resumable) {
                    let remaining = c.expires_at_ms.saturating_sub(self.ledger.now_ms());
                    if remaining < *lease_ms / 2 {
                        self.ledger.renew(&self.run_id, &job.claim, *lease_ms)?;
                    }
                }
                return Ok(());
            }
            WorkerStatus::Unknown => return Ok(()),
            WorkerStatus::Finished => {
                let collected = adapter.collect(job.handle);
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
                let usage = adapter.collect(job.handle).usage;
                self.ledger
                    .fail(&self.run_id, &job.claim, "worker stopped", usage)?;
            }
        }
        self.in_flight.remove(&fence);
        Ok(())
    }
}
