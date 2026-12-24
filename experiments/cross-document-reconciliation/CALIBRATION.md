# Cross-document reconciliation — calibration (2026-12-24)

**Status: deterministic scorer calibration completed; live model comparison not run.** No external inference calls, no inference charges, and no claim of a swarm quality advantage.

## Why this experiment

The existing [short error-finding](../error-finding/RESULTS.md), [paper analysis](../magentic-one/RESULTS.md), [hard-task](../hard-tasks/RESULTS.md) and [handover](../handover-trial/RESULTS.md) studies motivate comparing organization rather than just adding workers. Ceiling effects, evidence-format failures and unequal realized spend make the previous results insufficient to demonstrate a swarm quality benefit.

## Executed offline calibration

Three fictional datasets (inventory, course credits, meter usage) each have 36 opening records, 108 dated adjustment records and 36 closing records. Each has exactly 10 planted discrepancies. Old and unapproved adjustments are distractors. The generator's planted key and independently implemented reconciliation algorithm agree. These three cases are **structurally identical**, not evidence of generalization across three different reasoning domains.

| Control | Each case | Across 3 cases |
|---|---|---|
| Exact arithmetic and cross-source references | 10 TP, 0 FP, 0 FN | 30/30 discrepancies |
| Omitted findings | 6 TP, 4 FN | 18 TP, 12 FN |
| Plausible false finding | 10 TP, 1 FP | 3 false findings detected |
| Wrong expected value | 9 TP, 1 FP, 1 FN | 3 rejected |
| Evidence from another entity | 9 TP, 1 FP, 1 FN | 3 rejected |
| Duplicate finding | 10 TP, 1 FP | 3 duplicates detected |
| Empty answer | 0 TP, 10 FN | 30 missed |
| Reverse all source row orders | 10/10 retained | 3/3 pass |
| Clean counterfactual | 0 mismatches | 3/3 pass |

**27/27 assertions passed, 0 external inference calls, $0 incremental inference cost.** Exact references and values are checked, instead of counting keywords alone. A wrong or unsupported attempted finding counts as a false positive and leaves the target as a false negative. Duplicate claims count as false positives; empty precision is undefined. This deliberately narrow calibration does not test free-form entailment, model accuracy, latency, or performance under resource constraints. The examples and key below are public calibration fixtures, **never use them as held-out test cases**.

## Next live experiment (proposal, not executed)

- Independently authored, genuinely distinct fictional cross-document cases: reconcile 2–3 frozen sources, with changes in applicability, ambiguous/clean records and competing evidence. Use separate calibration cases for difficulty; keep held-out keys out of worker inputs. Aim for solo median 5–8/10 on calibration; if above 8, stop and redesign before collecting comparisons.
- A: one worker reads the whole corpus, with extra whole-corpus review calls. B: a single worker follows partition → summary → synthesis sequentially. C: independent partition readers work concurrently and a synthesis worker uses their results. B/C must share identical partitions and synthesis instructions. Use the same model/version, total call/token/cost/time limits, and source availability. A must fit the context; overflow only measures feasibility. Record cold/warm conditions and call failures. Rotate arm order. Compare actual spend as well as identical caps; no unapproved spend.
- Score by structured discrepancy ID, expected/actual values, cross-source evidence, false claims and unsupported claims; independently grade blinded free-form answers and uncertainty. Record evidence-gate corrections and failures separately. Measure latency end-to-end, coverage, cost/true positive and paired differences by distinct case. Do not infer significance from repeated runs of one case.
- Current `src/experiment.rs` case loader replaces a manifest's sources with one snapshot; implement/test multi-source case fixtures and a genuinely sequential vs parallel execution policy before using that runner. A keyword rubric alone is not adequate. Keep the live check behind its own manifest scope/budget approval. No changes to lounge request status are needed.
- Proposed first step: three solo calibration runs on new inputs; only if non-ceiling, freeze at least three independent held-out cases for an exploratory paired comparison. This sample is not a definitive effect estimate.

## 日本語

複数資料にまたがる矛盾検出の採点器を先に検証した。架空の3ケースに各10件の矛盾を埋め込み、全27検査が合格。正解の漏れ、誤検出、数値の誤り、別対象の証跡、重複、空回答、順序だけの変化、矛盾のない対照ケースを確認した。実モデルは呼び出していないため単体・チームの性能差は未測定。今後は単体全体読み＋見直し、単体逐次分割、並列分担の3条件を同一モデル・同一上限で比較し、実費・精度・時間も記録する。公開済みの校正データは本試験に流用しない。

## Reproduce (Node.js, no dependencies or network)

Save the following as `calibration.js`, run `node calibration.js`. The test program throws on a failed assertion and prints the measured control counts.

```js
// Synthetic calibration only; no LLM calls or real source data.
// Three fictional domains with identical rule structure. Each case contains
// 36 entities, 10 planted discrepancies, valid changes and non-actionable rows.
const cases=[
 {name:"inventory",seed:11431,kind:"count",unit:"units",baseline:30},
 {name:"course",seed:58163,kind:"credits",unit:"credits",baseline:6},
 {name:"meter",seed:80327,kind:"usage",unit:"kWh",baseline:120}
];
function rng(seed){return ()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}}
function shuffle(xs,r){for(let i=xs.length-1;i>0;i--){const j=Math.floor(r()*(i+1));[xs[i],xs[j]]=[xs[j],xs[i]]}return xs}
function fixture(c){
 const r=rng(c.seed),key=[],base=[],events=[],observed=[];
 const bad=new Set(shuffle(Array.from({length:36},(_,i)=>i),r).slice(0,10));
 for(let i=0;i<36;i++){
  const id=c.name+"-"+String(101+i),start=c.baseline+Math.floor(r()*20),delta=Math.floor(r()*8)-4;
  const expired=Math.floor(r()*11)+1;
  base.push({id,start,ref:"B-"+id});
  events.push({id,at:12,approved:true,delta,ref:"E-"+id+"-valid"},{id,at:8,approved:true,delta:expired,ref:"E-"+id+"-old"},{id,at:14,approved:false,delta:9,ref:"E-"+id+"-draft"});
  // Rule: approved adjustments after the opening day (10) and <= close (15).
  const expected=start+delta,actual=expected+(bad.has(i)?(i%2?3:-2):0);
  observed.push({id,actual,at:15,ref:"O-"+id});
  if(bad.has(i))key.push({id,expected,actual,evidence:["B-"+id,"E-"+id+"-valid","O-"+id]});
 }
 return {name:c.name,rule:"Opening day 10, close day 15. Add only approved adjustments with 10 < day <= 15. Compare closing value to expected.",base:shuffle(base,r),events:shuffle(events,r),observed:shuffle(observed,r),key};
}
function reconcile(f){
 // Algorithmic oracle independent of planted key and order of rows.
 const b=new Map(f.base.map(x=>[x.id,x])),sum=new Map(),refs=new Map();
 for(const e of f.events)if(e.approved&&e.at>10&&e.at<=15){sum.set(e.id,(sum.get(e.id)||0)+e.delta);refs.set(e.id,[...(refs.get(e.id)||[]),e.ref])}
 return f.observed.flatMap(o=>{const a=b.get(o.id),expected=a.start+(sum.get(o.id)||0);
 return expected!==o.actual?[{id:o.id,expected,actual:o.actual,evidence:[a.ref,...(refs.get(o.id)||[]),o.ref]}]:[]});
}
function grade(key,answer){
 const k=new Map(key.map(x=>[x.id,x])),seen=new Set(),out={tp:0,fp:0,duplicate:0,badEvidence:0,wrongValue:0};
 for(const a of answer){const e=k.get(a.id);if(seen.has(a.id)){out.duplicate++;out.fp++;continue}seen.add(a.id);
 if(!e){out.fp++;continue}
 if(e.actual!==a.actual||e.expected!==a.expected){out.wrongValue++;out.fp++;continue}
 const actual=new Set(a.evidence);if(actual.size!==e.evidence.length||!e.evidence.every(x=>actual.has(x))){out.badEvidence++;out.fp++;continue}
 out.tp++;
 }
 out.fn=key.length-out.tp;
 out.precision=out.tp+out.fp?out.tp/(out.tp+out.fp):null;
 out.recall=key.length?out.tp/key.length:null;
 return out;
}
function assert(cond,label){if(!cond)throw Error(label)}
const results=[];
for(const c of cases){
 const f=fixture(c),oracle=reconcile(f),k=f.key;
 // Oracle output must match generator's separately recorded planted truth.
 const p=grade(k,oracle);assert(p.tp===10&&p.fp===0&&p.fn===0,c.name+" oracle");
 const partial=grade(k,oracle.slice(0,6));assert(partial.tp===6&&partial.fn===4&&partial.fp===0,"partial");
 const clean=f.observed.find(x=>!k.some(y=>y.id===x.id));
 const noise=grade(k,[...oracle,{id:clean.id,expected:clean.actual-1,actual:clean.actual,evidence:[clean.ref]}]);assert(noise.tp===10&&noise.fp===1,"false positive");
 const wrong=grade(k,[{...oracle[0],expected:oracle[0].expected+1},...oracle.slice(1)]);assert(wrong.tp===9&&wrong.fp===1&&wrong.wrongValue===1,"wrong amount");
 const wrongRefs=grade(k,[{...oracle[0],evidence:[...oracle[1].evidence]},...oracle.slice(1)]);assert(wrongRefs.tp===9&&wrongRefs.fp===1&&wrongRefs.badEvidence===1,"cross entity evidence");
 const dup=grade(k,[...oracle,oracle[0]]);assert(dup.tp===10&&dup.fp===1&&dup.duplicate===1,"duplicate");
 const empty=grade(k,[]);assert(empty.tp===0&&empty.fn===10&&empty.precision===null,"empty");
 const reverse=reconcile({...f,base:[...f.base].reverse(),events:[...f.events].reverse(),observed:[...f.observed].reverse()});assert(grade(k,reverse).tp===10,"reordering");
 const cleanFixture={...f,observed:f.observed.map(o=>{const hit=k.find(x=>x.id===o.id);return hit?{...o,actual:hit.expected}:o})};assert(reconcile(cleanFixture).length===0,"clean case");
 results.push({case:c.name,records:[f.base.length,f.events.length,f.observed.length],planted:k.length,oracle:p,partial,noise,wrong,wrongRefs,dup,empty,reorder:"pass",clean:"pass"});
}
console.log(JSON.stringify({mode:"deterministic calibration; NOT LLM performance",cases:results,assertions:27,external_calls:0,paid_usd:0},null,2))
```
