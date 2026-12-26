# In progress: do the reading rules work on another answer?

Status on 26 December 2026: **6 of 18 gradings are done and no rating has been looked at yet.** This page was published before the results, so that the way of judging them cannot change afterwards.

[Deciding how to read the unclear wordings](../fixed-readings/RESULTS.md) made two AI graders agree more. But those rules were written after seeing how the same two answers had been graded. This experiment tries them on an answer that was not used to write them.

| Grader | Without the rules | With the rules |
|---|---|---|
| Opus 5.6 | 3 gradings, planned for 27 December | 3 gradings, planned for 27 December |
| Gemini 4 Neon (high) | 3 gradings, planned for 27 December | 3 gradings, planned for 27 December |
| GPT-6.3 Astra (high), through Codex | 3 done | 3 done |

**Change on 26 December:** the Gemini grader was switched from Carbon (high) to Neon (high), because Carbon used many tokens: about 67,000 to 141,000 per completed grading in the two earlier experiments. No grading by Opus or Gemini had started, and no rating from the finished Codex gradings had been looked at. Only the model name in the two manifests changed, and with it their scope hashes. The earlier version is in this page's Git history.

## Material

- **Answer C** is the design "B-2" from [cloud-validation-level3-architect](https://github.com/moruku36/cloud-validation-level3-architect), at commit `cbcc26d`, before it was graded there. Its six files are used unchanged. The task, requirements, rubric and gate criteria are the same as for answers A and B.
- **The rules** are the [third version](readings.md) (in Japanese). It settles the three points that were still split: G1, G3, and which item a gap counts against. G2 is unchanged. One premise was reworded, because answer C was written with access to price lists. We had read answer C when choosing it, but had seen no grading of it by these graders.
- With and without the rules, a grader gets the same files and instructions except for the rules themselves.

The manifests hold the full instructions, the limits and the hash of every file. The source files are not copied here, so `swarm plan` cannot run on them in this folder; the scope hashes are the ones approved by the owner.

| Manifest | Scope hash |
|---|---|
| [plain.json](plain.json) | `dc4d8516d8a6dfa2aa4c1eda8166a6ef73e805da95dff7eb92a660c8d79de30e` |
| [rules.json](rules.json) | `8005c5b995fec40767fe483953b8d618a68e816e7ffaf21ab02dbf10c7bde4d2` |
| [plain-codex.json](plain-codex.json) | `039aa1802f48c2bf92b458c44673713f1687210c85b3a592ea9ea068352ec50c` |
| [rules-codex.json](rules-codex.json) | `ec4ccf9b97fac9ac4f4a5b0ad0d9f9798890a5ecccf527eaa19684db8f633c04` |

## How it will be judged

There are 17 places: 11 rubric items and 6 gates. A place counts as split under the same rule as before: item ratings differ by 2 or more, or fall on both sides of a pass limit; or the verdicts on a gate are not all the same.

The verdict uses only the 12 gradings by Opus and Gemini:

| Verdict | Condition |
|---|---|
| The rules also work on this answer | At least 4 places split without the rules, and at most half as many with them |
| Cannot be judged | At most 3 places split without the rules |
| No effect confirmed | Anything else |

We will also report how often the graders agree, the difference between their mean totals, new splits, and whether G1, G3 and Security/IAM now agree. Whether the totals go up or down plays no part. If G2 is FAIL in all six gradings with the rules, we will check whether that rule is too strict.

## Codex as a third grader

Codex was added on 26 December, before any grading of this experiment had run. It is a reference and does not change the verdict. We will report agreement and splits for each pair of graders, and the places that split in at least two pairs.

Answer C was written by GPT-6 Astra Light, a model from the same company. If the mean total from Codex is at least 3 points above those of both other graders, we will say that it may be lenient. One answer cannot show whether the shared company is the reason.

## Known limits

- More agreement does not mean that the grades are right. That needs a person to grade the same answers.
- One answer and three gradings per case leave room for chance.
- Documents that answer C links to are not supplied, so totals may come out low. This is the same with and without the rules.
- One file of answer C mentions that another design got 65 points and failed. It stays in, because the answer is used unchanged.
- Answers A and B were graded by Gemini Carbon, not Neon. Both cases here use Neon, so they can be compared with each other. A difference from the earlier results could come from the answer or from the model.
- For Opus and Gemini, the gradings without the rules run first, and Codex ran a day earlier. Effects of time cannot be separated.

## Run so far

The two Codex runs finished on 26 December: 6 calls, all accepted on the first attempt, 179,934 tokens in total. Codex reports no cost. A failed grading will stay on record and will not be repeated without the owner's approval.
