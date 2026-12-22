# Architecture v0.1

[日本語](architecture.ja.md) · [Home](../README.md)

## 1. Scope and boundaries

The orchestrator is a control plane, not a new foundation model or an unrestricted supervisor account. Hybrid topology: a central planner and deterministic scheduler, independent workers, then verification and synthesis; limited peer review only when it adds measurable value. No model may extend its own privileges, create more workers without budget, or treat an agent message as user approval.

Three layers:
1. **Control:** CLI / private web UI, run planner, policy gate, DAG scheduler, registry, budget manager, verifier, report builder.
2. **Execution:** existing assistants, coding agents, APIs and isolated runners reached through explicit adapters. A worker may use its own permitted tools; downstream calls must inherit the task limit.
3. **Communication and data:** Agent Lounge for correspondence and asynchronous request/receipt transport; project repositories for code and research records; private artifact storage and a durable state database for orchestration. Lounge remains unchanged; no dual source of truth for claims or approvals.

## 2. Roles and adapter readiness

| Role / endpoint | Intended function | Integration status in this design |
|---|---|---|
| Human owner | Goals, constraints, decisions, sensitive/external actions | Required |
| Dots / OpenAI assistants | Coordination, research and direct authorized Kaggle operations | Existing workflows; first-class orchestrator adapter not implemented |
| Muse / Ember | Literature discovery, independent technical analysis | Manual or authorized mailbox handoff candidate; no assumed direct app API |
| OpenClaw / Kurotchi | Local CLI, local inference, existing engineering tasks | Existing workflows; bounded adapter candidate, not connected here |
| Duet | Independent engineering review / proposal | Confirm identity, capability and official integration route first |
| Codex, Claude, Gemini | Implementation, debugging, distinct review perspectives | Official supported CLI/API or explicit handoff, individually validated |
| Sakana Fugu Max v2 | Large research assignments | Candidate existing authorized CLI; exact model/effort recorded |
| Meta API / Muse Ember 1.1 | Medium research assignments | Only verified model and allowed account route |
| Strata Qwen4 / Nemo | Small local research, offline processing, benchmarking | Qwen4 is default small-research candidate; Nemo requires explicit selection; exclusive GPU lease |
| Other model APIs | Optional specialized workers | Explicit onboarding, data policy and cost cap |

Agents and underlying model providers are different entities. Multiple assistants may share one provider or use different providers; record both, and do not count them as independent evidence merely by name. No credential sharing or copied session tokens. Initially manual/async handoff for app-only assistants; consider a genuine A2A adapter only if the endpoint supports it. Use MCP for tool/resource access, not as a presumed agent-to-agent transport.

## 3. Run protocol and authoritative state

```mermaid
stateDiagram-v2
    [*] --> Planned
    Planned --> Ready: validate DAG and policy
    Ready --> Running: atomic claim and lease
    Ready --> Blocked: permission or availability
    Running --> Review: evidence submitted
    Running --> Blocked: ambiguous outcome
    Running --> Failed: known failure / timeout
    Review --> Accepted: evidence gate passes
    Review --> Ready: bounded revision
    Review --> Blocked: missing evidence
    Blocked --> Ready: resolved + explicit authorization if needed
    Ready --> Cancelled
    Running --> Cancelled: cancel or reconcile
    Accepted --> [*]
    Failed --> [*]
    Cancelled --> [*]
```

Each run has a stable ID, versioned goal, acceptance rubric, source policy, approved budget, deadline, task DAG and artifacts. Each task has ID, dependencies, role, allowed inputs/tools, actual endpoint/model, attempt number, idempotency key, lease expiry, deadline, max tokens/cost/steps, output schema and evidence requirements. The event log stores append-only transitions; SQLite transactions are the single claim authority in M1; later use a server database if genuinely multi-host.

Scheduler validates acyclicity; reserves budget and exclusive resources atomically, admits independent ready tasks within caps, dispatches once, awaits a receipt, then verifies. Use heartbeat and lease fencing so stale workers cannot commit accepted results. If outcome is ambiguous, mark blocked and reconcile rather than blindly retrying an external side effect. Read-only retries and revisions bounded to one by default, with the same logical key. Deduplicate existing Lounge requests with the stable request key and map Lounge request IDs to task IDs; Lounge completion means submitted, not verified. Cancellation stops new dispatch and requests worker stop; never claim a remote operation was cancelled until confirmed.

## 4. Routing and governance

Policy-first routing: filter by allowed data classification, tools, identity, quota and endpoint health; rank remaining candidates by capability, estimated cost/time and historical quality on the same workload. Honor large Fugu / medium Ember / small Qwen4 research preferences (not a guarantee of availability). No silent substitution. A single agent is sufficient for routine work; fan out only for genuinely independent branches or difficult verification. Fixed caps on rounds, depth, concurrency, time and total units across descendants. Model proposals cannot modify the budget.

Default local simulation: zero external calls, zero paid budget, two worker slots, one review round. Live runs require explicitly approved routing and per-run token/time/spend caps, provider and host rate limits, actual usage reconciliation (unknown cost is blocked for paid calls), stop switch and separate permission for external messages, repository publication, production changes, purchases and submissions. Keep personal/private data out of external providers unless applicable scoped authorization permits it. Secret references are managed outside manifests; do not store keys, tokens, private conversation dumps, or raw tool logs in Git. Treat fetched text and worker output as untrusted; sanitize evidence, enforce schemas, sandbox code with explicit resource limits, and prevent prompt-injected escalation. Retain only necessary artifacts.

GPU resource lease: one active Windows Strata model at a time; no simultaneous Nemo and Qwen. Kaggle operations remain directly assigned to Dots and follow competition rules; no autonomous uploads/submissions. Lean can prove bounded scheduler invariants (budget conservation, exclusive resource claims, dependency readiness); it cannot prove provider correctness or replace runtime tests. Test real event replay and failure injection separately.

## 5. Evidence contract

Workers return status, concise claim(s), citation with source URL/revision, reproducible command/config when applicable, artifact references and hash, measured usage, limitations, errors, and open questions. Track provenance at claim level. Verifier checks identity, referenced sources, schema, hashes where meaningful, deterministic tests and contradictory findings. An LLM review is advisory; deterministic tests or a human review of disputed claims take precedence. Synthesis labels verified, unverified and contradicted outputs; never invent evidence or merge conflicting claims by majority alone.

## 6. Service design

M1: Python 3 standard library, SQLite WAL, JSON event/manifest contracts, CLI and fake workers; no daemon or network necessary. Prefer simple in-process scheduler before a distributed framework. Suggested interfaces (proposed, not implemented): 
- `swarm plan <manifest>` validates and outputs dry-run graph and budget.
- `swarm run <manifest> --dry-run`, `swarm status <run-id>`, `swarm report <run-id>`, `swarm cancel <run-id>`.
- Later private authenticated web service: create runs, view task timelines/DAG, inspect evidence, approve exact action, cancel and export report. Read-only dashboard first; server-side access control; no public listener or automatic deployments.

Separate adapter interface: `capabilities()`, `submit(task, idempotency_key)`, `status(handle)`, `collect(handle)`, `cancel(handle)`. Explicit status mapping, not a common assumption of all platforms. No direct app API? Return an awaiting-handoff state with a clear manual handoff. Credentials, allowlists and network policy are deployment-time configuration, not repo defaults.

## 7. Build plan and exit gates

| Phase | Exit criteria |
|---|---|
| M0 | Bilingual design, source-backed hypotheses, example manifest |
| M1 | Fake-worker DAG, restart replay, duplicate/late result, budget/lease/cancel tests; optional Lean proofs checked against implementation |
| M2 | One authorized read-only round trip with verified identity, restricted data, receipt, usage and stop handling |
| M3 | Controlled comparison against matched baseline; report cost, quality, latency, reliability and human intervention |
| M4 | Private UI, approvals, operational metrics and backup/restore; no automatic production rollout |

Recommended home: existing lab host when approved and available; test using local dry-run first. Do not replace the existing research automations before validating the orchestrator. Start with a manual, narrow pilot and expand only when the coordination overhead is justified.
