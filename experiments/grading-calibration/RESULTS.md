# Results: how much AI grades of the same design answer vary

Run on 25 December 2026. Two frozen design answers, two graders (`claude-opus-5-6` and `gemini-4-carbon-high`), three separate gradings each: 12 gradings.

**One grading is not enough to say whether an answer passes, or which of the two is better. Totals ranged from 79 to 83 for answer A and from 75 to 85 for answer B, where 80 is needed to pass. One of the 12 gradings met every pass condition we measured; the other 11 did not. The two graders ranked the answers in opposite orders.**

## Material

Both answers and all grading material are public, in [cloud-validation-level3-architect](https://github.com/moruku36/cloud-validation-level3-architect/tree/c60166a). They are designs on paper for the same fictional web service, written in Japanese.

- **Answer A:** written by Opus 5.5. Earlier grades: 83 (Opus 5.5) and 68 (GPT-6.1 Sol).
- **Answer B:** written by Astra 6.3. Earlier grade: 78 (Astra 6.3).

Each grader got the unchanged answer, rubric, gate criteria and requirements. It was not told the author, the earlier grades or that a second answer existed. It rated 11 items from 1 to 5 and judged six gates as PASS, HOLD or FAIL, with a quote from the answer each time. A script calculated the totals. The rules for reading the result were written down before the first run. The manifests ([A](a.json), [B](b.json)) hold the full instructions and the hash of every file; the files themselves are not copied here.

## Totals

| | Opus 5.6 | Gemini Carbon (high) | Earlier |
|---|---|---|---|
| Answer A | 81, 83, 79 (mean 81.0) | 82, 83, 83 (mean 82.7) | 83, 68 |
| Answer B | 80, 80, 75 (mean 78.3) | 85, 85, 83 (mean 84.3) | 78 |

All ratings are in [ratings.csv](ratings.csv). Full gradings, in Japanese: [A](report-a.md), [B by Opus](report-b.md), [B by Gemini](report-b-repeat.md).

- **Pass or not.** Besides 80 points, a pass needs every item at 3 or more, six named items at 4 or more, and all gates at PASS. Only the third Gemini grading of B met all of these. The rubric also requires that no critical problem is open, which we did not ask about, so even that grading is not a pass.
- **Order.** Comparing each Opus grading of A with each of B, A was higher in 7 of 9 pairs and B in 2. For Gemini, B was higher in 7 and 2 were ties.

## Two kinds of variation

**Within one grader.** The same grader moved by up to 5 points between gradings, and by at most 1 point on any item. Opus crossed the 80-point line on both answers.

**Between graders.** On answer A the graders agreed closely. On answer B, each grader was consistent but they differed from each other:

| Answer B | Opus | Gemini |
|---|---|---|
| Availability | 3, 3, 3 | 4, 4, 4 |
| Complexity | 3, 3, 3 | 4, 4, 4 |
| Gate G4 | HOLD, HOLD, HOLD | PASS, PASS, PASS |

Repeating the grading does not remove this kind of difference. For Availability, all six gradings name the dependence on a control API or the missing recovery path for some outages. They differ on how serious that is.

## Where the rubric needs a decision

By the rules set beforehand, an item is listed if its ratings differ by 2 or more, or fall on both sides of a pass limit; a gate is listed if its six verdicts are not the same. The readings are those the graders themselves reported.

| Item or gate | Answer | Readings |
|---|---|---|
| Cost | A, B | Are missing price sources a lack of evidence (3), or an open decision kept apart from design quality (4 or 5)? |
| Availability | B | Is an undefined recovery path a design gap (3), or acceptable if it is disclosed and handed back for a decision (4)? |
| Backup/DR | A | Is a deletion ledger kept in one region only a minor fix (4) or an important gap (3)? |
| Architecture | B | How much do product facts stated from memory count against the design? |
| G1 | A | Is a row for every requirement enough, or must each lead to a design decision and a test? |
| G2 | A | Is a label on each row enough to separate estimates from unknowns, or are separate subtotals needed? |
| G3 | A, B | Where is the line between HOLD and FAIL? Must every minor copy be covered? |
| G4 | B | Does "hours" mean service hours or working time? Must every outage recover without people, or is stating the limits enough? |
| G6 | A | Is a cost left out of the table an unknown turned into zero? |

The material defines ratings 1 to 5 in general terms, but not per item, and it does not define HOLD and FAIL.

## Cost and failures

- Claude: 6 calls, about 2.81 USD (estimate by the Claude CLI, not a bill), under two minutes each. Gemini reports no cost; its accepted gradings took about 11 to 17 minutes each.
- All 12 accepted gradings passed the quote check on the first attempt.
- Gemini's first three gradings of B failed because the quota of the Google plan was used up. They gave no ratings. We repeated only those three after the quota was restored, with the same text and instructions, under a new approval ([manifest](b-repeat.json)). So 15 calls were made for 12 gradings.

## What this does not show

- Which grade is right. There is no reference grade; that needs a person to grade the same answers.
- Whether a grader favours its own model family. Opus preferred the answer written by an Opus model, but two answers and two graders cannot separate that from real differences.
- Why the earlier grades were 83 and 68. The lowest new total for A was 79, but both the models and the instructions differ from then.
- How large the variation is in general. Three gradings per case give only a rough idea.

## Next step

Decide the readings above, write them into the rubric, and grade again in the same way. Then try the new rubric on an answer that was not used to write it.

Update, 26 December 2026: the second grading is done. See [the results with the readings decided](fixed-readings/RESULTS.md).
