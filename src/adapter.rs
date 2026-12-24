use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use crate::clock::Clock;
use crate::manifest::{MOCK_ADAPTER, MicroUsd, TaskSpec, Usage};
use crate::verifier::{EvidenceClaim, WorkerOutput};

#[derive(Debug, Clone)]
pub struct Capabilities {
    pub name: &'static str,
    /// True only if repeating an attempt can never repeat an external effect.
    pub read_only: bool,
    pub uses_network: bool,
    /// The work outlives this process, and `submit` with the same key and
    /// attempt finds it again instead of starting it twice.
    pub resumable: bool,
    /// How often `status` is worth asking.
    pub poll: Duration,
}

/// For workers in this process or its children.
pub const FAST_POLL: Duration = Duration::from_millis(20);

#[derive(Debug, Clone)]
pub struct TaskRequest {
    pub goal: String,
    pub sources: Vec<String>,
    pub task: TaskSpec,
    pub attempt: u32,
    /// Accepted artifact hash per dependency.
    pub dependencies: BTreeMap<String, String>,
    /// Accepted output per dependency.
    pub dependency_outputs: BTreeMap<String, String>,
    /// Frozen text per source.
    pub snapshots: BTreeMap<String, String>,
    /// Why the previous attempt was sent back, if it was.
    pub feedback: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Handle(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerStatus {
    Running,
    Finished,
    /// Confirmed stopped after a cancel request.
    Cancelled,
    /// Contact lost. The lease is not renewed while this lasts.
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Collected {
    pub result: Result<String, String>,
    /// None when the provider did not report usage.
    pub usage: Option<Usage>,
    /// Models the provider reports having used.
    pub models: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum SubmitError {
    /// Refused before any work began.
    NotStarted(String),
    /// The request may have been received.
    Ambiguous(String),
}

pub trait Adapter {
    fn capabilities(&self) -> Capabilities;
    /// The key is the same for every attempt of a task, so a provider that
    /// supports idempotency can deduplicate retries.
    fn submit(
        &mut self,
        request: TaskRequest,
        idempotency_key: &str,
    ) -> Result<Handle, SubmitError>;
    /// Finds work submitted by an earlier process, without starting any.
    fn find(&mut self, _attempt: u32, _idempotency_key: &str) -> Option<Handle> {
        None
    }
    fn status(&mut self, handle: Handle) -> WorkerStatus;
    fn collect(&mut self, handle: Handle) -> Collected;
    /// Requests a stop. Only `status` returning `Cancelled` confirms it.
    fn cancel(&mut self, handle: Handle);
}

/// Scripted misbehaviour for failure-injection tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Fail,
    RefuseSubmit,
    AmbiguousSubmit,
    LoseContact,
    NoEvidence,
    Malformed,
    UnknownUsage,
    ExceedReservation,
    IgnoreCancel,
}

/// Deterministic in-memory worker. It reads nothing and calls nobody.
pub struct MockAdapter {
    clock: Rc<dyn Clock>,
    delay_ms: u64,
    faults: BTreeMap<(String, u32), Fault>,
    jobs: Vec<Job>,
}

struct Job {
    request: TaskRequest,
    done_at_ms: u64,
    cancelled: bool,
}

impl MockAdapter {
    pub fn new(clock: Rc<dyn Clock>, delay_ms: u64) -> Self {
        Self {
            clock,
            delay_ms,
            faults: BTreeMap::new(),
            jobs: Vec::new(),
        }
    }

    pub fn with_fault(mut self, task: &str, attempt: u32, fault: Fault) -> Self {
        self.faults.insert((task.into(), attempt), fault);
        self
    }

    /// Task IDs in dispatch order.
    pub fn dispatched(&self) -> Vec<&str> {
        self.jobs
            .iter()
            .map(|j| j.request.task.id.as_str())
            .collect()
    }

    fn fault(&self, request: &TaskRequest) -> Option<Fault> {
        self.faults
            .get(&(request.task.id.clone(), request.attempt))
            .copied()
    }

    fn job(&self, handle: Handle) -> &Job {
        &self.jobs[handle.0 as usize]
    }
}

impl Adapter for MockAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            name: MOCK_ADAPTER,
            read_only: true,
            uses_network: false,
            resumable: false,
            poll: FAST_POLL,
        }
    }

    fn submit(&mut self, request: TaskRequest, _key: &str) -> Result<Handle, SubmitError> {
        match self.fault(&request) {
            Some(Fault::RefuseSubmit) => {
                return Err(SubmitError::NotStarted("mock refused the task".into()));
            }
            Some(Fault::AmbiguousSubmit) => {
                return Err(SubmitError::Ambiguous("mock connection dropped".into()));
            }
            _ => {}
        }
        self.jobs.push(Job {
            request,
            done_at_ms: self.clock.now_ms() + self.delay_ms,
            cancelled: false,
        });
        Ok(Handle(self.jobs.len() as u64 - 1))
    }

    fn status(&mut self, handle: Handle) -> WorkerStatus {
        let job = self.job(handle);
        if self.fault(&job.request) == Some(Fault::LoseContact) {
            WorkerStatus::Unknown
        } else if job.cancelled {
            WorkerStatus::Cancelled
        } else if self.clock.now_ms() >= job.done_at_ms {
            WorkerStatus::Finished
        } else {
            WorkerStatus::Running
        }
    }

    fn collect(&mut self, handle: Handle) -> Collected {
        let request = &self.job(handle).request;
        let fault = self.fault(request);
        let limit = request.task.limits;
        let mut usage = Some(Usage {
            tokens: if self.job(handle).cancelled {
                0
            } else {
                limit.max_tokens / 2
            },
            external_calls: 0,
            paid: MicroUsd(0),
        });
        let mut sources: Vec<String> = request
            .dependencies
            .values()
            .map(|hash| format!("artifact:{hash}"))
            .collect();
        sources.extend(request.sources.first().cloned());
        let mut output = WorkerOutput {
            claims: vec![EvidenceClaim {
                text: format!(
                    "[simulated] {} produced: {}",
                    request.task.id, request.task.output
                ),
                sources,
                quote: request
                    .sources
                    .first()
                    .and_then(|source| request.snapshots.get(source))
                    .map(|text| text.chars().take(200).collect()),
            }],
            limitations: vec!["Mock output; no source was read.".into()],
            open_questions: Vec::new(),
        };
        let mut result = None;
        match fault {
            Some(Fault::Fail) => result = Some(Err("mock worker failed".into())),
            Some(Fault::Malformed) => {
                result = Some(Ok(r#"{"claims":[],"budget":{"max_paid_usd":1000}}"#.into()));
            }
            Some(Fault::NoEvidence) => output.claims[0].sources.clear(),
            Some(Fault::UnknownUsage) => usage = None,
            Some(Fault::ExceedReservation) => {
                usage = Some(Usage {
                    tokens: limit.max_tokens + 1,
                    ..Usage::default()
                });
            }
            _ => {}
        }
        Collected {
            result: result.unwrap_or_else(|| {
                Ok(serde_json::to_string(&output).expect("worker output serializes"))
            }),
            usage,
            models: Vec::new(),
        }
    }

    fn cancel(&mut self, handle: Handle) {
        if self.fault(&self.job(handle).request) != Some(Fault::IgnoreCancel) {
            self.jobs[handle.0 as usize].cancelled = true;
        }
    }
}
