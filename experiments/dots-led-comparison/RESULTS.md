# Results: Dots dividing the work among Claude workers, against one Claude worker

One run of each on 25 December 2026, with `claude-sonnet-5-6` for all Claude tasks. Both got the same question and the same five papers.

**No clear advantage of the led run was found. Both answers reached the same overall conclusion, at a similar cost on the Claude side. The checkers found nothing contradicted in either. They objected to more claims of the single worker, but this was one run each and the check was not blind.**

## Question and material

The five papers disagree about whether a team of LLM agents does better than one agent. The question was when a team really does better, how much of the disagreement comes from how the papers compare, and which conclusions survive.

| Paper | arXiv |
|---|---|
| Improving Factuality and Reasoning in Language Models through Multiagent Debate | [2305.14325v1](https://arxiv.org/abs/2305.14325v1) |
| Mixture-of-Agents Enhances Large Language Model Capabilities | [2406.04692v1](https://arxiv.org/abs/2406.04692v1) |
| Single-agent or Multi-agent Systems? Why Not Both? | [2505.18286v1](https://arxiv.org/abs/2505.18286v1) |
| Single-Agent LLMs Outperform Multi-Agent Systems on Multi-Hop Reasoning Under Equal Thinking Token Budgets | [2604.02460v2](https://arxiv.org/abs/2604.02460v2) |
| At Equal Inference Cost, Multi-Agent Structure Does Not Beat a Single Frozen Agent | [2609.04217v1](https://arxiv.org/abs/2609.04217v1) |

They were converted to plain text without figures, references and appendices, about 185,000 characters in total. The texts are not included here; the manifest lists their hashes.

- **Led run** (`dots-led-003`): Dots was told to give each paper to its own worker and to decide what each must report. It then wrote the answer.
- **Single worker** (`solo-led-003`): one Claude task read all five papers and wrote the answer. See the [manifest](solo.json) and the [full report](solo-report.md).
- **Check:** for each answer, five new Claude tasks compared it with one paper each.

## What happened

**Led run.** The first plan was refused because one instruction was longer than allowed, a limit we had not told Dots; we have since added it to the request. The second plan had five workers. Four were done, two of them after one revision for an inexact quote. The fifth did not start, because the calls set aside for the answer and its check left no room, so Dots read that paper itself. One checker then had to compare the answer with all five papers, reached its 0.80 USD limit and was stopped, so the run counts as failed. The answer was kept, and we repeated the check as a separate run with one checker per paper. The program can now [divide the check itself](../../docs/usage.en.md#research-led-by-dots); that has not been tried live inside a led run.

**Single worker.** The first answer was refused because one quote was inexact. The second was accepted. All five checks finished.

## Cost and time

| | Led by Dots | Single worker |
|---|---|---|
| Writing the answer, Claude | 0.76 USD, 138,124 tokens, 6 calls | 0.83 USD, 166,043 tokens, 2 calls |
| Writing the answer, Dots | not reported | none |
| Check by five tasks | 0.69 USD | 0.70 USD |
| Check that was stopped | 0.91 USD | none |
| Total, Claude only | 2.36 USD | 1.53 USD |
| Time until the answer was accepted | 106 minutes, mostly waiting for Dots | 3 minutes |

USD figures are estimates by the Claude CLI. The led run cost more in total than shown, by whatever Dots used.

## Verdicts of the checkers

A claim that cites several papers gets one verdict per paper.

| | Led by Dots | Single worker |
|---|---|---|
| Claims in the answer | 27 | 26 |
| Verdicts | 35 | 44 |
| Supported | 31 | 33 |
| Partly supported | 4 | 11 |
| Contradicted, or not shown | 0 | 0 |
| Claims with at least one "partly" | 3 | 8 |

The objections were about claims that go too far or leave out a condition, not about wrong figures:

- **Both** used the benefit of mixing different models as evidence for teams. The paper compares two kinds of team there, not a team with one agent.
- **Dots** counted "one agent first, a team only where it failed" as a case where a team wins. The checker noticed that the paper's token counts fit a perfect check of the first answer at no cost. The single worker called this approach useful but no evidence for teams.
- **The single worker** used a count of cells in which the best of five team designs scored above one agent. The count is right (we repeated it: 19 of 40), but the authors report no significant win for teams there, which the answer did not say.

Each checker could name at most two omissions, and every one named two, so their number says nothing. We looked instead at whether each answer covers what the checkers found missing in the other:

| Omissions named in the other answer | Covered | In part | Not covered |
|---|---|---|---|
| Led by Dots | 3 | 5 | 2 |
| Single worker | 3 | 1 | 6 |

Three points were missing or incomplete in both, among them that debate did better with more agents and more rounds.

## Reading this

- Dividing the work was not needed here. All five papers fit into one task, and one worker answered at a similar Claude cost and much sooner.
- The led answer drew fewer objections and covered somewhat more detail. This may be worth another look, but it cannot be told apart from chance here.

## Limits

- One run each on one question. Two runs of the same setup might differ as much.
- Dots is another model. A difference could come from the model that writes the answer or from dividing the work; this comparison cannot separate them. Dots alone was not tested.
- The checkers are the same model as the single worker, may share its errors, and knew what they were checking.
- The instructions of the two checks were not identical, and the single answer has more claims that span papers. Such claims collect more verdicts and are easier to object to.
- We chose the counts before the single run but after seeing the led result. Claude made the table of omissions by reading both answers. It was not blind.
- Dots' answer is not published here, because it was delivered through a private repository.
