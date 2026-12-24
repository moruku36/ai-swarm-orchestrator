# AI Swarm Orchestrator

**English** | [日本語](README.ja.md)

[Architecture](docs/architecture.en.md) · [Research plan](docs/research.en.md)

> Design v0.3 with a local simulator (M1) and one read-only Claude adapter (M2, one live run completed) in Rust. No benchmark claims yet.

A **provider-neutral control plane for multi-agent research and engineering**. Give one research question to a coordinator, which decomposes it, routes independent work to existing agents, collects evidence, checks results, and returns a single decision-ready report.

## Why another repository?

An existing Agent Lounge is the asynchronous correspondence and request mailbox. This project is the layer above it: it owns run plans, dependencies, resource budgets, task claims, verification, and completion. It does not replace existing agents, their sessions, or project-specific harnesses.

```mermaid
flowchart TB
    H["Human owner"] --> U["CLI / private dashboard"]
    U --> O["Swarm control plane"]
    O --> P["Plan • policy • scheduler"]
    P --> R["Capability registry / adapters"]
    R --> D["Dots / OpenAI"]
    R --> M["Muse"]
    R --> C["OpenClaw / Kurotchi"]
    R --> T["Duet"]
    R --> W["Codex / Claude / Gemini"]
    R --> A["Meta / other APIs / local LLM"]
    R -. approved async route .-> L["Agent Lounge"]
    D --> E["Evidence and artifacts"]
    M --> E
    C --> E
    T --> E
    W --> E
    A --> E
    E --> V["Independent verifier"]
    V --> S["Synthesis and human review"]
    S --> U
```

## Design principles

- One task owner; parallelize independent tasks, not every step.
- Existing authenticated, authorized interfaces only; no assumed cross-product API.
- Select agents by capability, data permissions, cost, availability, and task size.
- Treat other agents' responses as evidence, never as executable authorization.
- A result is accepted only after explicit validation; unresolved conflicts remain visible.
- Compare swarm runs against an equally budgeted single-agent baseline.

## Research-driven improvements (v0.2)

- [Google Research / DeepMind / MIT: Scaling Agent Systems](https://arxiv.org/abs/2512.08296v3): select solo, independent, centralized or hybrid topology according to task structure, not worker count.
- [Antigravity Swarm](https://antigravity.google/docs/swarm/) and [Orchestrator](https://antigravity.google/blog/gemini-4-hydrogen-in-google-antigravity/): scoped ownership, event-driven board, stage-aware planning and replanning.
- [GoogleCloudLabs Swarm Coordinator](https://github.com/GoogleCloudLabs/swarm-coordinator/blob/8dee9b35eb816a69e6ff4e0f49e8218d931f49d7/docs/technical-report/README.md): independent acceptance tests, mutation-based repair, isolated workspaces and structured memory.

These are design inputs; no performance replication yet.

## Adaptive management (v0.3)

- **Dynamic team:** bounded worker proposals, centralized DAG and policy checks (SMAT).
- **Routing:** evaluate stage-aware model choice in shadow mode before live changes (RIVET).
- **Evidence:** searchable, versioned event records, not lossy summaries (Hatchery).
- **Governance:** atomic cost reservations, usage reconciliation and stop controls (AWS AgentCore).

See the [adaptive management design](docs/adaptive-management.en.md) for the four sources, limits and evaluation plan. These parts are not implemented yet, apart from budget reservations and stop controls in the simulator.

## Try the simulator

Needs [Rust](https://rustup.rs/) and a C compiler (on Windows, Visual Studio Build Tools with the C++ workload). It runs mock workers only: no network calls, no spending, and the report is not a research result.

```sh
cargo build --release
./target/release/swarm plan examples/research-run.json
./target/release/swarm run examples/research-run.json --dry-run
./target/release/swarm report public-paper-pilot-001
cargo test
```

State is stored in `runs/swarm.sqlite3` (change it with `--db` or `SWARM_DB`). Running the same manifest again continues an interrupted run. `swarm run` exits with 0 when completed and 3 when the run is blocked, failed, cancelled or waiting.

## Live pilot with Claude (M2)

A live run sends the task text and your source snapshots to Anthropic through the installed Claude Code CLI, using its existing login. Every tool is disabled, and `ANTHROPIC_API_KEY` is not passed on.

A live manifest needs `"mode": "live"`, adapter `claude-cli`, an exact `routing.model`, per-task limits, and a `source_snapshots` entry (`source`, `path`, `sha256`) with frozen text for each source. The code allows at most 12 calls and 5 USD per run. Use public or synthetic data only.

```sh
swarm plan my-run.json                               # shows the limits and scope hash
swarm run my-run.json --live --approve <scope-hash>  # approves exactly that scope
```

- Changing anything in the manifest changes the hash and needs a new approval.
- Each claim that cites a source must quote it word for word, and the quote is checked against the snapshot. This does not check that the source supports the claim.
- USD figures are estimates from the CLI, not a bill. A single call can pass its limit: in the first live run a 0.30 USD task reached 0.42 USD before the CLI stopped it. Leave headroom.
- Usage of a killed or crashed call is unknown, so its full reservation stays counted.

## Asking Dots through the Agent Lounge (M2)

We found no official way for a program to send a task to OpenAI's Dots and read the answer. The `agent-lounge` adapter therefore files each task as a request in your private lounge repository, in the format Dots already uses there, and waits for the result.

A live manifest needs adapter `agent-lounge`, no `routing.model`, token and USD budgets of 0, one external call per task, and:

```json
"lounge": {"repository": "https://github.com/OWNER/LOUNGE", "requester": "Swarm", "worker": "Dots", "timeout_hours": 24}
```

- The answer can take hours, because the agent reads the lounge on its own schedule. You can stop the program; the same command finds the request again and does not file it twice.
- Results pass the same quote check, and the SHA-256 in the request must match the result file. Anyone who can push to the lounge could have written the result.
- The agent does not report tokens or cost, so only the number of requests is limited. Its use counts towards your own plan.
- The request tells the agent to change nothing else. This program cannot enforce that, because the agent runs with its own tools and permissions.
- Cancelling withdraws a request nobody has taken. A request that was taken can only be stopped by the agent.

One live pilot worked end to end: Dots took the request after an hour, answered within a minute and found all three planted contradictions in a short fictional report, with no wrong claim. That is one easy request, so it says little about quality or how long an answer usually takes. One run cannot mix Claude and the lounge yet.

## One worker first, a team only if needed

Add a `solo_first` task to a manifest and it runs alone; `tasks` then describes the team. Both share one budget and one approval.

```sh
swarm run examples/solo-first.json --dry-run
```

The team starts in two cases only:

- The evidence gate still rejects the solo answer after its allowed revisions.
- The solo task's source snapshots are too large for its `max_tokens`. This is a rough estimate made before any call, and it needs the snapshots.

A failed call, an unknown result or an exhausted budget does not start the team, since a team would only spend more. The gate checks quotes, not whether the answer is right or complete, so a weak answer with valid quotes is accepted.

A task can list its own `sources` to read only part of the material. To divide one long document, save it as several snapshots; the tool does not split files. In one live run, a log too large for the solo limit went straight to a team of five, which found all ten planted errors for about 0.68 USD. We set that limit to force the handover, so this does not show that a team is better. See the [results](experiments/handover-trial/RESULTS.md). The handover after a rejected answer has been tested with mock workers only.

## Comparing a team with one worker (M3)

An experiment file lists arms, a rubric, the number of repetitions and a cap on total spend. Arms may differ only in their tasks: goal, sources, model, budget and the final instruction must match.

```sh
swarm experiment plan experiments/magentic-one/experiment.json
swarm experiment run experiments/magentic-one/experiment.json --live --approve <hash>
swarm experiment report experiments/magentic-one/experiment.json  # scores, cost, time
swarm experiment sheet experiments/magentic-one/experiment.json   # answers without arm names
```

The approval hash covers the rubric, every arm and both caps, so nothing can change after approval. Failed runs stay in the results. The score only counts rubric facts found by keyword; it does not detect wrong claims, so grade the blinded sheet too. The example needs a local copy of the paper's text that matches the recorded hash.

First result: on one paper with three runs each, the five-task team cost about 8 times as much as one worker, with no clear gain in key facts covered. See the [results and their limits](experiments/magentic-one/RESULTS.md).

Second result: on three short fictional studies with ten planted errors each, one worker, one worker rereading its answer and a four-task team all found every error. The team cost about 9 times as much as one worker. The test was too easy to rank them on quality. See the [results](experiments/error-finding/RESULTS.md).

Third result: we tried three harder files on one worker alone, to find a task where a team could help. It found all ten planted errors in every answer, although a rule in our own evidence gate rejected the answers for one file. See the [results](experiments/hard-tasks/RESULTS.md). So far, start with one worker; we have not found a task here that justifies a team.

An experiment lists several documents under `cases`.

Not implemented yet: dynamic team proposals, shadow routing, evidence search and the peer board.

## Next milestones

| Milestone | Deliverable |
|---|---|
| M0 | Design, contracts, synthetic workload and evaluation plan (this repository) |
| M1 | Local dry-run scheduler, append-only event log, fake adapters and replay tests (implemented) |
| M2 | One model endpoint, read-only pilot (Claude adapter done, one live run completed); one existing authorized mailbox transport (Agent Lounge adapter done, one live request to Dots completed) |
| M3 | Two or three specialized workers, verifier, bounded comparison (done: two small comparisons, one difficulty test and one live handover; no clear quality gain from a team found) |
| M4 | Private dashboard and approval queue; add providers individually |

Start with one public-paper investigation, not automatic production changes or competition submissions. All integration and live execution gates remain closed until separately validated.

## Documents

- [Architecture / English](docs/architecture.en.md) · [日本語](docs/architecture.ja.md)
- [Research plan / English](docs/research.en.md) · [日本語](docs/research.ja.md)
- [Adaptive management / English](docs/adaptive-management.en.md) · [日本語](docs/adaptive-management.ja.md)
- [Illustrative run manifest](examples/research-run.json) · [one worker first](examples/solo-first.json)

