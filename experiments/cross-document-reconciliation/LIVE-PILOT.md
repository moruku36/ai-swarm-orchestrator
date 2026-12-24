# Live difficulty pilot — 2026-12-24

**Result: 60/60 planted discrepancies recovered with exact required evidence, zero false or duplicate reports, in six single-worker calls. Both difficulty gates failed because of a ceiling effect. No held-out or parallel-team comparison was run.**

## Question and preregistered decision

Following the [offline scorer calibration](CALIBRATION.md), look for cross-document tasks on which one model finds only 5–8 of 10 errors (median across three calibration cases). Only then compare a whole-corpus reader with self-review, a sequential partition–summary–synthesis procedure, and an otherwise identical parallel partition procedure on new held-out cases with the same call/cost envelopes. This prevents spending on a comparison whose outcome is capped by the test. The previous [hard-task study](../hard-tasks/RESULTS.md) also encountered a ceiling.

Setup: Windows, Claude Code CLI 2.1.358, verified returned model `claude-sonnet-5-6` on all requests, medium effort, fresh sessions, custom text-only system prompt, no tools, no fallback, strict empty MCP configuration, no external data beyond the generated synthetic prompts. Three rule-based cross-source cases, followed by three newly generated multi-level dependency-graph cases after the first gate failed. For each phase the seeds, rules, answer keys and stopping condition were fixed before contacting the model. The owner approved up to 30 calls and an estimated $5 envelope; reserve $0.50 headroom and stop before new allocations reach $4.50, with a $0.24 CLI estimate per call. This is not a guaranteed billing limit.

## Measured results

| Calibration case | Input bytes | Exact findings | Required evidence | FP | FN | Elapsed s | CLI estimated USD |
|---|---:|---:|---:|---:|---:|---:|---:|
| Inventory, 72 entities | 22,707 | 10/10 | 10/10 | 0 | 0 | 16.279 | 0.076696 |
| SLA, 72 entities | 27,165 | 10/10 | 10/10 | 0 | 0 | 21.225 | 0.094378 |
| Invoice, 72 entities | 17,472 | 10/10 | 10/10 | 0 | 0 | 22.580 | 0.078414 |
| DAG 4 × 16 jobs | 12,697 | 10/10 | 10/10 | 0 | 0 | 23.896 | 0.076262 |
| DAG 4 × 17 jobs | 13,863 | 10/10 | 10/10 | 0 | 0 | 24.048 | 0.080200 |
| DAG 4 × 18 jobs | 14,447 | 10/10 | 10/10 | 0 | 0 | 25.685 | 0.086388 |
| **Total** | | **60/60** | **60/60** | **0** | **0** | **133.713** | **0.492338** |

Elapsed total sums call durations, not end-to-end session time. CLI reported 12 uncached input tokens, 64,991 cache-creation input tokens, zero cache-read tokens, and 23,235 output tokens. These are CLI usage estimates, not a provider invoice. Six of the approved 30 calls were made. All six returned success, valid JSON, exact model and reported cost; no retries, fallback or tools. The first phase cost $0.249488; the second $0.242850.

## Evidence and reproducibility

The [calibration-only generator and scorer](calibration-fixtures.py) reproduces the exact six scenario prompts (byte counts and SHA-256), using only Python's standard library. Run `python calibration-fixtures.py` to confirm source identities and validate generator/scorer controls without any model calls. The published calibration-only script was independently executed and reproduced all six prompt digests byte-for-byte. It intentionally excludes the planned held-out seeds/keys and does not execute inference.

| Case | SHA-256 of actual user prompt |
|---|---|
| Inventory | `1e254e48a48ea32be8f856de7ae53860801d94f7d40c890ac60844ae42d0a855` |
| SLA | `74e075cc87b1ff80360d2586471b4a515d1f420855eeb9d84239d742533dba51` |
| Invoice | `9e9735645fc186e52e888ea79267150dce8db97bec4e19bcb365d21e5d972873` |
| DAG 1 | `7ef2cbba9f714071edf16bb8bb03e759f2f5da7ab030615816d974ecacf328fb` |
| DAG 2 | `35248578359f979b45f1e53079be7ca4809740c04ac08c23090812a1366de56d` |
| DAG 3 | `185257999c303a481f4ecdcd6c1ee2bc02973631ed6954979ac240c5b5e508be` |

For the first three cases, numeric truth is computed independently on shuffled records: signed stock adjustments, tier/region SLA plus eligible extensions, and graduated invoice rates with discounts. The DAG family uses independent topological generation and memoized recursion to check true finish dates; only approved predecessor links and lags contribute. Reported predecessor finish dates are never accepted as ground truth. Plant ten discrepancies at deeper nodes. Structured grading requires matching IDs, both integer values and required record references; rejects duplicate/false findings and counts omissions. Perfect, partial, duplicate and missing-evidence controls passed before inference. This validates structured reconciliation, not all natural-language entailment or independent expert judgment.

## Interpretation and next step

Both independent calibration phases had a median semantic score of 10/10, not the preregistered 5–8. The gate stopped both phases, so the proposed A/B/C comparison produced **zero observations**. Do not treat this as proof that a single model outperforms a team; the study shows that straightforward but multi-source numeric reconciliation, even with synthetic DAGs and distractors, could not discriminate the arrangements. No paired effect sizes or confidence intervals are meaningful here.

Instead of repeatedly enlarging synthetic arithmetic problems, change task families to ambiguous real-world cross-document reasoning with fixed evidence and independent human/ground-truth assessment (e.g., contradictory versions of policy/specification and incident investigation, with clean distractors and a correct uncertainty outcome). Preregister that corpus and rubric separately, retain real tool/permission constraints, and only compare when the solo calibration has genuine headroom. Distinct cases, not repeated calls to one fixture, are the unit of comparison. No new paid runs are planned under this pilot.

## 日本語の要約

単独のSonnet 5.6による難易度確認を2段階、計6ケースで実施した。在庫・SLA・請求の数値照合に加え、64〜72ジョブの依存グラフを再帰的に解く課題でも、**全60件を正しく検出し、必須証跡60/60、誤検出・重複ゼロ**だった。CLI推定額は合計0.492338ドル。単独の中央値が5〜8/10の場合だけ本比較する事前ルールにより、両段階とも打ち切った。単独・逐次分割・並列チームの比較は未実施であり、チームの効果を測定したとは言えない。次は算術的な合成課題ではなく、根拠の解釈や不確実性を伴う複数資料の照合に切り替えるのが妥当。
