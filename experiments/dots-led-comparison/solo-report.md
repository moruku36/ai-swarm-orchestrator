# Run report: solo-led-003

> Written by an AI model. Every quote was found in the stored source text, but whether the source supports the claim was not checked. Review it before relying on it. USD figures are estimates by the Claude CLI, not a bill.

- Status: Completed
- Goal: These five papers disagree about whether a team of LLM agents does better than a single agent. Under what conditions does a team really do better, and how much of the disagreement comes from how the papers compare them (compute spent, strength of the baseline, model, task)? Say which conclusions survive and which do not.
- Scope hash: `11461c29325c996601cf6d963847090444c37c9c28433acbca851be5600e1c13`
- Events: 167
- Rejected receipts: 0

## Usage

| | |
|---|---|
| Limit | 850000 tokens, 8 external calls, $5.000000 |
| Used | 299971 tokens, 7 external calls, $1.531462 |
| Reserved | 0 tokens, 0 external calls, $0.000000 |
| Held, usage unknown | 0 tokens, 0 external calls, $0.000000 |

## Tasks

### solo (researcher who answers the question alone)

- State: Accepted, attempts: 2
- Artifact: `337a98904929937a46b6b26602cc5afc1dff8e9891f300a0de17dcff4efd0c0a`
- Models: claude-sonnet-5-6
- Claim (unverified): Bottom line (my inference): teams often beat a single agent when they also get more calls, different models or a weaker comparator. None of the five papers shows a general advantage from team structure with actual test-time compute matched, a strong single-agent baseline and a reported significance test. The papers measure different things, so the disagreement cannot be split into exact shares for compute, baseline, model and task. [paper:equal-inference-cost; paper:equal-thinking-budget; paper:debate-improves; paper:mixture-of-agents; paper:why-not-both]
  - Quote: "We instead fix the total number of language-model calls and ask whether evolving a multi-agent team beats evolving a single agent under that budget."
- Claim (unverified): Debate paper, setup: 3 agents debating for two rounds are compared with a single agent, self-reflection and majority voting, using the same starting prompt and model (mainly ChatGPT). Compute is not matched; by my estimate debate uses about 6 to 9 generations to the single agent's 1. Tasks are arithmetic, GSM8K, chess, biographies and MMLU. [paper:debate-improves]
  - Quote: "Multi-agent results in the table are run with 3 agents and two rounds of debate."
- Claim (unverified): Debate paper, figures (recalculated): debate minus single agent is +14.8 (arithmetic), +8.0 (GSM8K), +31.5 (chess pawn score), +7.8 (biographies), +7.2 (MMLU) and +15.9 (chess move validity). If the ± values are standard errors (the text shown does not say), a rough unpaired check puts the GSM8K and MMLU gaps at only about 1.5 and 1.1 combined standard errors. [paper:debate-improves]
  - Quote: "we run both baselines and our approach, using the identical starting prompt and language model across all evaluations."
- Claim (unverified): Debate paper, baseline effect (recalculated): majority voting, which uses several agents without debate, already gains 2.0 of debate's 14.8 points on arithmetic, 4.0 of 8.0 on GSM8K and 10.8 of 31.5 on chess. Debate's margin over voting is +12.8, +4.0 and +20.7. So interaction may add something beyond extra sampling, but voting was not given the second round's compute. [paper:debate-improves]
  - Quote: "Finally, we consider generating responses using multiple agents and performing majority voting"
- Claim (unverified): Equal-inference-cost paper, setup: a Planner-Executor-Critic team and a single agent share one frozen Qwen2.5-7B, and their prompts are evolved on ALFWorld and WebShop. Only the search budget in calls is equalised. At test time the team still uses 32.2 calls per task to the single agent's 18.0 (1.79×), so despite the title, deployment inference is not equal. [paper:equal-inference-cost]
  - Quote: "Meanwhile the team spends 32.2 evaluation calls per task against the single agent’s 18.0"
- Claim (unverified): Equal-inference-cost paper, ALFWorld (134 tasks): untuned agent 0.657, evolved single 0.754, team 0.769. About 87% of the team's gain over the untuned agent (0.097 of 0.112) is matched by tuning the single agent. Team versus single is +0.015 (9 wins to 7, p=0.80). My approximate paired 95% interval is -0.04 to +0.07, so this is not proof of equality. [paper:equal-inference-cost]
  - Quote: "is not statistically separable from a single evolved agent"
- Claim (unverified): Equal-inference-cost paper, WebShop (80 sessions): untuned 0.242, evolved single 0.245, team 0.185. The team is 0.060 below the single agent (p=0.12), a non-significant deficit, at higher cost. [paper:equal-inference-cost]
  - Quote: "The direction is the same as ALFWorld: the added structure does not pay, and on the dense benchmark it mildly hurts."
- Claim (unverified): Problems in that paper (my check): its own per-family table has the team at 0.471 and the single agent at 0.353 on 17 two-object tasks, which is 8 versus 6 tasks and contradicts the sentence quoted here. The team is also 2 tasks worse on pick-and-place. The free-compute result (0.739 versus 0.739) matches neither headline arm mean, and its per-role cells were not completed. [paper:equal-inference-cost]
  - Quote: "on no family does the team beat the single agent by more than a single task"
- Claim (unverified): Equal-thinking-budget paper, setup: a single agent and five team designs get the same requested thinking-token budget, from 100 to 10,000, on FRAMES and 4-hop MuSiQue with four models. Prompts and final answers are excluded from the budget. This matches a nominal budget, not total tokens or actual use. [paper:equal-thinking-budget]
  - Quote: "which we define as the total number of tokens used for intermediate reasoning, excluding prompts and final answers."
- Claim (unverified): Equal-thinking-budget figures, sequential team (my count): across 40 model-dataset-budget cells from 500 tokens up, the single agent beats the sequential team in 35, ties 1 and loses 4. Its average lead at 500, 1000, 2000, 5000 and 10000 tokens is 0.014, 0.039, 0.032, 0.041 and 0.039. [paper:equal-thinking-budget]
  - Quote: "| Average | – | 0.418 | 0.397 | 0.379 | 0.369 | 0.381 | 0.388 | 0.333 |"
- Claim (unverified): Equal-thinking-budget figures, all teams (my count): in 19 of the same 40 cells at least one of the five team designs scores above the plain single agent. Picking the best of five favours teams, and many margins are small. Still, on Gemini-2.5-Pro MuSiQue, debate is ahead at all five budgets (for example 0.444 versus 0.413 at 1000). [paper:equal-thinking-budget]
  - Quote: "| MuSiQue | G2.5-P | 0.413 | 0.414 | 0.400 | 0.397 | 0.430 | 0.444 | 0.325 |"
- Claim (unverified): Baseline and budget-control effects there (recalculated): at 100 tokens the best team average beats the plain single agent by 0.080 (0.370 versus 0.290), but the longer-thinking single variant (0.337) cuts that to 0.033. The authors also report API budget artifacts that can inflate team gains. So Gemini wins for teams may partly reflect extra effective compute (my inference). [paper:equal-thinking-budget]
  - Quote: "We identify significant artifacts in API-based budget control (particularly in Gemini 2.5) and in standard benchmarks, both of which can inflate apparent gains from MAS."
- Claim (unverified): Degraded context: with Qwen3-30B on MuSiQue at 1000 tokens, the sequential team overtakes the single agent under heavy (0.7) masking or substitution of context tokens. It does not under distractor sentences or heavy deletion. This is one model, dataset, budget and team design, with no values or intervals given in the text. [paper:equal-thinking-budget]
  - Quote: "These are precisely the settings in which a structured multi-step pipeline is more robust to degradation through filtering, decomposing, or stabilizing reasoning"
- Claim (unverified): Mixture-of-Agents, setup: several different models propose answers over layers and an aggregator combines them; the default has 6 open models and 3 layers. It is compared with single models on AlpacaEval 2.0, MT-Bench and FLASK, mostly with far more model calls. Its tasks are open-ended response quality, scored by GPT-4-based judges on the first two. [paper:mixture-of-agents]
  - Quote: "We construct 3 MoA layers and use the same set of models in each MoA layer."
- Claim (unverified): Mixture-of-Agents, metric dependence (recalculated): on length-controlled win rate the open-model team (65.1%) beats its best member, WizardLM (51.3%), by 13.8 points and GPT-4 Omni (57.5%) by 7.6. On raw win rate WizardLM alone (62.3%) beats the team (59.8%). [paper:mixture-of-agents]
  - Quote: "| WizardLM 8x22B† | 51.3% | 62.3%"
- Claim (unverified): Mixture-of-Agents, MT-Bench: the open-model team scores 9.25, only 0.29 above its aggregator model alone (8.96) and below single GPT-4 Turbo (9.31). Only the variant with a GPT-4o aggregator (9.40) ranks first. [paper:mixture-of-agents]
  - Quote: "| GPT-4 Turbo (04/09) | 9.31 | 9.35 | 9.28"
- Claim (unverified): Mixture-of-Agents, closest to a matched test (2 layers, same proposer count): 6 different proposers score 61.3% against 56.7% for 6 samples from one model, so diversity adds 4.6 points. Samples from one model already add 8.9 over one proposer (47.8%). Tokens and cost are not matched. The claimed monotonic rise with proposer count fails for diverse proposers (58.8% with 2, 58.0% with 3). [paper:mixture-of-agents]
  - Quote: "Overall, using multiple different LLMs consistently yielded better results."
- Claim (unverified): Single-or-multi paper, setup: it compares published team frameworks with single agents on many tasks, mainly with Gemini-2.0-Flash, following earlier setups and without equalising compute. Recalculated team-minus-single gains go from 20.7, 16.0 and 8 points with ChatGPT to 3.0, 1.2 and 0.8 with Gemini. Its table misprints the first as 10.7%. [paper:why-not-both]
  - Quote: "| MetaGPT-HumanEval | 67.0% | 87.7% | 10.7% | 90.2% | 93.2% | 3.0%"
- Claim (unverified): The shrinkage is not only a ceiling effect (my calculation): the share of the single agent's errors that the team removes falls from about 63% to 31% (HumanEval), 33% to 6% (MBPP) and 35% to 13% (GSM8K). This still compares different model families and does not isolate capability. In a second table the GSM8K team is even 0.4 points below the single agent. [paper:why-not-both]
  - Quote: "| Debate | GSM8K | 94.0 | 93.6 | 94.8 |"
- Claim (unverified): Hard tasks: on AIME the debate team scores 38.3% against 25.0% for the single agent, but uses about 20 times the normalised tokens (81,159 versus 4,010). This shows that more agents plus more compute helped; it does not show that structure beats an equally funded single agent. [paper:why-not-both]
  - Quote: "| Debate | AIME | 25.0 | 38.3 | 38.3 | 4010.27 | 81158.69 | 64879.29"
- Claim (unverified): The single-then-team cascade is a useful deployment idea but not evidence that teams are better. It relies on judging whether the single agent's output is good enough, and the paper does not show that this needs no ground truth. Recalculated, it matches but does not beat the team on AIME, and its token saving against always using the team ranges from about 3% to 88%. [paper:why-not-both]
  - Quote: "The output is then evaluated for its quality (e.g., correctness)."
- Claim (unverified): Why they disagree (my synthesis): first, comparator and compute. The large positive results set teams against single models or untuned agents with fewer calls. The sceptical results tune the single agent or cap the budget. Within papers, voting, same-model sampling, a longer-thinking prompt or single-agent tuning each recover part, sometimes most, of a team's apparent gain. [paper:equal-inference-cost; paper:debate-improves; paper:mixture-of-agents; paper:equal-thinking-budget]
  - Quote: "Evolving the single executor preamble lifts held-out success"
- Claim (unverified): Why they disagree, second, model and task: the positive papers use a mix of different models, or older ChatGPT on reasoning and factuality tasks. The negative ones use one frozen 7B on agent environments, or matched budgets on multi-hop questions. These factors change together across papers, so their separate effects cannot be identified. Team design also differs: pipelines, debate, voting and layered aggregation are not one treatment. [paper:equal-inference-cost; paper:debate-improves; paper:mixture-of-agents; paper:equal-thinking-budget; paper:why-not-both]
  - Quote: "We did not find these conditions on ALFWorld/WebShop with one frozen 7B"
- Claim (unverified): When a team may really do better (my inference, as leads rather than established rules): (1) proposers are different models with complementary strengths; (2) the single agent's context is heavily corrupted; (3) the task is far from solved and extra compute is affordable, as with AIME; (4) some debate-style designs on some strong models, as with Gemini-2.5-Pro on MuSiQue. Each rests on limited or confounded evidence. [paper:mixture-of-agents; paper:equal-thinking-budget; paper:why-not-both]
  - Quote: "Debate is the most consistently strong MAS variant."
- Claim (unverified): Conclusions that survive, within the setups tested: more agents with more compute can raise scores; part of that gain is available without team interaction; a sequential or planner-critic pipeline is not a reliable improvement over a well-run single agent when budget is controlled; and teams usually cost more, so cost must be reported beside accuracy. [paper:equal-thinking-budget; paper:equal-inference-cost; paper:why-not-both; paper:debate-improves]
  - Quote: "SAS also consumes much less thinking token than any MAS variants while achieving the same or better results"
- Claim (unverified): Conclusions that do not survive as general claims: that teams are inherently better; that team structure never helps (19 of 40 cells and the diversity result cut against it); and that stronger models necessarily erase the advantage. The information-theoretic guarantee for single agents assumes ideal use of the full context, so it does not settle how real models behave under finite budgets (my reading). [paper:equal-thinking-budget; paper:mixture-of-agents; paper:why-not-both]
  - Quote: "Hence, the single-agent system (with full access to C) is information-theoretically guaranteed to perform at least as well as the multi-agent system operating on M=g(C)."
- Limitation: The source texts had figures and appendices removed. Confidence intervals, actual thinking-token use, error analyses and several figure values for the budget, debate and Mixture-of-Agents papers could not be checked.
- Limitation: Recalculations use rounded table values. The standard-error checks and the paired interval for ALFWorld are rough approximations of mine and assume things the papers do not state.
- Limitation: The counts of 35/1/4 and 19/40 are hand counts of point estimates, not significance tests.
- Limitation: No two papers share the same model, task, team design and budget rule, so the cross-paper explanation of the disagreement is inference and not a measured decomposition.
- Open question: Does any team design still win when actual total tokens (input and output) are matched at test time against a tuned single agent that also has self-consistency or voting?
- Open question: Do diverse-model teams beat the best single member given the same money, on tasks with objective answers?
- Open question: Does the advantage under degraded context hold for other models, team designs and naturally long or noisy contexts?
- Open question: How much of the shrinking gain with newer models comes from capability, ceiling effects or benchmark contamination?

### check-debate-improves (independent checker who did not write the answer)

- State: Accepted, attempts: 1
- Artifact: `9bb8661d49b6561003ef6a13fc7c29914b1d91fed0153bd5afa006aaed968f0b`
- Models: claude-sonnet-5-6
- Claim (unverified): "Bottom line (my inference): teams often beat a single agent": SUPPORTED for this paper. Debate beats a single ChatGPT agent with more generations, compute is not matched, and the text shown reports no significance test despite saying debate "significantly outperforms" (appendices were removed). [paper:debate-improves]
  - Quote: "our multiagent debate procedure is more computationally expensive, as it requires both multiple language generations, and an underlying debate procedure."
- Claim (unverified): "Debate paper, setup: 3 agents debating for two rounds": PARTLY. Agents, rounds, prompt, model and the unmatched compute are right (6 to 9 generations is a fair estimate, depending on whether the initial answers count as a round), but majority voting was run only on the three reasoning tasks, not on biographies, MMLU or chess move validity. [paper:debate-improves]
  - Quote: "The multiagent (majority) is not directly applicable in this setting as individual responses are not easily comparable"
- Claim (unverified): "Debate paper, figures (recalculated): debate minus single agent": SUPPORTED. I get the same differences (14.8, 8.0, 31.5, 7.8, 7.2, 15.9) and, if ± is a standard error (not stated), 8.0/√(4.2²+3.5²)≈1.46 for GSM8K and 7.2/√(4.8²+4.6²)≈1.08 for MMLU. The other four gaps come to about 2.4 to 4.1 on the same rough check. [paper:debate-improves]
  - Quote: "| Single Agent | 67.0 \pm 4.7 | 77.0 \pm 4.2 | 91.4 \pm 10.6"
- Claim (unverified): "Debate paper, baseline effect (recalculated): majority voting": SUPPORTED. Voting minus single is 2.0, 4.0 and 10.8, and debate minus voting is 12.8, 4.0 and 20.7. That voting lacked the second round's compute is a reasonable reading of its description, and this comparison exists only for the three reasoning tasks. [paper:debate-improves]
  - Quote: "| Multi-Agent (Majority) | 69.0 \pm 4.6 | 81.0 \pm 3.9 | 102.2 \pm 6.2"
- Claim (unverified): "Why they disagree (my synthesis): first, comparator and compute": SUPPORTED for this paper. Its comparators get fewer generations, and voting recovers about 14%, 50% and 34% of debate's gain on arithmetic, GSM8K and chess, so it shows "part" (at most half), not "most". [paper:debate-improves]
  - Quote: "Finally, we consider generating responses using multiple agents and performing majority voting"
- Claim (unverified): "Why they disagree, second, model and task": SUPPORTED for this paper. The main results use a ChatGPT-based model on reasoning and factuality tasks with a debate design; "older" is the answer's relative description, not something the paper states. [paper:debate-improves]
  - Quote: "We use chatGPT-based language model [21] in all our experiments except those in Figure 11 where we compare multiple language models."
- Claim (unverified): "Conclusions that survive, within the setups tested": SUPPORTED for the parts this paper bears on. More agents raised arithmetic scores, voting without interaction gained over a single agent on three tasks, and debate costs more; the paper does not test sequential or planner-critic pipelines. [paper:debate-improves]
  - Quote: "On arithmetic, performance monotonically increases with the increased number of agents."
- Claim (unverified): MISSED: the paper's own conditions for larger team gains are absent from "When a team may really do better". More agents and more rounds helped (rounds levelled off beyond four, shown for arithmetic), and longer, more stubborn prompts, summarisation and distinct personas (MMLU 71.1 to 74.2) also helped, though none of these was compute-matched. [paper:debate-improves]
  - Quote: "However, we found that additional debate rounds above four led to a similar final performance to 4 rounds of debate."
- Claim (unverified): MISSED: the answer omits the paper's direct mixed-model test, which bears on its condition (1). On 20 GSM8K problems Bard solved 11, ChatGPT 14 and their debate 17, which is 3 problems (15 points) above the better member, but the sample is very small and compute is again unmatched. [paper:debate-improves]
  - Quote: "with Bard solving 11 problems, chatGPT solving 14 problems, and joint multi-agent debate solving 17 problems."
- Limitation: I checked only against paper:debate-improves, with figures and appendices removed; the parts of the answer about the other four papers were not judged.
- Limitation: The standard-error ratios assume ± is a standard error and that the comparisons are unpaired; the text shown states neither.
- Open question: What do the ± values in Tables 1 and 2 denote, and how many problems were evaluated per task?
- Open question: Did majority voting use the same three initial answers as debate?

### check-mixture-of-agents (independent checker who did not write the answer)

- State: Accepted, attempts: 1
- Artifact: `0deb2d88958091a8ee496be357e1b3f2ac32e203a724d61d1d6086f79c5754aa`
- Models: claude-sonnet-5-6
- Claim (unverified): "Bottom line (my inference): teams often beat…": SUPPORTED for this paper. Its large gains are over single models that get fewer calls, and it reports means and standard deviations over three runs but no significance test. Its dollar-cost comparison with GPT-4o (see MISSED) is not a match of actual test-time compute. [paper:mixture-of-agents]
  - Quote: "We ran our experiments three times and reported the average scores along with the standard deviation."
- Claim (unverified): "Mixture-of-Agents, setup: several different models…": SUPPORTED. The default uses six open models in 3 layers and is evaluated on AlpacaEval 2.0, MT-Bench and FLASK, with GPT-4-based grading stated for the first two. The extra calls follow from the design, although the paper gives no exact call count. [paper:mixture-of-agents]
  - Quote: "We construct 3 MoA layers and use the same set of models in each MoA layer."
- Claim (unverified): "Mixture-of-Agents, metric dependence (recalculated): on length-controlled…": SUPPORTED. 65.1−51.3 = 13.8 and 65.1−57.5 = 7.6 are correct, and on raw win rate WizardLM (62.3%) exceeds the open-model MoA (59.8%) by 2.5 points. The reversal does not apply to the GPT-4o-aggregator variant (78.7% raw). [paper:mixture-of-agents]
  - Quote: "| WizardLM 8x22B† | 51.3% | 62.3%"
- Claim (unverified): "Mixture-of-Agents, MT-Bench: the open-model team…": SUPPORTED. 9.25−8.96 = 0.29, MoA is below GPT-4 Turbo (9.31), and only MoA w/ GPT-4o (9.40) tops the table. [paper:mixture-of-agents]
  - Quote: "| GPT-4 Turbo (04/09) | 9.31 | 9.35 | 9.28"
- Claim (unverified): "Mixture-of-Agents, closest to a matched test…": PARTLY. 4.6, 8.9 and the non-monotonic 58.8%/58.0% are correct, but Table 4 shows WizardLM as proposer at 63.8%, above the diverse mix's 61.3%. Reading Table 4's proposer column as single-proposer runs is my inference (Qwen's 56.7% matches Table 3), and if right, the 4.6-point diversity gain depends on which model is repeated. [paper:mixture-of-agents]
  - Quote: "| WizardLM 8x22B | 52.9% | 63.8%"
- Claim (unverified): "Why they disagree (my synthesis): first, comparator…": SUPPORTED for this paper. Recalculated, same-model sampling recovers 8.9 of the 13.5 points (66%) between one proposer (47.8%) and six diverse ones (61.3%). The one-proposer baseline is itself a 2-layer aggregation pipeline, not a plain single model. [paper:mixture-of-agents]
  - Quote: "| n=1 | 47.8% | 47.8%"
- Claim (unverified): "Why they disagree, second, model and task…": SUPPORTED for this paper. It is a positive result using a mix of different models with layered aggregation on open-ended response quality. [paper:mixture-of-agents]
  - Quote: "These findings validate our hypothesis that integrating diverse perspectives from various models can lead to superior performance compared to relying on a single model alone."
- Claim (unverified): "When a team may really do better (my inference…": PARTLY for lead (1). The paper reports that diverse proposers beat repeated samples of one model, but it does not measure whether their strengths are complementary in this comparison. Table 4's higher WizardLM-as-proposer score (63.8% vs 61.3%) also suggests that a strong repeated proposer can beat the mix, on my reading of that column. [paper:mixture-of-agents]
  - Quote: "Overall, using multiple different LLMs consistently yielded better results."
- Claim (unverified): "Conclusions that do not survive as general claims…": PARTLY for this paper. The diversity result compares two aggregation pipelines, so by itself it shows that model mix matters, not that team structure beats a single agent; 56.7% vs 47.8% or MoA vs its member models bears more directly on that. The information-theoretic point is not from this paper. [paper:mixture-of-agents]
  - Quote: "| n=6 | 61.3% | 56.7%"
- Claim (unverified): MISSED: The answer omits the paper's cost analysis, which says MoA-Lite matches GPT-4o's cost at higher quality (59.3% vs 57.5% LC) and beats GPT-4 Turbo by about 4% while being more than twice as cost-effective. This is the paper's main evidence against attributing all its gain to extra spend, though it rests on API dollar prices rather than matched compute, and MoA-Lite's MT-Bench score (9.18) does not exceed GPT-4o's (9.19). [paper:mixture-of-agents]
  - Quote: "However, if we want to strike a good balance between quality and cost, MoA-Lite can match GPT-4o’s cost while achieving higher level of quality."
- Claim (unverified): MISSED: The aggregator is a major condition on whether the team wins, with the same six proposers scoring from 41.5% to 61.3% in 2-layer MoA. With dbrx, LLaMA-3 or Mixtral aggregating (41.5%, 45.0%, 48.4%), the team falls below WizardLM alone (51.3%). [paper:mixture-of-agents]
  - Quote: "| dbrx-instruct | 41.5% | 55.1%"
- Limitation: Only this paper was available, so parts of claims about other papers were not checked.
- Limitation: Figures and appendices were removed from the source, so the cost and tflops plots, FLASK scores and LLM-ranker curves could not be verified.
- Limitation: The answer's claim on conclusions that survive does not cite this paper and was not assessed.
- Open question: Does Table 4's 'As proposer' column use six samples from that one model? The text shown does not say, and the verdicts on the diversity claims partly depend on it.
- Open question: How many model calls and tokens do MoA and MoA-Lite actually use per instance?

### check-why-not-both (independent checker who did not write the answer)

- State: Accepted, attempts: 1
- Artifact: `a0bc4a7086948060611a8db82e61b44407c908574c3a3d37f2ceee144b850cbb`
- Models: claude-sonnet-5-6
- Claim (unverified): "Bottom line (my inference): teams often beat…": SUPPORTED for this paper. Its comparisons do not equalise compute (teams use far more tokens), and the supplied text reports no significance test, so it does not show a team advantage under matched conditions. [paper:why-not-both]
  - Quote: "MAS consumes significantly more tokens, incurring efficiency challenges in deployments."
- Claim (unverified): "Single-or-multi paper, setup…": SUPPORTED. Recalculated gains are 20.7, 16.0 and 8.0 points with ChatGPT and 3.0, 1.2 and 0.8 with Gemini, and 87.7 − 67.0 is 20.7, not the printed 10.7%. The GSM8K row also prints 9% for an 8-point gap, which the answer does not mention. [paper:why-not-both]
  - Quote: "| MathDebate-GSM8K | 77% | 85% | 9% | 93.8% | 94.6% | 0.8%"
- Claim (unverified): "The shrinkage is not only a ceiling effect…": PARTLY. The net error reductions recalculate correctly (62.7→30.6%, 33.5→5.9%, 34.8→12.9%), as does the 0.4-point GSM8K deficit (93.6 − 94.0). Relative error reduction does not by itself rule out ceiling effects, since the few remaining errors may be unusually hard or faulty items, and the paper does not test this. [paper:why-not-both]
  - Quote: "| MetaGPT-HumanEval | 67.0% | 87.7% | 10.7% | 90.2% | 93.2% | 3.0%"
- Claim (unverified): "Hard tasks: on AIME…": SUPPORTED. The table gives 38.3% against 25.0%, and 81,158.69 / 4,010.27 = 20.2 times the normalised tokens. Nothing in this comparison gives the single agent equal compute. [paper:why-not-both]
  - Quote: "| Debate | AIME | 25.0 | 38.3 | 38.3 | 4010.27 | 81158.69 | 64879.29"
- Claim (unverified): "The single-then-team cascade…": SUPPORTED. The paper assumes outputs can be verified and gives correctness as the example, without showing a verifier that works without ground truth. The cascade ties the team on AIME (38.3), and recalculated token savings against the team run from 3.1% (B.C.B-H) to 88.0% (GSM8K). [paper:why-not-both]
  - Quote: "The output is then evaluated for its quality (e.g., correctness). If the result from SAS is satisfactory, it is returned directly; otherwise, the request is escalated to MAS."
- Claim (unverified): "Why they disagree, second, model and task…": PARTLY. This paper fits neither group as described: its own sceptical results come from newer models (Gemini-2.0-Flash by default) on code, math and other tasks, not from a frozen 7B or matched budgets. The point that model, task and design change together across papers is consistent with it. [paper:why-not-both]
  - Quote: "We use Gemini-2.0-flash as the default model and follow the generation configuration settings established in prior advances for each MAS application."
- Claim (unverified): "When a team may really do better…": PARTLY. AIME does show a gain with far more compute, but "far from solved" is not enough: on B.C.B-H (single agent 22.3%) the team adds only 0.7 points at about 5.2 times the tokens. On B.C.B (47.4%) the team is worse, so the answer should state these counterexamples. [paper:why-not-both]
  - Quote: "| SelfCol. | B.C.B-H | 22.3 | 23.0 | 32.4 | 603.50 | 3144.00 | 3046.47"
- Claim (unverified): "Conclusions that survive…": SUPPORTED for the parts this paper bears on, namely that teams with more compute can score higher (AIME) and that teams cost more. It does not test team gains without interaction or pipelines under a controlled budget. [paper:why-not-both]
  - Quote: "MAS incurs substantially higher costs due to complex interactions among agents."
- Claim (unverified): "Conclusions that do not survive…": SUPPORTED for this paper. The team scores below the single agent on some datasets, and AIME shows that a newer model does not necessarily erase the team's advantage, though compute there is unmatched. [paper:why-not-both]
  - Quote: "There are exceptions like AIME, which is considered the most difficult math dataset. As such, MAS is able to consistently outperform SAS on this dataset"
- Claim (unverified): MISSED: In the paper's seven-dataset table the single agent beats the team on three: GSM8K (+0.4), DS1000 (+0.6) and B.C.B (+1.4), recalculated. Team gains are 13.3 (AIME), 3.1 (HumanEval), 1.2 (MBPP) and 0.7 (B.C.B-H), so with newer models a large gain appears only on AIME; the answer reports only the GSM8K reversal. [paper:why-not-both]
  - Quote: "| SelfCol. | B.C.B | 47.4 | 46.0 | 54.9 | 517.10 | 1844.00 | 1487.63"
- Claim (unverified): MISSED: The paper directly addresses when teams lose, naming a bottleneck agent that caps performance, downstream agents overwhelmed by upstream input, and information lost along agent chains, and it reports about 80% of examples as ties. The answer omits these mechanisms; the paper supports them with figures and manual case studies (partly absent from the supplied text), not controlled tests. [paper:why-not-both]
  - Quote: "However, the influx of information from upstream agents can overwhelm the receiving agent, leading to overthinking on edge cases and ultimately producing incorrect results."
- Limitation: Checked only against paper:why-not-both; parts of the answer's claims that rest on the other four papers were not judged.
- Limitation: The supplied text has figures and appendices removed, so significance tests, configurations, the win/tie breakdown and the case studies may be reported there and could not be checked.
- Limitation: The paper does not define 'normalised tokens', and its token table implies a different AIME cost ratio (about 29 times, summing prefill and decode) from the 20 times in the cascade table.
- Limitation: The paper's headline figures vary: cost savings are 'up to 20%' in the abstract and 'up to 88.1%' elsewhere, and its model lists differ between sections.
- Open question: How is the single agent's output judged in the cascade, and would the accuracy gains hold without access to correct answers?
- Open question: Would the AIME gain remain if the single agent received the same token budget, for example through repeated sampling and voting?

### check-equal-thinking-budget (independent checker who did not write the answer)

- State: Accepted, attempts: 1
- Artifact: `5f60129698be751b59e97771fde66a5b2ea21e9760398ef9fa955c7aa2ed5ae9`
- Models: claude-sonnet-5-6
- Claim (unverified): "Bottom line (my inference): teams often beat…": SUPPORTED for this paper. It finds no general team advantage at matched requested thinking budgets and uses bootstrap intervals; the match is nominal, not measured total compute. [paper:equal-thinking-budget]
  - Quote: "We find that SAS consistently match or outperform MAS on multi-hop reasoning tasks when reasoning tokens are held constant."
- Claim (unverified): "Equal-thinking-budget paper, setup: a single agent…": SUPPORTED. The budgets (100 to 10,000), two datasets, four models, five team designs and exclusion of prompts and final answers all match; the paper also runs a second single-agent variant, SAS-L. [paper:equal-thinking-budget]
  - Quote: "which we define as the total number of tokens used for intermediate reasoning, excluding prompts and final answers."
- Claim (unverified): "Equal-thinking-budget figures, sequential team (my count)…": SUPPORTED. My recount of the 40 cells from 500 tokens up also gives 35 single-agent wins, 1 tie and 4 losses. The Average rows give leads of 0.014, 0.039, 0.032, 0.041 and 0.039. [paper:equal-thinking-budget]
  - Quote: "| Average | – | 0.418 | 0.397 | 0.379 | 0.369 | 0.381 | 0.388 | 0.333 |"
- Claim (unverified): "Equal-thinking-budget figures, all teams (my count)…": SUPPORTED as point estimates. My recount gives 19 of 40 cells, and Debate beats plain SAS on Gemini-2.5-Pro MuSiQue at all five budgets. Against SAS-L, though, Debate is behind at 2000 tokens (0.448 vs 0.449). [paper:equal-thinking-budget]
  - Quote: "| MuSiQue | G2.5-P | 0.413 | 0.414 | 0.400 | 0.397 | 0.430 | 0.444 | 0.325 | 0.412 | 0.449 | 0.414 | 0.381 | 0.409 | 0.448 | 0.372 |"
- Claim (unverified): "Baseline and budget-control effects there (recalculated)…": PARTLY. The gaps are right (0.370−0.290=0.080 and 0.370−0.337=0.033), but they come from the 100-token budget, which the authors say yields no useful reasoning. At 500 tokens and above, SAS-L's average is below plain SAS at every budget, so the example does not show a general baseline effect. [paper:equal-thinking-budget]
  - Quote: "except the lowest one (100 tokens), in which case the model does not produce a useful reasoning trace at all (for either approach)."
- Claim (unverified): "Degraded context: with Qwen3-30B on MuSiQue…": SUPPORTED. The text reports Sequential ahead at heavy masking and substitution, and SAS ahead with distractors and at heaviest deletion. It is one model, dataset, budget and team design, and the values are only in a removed figure. [paper:equal-thinking-budget]
  - Quote: "Deletion produces a weaker version of the same trend. SAS remains stronger at mild degradation, the systems overlap at moderate degradation, and SAS regains a small edge at the heaviest deletion level."
- Claim (unverified): "Why they disagree (my synthesis): first…": PARTLY. This paper does cap the budget, but its longer-thinking prompt recovers team gains mainly on Gemini or at the degenerate 100-token budget. It is not a generally stronger comparator. [paper:equal-thinking-budget]
  - Quote: "In conclusion, SAS-L is mainly a Gemini effect: it helps when the Gemini models’ thinking channel appears underutilized, but it does not produce the same consistent benefit for the open-source runs."
- Claim (unverified): "Why they disagree, second, model and task…": SUPPORTED for this paper. It is a negative result under matched requested budgets on multi-hop questions, across three model families. [paper:equal-thinking-budget]
  - Quote: "Our results across two datasets (FRAMES, MuSiQue), three model families (Qwen3, DeepSeek, Gemini), and five different MAS architectures"
- Claim (unverified): "When a team may really do better (my inference…)": PARTLY. The degraded-context lead holds only for heavy masking or substitution with Sequential on Qwen3. The Debate/Gemini-2.5-Pro lead is a point-estimate edge, and the authors report SAS as best or statistically indistinguishable from best above 100 tokens. [paper:equal-thinking-budget]
  - Quote: "SAS is the best-performing system or statistically indistinguishable from the best for all budgets except the lowest one (100 tokens)"
- Claim (unverified): "Conclusions that survive, within the setups tested…": SUPPORTED for this paper's part: Sequential is not a reliable improvement under matched budgets, and teams use more thinking tokens. The pipeline conclusion needs the paper's exception for sufficiently degraded context, which the answer reports elsewhere. [paper:equal-thinking-budget]
  - Quote: "consistently show that SAS matches or outperforms MAS when computation is normalized, unless context utilization is degraded to a certain point."
- Claim (unverified): "Conclusions that do not survive as general claims…": PARTLY. The reading of the information-theoretic argument is right, and the degradation results count against "never helps". The 19 of 40 cells are weak counter-evidence: they are best-of-five point estimates, and the authors find no significant team win over SAS above 100 tokens. [paper:equal-thinking-budget]
  - Quote: "Across model families and datasets, SAS is the best-performing system or statistically indistinguishable from the best for all budgets except the lowest one"
- Claim (unverified): MISSED: the answer never states the paper's main statistical finding, that above 100 tokens the plain single agent is best or statistically indistinguishable from the best. Without it, the 19-of-40 count and the Debate cells look like stronger support for teams than the authors' bootstrap comparison allows. The interval values are in a removed appendix, so I could not verify them. [paper:equal-thinking-budget]
  - Quote: "Bold indicates the highest-accuracy systems and every other system whose 95% bootstrap confidence interval overlaps with that highest system’s confidence interval"
- Claim (unverified): MISSED: the answer omits the sweep across Gemini versions on MuSiQue with unlimited thinking tokens, which bears directly on the model factor. Stronger models improved both designs, but Sequential never became systematically better; this covers only Sequential, and the values are in a removed figure. [paper:equal-thinking-budget]
  - Quote: "stronger models improve both architectures, but they do not create a regime in which Sequential becomes systematically superior."
- Limitation: I checked only against paper:equal-thinking-budget; parts of claims that concern the other four papers were not judged.
- Limitation: Figures, appendices and the bold formatting of Table 1 are missing, so confidence intervals, actual thinking-token use, degradation values and the Gemini sweep values could not be verified.
- Limitation: Counts and differences are recalculated from rounded table values and are not significance tests.
- Open question: Do any of the team-over-single cells have non-overlapping bootstrap intervals in the paper's Appendix F?

### check-equal-inference-cost (independent checker who did not write the answer)

- State: Accepted, attempts: 1
- Artifact: `c2f5c3ad004b42bffdf0fa7cbfa665c421d5d0bae17e7257ae7d6d3baa582e9a`
- Models: claude-sonnet-5-6
- Claim (unverified): "Bottom line (my inference): teams often beat a single agent…" SUPPORTED (this paper only): the team beats the untuned agent (+0.112, p=0.018) but not the tuned one (+0.015, p=0.80), despite using more test-time calls. So the paper shows no advantage of structure that meets the claim's conditions. [paper:equal-inference-cost]
  - Quote: "But the comparison that isolates the structure is team versus single, and there the margin is"
- Claim (unverified): "Equal-inference-cost paper, setup: a Planner-Executor-Critic team…" SUPPORTED: one frozen Qwen2.5-7B serves all arms, search is capped in calls, and test-time calls are 32.2 against 18.0. Recalculated, 32.2/18.0 = 1.79, so deployment compute was not equal. [paper:equal-inference-cost]
  - Quote: "The headline is held-out success at iso-search-calls; the evaluation-calls-per-task multiplier sits in the same table"
- Claim (unverified): "Equal-inference-cost paper, ALFWorld (134 tasks)…" SUPPORTED: the three means, 9–7 and p=0.80 match, and recalculation gives 0.097/0.112 = 87% and exact McNemar p=0.80. My paired normal-approximation 95% interval for +0.015 is about -0.044 to +0.073, agreeing with the answer. [paper:equal-inference-cost]
  - Quote: "is not statistically separable from a single evolved agent"
- Claim (unverified): "Equal-inference-cost paper, WebShop (80 sessions)…" SUPPORTED: scores are 0.242, 0.245 and 0.185, and 0.185 − 0.245 = -0.060 with p=0.12. The paper says the team costs more calls but gives no WebShop cost figure. [paper:equal-inference-cost]
  - Quote: "The direction is the same as ALFWorld: the added structure does not pay, and on the dense benchmark it mildly hurts."
- Claim (unverified): "Problems in that paper (my check)…" SUPPORTED: on 17 two-object tasks 0.471 versus 0.353 is 8 versus 6, and on 24 pick-and-place tasks 0.917 versus 1.000 is 22 versus 24. The first contradicts the paper's "no more than a single task" sentence; 0.739 matches neither 0.769 nor 0.754, and the env-rollouts per-role cells were not completed. [paper:equal-inference-cost]
  - Quote: "| two-obj & place | 17 | 0.471 | 0.353 |"
- Claim (unverified): "Why they disagree (my synthesis): first, comparator and compute…" SUPPORTED (this paper's part): it tunes the single agent and caps search calls. Tuning alone gains 0.097 of the team's 0.112 over the untuned agent. [paper:equal-inference-cost]
  - Quote: "Evolving the single executor preamble lifts held-out success from Stock’s 0.657 to 0.754"
- Claim (unverified): "Why they disagree, second, model and task…" SUPPORTED (this paper's part): it uses one frozen 7B, two agent environments and a fixed pipeline. The authors themselves name scale, budget and heterogeneity as untested conditions that could change the result. [paper:equal-inference-cost]
  - Quote: "We did not find these conditions on ALFWorld/WebShop with one frozen 7B"
- Claim (unverified): "Conclusions that survive, within the setups tested…" SUPPORTED (this paper's part): the planner-critic team is not separably better than the tuned single agent and costs 1.79× the evaluation calls. This is a failure to detect a gain with one 7B and one topology, not proof that there is none. [paper:equal-inference-cost]
  - Quote: "adding a planner and a critic to an evolved executor buys cost, not a separable benefit."
- Claim (unverified): MISSED: the paper's claim that all value lies in the executor is weak, and the answer does not flag it. The critic-only arm gains as much as the tuned single agent (+0.097, p=0.037), while the executor-only leave-one-in arm gains +0.075 (not significant). That arm also scores 0.731 against 0.754 for the other executor-only evolution, a gap larger than the +0.015 team margin. [paper:equal-inference-cost]
  - Quote: "(LOI:crit reaches significance versus Stock because the critic arm still benefits from the shared executor default; it does not beat the single executor.)"
- Claim (unverified): MISSED: the evolved team's planner and critic prompts ended empty, which the authors partly attribute to each role getting only B/N of the search budget. So the result does not test a team with successfully optimised steering roles, and it limits how far "planner-critic pipelines do not help" can be carried. [paper:equal-inference-cost]
  - Quote: "the Planner and Critic prompts froze empty across every clean run"
- Limitation: Checked only against paper:equal-inference-cost, whose figures and appendices were removed. Parts of claims that rest on the other four papers were not judged.
- Limitation: The ALFWorld interval is a normal approximation from the discordant counts (9 and 7), not the paper's bootstrap.
- Open question: The setup gives a budget of "a rollout pool of 120 per role" while the method says arms are capped in calls, and search calls are reported only as "B". Were search calls actually equal across arms?
