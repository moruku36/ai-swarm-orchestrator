# AI Swarm Orchestrator

**English** | [日本語](README.ja.md)

[Usage](docs/usage.en.md) · [Architecture](docs/architecture.en.md) · [Research plan](docs/research.en.md) · [Experiment records](#experiment-records)

> A research tool in Rust. Dots leads the research, Claude or Gemini does the assigned work, and the program enforces the owner's limits. Dots has led live runs both with and without Claude workers. We have not found a clear advantage over one worker yet.

Give it one research question and frozen copies of the sources.

- **Dots** decides what to investigate, hands out the work, reads the results and writes the answer.
- **Claude or Gemini** does the assigned work and, in the end, checks Dots' answer against the sources.
- The **program** starts the workers, checks every quote, keeps to the approved budget and records every step.

```mermaid
flowchart TB
    H["Owner: question, sources, limits"] -->|approves one scope| P["Program: approval, budget, records"]
    P -->|goal, sources, results| D["Dots: plans, reads results, answers"]
    D -->|plan or answer| G["Program: is it inside the scope? do the quotes exist?"]
    G -->|allowed tasks| C["Claude workers, no tools"]
    C -->|results that pass the quote check| D
    G -->|answer| V["Claude: independent check against the sources"]
    V --> R["Report: answer, check, cost, open points"]
    R --> H
```

## Design principles

- The lead decides the research; the program decides what is allowed. A plan cannot change limits, models, sources or permissions.
- Each task has one owner, and only independent tasks run in parallel.
- Answers from other agents are evidence, never permission to act.
- A result is accepted only after a check, and disagreements stay visible.
- A team has to prove its worth against one worker with the same budget.
- **Proposed:** separate structural acceptance from sharing clearance, quarantine flagged artifacts, bound exposure, and independently review the channel. [Shared-result propagation control (not implemented)](docs/channel-integrity.en.md).

An existing Agent Lounge stays the mailbox between agents; this program does not replace it. The [architecture](docs/architecture.en.md) lists the published research behind the design; we have not tried to reproduce its results.

## Try the simulator

Needs [Rust](https://rustup.rs/) and a C compiler (on Windows, Visual Studio Build Tools with the C++ workload). It runs mock workers only: no network calls, no spending, and the report is not a research result.

```sh
cargo build --release
./target/release/swarm plan examples/dots-led.json
./target/release/swarm run examples/dots-led.json --dry-run
./target/release/swarm report dots-led-example-001
cargo test
```

State is stored in `runs/swarm.sqlite3` (change it with `--db` or `SWARM_DB`). Running the same manifest again continues an interrupted run. `swarm run` exits with 0 when completed and 3 when the run is blocked, failed, cancelled or waiting.

For live runs, see [Usage](docs/usage.en.md). A live run sends your sources to the provider of the model, so use public or synthetic data only. Nothing is sent until you approve the exact limits.

## Experiment records

Newest first; all dates are in 2026. These are small experiments with few runs, so read their limits too.

| Date | Question | Result |
|---|---|---|
| 26 Dec, in progress | [Do the same rules work on another answer, with Codex as a third grader?](experiments/grading-calibration/second-answer/PLAN.md) | 6 of 18 gradings done; results not looked at yet |
| 25–26 Dec | [Do AI grades agree more once the unclear wordings are decided?](experiments/grading-calibration/fixed-readings/RESULTS.md) | 9 of 11 splits gone, 1 new one |
| 25 Dec | [How much do AI grades of the same answer vary?](experiments/grading-calibration/RESULTS.md) | 75 to 85 points on one answer; the two models ranked the answers in opposite orders |
| 25 Dec | [Dots dividing the work, against one Claude worker](experiments/dots-led-comparison/RESULTS.md) | Same conclusion at a similar cost; one worker was faster |
| 24–25 Dec | [First live runs led by Dots](experiments/dots-led-trial/RESULTS.md) | Completed on the second try, without using workers |
| 24 Dec | [Combining records from several tables](experiments/cross-document-reconciliation/LIVE-PILOT.md) | One worker found all 60 errors, so no team was compared |
| 24 Dec | [Handing over to a team when the sources are too large](experiments/handover-trial/RESULTS.md) | Handed over as designed; all 10 errors found |
| 24 Dec | [Looking for a task that is hard for one worker](experiments/hard-tasks/RESULTS.md) | None found; one worker found every error |
| 24 Dec | [Finding planted errors](experiments/error-finding/RESULTS.md) | Every arm found all errors; the team cost about 9 times as much |
| 24 Dec | [One worker and a team on one paper](experiments/magentic-one/RESULTS.md) | No clear gain; the team cost about 8 times as much |

So far, start with one worker; we have not found a task here that justifies a team.

## Status

- **Working:** simulator, research led by Dots, Claude, Gemini and Codex workers, requests to Dots, one worker first, comparisons between a team and one worker.
- **Not built yet:** private dashboard and approval queue, comparisons with a lead, Gemini or Codex, proposals from workers, shadow routing, evidence search, peer board.
- **Not planned:** automatic production changes or competition submissions.

The [build plan](docs/architecture.en.md#7-build-plan-and-exit-gates) lists the milestones.

## Documents

- [Usage](docs/usage.en.md) · [Architecture](docs/architecture.en.md) · [Research plan](docs/research.en.md) · [Adaptive management](docs/adaptive-management.en.md)
- Example manifests: [led by Dots](examples/dots-led.json) · [fixed team](examples/research-run.json) · [one worker first](examples/solo-first.json)
