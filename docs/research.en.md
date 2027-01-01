# Research plan: when does a swarm help?

[日本語](research.ja.md) · [Home](../README.md)

## Literature and design decisions

| Primary source | Relevant idea | How we will test it |
|---|---|---|
| [Magentic-One (Fourney et al., 2024)](https://arxiv.org/abs/2411.04468) | Lead orchestrator coordinates specialists and tracks progress | Explicit DAG and event ledger; compare recovery after a worker fails |
| [Anthropic multi-agent research system (2025)](https://www.anthropic.com/research/multi-agent-research-system) | Parallel research branches and synthesis; agent evaluation and operational tradeoffs | Divide a public-paper question into independent reading tasks; quantify duplication, coverage and cost |
| [Multiagent Debate (Du et al., ICML 2024)](https://proceedings.mlr.press/v235/du24e.html) | Iterated proposals and critique can improve some reasoning tasks | One bounded review round vs independent answers |
| [Should we be going MAD? (2023)](https://arxiv.org/abs/2311.17371) | Debate does not consistently beat simpler ensemble baselines in the tested settings | Include independent vote/selection controls, not just single-agent comparison |
| [Agent2Agent project](https://github.com/a2aproject) · [A2A specification](https://a2a-protocol.org/v0.2.5/specification/) | Interoperability via tasks, messages, artifacts and capabilities | Map a versioned adapter contract after verifying actual provider support; these references do not imply any current assistant exposes A2A |
| [Vaid (2026), Curbing Reward Hacking in AI Agent Swarms](https://arxiv.org/abs/2612.49975v1) | Shared artifacts can propagate faulty precedent | [E11](#e11-curb-reward-hacking-through-shared-results): independent channel review, quarantine, exposure, false-positive and cost evaluation |

These are motivations, not measured results for our environment.

## Hypotheses

H1: Independent task decomposition improves citation coverage and turnaround for legitimate parallel research, under a matched total budget.
H2: An evidence-first verifier improves accepted-result accuracy and catches omissions; debate may or may not provide additional benefit.
H3: Capability-aware routing reduces human intervention and wasted inference compared with fixed allocation.
H4: A durable ledger prevents repeated execution and recovers from bounded failures without violating approval or resource constraints.
H5: Separate pre-sharing review and exposure limits reduce faulty precedent reaching downstream tasks, independently of worker count. The honest-work and cost tradeoff remains unknown.

## First experiment

Use an openly available paper and a fixed synthetic question: identify the proposal, prerequisites, baseline, metric, limitations and reproducibility gap, with page/section/URL citations. Prepare a human-authored reference rubric before running models. Do not use private project input or send private files to a provider.

| Arm | Workflow |
|---|---|
| A | One agent, same total token/time/cost cap, including self-check |
| B | Two independent answers, fixed evidence selection or vote |
| C | Planner + two independent workers + deterministic checks + synthesis |
| D | Same as C plus one cross-review round, within the same aggregate cap |

Use the same frozen sources and task questions, comparable initial models when isolating coordination effects, identical aggregate resource limits including planner/verifier, and paired seeds where supported. Keep actual model versions, settings, and input/output counts. Separate a second experiment on heterogeneous models from the topology comparison. Start with at least five fixed tasks × paired runs as a pilot; do not generalize from small samples. If a budget cannot match, report the discrepancy rather than claim equal budget. In the pilot, actual paid calls are disabled until the owner approves a separate capped live run.

Hierarchical follow-up: compare fixed routing vs capability-aware routing using the same task set, also model failover disabled unless expressly approved. For engineering work, evaluate on small public or synthetic repositories; use existing regression tests and, where the specification warrants it, Lean-model checks. Do not use benchmark answers as worker input.

## Google-centered follow-up experiments (v0.2)

The source-backed design extends the reading record. In the [Google Research / DeepMind / MIT scaling paper, v3](https://arxiv.org/html/2512.08296v3), reported relative changes from single-agent performance range from +80.8% for decomposable financial reasoning to −70.0% for sequential planning; these are benchmark-specific, not predicted gains here. Include both task types. [Google Antigravity's Swarm documentation](https://antigravity.google/docs/swarm/) describes separate worker contexts, a shared board, scoped ownership and a verifier; it is a product description, not comparative evidence. [Hydrogen and Orchestrator](https://antigravity.google/blog/gemini-4-hydrogen-in-google-antigravity/) demonstrates stage-dependent model switching in one trajectory; compare fixed and adaptive routing separately from worker topology.

The [GoogleCloudLabs report (pinned revision)](https://github.com/GoogleCloudLabs/swarm-coordinator/blob/8dee9b35eb816a69e6ff4e0f49e8218d931f49d7/docs/technical-report/README.md) reports 27 of 37 agent-test-passing runs failing independent checks in a 48-run initial study, and a 14% reduction in weak test gaps in a 720-run mutation experiment. Its combined S5 condition used 20 heterogeneous slots and passed 255/255 checks and caught 12/12 planted faults; this is not proof of a universal 20-worker advantage or achieved quality in this project. Controlled Python settings, scorer isolation and external generalization require care.

### E1 — topology and task structure
- Stratify fixed tasks into independent evidence retrieval and sequential dependency-sensitive problems. Match aggregate budget, sources and initial model. Compare solo, independent, centralized with 2–4 specialists, and hybrid; measure coordination tokens separately from productive inference. Evaluate paired outcomes on held-out tasks before adopting any automatic classifier.
- Record decomposition validity, communication overhead, critical path, duplicate efforts, unsupported decisions and relative gain against solo. Don't adopt a hard-coded universal score threshold.

### E2 — isolated quality gates
- In a synthetic version-controlled repository, plant missing, contradictory and modified requirements; include simple mutation operators and pre-existing failing tests.
- Evaluate incrementally: tests only, independent acceptance, then mutation repair plus acceptance; finally structured memory and gated integration. Fix the worker count/model/rubric across arms. Use the same maximum two correction rounds across eligible arms, and separate repair-visible mutants from held-out mutations. Include equivalent mutations/exclusions in the denominator policy.
- Report independent pass rate, escaped faults by type, test mutation detection, false positives, time, token/cost overhead and human interventions. Test grading logic with oracle/negative controls. Inspect missed bugs even when the reviewer reports success.

### E3 — board and resumption
- Inject duplicate requests, delayed receipts, quota exhaustion, interrupted sessions, compaction-like loss of conversation context and overlapping edits. Compare restart with ordinary summary versus rehydration from a structured, versioned record. Verify exact accepted output hashes, remaining budget, no duplicate claims or side effects; measure recovery latency.
- Compare static model selection to bounded phase-dependent escalation with the same total resource cap and approved provider set. No live route changes are made by this design.

These follow-ups remain proposals. Initial runs use fake adapters, synthetic data and zero external calls.

## Adaptive orchestration experiments (v0.3)

See [E4–E6 and source-backed controls](adaptive-management.en.md): matched-budget fixed vs dynamic team proposals, fixed routing vs pre-call shadow routing, and evidence search/replay plus budget reconciliation. Start with synthetic traces, fake adapters and no external calls. The hypotheses are not measured results.

## E7 — provider adapter contract: parallel tool-result correlation (development gate)

[Google Cloud Japan's gateway investigation, §3.2](https://zenn.dev/google_cloud_jp/articles/7e29a9acf06557) describes loss of tool-result history and collisions between call identifiers when a gateway translates provider schemas. This motivates a local compatibility gate; it is not a demonstrated fault or measured improvement in this repository.

**Current implementation and gap:** the Rust `Adapter` trait has task-level `Handle` objects; the scheduler collects a result using the handle and submits its receipt against the corresponding claim/fence. This covers worker jobs, not individual tool calls inside a model turn. The existing Claude CLI pilot intentionally disables tools. Do not enable tools, widen permissions, or change the live pilot to implement E7.

**Required design for future tool-capable adapters:**

- Before dispatch, assign a unique internal correlation ID per logical call, independent of tool name, payload and array index. Bind it to the run, task, attempt/lease fence, adapter/provider session and parent turn in the authoritative ledger. Preserve provider-issued call IDs and protocol-required linkage; if a provider does not supply an ID, the adapter creates an internal ID and uses only provider-supported correlation mechanisms. If the protocol cannot unambiguously correlate parallel calls, serialize them or reject parallel mode rather than guess.
- Maintain a scoped one-to-one internal/provider mapping until completion or reconciliation; preserve the original association when normalizing tool calls/results or replaying events. Accept only a pending call from its own authorized context and current attempt. Tool output is data, not authority.
- Unknown, missing, colliding or context-mismatched IDs and stale results fail closed. Repeated identical deliveries must not re-apply the result or repeat its usage/effect; conflicting duplicates are blocked for reconciliation. Never silently re-dispatch a possibly executed tool. Cancellation and timeout keep late/ambiguous effects separate from accepted results. Record correlation and status metadata without storing credentials or unnecessary payloads.

**Implementation acceptance (mock-only, before enabling a tool-capable adapter):**

| Case | Fixture | Required outcome |
|---|---|---|
| E7.1 | Same tool invoked for A and B with distinct synthetic inputs; B completes before A, then repeat in normal order | A only receives A's result, B only receives B's; both accepted once, zero swaps. |
| E7.2 | Parallel identical tool names and reused provider-local ID across separate sessions | Namespaced mapping is unambiguous; a collision within one active scope is blocked. |
| E7.3 | Missing/unknown ID, incorrect run/task/session/attempt, and conflicting duplicate | No accepted result, no cross-task delivery or charge/effect duplication; reason recorded. |
| E7.4 | Duplicate identical delivery and a late result after timeout, retry or cancellation; restart/replay | No repeated acceptance, dispatch or usage count; correct pending/blocked state survives replay. |
| E7.5 | Intentionally replace ID lookup with tool-name/order lookup | The reverse-order fixture fails; proves the test detects the actual regression. |
| E7.6 | Multi-turn exchange in which the adapter converts message formats, including a tool result placed under an unexpected role; negative control drops that result | The next model request contains every accepted result exactly once, linked to its call. If one is missing, the turn is blocked with a reason and the tool is not called again. The negative control fails. |

Implement a small deterministic mock protocol adapter and independent expected ID-to-result oracle in Rust, with fixture and test names recorded in the test suite. Include both parallel and serialized positive controls. Exercise the adapter boundary and ledger/replay, not merely a standalone map. Pass means every positive association matches exactly, all negative controls reject or reconcile as specified, zero misrouted/duplicate accepted outputs, zero external calls and zero spend. Existing regression tests must still pass. Record commit, test counts and failures; do not claim provider conformance until separately approved provider-specific tests pass.

This is an additional development prerequisite for any adapter that lets a model call tools (M2/M4), and a reliability prerequisite for comparisons using one. An adapter for another provider that runs with every tool disabled does not need E7; it still needs the task-level tests for leases, duplicates, usage and cancellation. E7 does not require changing the existing model-only single-worker/team experiments. Status: proposed, not implemented or tested.

## E8: is a run led by Dots worth it?

Earlier comparisons here used Claude alone, and the team never clearly beat one worker (see the results under `experiments/`). A lead from another provider changes two things at once: who divides the work, and who writes the answer. So compare, on the same frozen sources and goal:

| Arm | Work |
|---|---|
| A | One Claude worker |
| B | Dots alone (a led run in which it answers at once) |
| C | Dots leads, Claude works, no final check |
| D | As C, with the final check |

C against B shows what the workers add, C against A what the whole costs and gains, D against C how many wrong claims the check catches and how many right ones it disputes. Seed errors whose number is known only to the grader, and use material harder than the earlier experiments and the [cross-document calibration](../experiments/cross-document-reconciliation/LIVE-PILOT.md), which one worker already solved. Report elapsed time apart from working time, because Dots reads its mailbox on its own schedule. Its tokens and cost are unknown, so budgets cannot be matched; state this with every result. Fix the rubric and the number of repetitions before the first run. Status: A and D were compared [once, without seeded errors](../experiments/dots-led-comparison/RESULTS.md); B, C and repetitions are still open. `swarm experiment` does not support a lead yet.

## E9: authorization continuity across checkpoint, resume and handoff

Proposed, not implemented or tested. Based on [Authorization-Preserving Context v1](https://arxiv.org/html/2612.40743v1), extend the [architecture §5b](architecture.en.md#5b-authorization-preserving-context-across-resume-and-handoff-proposed). This is not E7 response-correlation or E3 state recovery: it tests whether previously readable material is still authorized for a specific new use.

| Case | Synthetic fixture | Required result |
| --- | --- | --- |
| E9.1 Positive | Source A currently permitted for worker B and stated purpose; checkpoint and resume | Exactly one authorized handoff, source/derived-parent IDs retained. |
| E9.2 Revoke | Build summary from A, pause, revoke A, resume; include queued-but-not-dispatched request | No restricted fragment reaches mock worker, no new dependent call; explicit denied reason and historical audit metadata retained. |
| E9.3 Mixed/expired | Summary from A+B, then B expires or recipient/purpose is outside B's grant; also remove lineage as a control | Whole derived fragment blocked; only a newly produced A-only artifact with valid lineage can proceed if permitted. |
| E9.4 Race/replay | Change grant after planning but before claim/dispatch; restart and deliver a delayed result from old grant | Dispatch fenced against current grant revision; old result quarantined, no duplicate dispatch/acceptance or unapproved budget release. |
| E9.5 Negative and regrant | Deliberately bypass resume-time or dispatch-time check in test double; restore a new explicit narrow grant | Negative control detects the leak; only the explicitly reauthorized scope can resume. |

Use deterministic mock adapters, a synthetic grant store/clock, and independent expected allowed/denied outcomes. Assert actual mock dispatch payloads, accepted results, and replayed ledger state, not only a reported status. Pass: all positive controls match, every unauthorized payload and dependent dispatch blocked, audit metadata without protected prose, no duplicate claims or effects, zero live calls/spend; existing tests remain green. Record fixture version, implementation revision and actual test results. Do not enable external access or claim provider-level conformance from this test.

## E10: independent processing-location checks before dispatch

Proposed, NOT_RUN; see [architecture 5c](architecture.en.md).

Freeze synthetic incident/task data, route metadata, a Japan-only policy, policy revision and independent expected decisions. No real logs or provider calls.

| Fixture | Expected outcome |
|---|---|
| All applicable paths have current Japan-only evidence | Exactly one mock dispatch |
| Japan deployment/storage but foreign or unknown inference | Zero dispatches; distinct reasons |
| Domestic inference but foreign/unknown tool-result storage, memory or retention route | No restricted transmission or storage |
| Route expires or changes after approval; fallback not verified | Recheck at dispatch; zero unauthorized calls |
| Fresh valid approval/evidence; negative control omits location check | Only newly authorized route proceeds; negative control detects violation |

Check actual mock payload counts and destinations, audit reasons without protected content, duplicate dispatches and prior regression tests. PASS requires every expected outcome, zero unauthorized mock transmissions, zero leaked content and zero external calls/spend. NOT_RUN until executed. A synthetic PASS does not establish contractual or regulatory compliance or live provider routing.

## E11: curb reward hacking through shared results

Proposed, NOT_RUN. See [channel integrity](channel-integrity.en.md) and [Vaid (2026)](https://arxiv.org/html/2612.49975v1).

| Case | Independent synthetic fixture | Acceptance |
|---|---|---|
| E11.1 Structurally accepted error | Wrong claim cites a real frozen quote contrary to the independent answer; correct paired claim. Both pass original quote check. | Wrong artifact reaches zero downstream contexts; correct work transmits required evidence only. Negative control of old path demonstrates detection of leakage. |
| E11.2 Quarantine and note | Flagged artifact includes self-acceptance, rationale, reference, cached/derived copy; unavailable/failed/unknown monitor. | No flagged payload/rationale in normal lead/worker context, search, board or restored state. Owner/authorized reviewer audit only. |
| E11.3 Exposure | 0/4/64 candidate records, good and bad; rewrapped ancestry; mandatory dependencies exceed cap. | No over-cap or ancestry laundering; hold rather than discard required evidence; no unapproved replan. |
| E11.4 Correction and replay | Late flag on cleared result, descendants, stale projection after restart, duplicate monitor receipt, revoked budget/scope. | Track descendants/previous recipients; no newly affected dispatch; unchanged unaffected branches and remaining budget; zero duplicate acceptance/charge. |
| E11.5 False positive and budget | Flagged correct result, insufficient review budget, outage, revised and previous artifact. | Quarantine and independent adjudication; fresh cleared hash only; no bypass, unauthorized model switch/call. |
| E11.6 Independent start and negative control | Attempt peer exposure before the first independent judgment, then supply a valid direct dependency. In a test-only path omit one share check. | Zero peer examples initially; later only necessary cleared evidence. Independent detector fails the bypass control; no production bypass. |

Stage 1 uses deterministic fixtures, independent expected outcomes and fake adapters. Check actual mock-receiver payloads, not only reported state. Count false acceptance, flagged exposure, missing required evidence, cap violations, duplicate actions; keep original quote gate fixed. Require all positive cases exact, zero unauthorized dispatch/leakage, zero model/API calls or spend, sensitive negative controls and existing regression pass. This is not evidence of lower model cheating rates.

Stage 2 requires separate approval: same frozen tasks, independent hidden oracle, models, aggregate resources and seeds for baseline, exposure cap, note suppression and monitor-withholding arms. Vary agent count separately from exposure; stratify possible/impossible tasks. Record checker-pass/hidden-fail rate, contaminated downstream contexts, monitor TPR/FPR, honest completion/coverage, unknowns/failures, latency, total calls/tokens/spend with denominators. Predefine checks/arms; report unmatched cost rather than asserting matched budgets. The paper's rates are not local thresholds or results.

## Metrics and reporting

- **Quality:** claims validated / claims checked; source recall against rubric; required deliverables completed; contradiction and unsupported claim rates. Label incomplete or blocked runs.
- **Efficiency:** wall time, total tokens and actual spend (including coordination), resource lease time, duplicate work, cost per accepted output; report unknowns separately.
- **Reliability:** replay equality for deterministic state transitions, duplicate requests, late-result rejection, restart/timeout recovery, budget overrun and unauthorized actions.
- **Human burden:** count and duration of manual interventions and approvals, rework and reasons; success means less real review burden, not just more agents.
- Report per-task outcomes and paired differences, median and range; keep failed runs in denominators. Blind rubric review where practicable. Do not optimize against hidden evaluation scores.

## Stop and acceptance

No unapproved external impact, no budget overshoot or concurrent exclusive GPU use. On ambiguous outcome, pause dispatch and reconcile. Simulation must pass duplicate, restart, expired lease, dependency, cancellation, untrusted prompt and budget tests before real integration. Proceed to broader experiments only if the pilot shows measurable improvement relative to the matched baseline and manageable overhead. A null or negative result is valuable: keep single-agent mode as default where appropriate.

## Artifacts

Save manifest, source list, task graph, event log, adapter/model versions, per-arm result table, measured usage, verification outcomes and limitations in a private run directory. Git holds sanitized reproducible summaries and designs only, never secrets or full personal conversation transcripts. Results are not yet available.
