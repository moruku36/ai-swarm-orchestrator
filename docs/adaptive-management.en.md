# Adaptive team orchestration and evidence management (v0.3 proposal)

[日本語](adaptive-management.ja.md) · [Architecture](architecture.en.md) · [Research](research.en.md)

## Design decisions

| Source | Adopted design | Initial implementation |
|---|---|---|
| [SMAT, v1](https://arxiv.org/abs/2612.34628v1) | Workers suggest changes to team membership, dependencies and shared knowledge | Decentralized proposals, centralized policy enforcement; bounded changes |
| [RIVET, v2](https://arxiv.org/html/2610.23239v2) | Stage-aware routing informed by previous completed trajectories | Deterministic baseline, offline/shadow scorer; use pre-call information only |
| [Hatchery event-log experiment](https://hatchery.build/blog/the-bitter-lesson-for-agent-memory) | Retrieve original evidence on demand instead of relying on lossy summaries | Scoped SQLite FTS5 index of redacted structured events; versioned source references |
| [AWS AgentCore / Bedrock governance](https://aws.amazon.com/blogs/machine-learning/reinvent-2026-recap-control-ai-costs-and-govern-agent-fleets-with-amazon-bedrock-agentcore-and-strands/) | Registry, spend reservations, per-agent visibility and stop mechanisms | Local ledger and deterministic enforcement; no AWS deployment required |

No claim of reproduction or production gains. SMAT reports improvements on ProgramBench under its own conditions; our policy-constrained adaptation is not identical.

## Status

Implemented: the lead (Dots) changes the plan while a run goes on, at most as often as the owner approved; accepted results stay; each change is one event with all its tasks; replay reuses it. See [Dots leads](architecture.en.md#2d-dots-leads-implemented). Not implemented: proposals from workers, routing scores, evidence search. The rest of this page is design.

## Runtime contract

```mermaid
flowchart TB
    H["Owner-approved goal / constraints"] --> P["Planner and initial DAG"]
    P --> S["Scheduler / policy gate"]
    S --> R["Approved adapter and model"]
    S --> B["Budget / lease ledger"]
    R --> W["Specialized worker"]
    W --> X["Role-change or knowledge proposal"]
    X --> S
    W --> E["Versioned evidence events"]
    E --> V["Independent verifier"]
    E --> F["Scoped search index"]
    F --> S
    V --> Q["Synthesis / human review"]
```

### Team changes

A worker can propose adding, splitting, pausing, resuming, or retiring a role or revising dependencies/knowledge; it cannot dispatch workers itself or expand permissions. A proposal carries run/task/actor/proposal IDs, expected graph and knowledge versions, affected roles/dependencies, reason and evidence, incremental resource estimate. An amendment that would invalidate accepted work requires a separately authorized scope revision; otherwise replan only unfinished branches. Scheduler checks DAG acyclicity, capability, data scope, approval envelope, remaining budget, max slots/depth/changes, outstanding leases and affected accepted branches; record accepted/rejected proposal with reasons. Apply only atomically. Reevaluate stale proposals. Queue a new role when slots are occupied; don't increase cap. Reconcile in-flight attempts before retiring or releasing a lease. Record graph version, attempt, chosen provider/model/route, exact signed-off rubric and source/dependency artifact versions in the event. Resume by replaying that recorded decision, never re-running routing unless a new authorized replan event is accepted. Preserve accepted unaffected branches; reject late or source-version-mismatched receipts. Record first independent judgment before peer discussion where useful.

### Routing, cost and fleet control

Filter by approved model, identity, data/tool policy, capacity and availability, then estimate time/quality/cost using past outcomes and current phase. Use shadow decisions initially. Score only pre-call state and actually available prior outputs. No automatic replacement when unavailable and no live policy relaxation. Store reserved and confirmed usage separately from estimates and unknowns; charge planner/checkers/tools/compute too where measurable. For each cap, committed + reserved ≤ approved limit. Reserve upper-bound usage atomically before dispatch. Reconcile receipt; hold reservation for unknown result or spend. A gateway enforces only traffic it receives. Manual/app-only routes without equivalent usage controls remain handoff-only. Show costs, quota, credit, telemetry gaps and owner/provider separately; pause or quarantine prevents new dispatch, not a guarantee of remote termination. Reconcile remote state.

### Evidence memory

Structured append-only policy/evidence events are authoritative, not chat or a derived summary. Index allowed redacted events with read-only parameterized queries; include source ID, revision/epoch, hash, acceptance state and a reference. Keep protected inputs, secret checks and credentials out of searchable text. Version corrections, invalidate stale views, restrict cross-run queries, apply retention/deletion to source payloads, derived indexes, caches and backups. Approvals and leases must always be checked against live state, not remembered text.

**Additional channel gate (proposed):** historical structural acceptance alone does not make an artifact eligible for peer retrieval, summarization or reuse. Follow [shared-result propagation control](channel-integrity.en.md): return only independently cleared, minimal projections to agents; recheck clearance version, provenance and exposure limits, and propagate revocations to indexes, caches and derived artifacts. Raw audit records stay in a restricted view.

## Evaluation addition

- **E4 fixed team vs bounded dynamic role proposals**: fixed initial team, models, tasks, aggregate time/cost and max slots. Inject missing specialty, contradictions, stale graph and stalled workers. Measure verified outcome, rework, budget, proposals/acceptances, duplicate execution and burden. Keep independent attempts as baseline.
- **E5 fixed routing vs shadow pre-call scorer**: synthetic completed traces, task-level train/holdout separation; compare latency and accepted quality per measured cost, including routing and verification.
- **E6 evidence/restart + governance**: test no retrieval vs direct event search vs curated references, stale versions/access revocation and context loss. Test crash at every event boundary; exact replay, recorded route, unchanged verified branches, stale and wrong-source receipt rejection. Inject concurrent reservations, duplicates and unknown charges; enforce cap and hold reservation. Negative controls demonstrate test sensitivity.

M1: fake adapters, two slots, zero external calls/paid spend, at most two role-change proposals accepted, one review round. No model deployment or external data sharing. Real integration requires separate user-approved provider routes and budgets.
