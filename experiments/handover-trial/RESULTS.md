# Results: handing over to a team when the sources are too large for one worker

One live run on 2026-12-24 with `claude-sonnet-5-6`. The aim was to check that `solo_first` works with a real model, not to compare a team with one worker.

**The run handed over as designed and completed. The final report named all ten planted errors, including the five that no single reader could see, and reported nothing else as an error.**

- Scope hash: `a2691b61ed21faa291284ae7aa2421b9c59b04ca7826ae309f0a00936e3980df`
- Cap: 2.50 USD and 8 calls. Used: about 0.68 USD, 6 calls and 113,255 tokens in 2 minutes 20 seconds. USD figures are estimates by the Claude CLI.

## Setup

The material is a fictional equipment loan log for one year: one page of rules and four quarterly parts with 846 entries in total, about 104,000 characters. Ten entries break a rule. Five can be seen within one part; the other five need two parts, and one of those skips a quarter. [answer-key.json](answer-key.json) lists them. A script separate from the one that made the log found exactly these ten.

Each task was limited to 50,000 tokens. The solo task was estimated to need 52,002, so it was never called. Four readers each got the rules and one part. A fifth worker got the rules and the readers' findings, but not the log.

## What happened

| Task | Calls | USD | Result |
|---|---|---|---|
| solo | 0 | 0 | not started: sources too large |
| part-1 | 1 | 0.11 | accepted |
| part-2 | 1 | 0.12 | accepted |
| part-3 | 1 | 0.11 | accepted |
| part-4 | 2 | 0.22 | one claim had no quote; accepted after one revision |
| report | 1 | 0.11 | accepted |

| Errors | Planted | Named in the report |
|---|---|---|
| Within one part | 5 | 5 |
| Across two parts | 5 | 5 |
| Reported but not an error | | 0 |

Each reader also had to give the first and last entry of every item in its part, so that the fifth worker could compare the parts. We checked these against the log by script: all 63 were present with the right entry numbers.

The revision of part-4 was caused by our gate, not by a wrong finding. The reader added a claim that it had found no other errors. Nothing can be quoted for that, so the gate rejected the whole answer, which cost one extra call of 0.11 USD. Such statements belong in `limitations`; the instructions could say so.

## Limits

- One run on one file. It shows that the handover works, not how often it does.
- We set the 50,000 token limit so that the handover would happen. It is not the most the model can read. One worker with a higher limit might do as well for less; we did not test that.
- The instructions told the readers what to pass on. Without that, errors across parts would probably be missed.
- We split the file by hand, along its quarters. The tool does not split files.
- Only the handover because of size was tested live. The handover after a rejected answer has been tested with mock workers only.
- Claude wrote the file, the answer key and this tool, and also read the report against the key. This was not an independent review.
