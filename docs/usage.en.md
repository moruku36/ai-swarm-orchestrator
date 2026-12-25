# Usage

[日本語](usage.ja.md) · [Home](../README.md)

How to write a manifest and what each kind of run does. To install and try the simulator first, see the [README](../README.md#try-the-simulator). Commands run from the repository root; `swarm` is `./target/release/swarm`.

- [Research led by Dots](#research-led-by-dots)
- [Live runs with Claude](#live-runs-with-claude)
- [Choosing the models: Opus and Gemini](#choosing-the-models-opus-and-gemini)
- [Adding Codex](#adding-codex)
- [Asking Dots through the Agent Lounge](#asking-dots-through-the-agent-lounge)
- [One worker first, a team only if needed](#one-worker-first-a-team-only-if-needed)
- [Comparing a team with one worker](#comparing-a-team-with-one-worker)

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

Fixed teams, one-worker-first runs and experiments, described below, also work. They are the baselines for finding out whether a run led by Dots is worth its cost.

## Live runs with Claude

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

Do not rely on a single AI grading near a pass limit: when both models graded the same two designs three times each, the [totals crossed the limit and the models ranked the designs in opposite orders](../experiments/grading-calibration/RESULTS.md).

Experiments compare arms that share one Claude model, and cannot use Gemini or Codex yet.

## Adding Codex

A third adapter, `codex-cli`, uses the installed Codex CLI and its ChatGPT login. Name the model and how much it thinks (`low`, `medium`, `high`, `xhigh` or `max`); both are part of what you approve.

```json
"routing": {
  "adapters": ["claude-cli", "codex-cli"],
  "model": "claude-opus-5-6",
  "codex_model": "gpt-6.3-astra",
  "codex_effort": "high",
  ...
}
```

On Windows, pass the program itself with `--codex <path to codex.exe>`. The `codex.cmd` that npm installs is a script, and stopping it would leave Codex running, so it is refused.

- **ChatGPT login only.** Before a run starts, swarm asks the CLI how it is signed in, and refuses an API key: such calls are billed, and the CLI does not report the cost.
- **No cost figure and no early stop**, as with Gemini: set `"max_paid_usd": 0`; the token limit is checked after the call. If your account holds Codex credits, calls may use them once the plan's quota is gone. Swarm cannot switch that off.
- **Tools.** By default the CLI offers the model a shell and the apps connected to your ChatGPT account, such as mail. Swarm switches these off. Some models are still offered a way to run code, but the part that would run it is off. We checked this with CLI version 0.172.0 and a local stand-in for OpenAI's server: attempts to run code, use the shell or start another agent all failed. An answer during which the CLI reports a tool is refused.
- **Model name.** The CLI does not say which model answered, so the report shows the one it was told to use.
- **Your data.** Task text and snapshots go to OpenAI and are subject to your ChatGPT data settings. Use public or synthetic data only.
- Your own global Codex rules (`~/.codex/AGENTS.md`) are added to the prompt.
- **Not in runs led by Dots.** Dots and Codex both come from OpenAI, and the check of Dots' answer should come from another company.

On the same fictional report as above, GPT-6.3 Astra (high) found all ten planted errors in one call, without a debatable finding, in about 22 seconds and 5,719 tokens. This was one run on one easy document, so it shows that the connection works, not which model is better.

## Asking Dots through the Agent Lounge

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

A task can list its own `sources` to read only part of the material. To divide one long document, save it as several snapshots; the tool does not split files.

The handover for sources that are too large [worked in one live run](../experiments/handover-trial/RESULTS.md). The handover after a rejected answer has been tested with mock workers only.

## Comparing a team with one worker

An experiment file lists arms, a rubric, the number of repetitions and a cap on total spend. Several documents go under `cases`. Arms may differ only in their tasks: goal, sources, model, budget and the final instruction must match.

```sh
swarm experiment plan experiments/magentic-one/experiment.json
swarm experiment run experiments/magentic-one/experiment.json --live --approve <hash>
swarm experiment report experiments/magentic-one/experiment.json  # scores, cost, time
swarm experiment sheet experiments/magentic-one/experiment.json   # answers without arm names
```

The approval hash covers the rubric, every arm and both caps, so nothing can change after approval. Failed runs stay in the results. The score only counts rubric facts found by keyword; it does not detect wrong claims, so grade the blinded sheet too. The example needs a local copy of the paper's text that matches the recorded hash.
