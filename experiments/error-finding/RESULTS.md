# Results: finding planted errors

Run on 2026-12-24 with `claude-sonnet-5-6`. Three fictional studies of about 1,000 words, ten planted errors in each, two runs per arm and document.

**Every arm found every planted error in every run, so this experiment cannot rank the arms on quality. One worker with one call reached that result at about a ninth of the team's cost.**

- Experiment hash: `07313b87b640ba874b16838c8cbbada898fad8aacc16b6020cdd1a146e133840`
- Cap: 8.00 USD and 60 calls. Used: about 2.76 USD and 58 calls. USD figures are estimates by the Claude CLI.
- All 18 runs completed. Nothing was excluded.

## Arms

- **solo**: one worker, one call.
- **repeat**: one worker rereads its own answer three times, four calls.
- **team**: a number checker and a statement checker in parallel, then a verifier and a final report, four calls plus corrections.

Median (min to max) over six runs.

| Arm | Found, of 10 | Unmatched claims | USD | Tokens | Seconds |
|---|---|---|---|---|---|
| solo | 10 (10 to 10) | 0 (0 to 0) | 0.028 (0.027 to 0.037) | 6,054 (5,694 to 6,665) | 15 (13 to 16) |
| repeat | 10 (10 to 10) | 0 (0 to 0) | 0.183 (0.169 to 0.194) | 31,702 (30,404 to 35,469) | 70 (66 to 74) |
| team | 10 (10 to 10) | 0 (0 to 1) | 0.258 (0.186 to 0.315) | 44,130 (33,782 to 52,429) | 88 (62 to 98) |

## Reading the answers

Claude, which also wrote the documents, the answer key and this tool, read all 18 answers after seeing the scores. This was not an independent review.

- All 180 keyword matches were correct descriptions of the planted errors.
- The only two unmatched claims came from the team, both on `green-roofs`. They report the same loose wording about which bees were counted, and both call it minor. One other answer noticed it too but listed it as a limitation instead.
- Four of the six team runs had one answer sent back because a claim lacked the required quote. The other arms had none. These were format corrections, and they added to the team's cost.

## What this does and does not show

- For short documents with errors like these, one call was enough. Rereading and splitting the work only added cost.
- It does not show that teams never help. A test that everyone passes cannot detect a difference.
- The documents and the solver come from the same model family, so the errors may be the kind it finds easily.

## Before another comparison

Try the task on one worker first, which costs about 0.03 USD per run here. Compare arms only if that worker misses a fair share of the items. Longer documents, errors that need several distant passages, and errors planted by someone else are the obvious ways to make it harder.
