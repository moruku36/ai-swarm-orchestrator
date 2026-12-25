# Results: the first live runs led by Dots

Two live runs on 24 and 25 December 2026. Dots led, `claude-sonnet-5-6` was the worker and checker. The aim was to see whether the whole path works with real agents, not to measure quality.

**The second run completed: Dots answered, the program found every quote in the sources, and a separate Claude task checked the answer. Dots asked for no worker tasks, so handing work from Dots to Claude was not tested here.** A [later run](../dots-led-comparison/RESULTS.md) did that.

## Question and material

Dots received the reports of our first four experiments ([paper](../magentic-one/RESULTS.md), [error finding](../error-finding/RESULTS.md), [harder files](../hard-tasks/RESULTS.md), [handover](../handover-trial/RESULTS.md)) and was asked when a team is worth using, what is unsettled and which experiment should come next.

Cap for each run: 12 external calls, 450,000 tokens, 3.00 USD, 2 plans and 4 worker tasks.

## What happened

| Run | Result | Claude calls | USD (CLI estimate) |
|---|---|---|---|
| `dots-led-001` | failed on our side | 0 | 0 |
| `dots-led-002` | completed | 1 (the check) | 0.09 |

**First run.** Dots' answer was correct in form and its hash matched. Dots had put a progress note inside another heading of the request, and our adapter then looked for the hash in the wrong section and rejected the answer. A failed run cannot be reopened, so we fixed the adapter and started a new one.

**Second run.** Dots took the request after 5 hours, once the owner asked it to, and answered within 3 minutes. Our program had been stopped by then; it continued the same run and did not file a second request. The check took about half a minute.

## The answer

- Use one worker first. No experiment showed better quality from a team.
- Divide the work when one permitted task cannot see all the material. The one live case shows that this works, not that it is better.
- Compare next on contradictions that span several documents, after checking that one worker does not already find them all.

The checker marked all 11 claims as supported by the reports. It also listed omissions, among them: the overall rule was given only as a reason and not as a claim, work needing separate sources or tools was not mentioned, and the proposed experiment had no number of tasks or budget.

## The suggested next experiment had already met its stopping rule

Dots had already run a [calibration](../cross-document-reconciliation/LIVE-PILOT.md) of this kind before the second run: one worker found all 60 planted discrepancies in six cases. That report was not among the sources of either run, so neither the answer nor the check takes it into account.

We ran the published generator again. It gave the same six inputs, byte for byte. We did not repeat the model calls and have not seen the raw answers.

## Limits

- One completed run on short reports that Dots could read by itself. This says nothing about quality or value compared with one worker.
- Dots had prepared an analysis of the same sources for the first run.
- The checker is another AI reading the same reports. Its verdicts are not proof.
- Dots reports no tokens or cost, so the figure above covers Claude only.
