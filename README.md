# AI Swarm Orchestrator

**English** | [日本語](README.ja.md)

[Architecture](docs/architecture.en.md) · [Research plan](docs/research.en.md) · [Experiment records](#experiment-records)

> A research tool in Rust. Dots leads the research, Claude does the assigned work, and the program enforces the owner's limits. One live run led by Dots has completed; Dots answered without using workers, so that step is tested only without network access.

Give it one research question and frozen copies of the sources. **Dots** decides what to investigate, hands out the work, reads the results, asks for more if needed and writes the answer. **Claude** does the assigned work and, in the end, checks Dots' answer against the sources. The **program** starts the workers, checks every quote, keeps to the approved budget and records every step.

## Why another repository?

An existing Agent Lounge is the asynchronous correspondence and request mailbox. This project is the layer above it: it carries out the plans that Dots makes and owns budgets, task claims, evidence checks, and completion. It does not replace existing agents, their sessions, or project-specific harnesses.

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

- One task owner; parallelize independent tasks, not every step.
- The lead decides the research; the program decides what is allowed. A plan cannot change limits, models, sources or permissions.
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

See the [adaptive management design](docs/adaptive-management.en.md) for the four sources, limits and evaluation plan. Implemented so far: budget reservations, stop controls, and planning during a run by the lead. Proposals from workers, shadow routing and evidence search are not.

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

## Research led by Dots

A manifest with a `lead` has no tasks of its own. The run goes like this:

1. Dots receives the goal and the sources. It either answers at once or returns a plan: who reads what, and which task needs the result of another.
2. The program checks the plan and lets Claude do the tasks, two at a time.
3. Dots receives the accepted results, and the reason for each one that was not accepted. It plans again or answers.
4. Claude, in a new session that saw none of the earlier work, compares the answer with the sources. The report shows both.

```json
"routing": {
  "adapters": ["agent-lounge", "claude-cli"],
  "model": "claude-...",
  "lounge": {"repository": "https://github.com/OWNER/LOUNGE", "requester": "Swarm", "worker": "Dots", "timeout_hours": 24},
  ...
},
"lead": {
  "id": "dots", "adapter": "agent-lounge", "max_plans": 2,
  "workers": {
    "adapter": "claude-cli", "max_tasks": 4,
    "limits": {"max_tokens": 60000, "max_external_calls": 1, "max_paid_usd": 0.4}
  },
  "final_check": {"max_tokens": 60000, "max_external_calls": 1, "max_paid_usd": 0.4}
},
"tasks": []
```

Approval works as in every live run: you approve the hash of the manifest once. It covers the sources, the model, the number of plans and tasks, and every limit. Dots can then plan freely inside that scope, without asking you again.

- A plan outside the scope starts nothing. It goes back to Dots once with the reason, then the run stops for you. The same happens if the answer fails the quote check.
- Budget for the answer and its check is set aside, so workers cannot use it up.
- If a worker's result is unknown or it overspent, the run stops for you. If every task failed outright, the run fails, because asking Dots again would not repair an outage.
- Each decision by Dots can take hours. You can stop the program and continue later with the same command.
- The check at the end is advice from another AI, not proof. Read it together with the answer.
- With long sources, add `"check_tasks": 3` to `lead`. The sources are then divided among three checkers, each with the limits of `final_check`. No checker sees all sources, so a claim that compares sources is judged only in parts.
- If a check fails, the answer is kept and the run waits for you. `swarm resolve <run> <task> --action retry --note "..."` repeats only that check.
- Dots works only from the sources in the manifest. It cannot add new ones during a run.
- Without `final_check`, the report says that the answer is unchecked.

In the first completed live run, Dots answered from four short reports and Claude checked the answer, for about 0.09 USD on the Claude side. An earlier attempt failed because our program misread the request file, which is fixed. See the [results](experiments/dots-led-trial/RESULTS.md).

Fixed teams, one-worker-first runs and experiments, described below, still work. They are the baselines for finding out whether a run led by Dots is worth its cost.

In a first comparison, Dots divided five papers among Claude workers, and one Claude worker read all five alone. Both answers reached the same overall conclusion at a similar cost on the Claude side, and the single worker was much faster. The checkers objected to fewer claims in Dots' answer, but one run each is too little to call that an advantage. The led run itself ended as failed, because its final check went over budget; the check was repeated separately. See the [results and their limits](experiments/dots-led-comparison/RESULTS.md).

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

## Choosing the models: Opus and Gemini

`routing.model` takes any exact Claude model ID your Claude Code CLI accepts, for example `claude-opus-5-6`. Gemini runs through a second adapter, `antigravity-cli`, which uses the installed Antigravity CLI (`agy`) and its existing login. `agy models` lists the exact names; the last part of the name is the effort.

```json
"routing": {
  "adapters": ["claude-cli", "antigravity-cli"],
  "model": "claude-opus-5-6",
  "gemini_model": "gemini-4-carbon-high",
  ...
}
```

Each task names its adapter, so Claude can write an answer and Gemini check it, or the other way round. List only the adapters you use. A run has one Claude model and one Gemini model at most. In a run led by Dots, `lead.workers.adapter` can be either one, and the final check uses the same one.

Differences from Claude:

- **No cost figure.** The Antigravity CLI reports tokens but no price, because its use counts towards your Google plan. A Gemini task therefore needs `"max_paid_usd": 0`, and a run with Gemini alone needs a USD budget of 0. Buying extra credits is switched off for these calls.
- **The token limit does not stop a call.** It is checked afterwards. A call that went over is recorded as over budget.
- **Tools.** The CLI has no switch that removes every tool. The worker is defined without tools, every permission is denied, and an answer during which a tool was called is refused.
- **Answer format.** The CLI can enforce a format only through a tool, so the format is described in the prompt instead. An answer in another format is sent back like any rejected answer, which takes another call.
- **Model name.** The CLI confirms the model it was started with, but not which model wrote the answer.
- **Your data.** Task text and snapshots go to Google. While "Enable Telemetry" is on in your account, Google may use them to improve its products. You can turn it off with `/config` in `agy`. Use public or synthetic data only.
- Your own global Antigravity rules (`~/.gemini/AGENTS.md`) may be added to the prompt.

We tried both models on one short fictional report with ten planted errors. Each found all ten. Opus 5.6 took about 18 seconds, 5,787 tokens and an estimated 0.07 USD. Gemini Carbon (high) took about 6 minutes and 45,252 tokens, and added one debatable finding. Its first attempt had failed because we relied on the CLI's own format option. One easy document says little about which model is better.

We also used both models to grade the same two cloud designs three times each. Totals for one design ranged from 75 to 85 where 80 is needed to pass, and the two models ranked the designs in opposite orders. So do not rely on a single AI grading near a pass limit. See the [results](experiments/grading-calibration/RESULTS.md). Deciding in advance how to read the unclear parts of the rubric removed 9 of the 11 places where the grades had split, though that does not show the grades are right. See the [follow-up](experiments/grading-calibration/fixed-readings/RESULTS.md).

Experiments compare arms that share one Claude model, and cannot use Gemini yet.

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

One live pilot worked end to end: Dots took the request after an hour, answered within a minute and found all three planted contradictions in a short fictional report, with no wrong claim. That is one easy request, so it says little about quality or how long an answer usually takes.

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

Fourth result: Dots tried six files in which records from several tables must be combined, including chains of dependent jobs. One worker found all 60 planted errors with no false reports, so no team was compared. See the [results](experiments/cross-document-reconciliation/LIVE-PILOT.md).

An experiment lists several documents under `cases`.

Not implemented yet: experiments with a lead or with Gemini, proposals from workers, shadow routing, evidence search and the peer board.

## Experiment records

Newest first; all dates are in 2026. These are small experiments with few runs, so read their limits too.

| Date | Question | Result |
|---|---|---|
| 25–26 Dec | [Do AI grades agree more once the unclear wordings are decided?](experiments/grading-calibration/fixed-readings/RESULTS.md) | 9 of 11 splits gone, 1 new one |
| 25 Dec | [How much do AI grades of the same answer vary?](experiments/grading-calibration/RESULTS.md) | 75 to 85 points on one answer; the two models ranked the answers in opposite orders |
| 25 Dec | [Dots dividing the work, against one Claude worker](experiments/dots-led-comparison/RESULTS.md) | Same conclusion at a similar cost; one worker was faster |
| 24–25 Dec | [First live runs led by Dots](experiments/dots-led-trial/RESULTS.md) | Completed on the second try, without using workers |
| 24 Dec | [Combining records from several tables](experiments/cross-document-reconciliation/LIVE-PILOT.md) | One worker found all 60 errors, so no team was compared |
| 24 Dec | [Handing over to a team when the sources are too large](experiments/handover-trial/RESULTS.md) | Handed over as designed; all 10 errors found |
| 24 Dec | [Looking for a task that is hard for one worker](experiments/hard-tasks/RESULTS.md) | None found; one worker found every error |
| 24 Dec | [Finding planted errors](experiments/error-finding/RESULTS.md) | Every arm found all errors; the team cost about 9 times as much |
| 24 Dec | [One worker and a team on one paper](experiments/magentic-one/RESULTS.md) | No clear gain; the team cost about 8 times as much |

## Next milestones

| Milestone | Deliverable |
|---|---|
| M0 | Design, contracts, synthetic workload and evaluation plan (this repository) |
| M1 | Local dry-run scheduler, append-only event log, fake adapters and replay tests (implemented) |
| M2 | One model endpoint, read-only pilot (Claude adapter done, one live run completed); one existing authorized mailbox transport (Agent Lounge adapter done, one live request to Dots completed) |
| M3 | Two or three specialized workers, verifier, bounded comparison (done: two small comparisons, one difficulty test and one live handover; no clear quality gain from a team found) |
| M4 | Research led by Dots with Claude as worker and checker (implemented; tried live with and without workers), then a comparison with one worker (one run each; no clear advantage found) |
| M5 | Private dashboard and approval queue; add providers individually (Gemini adapter done, tried live once) |

Start with one public-paper investigation, not automatic production changes or competition submissions. All integration and live execution gates remain closed until separately validated.

## Documents

- [Architecture / English](docs/architecture.en.md) · [日本語](docs/architecture.ja.md)
- [Research plan / English](docs/research.en.md) · [日本語](docs/research.ja.md)
- [Adaptive management / English](docs/adaptive-management.en.md) · [日本語](docs/adaptive-management.ja.md)
- Example manifests: [led by Dots](examples/dots-led.json) · [fixed team](examples/research-run.json) · [one worker first](examples/solo-first.json)

