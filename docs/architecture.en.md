# Architecture v0.3

[日本語](architecture.ja.md) · [Home](../README.md)

## 1. Scope and boundaries

The orchestrator is a research tool: Dots leads, and this program is the control plane that carries out its plans and enforces the owner's limits. It is not a new foundation model or an unrestricted supervisor account. Dots judges whether to answer alone or to divide the work; the scheduler stays deterministic. Limit peer review to cases where it adds measurable value. No model may extend its own privileges, create more workers without budget, or treat an agent message as user approval.

Three layers:
1. **Control:** CLI / private web UI, run planner, policy gate, DAG scheduler, registry, budget manager, verifier, report builder.
2. **Execution:** existing assistants, coding agents, APIs and isolated runners reached through explicit adapters. A worker may use its own permitted tools; downstream calls must inherit the task limit.
3. **Communication and data:** Agent Lounge for correspondence and asynchronous request/receipt transport; project repositories for code and research records; private artifact storage and a durable state database for orchestration. Lounge remains unchanged; no dual source of truth for claims or approvals.

## 2. Roles and adapter readiness

| Role / endpoint | Intended function | Integration status in this design |
|---|---|---|
| Human owner | Goals, constraints, decisions, sensitive/external actions | Required |
| Dots / OpenAI assistants | **Lead:** plans the research, reads the results and gives the answer (section 2d). Direct authorized Kaggle operations | Existing workflows; reached through the `agent-lounge` adapter (one live request completed). Dots runs its own tools on its side; those calls do not pass through this system, so it cannot check or limit them |
| Muse / Ember | Literature discovery, independent technical analysis | Manual or authorized mailbox handoff candidate; no assumed direct app API |
| OpenClaw / Kurotchi | Local CLI, local inference, existing engineering tasks | Existing workflows; bounded adapter candidate, not connected here |
| Duet | Independent engineering review / proposal | Confirm identity, capability and official integration route first |
| Claude | **Worker** for Dots, and independent check of its answer | Connected through the `claude-cli` adapter, without tools |
| Gemini | Second **worker** or checker, from another provider than Dots and Claude | Connected through the `antigravity-cli` adapter; tools are denied and an answer that used one is refused |
| Codex | **Worker** or checker in runs that Dots does not lead, since both come from OpenAI | Connected through the `codex-cli` adapter, with tools switched off and a ChatGPT login only |
| Sakana Fugu Max v2 | Large research assignments | Candidate existing authorized CLI; exact model/effort recorded |
| Meta API / Muse Ember 1.1 | Medium research assignments | Only verified model and allowed account route |
| Strata Qwen4 / Nemo | Small local research, offline processing, benchmarking | Qwen4 is default small-research candidate; Nemo requires explicit selection; exclusive GPU lease |
| Other model APIs | Optional specialized workers | Explicit onboarding, data policy and cost cap |

Agents and underlying model providers are different entities. Multiple assistants may share one provider or use different providers; record both, and do not count them as independent evidence merely by name. No credential sharing or copied session tokens. Initially manual/async handoff for app-only assistants; consider a genuine A2A adapter only if the endpoint supports it. Use MCP for tool/resource access, not as a presumed agent-to-agent transport.

## 2a. Topology selection and adaptive planning (Google research)

Inspired by [Towards a Science of Scaling Agent Systems, v3](https://arxiv.org/abs/2512.08296v3), the scheduler chooses a topology **before** dispatch, rather than assuming more agents are better. In a led run, Dots makes this choice, and answering without workers is one of the options. The planner records task type, dependency depth, independent work units, state-sharing intensity, estimated communication overhead, baseline success uncertainty and verification cost.

| Topology | Choose when | Coordination |
|---|---|---|
| Solo | Tightly sequential work, simple tasks, already-effective baseline | One owner and a bounded self-check |
| Independent | Multiple independent candidate solutions or perspectives | No peer influence until a fixed evidence-based selection |
| Centralized swarm | Broad, separable research or code ownership | One coordinator, 2–4 specialist slots, shared task board and verifier |
| Hybrid | Decomposable milestones but some cross-role questions | Central DAG plus scoped, evidence-bearing peer updates |

Choose solo whenever independence is unclear. Local measurements, not thresholds copied from a paper, determine the eventual routing rules. Model and topology selection are separate: [Antigravity's Hydrogen + Orchestrator](https://antigravity.google/blog/gemini-4-hydrogen-in-google-antigravity/) motivates stage-aware planning/execution/repair, with an approved model roster. Escalate for missing prerequisites, contradictory evidence, blocked tests, or exhausted repair rounds. Replan only unfinished branches; retain validated results and remaining budget. Changing model, scope or cost outside the approved envelope requires consent.

**Implemented: one worker first.** An optional `solo_first` task runs before the approved team graph, under the same budget and approval. A `HandedToTeam` event starts the graph, at most once, when the evidence gate rejects the solo answer after its last revision or when its snapshots exceed its token limit by estimate. Provider failures, unknown results and exhausted budgets stop the run instead. The team is fixed in advance; it is not proposed at run time.

## 2b. Shared board, ownership and isolation

Drawing from [Antigravity Swarm](https://antigravity.google/docs/swarm/), publish a scoped task brief with acceptance criteria, allowed directories, dependencies and intended owner to a run-specific board. Board posts: assignment, finding, question, blocker, result, review verdict, response; every post has run/task ID, actor, timestamp and artifact reference. The board is a read model of the authoritative event ledger, not a source of permissions. Agents may ask questions and reference evidence, but direct peer messages cannot create runnable tasks, change policy, or grant authority. Wake workers only for actionable events; use bounded polling for async external adapters, not token-consuming idle conversations. A stale-run monitor marks no-progress / quota wait states, alerts the coordinator and avoids duplicate dispatch.

For edits, allocate isolated working copies/branches and file ownership; the verifier runs tests in a separate copy. Shared read-only base revisions are safe; never share a mutable Git object store across concurrently writing workers. Changes touching overlapping interfaces require explicit coordination. The integration owner applies patches to a candidate integration branch and re-tests the combined result. Actual Git push/merge stays behind an explicit approval gate.

## 2c. Bounded dynamic team management (v0.3)

See [Adaptive management](adaptive-management.en.md). Record worker-originated role/knowledge proposals and accept them only through centralized policy, atomic DAG changes and bounded budgets. Keep accepted unaffected branches and replay recorded route, attempt, rubric and source versions after interruption. Changes invalidating accepted work require separately authorized scope revision. Initial routing is deterministic; evaluate stage-aware scoring in shadow mode. Reserve resources before dispatch and retain unknown reservations until reconciliation. Evidence retrieval is a scoped read model, never a permission source.

## 2d. Dots leads (implemented)

| Decides | Who |
|---|---|
| Question, sources, model, limits, number of plans and tasks | Owner, by approving the manifest's hash |
| What to investigate, division of work, order, whether results suffice, the answer | Dots |
| Findings of one task; check of the final answer | Claude |
| Whether a plan is inside the approved scope, whether quotes exist, when something may start or must stop | Program |

**Turns.** Each decision by Dots is a task (`<id>-1`, `<id>-2`, ...) with the usual lease, fence and evidence rules. Its output is either `plan` or `answer`. An accepted plan is one `PlanAccepted` event that contains the new tasks and Dots' next turn, so a crash can never leave a plan without them, and a replay never asks for the plan again. An accepted answer is one `AnswerAccepted` event that adds the check.

**What a plan can say.** Task id, role, expected output, sources and dependencies. Adapter, model and limits come from the manifest, and unknown fields are rejected. A plan is refused if it has too many tasks, names an unapproved source, depends on something that was not accepted, contains a cycle, or gives a worker more text than its token limit allows by estimate. The reason goes back to Dots once; after that the owner decides.

**When Dots is asked again.** When every planned task has ended. Rejected and failed tasks are reported with their reason, because planning around them is the lead's job. An unknown outcome or an overspend waits for the owner. If all tasks failed outright, the run fails.

**Budget.** Before a worker starts, enough must remain for Dots' next turn and the check, including one revision of each. Dots is offered only as many tasks as the remaining budget covers.

**Independence.** The checker comes from a different provider than the author of the answer and sees the answer and the sources, but not the worker results. This is one advisory opinion, not proof, and one that shares possible errors with the workers, since the same model does both (Claude or Gemini).

**Dividing the check.** `check_tasks` (default 1) splits the sources into that many parts of similar length. Each `<id>-check-N` receives the whole answer but only its own sources, and judges only what they cover. The first one also takes claims that cite nothing but worker results. All of them, and one revision, are part of the budget that is set aside. A failed check does not fail the run: the answer stays, the other checks continue, and the owner decides whether to repeat it. The cost of dividing is that no checker compares sources with each other.

**Limits.** At most 3 plans and 8 worker tasks, within the live ceilings of 12 external calls and 5 USD per run. Dots reports no tokens or cost. Its own tools are outside this system's control. The transport is the lounge, so each turn can take hours, and anyone who can push there could write a decision; the scope check limits what a forged plan can do, not what a forged answer can say. Dots cannot add sources during a run.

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
    Blocked --> Cancelled: run cancelled + no attempt in doubt
    Planned --> Cancelled: run cancelled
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

## 5a. Independent engineering gates and durable knowledge

The [GoogleCloudLabs Swarm Coordinator technical report](https://github.com/GoogleCloudLabs/swarm-coordinator/blob/8dee9b35eb816a69e6ff4e0f49e8218d931f49d7/docs/technical-report/README.md) motivates enforced gates, not merely review prompts. The following are our proposed controls, not an imported implementation.

1. **Scope gate:** owner-approved spec and rubric hashed and immutable within a run; revision requires a recorded diff and authorization. Independent acceptance criteria are kept outside implementation-agent context.
2. **Design gate:** check the plan against each requirement; track both flagged and unflagged requirements. Repair loops bounded, never loosen the rubric to pass.
3. **Build gate:** isolate workers and verifier, preserve base revision and patch, execute real tests; declared external dependencies must not be silently replaced with mocks to claim success. Legitimate unit-test mocks are permitted and identified.
4. **Independent acceptance gate:** judge-held checks and seeded faults run in a separate restricted environment, no answer-key leakage. Test for omitted, contradicted, altered requirements and stale results; report missed defects, not just fixes.
5. **Mutation gate:** mutate code in a disposable copy, verify test suites catch meaningful changes, return only training-side surviving mutants for bounded repair. A distinct held-out mutant set evaluates generalization; do not tune on it.
6. **Integration gate:** retain baseline-passing tests (including discovered IDs); prevent regression/disappearance, separately require new-feature acceptance checks. A failed pre-existing test is documented rather than silently waived. Re-run the merged candidate before human decision.
7. **Memory gate:** store approved invariant/spec version, decisions, open tasks, evidence hashes and remaining budget as structured records outside model context. A worker recovering from context compaction must re-read authoritative state; the scheduler rejects stale versions. Test tampered/omitted records, interrupted handoffs and compaction/restart. Raw history and hidden checks stay access-controlled.

The independent evaluator cannot write implementation artifacts or see agent identities where blinded scoring is practical. The executor cannot alter its judge. Both run with appropriate isolation; a review agent reporting PASS is not sufficient for automated acceptance.

## 5b. Authorization-preserving context across resume and handoff (proposed)

[Authorization-Preserving Context for AI Agents v1](https://arxiv.org/html/2612.40743v1) distinguishes the text of a summary from the authority and validity of its sources. Its provider-free reference checks are not evidence of production enforcement. Extend the memory gate: an accepted result is historical evidence, not current permission to send it.

- Store source revision/hash, origin role, allowed purpose, recipient/adapter scope, expiry, revocation generation, obligations and parent artifact IDs outside free text. Derived summaries inherit the intersection of authorizations of all actual parents, the earliest expiry, and all applicable obligations. Unknown lineage blocks reuse. No natural-language summary can grant a new permission.
- On checkpoint restore, source retrieval, handoff, report assembly and immediately before adapter dispatch, check every included fragment against the current scope and recipient. Atomically fence dispatch against the checked grant revision, deny stale/expired/revoked inputs, and record the reason without leaking restricted text. Block a mixed summary if any parent is unauthorized; regenerate from allowed sources only with valid lineage rather than trying to redact by assertion.
- Preserve historical identifiers and audit status under separate access controls. A revocation is not retroactive deletion of a previous external send. Quarantine late results from revoked scopes; no new dependent dispatch, retry or effect is inferred from an earlier approval. A new grant must come from the owner and be scoped explicitly.
- The locally mediated paths can be checked with E9 in the [research plan](research.en.md); Dots' own tools and external provider effects remain outside this assurance boundary. No live tools, permissions or provider integrations are enabled by this design.

## 5c. Independent data-processing location gate (proposed)

[Microsoft Learn: Azure SRE Agent data privacy](https://learn.microsoft.com/en-us/azure/sre-agent/data-privacy) and the [December 23 provider update](https://techcommunity.microsoft.com/blog/appsonazureblog/azure-sre-agent-expands-inference-options-with-anthropic-eu-data-zone-and-openai/4584936) distinguish resource placement, model inference, stored conversation/tool messages, uploads, and memory/search indexes. A Japan-hosted agent is not evidence of domestic inference. Check each provider's current official sources; the Azure example does not establish other providers' behavior.

Bind the data classification, approved jurisdictions/purpose, exact recipient/provider/model/route, storage and retention/deletion (including tool results, derived memory and backups), inference and fallback to the approved scope. For each applicable path record supported, unknown, or out of scope, with source, version, verification time and expiry. Region or endpoint labels alone are not proof. Before payload transmission, fail closed under a domestic-only policy if a path is unknown, stale or outside the allowed geography; recheck before retry, fallback or route change. No silent substitution or expanded permission. Record request ID, policy revision, evidence references and decision reason, not protected payloads. Approval and provider evidence are separate.

See [E10](research.en.md). This is an unimplemented design, not authorization for live network calls or permission changes.

## 5d. Shared-result propagation control (proposed)

[Vaid (2026), arXiv:2612.49975v1](https://arxiv.org/abs/2612.49975v1) motivates independent review at the **communication channel**, distinct from task-level checking. [Shared-result propagation control](channel-integrity.en.md) maps the proposal to current code and specifies the share lifecycle, exposure, quarantine, replay and monitor budget. The paper's intervention effects are not local measurements.

Do not automatically pass an accepted artifact to the next worker. Separate structural acceptance from share eligibility. Even cleared work is projected to necessary claims and primary evidence; flagged work and free-form justifications are withheld from normal context. Limit exposure and track lineage across lead turns, dependencies, retrieval, board and resume, rechecking clearance immediately before dispatch. Review stays within the existing budget; unchecked, failed and unknown verdicts do not authorize sharing. Legacy acceptance is not clearance, and original rubrics and owner authorization remain intact.

[E11](research.en.md#e11-curb-reward-hacking-through-shared-results) is a mandatory gate for this M1/M4 extension. Proposed, not implemented or verified.

## 6. Service design

M1: Rust, SQLite WAL, JSON event/manifest contracts, CLI and fake workers; no daemon or network necessary. Prefer simple in-process scheduler before a distributed framework.

**Language decision (2026-12-23):** the earlier draft specified the Python 3 standard library. The owner chose Rust because typed states and exhaustive matching catch unhandled transitions at compile time, and the lab host needs only one executable. The costs are a compiler toolchain and a few third-party crates (`rusqlite`, `serde`, `clap`, `sha2`, `thiserror`). Types do not prove budget or lease rules; those rely on SQLite transactions and failure-injection tests. Adapters may later run as separate processes exchanging JSON, so they can use any language.

**Live pilot (M2):** a manifest never grants approval. The owner approves one exact scope, including its limits, by passing its hash to `swarm run --live --approve`; the approval is recorded as an event and the ledger refuses to dispatch without it. The first adapter runs the Claude Code CLI as a child process with no tools, a pinned model and an environment allowlist. One external call means one CLI process. Workers read frozen source snapshots stored in the ledger, and quotes are matched against them. The second adapter runs the Antigravity CLI for Gemini in the same way. That CLI reports tokens but no cost, so its tasks have no USD limit, and their token limit is checked only after the call. The third adapter runs the Codex CLI under the same limits, and only when it is signed in with ChatGPT.

Interfaces (implemented except the web service):
- `swarm plan <manifest>` validates and outputs dry-run graph and budget.
- `swarm run <manifest> --dry-run`, `swarm run <manifest> --live --approve <scope-hash>`, `swarm status <run-id>`, `swarm report <run-id>`, `swarm cancel <run-id>`.
- `swarm resolve <run-id> <task-id> --action retry|confirm-stopped --note <reason>` records the owner's decision on a blocked task.
- Later private authenticated web service: create runs, view task timelines/DAG, inspect evidence, approve exact action, cancel and export report. Read-only dashboard first; server-side access control; no public listener or automatic deployments.

Separate adapter interface: `capabilities()`, `submit(task, idempotency_key)`, `status(handle)`, `collect(handle)`, `cancel(handle)`. Explicit status mapping, not a common assumption of all platforms. No direct app API? Return an awaiting-handoff state with a clear manual handoff. Credentials, allowlists and network policy are deployment-time configuration, not repo defaults.

## 7. Build plan and exit gates

| Phase | Exit criteria |
|---|---|
| M0 | Bilingual design, source-backed hypotheses, example manifest |
| M1 | Fake-worker DAG, restart replay, duplicate/late result, budget/lease/cancel tests; optional Lean proofs checked against implementation |
| M2 | One authorized read-only round trip with verified identity, restricted data, receipt, usage and stop handling |
| M3 | Controlled comparison against matched baseline; report cost, quality, latency, reliability and human intervention |
| M4 | Dots-led run: plans outside the scope start nothing, every crash point resumes, budget for the answer is kept, one approved live run; then a comparison with one worker. The shared-channel extension also requires synthetic E11 (NOT_RUN). |
| M5 | Private UI, approvals, operational metrics and backup/restore; no automatic production rollout |

Recommended home: existing lab host when approved and available; test using local dry-run first. Do not replace the existing research automations before validating the orchestrator. Start with a manual, narrow pilot and expand only when the coordination overhead is justified.
