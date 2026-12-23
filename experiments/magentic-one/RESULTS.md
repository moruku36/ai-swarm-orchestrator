# Results: one worker and a five-task team on one paper

Run on 2026-12-24 with `claude-sonnet-5-6`. This is a rehearsal of the method, not evidence about teams in general: one paper, three runs per arm.

**On this paper, the team cost about 8 times as much and took about 5 times as long, and we found no clear gain in the number of key facts covered.**

- Experiment hash: `a0988bea3e7dac402caf5f7af6e34dc4ee8faa344913f1903ec1c0e07c2de15d`
- Cap: 6.00 USD and 48 calls. Used: about 3.20 USD and 18 calls. USD figures are estimates by the Claude CLI.
- All six runs completed. Nothing was excluded.

## Keyword scores (fixed before the runs)

Median (min to max).

| Arm | Score of 30 | USD | Tokens | Seconds |
|---|---|---|---|---|
| solo | 27 (27 to 28) | 0.129 (0.066 to 0.166) | 33,605 (33,027 to 70,377) | 36 (33 to 54) |
| swarm | 29 (28 to 30) | 0.983 (0.783 to 1.074) | 222,751 (183,099 to 223,752) | 166 (134 to 182) |

| Repetition | solo | swarm | Difference |
|---|---|---|---|
| 1 | 27 | 28 | +1 |
| 2 | 27 | 30 | +3 |
| 3 | 28 | 29 | +1 |

## Reading the answers

Claude, which also wrote the rubric and this tool, read all six answers after seeing the scores. This was not a blind or independent review. It found keyword errors in both arms:

| Run | Item | Problem | Score after correction |
|---|---|---|---|
| solo 1 | C3 | States the claim, but the terms are spread over several claims | 28 |
| solo 2 | S4, S5 | Stated under "Limitations", which the scorer does not read | 29 |
| solo 3 | C3 | Says "three benchmarks" without naming them in that claim | 29 |
| swarm 2 | S8 | Matched the answer's own calculation, not the paper's caveat | 29 |
| swarm 3 | S5 | "neither open-source nor documented" is not in the term list | 30 |

With these corrections solo scores 28, 29, 29 and swarm 28, 29, 30. The medians are equal, so the two-point gap in the keyword scores should not be read as a quality gain. The scores above and the rubric were left unchanged.

Two differences the rubric does not measure:

- All three swarm answers recalculated the paper's WebPilot comparison (37.2% against 32.8%) and reported that a two-sided z-test gives z≈1.86, below the 1.96 needed at α=0.05. No solo answer questioned it. The recalculation assumes 812 tasks for both systems, and the paper may have used another procedure. We noticed this after the runs, so it is a hypothesis for the next experiment, not a result.
- Two swarm answers noted that no experiment tests adding agents without prompt tuning (C5). No solo answer mentioned that claim.

Every decimal number in the answers appears in the paper's text, except values the answers say they calculated. This check does not show that each number is attached to the right statement.

## Limits

- The rubric was too easy to separate the arms: all six runs matched 25 of the 30 items.
- The rubric was written after reading an earlier team report on the same paper, which may favour the team.
- The caps were equal, but actual spending was not. This does not show what one worker could do with the team's budget.

## Before the next experiment

- Score the limitations section too, and test the terms against paraphrases.
- Measure checking, not only coverage: wrong claims, and errors in the source that an answer catches.
- Add an arm that spends the team's budget on one worker, for example one draft and one self-check.
- Use several papers and a grader who did not write the rubric.
