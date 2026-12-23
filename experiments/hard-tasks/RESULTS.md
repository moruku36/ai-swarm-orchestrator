# Results: looking for a task that is hard for one worker

Run on 2026-12-24 with `claude-sonnet-5-6`. One worker, one call, three fictional files with ten planted errors each. The aim was to find a task where one worker misses a fair share of the errors, so that a comparison with a team could show a difference.

**None of the three files is hard enough. Every answer the worker gave named all ten errors, including the answers that our own evidence gate rejected.**

- Experiment hash: `a8a444647c2e09526ae9c0fd91b350b3514b8223ce2596162a3979a865326234`
- Cap: 2.50 USD and 12 calls. Used: about 0.63 USD and 11 calls. USD figures are estimates by the Claude CLI.
- Eight of nine runs started. The last one was not started because it could have passed the call cap.

## Scores as recorded

| File | What makes it harder | Runs | Completed | Keyword score of 10 | After reading |
|---|---|---|---|---|---|
| `trial-file` | Rules change twice; dates decide which apply | 3 | 3 | 10, 10, 10 | 10, 10, 10 |
| `freezer-log` | 127 entries that must be followed in order | 2 | 2 | 9, 9 | 10, 10 |
| `clinic-network` | Large tables checked against the text | 3 | 0 | 0, 0, 0 | 10, 10, 10 (rejected answers) |

Before the runs we decided to use a file for a team comparison if its median score was 5 to 8, to drop it at 9 or 10, and to consider changing it at 4 or below. `trial-file` and `freezer-log` are dropped. `clinic-network` scored 0, but not because it was hard.

## Why the clinic runs scored 0

A claim about a source needs a word-for-word quote of at least 20 characters. One planted error sits in the table row `Fir | 17.5 | 760`, which has 16. The worker quoted the row exactly. The gate rejected the answer and only said that a quote of at least 20 characters was needed, so the second attempt quoted the same row and the run was blocked. This happened in all three runs. All six rejected answers named all ten errors.

The 20-character minimum stays, because very short quotes match almost any text. The feedback now says that the quote is too short and to extend it into the neighbouring row. This has a test, but we have not run it live.

## Reading the answers

Claude, which also wrote the files, the answer key and this tool, read the answers after seeing the scores. This was not an independent review.

- `freezer-log`, item `late`: both answers reported it, for example "due by 30 March" but returned on 1 April. The answer key did not expect that wording. It was left unchanged.
- The three unmatched claims in each `freezer-log` answer are that late return and two consequences of another planted error, the box that was never returned.
- No completed answer contained a clearly wrong claim. The rejected clinic answers were checked for the ten errors, not for every detail.

## What this suggests

- Finding contradictions in one file of up to about 2,000 words is not a useful test for teams with this model. One worker already does it for 0.04 to 0.08 USD per answer.
- It does not show that teams never help. Material that does not fit in one call, and work that needs separate sources or tools, were not tested.
- The files come from the same model family as the worker, so the errors may be the kind it finds easily.
