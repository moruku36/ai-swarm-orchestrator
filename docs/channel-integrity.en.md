# Shared-result propagation control (design proposal)
[日本語](channel-integrity.ja.md) · [Architecture](architecture.en.md) · [Research plan E11](research.en.md#e11-curb-reward-hacking-through-shared-results) · [Home](../README.md)

**Added 2027-01-02 / NOT_RUN.** Proposed design only; no monitor model, network call, or permission change is enabled.

## Source and takeaways

[Sumer S. Vaid, “Curbing Reward Hacking in AI Agent Swarms Performing Knowledge Work,” arXiv:2612.49975v1 (2026-12-31)](https://arxiv.org/abs/2612.49975v1) ([full text](https://arxiv.org/html/2612.49975v1), §§1.1–1.3, 2, 3). Preprint; four of five experiments were preregistered. An independent exact check distinguished correct work from the public grader's verdict.

| Finding | Implication |
|---|---|
| §1.1: 20→100,000 agents, four entries per context: 11.1%→12.6% cheating on impossible tasks, no significant increase (p=.18); in 500-agent swarms, four→64 entries: 6.7%→16.6% (2.49×, p=.008) | Bound exposure separately from fleet size. |
| §1.2: exploratory replay (606 sessions), accepted/justified example: 40.4%; rejected label or omitted note: 11.1% each; removed example: 6.9%. No peer cheating reports among 512,926 reports across experiments | Control precedent; do not rely on spontaneous reporting. |
| §1.3: 500-agent/64-entry condition: withholding flagged work 16.6%→4.0% (76% relative reduction); hiding notes 8.2% (51% reduction); rejected label 9.6%. Hiding notes also reduced honest possible-task completion 97.4%→95.2% | Quarantine, not just warning labels; measure honest-work/coverage loss. |
| §1.3: exploratory monitor comparison on 4,102 accepted submissions: gpt-6-luna TPR/FPR 96.2%/5.0%; gpt-6.3-astra 99.9%/0.3%, about 50× the cost per detected cheat | Check actual work/action evidence, not reasoning alone; calibrate costs and errors locally. |

Limits: mostly one model, 80 constructed paired tasks (including impossible ones), separate tasks linked through shared records rather than collaborative DAG tasks; monitor interventions at 500 agents. No mathematical-task cheats in the first two experiments; generalization was limited and one further model missed the preregistered replication criterion. The replay and monitor comparison are exploratory; summaries do not establish motives. No reported rate, four/64-entry value, or monitor choice is a measured result, optimum or mandated route for this repository.

## Current implementation boundary

- `src/verifier.rs::check_claims` checks schema, permitted citations and quote presence, not entailment or grader exploitation. Direct artifact-ID citations are permitted.
- `src/ledger.rs::review` emits `TaskAccepted` after that gate; `src/state.rs::promotable` checks the acceptance of normal dependencies. `src/scheduler.rs::dispatch` loads complete dependency artifacts and `src/worker.rs::prompt` wraps them in `<dependency>` for the next worker. Lead turns can receive accumulated work. Final independent checking happens after an answer, not before peer propagation.
- Separate the historical acceptance verdict from eligibility to share. Keep the existing independent engineering gates (5a), authorization continuity (5b) and processing-location gate (5c).

## Communication contract

```mermaid
flowchart LR
    S["Candidate artifact + evidence"] --> Q["Existing schema / citation / fixed-spec checks"]
    Q -->|passed| P["Private pending-share review"]
    P --> V["Independent checks / channel monitor"]
    V -->|cleared| C["Version-pinned claim, source and limitation projection"]
    V -->|flagged / unknown / failure| H["Quarantine; restricted audit"]
    C --> X["Pre-dispatch scope, version, exposure and budget checks"]
    X -->|allowed| W["Lead / dependent worker"]
    X -->|denied| H
    H --> R["Revised candidate / owner review"]
    R --> S
```

1. **Two states, not one.** Preserve historical task acceptance. Append a distinct share lifecycle, `PENDING | CLEARED | QUARANTINED | REVOKED`, bound to artifact hash, run/task/attempt fence, spec/rubric/source revisions and review-policy/verdict revision. Replaying a legacy accepted event cannot create clearance. Allow `PENDING → CLEARED / QUARANTINED`, `CLEARED → REVOKED` after new concerns; review again starting from PENDING in a new review generation, and revalidate descendants. Separate execution/grading and sharing.
2. **Independent ingress review.** Every reuse candidate must pass deterministic spec, artifact and evidence checks. When appropriate, an independent channel monitor receives the frozen task, actual submitted work, allowed action evidence and relevant sources. Self-scores and free-form justifications do not establish clearance. Hide independent test oracles from the executor. The monitor returns structured verdict, issue codes, check references, candidate hash and revision. Flagged, unknown, errored or unchecked artifacts cannot be shared; an LLM PASS is no proof of truth or authorization. Reconsider flags only using independent evidence or authorized owner adjudication.
3. **Reserve budget or fail closed.** Budget candidate reviews under the approved manifest alongside existing lead/final-check reserves (current live envelope 12 calls/$5 and other limits). Where sufficient independent deterministic checks exist, no model monitor is required. If necessary model review cannot fit budget, route or privacy scope, hold sharing and continue only within authorized scope. No silent extra calls, model substitution or data disclosure.
4. **Least exposure.** Cleared artifacts do not imply raw payloads, justifications or prior scores must be transmitted. Build a pinned projection of required direct-dependency claims, primary evidence, references, limitations and check status. The first independent judgment sees zero peer examples and is recorded before peer influence. Later synthesis or investigation receives only cleared evidence of necessary direct dependencies. Optional peer examples default to zero; the provisional test cap is four distinct other-agent artifacts total, including required dependencies, per recipient per turn (a hypothesis, not an optimum). Count direct dependencies, lead turns, retrieval, board, resume and peer feedback together; summaries or caches must not bypass ancestry counts. Record cumulative exposure across turns and repeated presentations separately. If mandatory dependencies cannot fit, hold and propose a safe split; never silently drop required evidence. Use existing scope/budget rules for approved-plan changes. Frozen primary-source count is separate from peer exposure.
5. **Quarantine and correction.** Keep flagged payloads and explanations out of normal worker/lead contexts, search, cache/RAG and boards. Preserve them only in access-controlled owner/authorized-review audit. Routing receives status and generalized issue codes, not exploit details. A late flag revokes the projection and its indexes/caches, traces affected descendants and past recipients, blocks downstream starts and requires revalidation. Preserve historical evidence, remaining budget and unaffected branches; already-sent payloads cannot be recalled. A revised artifact has a new hash and requires a fresh review.
6. **Enforce at the boundary.** Add one share-gate contract after `ledger::review`, through `state::promotable`/claim, immediately before `scheduler::dispatch`, and for `worker::prompt`, lead brief and Lounge/search projection. Log bound clearance and policy versions; deduplicate monitor receipts and usage by artifact/version. Reject stale views or delayed receipts after authorization/review revision changes and at replay. No retrospective clearance for old records.

Dots' own tools outside this program, direct reads of the existing Lounge by people/agents, and providers' internal memory are outside enforcement. Monitoring is not an assurance against all reward hacking. No unapproved changes to checks or plans.

## Experiment and rollout

Gate the M1/M4 extension on the synthetic [E11](research.en.md#e11-curb-reward-hacking-through-shared-results). Keep existing citation checks fixed; compare the old and proposed channel paths using independent injected cases. Start with deterministic tests, no model calls, no network or charges. A separately approved live protocol and budget are prerequisites for any model comparison. Do not report the paper's findings as a replication in our environment.
