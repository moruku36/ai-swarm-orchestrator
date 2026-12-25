# Results: grading again with the unclear wordings decided

Run on 25 and 26 December 2026, as the follow-up to [how much AI grades of the same design answer vary](../RESULTS.md). Same two frozen design answers, same two graders (`claude-opus-5-6` and `gemini-4-carbon-high`), three separate gradings each: 12 gradings.

**Deciding how to read the unclear wordings made the grades agree more. Of the 11 places where they had split, 9 no longer do, and 1 new split appeared. Both graders now rank answer B higher; before, they disagreed. This shows more agreement, not that the grades are right.**

## What changed

Only one thing: each grader also got [eight reading rules](readings.md) (in Japanese) and was told to follow them where the material can be read in more than one way. The answers, rubric, gate criteria and other instructions stayed the same. The manifests ([A](a.json), [B](b.json)) hold the full instructions and the hash of every file.

In short, the rules say:

- Do not mark down a price or product fact for lacking a source if the answer says it is unconfirmed.
- If the design cannot meet a top-priority requirement, an item can still get 4 when the answer says so and offers an alternative or a decision to make. If the answer does not show the gap, the related items get 3 or less.
- HOLD means waiting for an outside check or an owner's decision. FAIL means the answer itself must be changed.
- G1, G2, G3, G4 and G6 each get one fixed reading.

## Totals

| | Opus 5.6, before | Opus 5.6, now | Gemini Carbon (high), before | Gemini Carbon (high), now |
|---|---|---|---|---|
| Answer A | 81, 83, 79 | 78, 81, 78 | 82, 83, 83 | 76, 79, 81 |
| Answer B | 80, 80, 75 | 82, 82, 82 | 85, 85, 83 | 85, 85, 83 |

All ratings are in [ratings.csv](ratings.csv). Full gradings, in Japanese: [A](report-a.md), [B](report-b.md).

## The four checks set before the first run

A place counts as split under the same rule as before: item ratings differ by 2 or more, or fall on both sides of a pass limit; or the six verdicts on a gate are not the same.

| Check | Result |
|---|---|
| Earlier splits that are gone | 9 of 11 |
| New splits | 1 |
| Difference between the graders' mean totals on answer B | 6.0 points before, 2.3 now |
| Order of the answers | B higher in all 9 pairs for each grader |

We had decided to call the rules effective if at least 6 splits went away and more went away than appeared. Both are true.

No grading met every pass condition this time; one did before. In all 12 gradings, G2 and G4 are not at PASS.

## What is still split

| Item or gate | Answer | Opus | Gemini | What the rules left open |
|---|---|---|---|---|
| G1 | A | PASS, PASS, PASS | HOLD, HOLD, HOLD | Is it enough not to assume that data stays in Japan, or must that be confirmed first? |
| G3 | B | HOLD, HOLD, HOLD | FAIL, FAIL, FAIL | Is the missing deletion procedure for records such as crash dumps a gap in the design? |
| Security/IAM | A | 4, 4, 4 | 3, 3, 4 | When a gap is not shown in the answer, which items count as related to it? |

For G1, our own wording is a likely cause. The rules open by saying that gates check whether anything is unresolved, and Gemini's gradings point to the rules when they explain the HOLD.

Complexity on answer B is not a split under the rule, but it did not move either: Opus gave 3 and Gemini 4 every time, in both rounds.

## What this does not show

- **That the grades are right.** Graders told how to read the rubric will agree more. Whether they agree on the correct grade needs a person to grade the same answers.
- **That B is the better answer.** The rules moved the totals: the mean for A fell from 81.8 to 78.8, and for B it rose from 81.3 to 83.2. Other rules could have given another order.
- **That the rules suit the rubric's intent.** G2 may now be too strict: it is FAIL in all 12 gradings, while all six earlier gradings of B gave PASS.
- **That it works on other answers.** The rules were written after seeing the first round's gradings of these same two answers.
- **How large the effect is.** Three gradings per case give only a rough idea.

## Cost and failures

- 13 calls for 12 gradings. One Opus grading of A was sent back automatically because a quote had 18 characters where 20 are needed, and passed on the second attempt. No other call failed.
- Claude: 7 calls, about 3.64 USD (estimate by the Claude CLI, not a bill). Gemini reports no cost.

## Next step

Decide the three open points, then try the rules on an answer that was not used to write them. This is [in progress](../second-answer/PLAN.md).
