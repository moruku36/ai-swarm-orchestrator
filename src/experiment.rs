//! Compares ways of organising the same work, for example one worker against a
//! team. Arms must match in everything except their tasks, the total spend is
//! capped, and answers are scored against a rubric fixed before any run. With
//! `cases`, every arm repeats the same work on several documents.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::ledger::Ledger;
use crate::manifest::{Manifest, MicroUsd, Mode, SourceSnapshot, Usage, valid_id};
use crate::report::{clean, clean_cell};
use crate::state::RunStatus;
use crate::verifier::{WorkerOutput, normalize};
use crate::{Error, Result, sha256_hex};

const SCHEMA_VERSION: &str = "experiment-1";
const MAX_REPETITIONS: u32 = 5;
const MAX_PAID: MicroUsd = MicroUsd(10_000_000);
const MAX_CALLS: u64 = 60;
/// A repeated failure is more likely a shared cause, such as a usage limit,
/// than a property of the arm. Stop instead of spending on it.
pub const MAX_CONSECUTIVE_FAILURES: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub schema_version: String,
    pub experiment_id: String,
    pub question: String,
    pub arms: Vec<ArmSpec>,
    pub repetitions: u32,
    /// Cap over all runs together.
    pub budget: ExperimentBudget,
    /// Rubric file, relative to this one. Absent if `cases` is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rubric: Option<String>,
    /// Documents that replace the arms' own source, one at a time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cases: Vec<CaseSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseSpec {
    pub name: String,
    /// Snapshot path is relative to this file.
    pub source: SourceSnapshot,
    /// Rubric file, relative to this one.
    pub rubric: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmSpec {
    pub name: String,
    /// Manifest file, relative to this one. Its run_id is replaced per run.
    pub manifest: String,
    /// Task whose accepted output is the arm's answer.
    pub answer_task: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentBudget {
    pub max_external_calls: u64,
    #[serde(rename = "max_paid_usd")]
    pub max_paid: MicroUsd,
    pub max_total_tokens: u64,
}

impl ExperimentBudget {
    fn limit(&self) -> Usage {
        Usage {
            tokens: self.max_total_tokens,
            external_calls: self.max_external_calls,
            paid: self.max_paid,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rubric {
    pub title: String,
    /// Also look in the answer's limitations, not only in its claims.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub score_limitations: bool,
    pub items: Vec<RubricItem>,
}

/// One fact a good answer should mention.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RubricItem {
    pub id: String,
    pub topic: String,
    pub description: String,
    /// Passage of the source that establishes the fact.
    pub evidence: String,
    /// The item is met when one claim contains a term from every group.
    pub terms: Vec<Vec<String>>,
}

pub struct Experiment {
    pub spec: Spec,
    /// Covers the spec, every arm's scope on every case, and the rubrics.
    pub hash: String,
    arms: Vec<Arm>,
    /// Never empty: without `cases` there is one unnamed case.
    cases: Vec<Case>,
}

struct Case {
    /// Empty if the experiment has no `cases`.
    name: String,
    rubric: Rubric,
    /// Replaces the arms' source. None: the arms keep their own.
    source: Option<(SourceSnapshot, Vec<String>)>,
}

impl Case {
    fn apply(&self, template: &Manifest) -> Manifest {
        let mut manifest = template.clone();
        if let Some((snapshot, _)) = &self.source {
            manifest.sources = vec![snapshot.source.clone()];
            manifest.source_snapshots = vec![snapshot.clone()];
        }
        manifest
    }

    fn texts<'a>(&'a self, arm: &'a Arm) -> &'a [String] {
        self.source.as_ref().map_or(&arm.snapshots, |s| &s.1)
    }
}

struct Arm {
    name: String,
    answer_task: String,
    template: Manifest,
    snapshots: Vec<String>,
}

pub struct PlannedRun<'a> {
    pub arm: &'a str,
    /// Empty if the experiment has no `cases`.
    pub case: &'a str,
    pub repetition: u32,
    pub manifest: Manifest,
    pub snapshots: &'a [String],
    answer_task: &'a str,
    rubric: &'a Rubric,
}

/// Snapshot paths are relative to the manifest.
pub fn load_manifest(path: &Path) -> Result<(Manifest, Vec<String>)> {
    let manifest = Manifest::from_json(&read(path)?)?;
    let snapshots = manifest
        .source_snapshots
        .iter()
        .map(|s| read(&sibling(path, &s.path)))
        .collect::<Result<_>>()?;
    Ok((manifest, snapshots))
}

fn sibling(path: &Path, relative: &str) -> std::path::PathBuf {
    path.parent().unwrap_or(Path::new(".")).join(relative)
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path)
        .map_err(|e| Error::Refused(format!("cannot read {}: {e}", path.display())))
}

impl Experiment {
    pub fn load(path: &Path) -> Result<Self> {
        let parse = |e: serde_json::Error| Error::InvalidManifest(vec![e.to_string()]);
        let spec: Spec = serde_json::from_str(&read(path)?).map_err(parse)?;
        let rubric = |file: &str| -> Result<Rubric> {
            serde_json::from_str(&read(&sibling(path, file))?).map_err(parse)
        };
        let mut cases = Vec::new();
        for case in &spec.cases {
            let text = read(&sibling(path, &case.source.path))?;
            cases.push(Case {
                name: case.name.clone(),
                rubric: rubric(&case.rubric)?,
                source: Some((case.source.clone(), vec![text])),
            });
        }
        match &spec.rubric {
            Some(file) if cases.is_empty() => cases.push(Case {
                name: String::new(),
                rubric: rubric(file)?,
                source: None,
            }),
            None if !cases.is_empty() => {}
            _ => {
                return Err(Error::InvalidManifest(vec![
                    "give either 'rubric' or 'cases'".into(),
                ]));
            }
        }
        let mut arms = Vec::new();
        for arm in &spec.arms {
            let (template, snapshots) = load_manifest(&sibling(path, &arm.manifest))?;
            arms.push(Arm {
                name: arm.name.clone(),
                answer_task: arm.answer_task.clone(),
                template,
                snapshots,
            });
        }
        let scopes = cases
            .iter()
            .flat_map(|c| arms.iter().map(|a| c.apply(&a.template).scope_hash()))
            .collect::<Result<Vec<_>>>()?;
        let covered = if spec.cases.is_empty() {
            serde_json::to_string(&(&spec, scopes, &cases[0].rubric))?
        } else {
            let rubrics: Vec<_> = cases.iter().map(|c| &c.rubric).collect();
            serde_json::to_string(&(&spec, scopes, rubrics))?
        };
        let experiment = Self {
            hash: sha256_hex(covered.as_bytes()),
            spec,
            arms,
            cases,
        };
        experiment.validate()?;
        Ok(experiment)
    }

    fn validate(&self) -> Result<()> {
        let mut problems = Vec::new();
        let mut require = |ok: bool, message: String| {
            if !ok {
                problems.push(message);
            }
        };
        let s = &self.spec;
        require(
            s.schema_version == SCHEMA_VERSION,
            format!("schema_version must be '{SCHEMA_VERSION}'"),
        );
        // Run IDs are "<experiment>-<arm>-<n>" and must stay within 64 characters.
        require(
            valid_id(&s.experiment_id) && s.experiment_id.len() <= 40,
            "experiment_id must be 1-40 characters of [A-Za-z0-9._-]".into(),
        );
        require(
            (1..=MAX_REPETITIONS).contains(&s.repetitions),
            format!("repetitions must be 1-{MAX_REPETITIONS}"),
        );
        require(
            s.budget.max_paid <= MAX_PAID && s.budget.max_external_calls <= MAX_CALLS,
            format!(
                "budget must not exceed {} USD and {MAX_CALLS} calls",
                MAX_PAID.0 / 1_000_000
            ),
        );
        // One arm alone measures how hard a task is.
        require(!self.arms.is_empty(), "no arms".into());
        let names: BTreeSet<_> = self.arms.iter().map(|a| &a.name).collect();
        require(names.len() == self.arms.len(), "duplicate arm name".into());
        for arm in &self.arms {
            let (name, m) = (&arm.name, &arm.template);
            require(
                valid_id(name) && name.len() <= 20,
                format!("arm '{name}': name must be 1-20 characters of [A-Za-z0-9._-]"),
            );
            require(
                m.task(&arm.answer_task).is_some(),
                format!("arm '{name}': no task '{}'", arm.answer_task),
            );
            // An arm must always do the same work, or its cost means nothing.
            require(
                m.routing.lounge.is_none(),
                format!("arm '{name}': the agent-lounge adapter is not supported in experiments"),
            );
            require(
                m.solo_first.is_none(),
                format!("arm '{name}': solo_first is not supported in experiments"),
            );
            require(
                m.lead.is_none(),
                format!("arm '{name}': a lead is not supported in experiments"),
            );
            // A difference here would be mistaken for an effect of the arm.
            let first = &self.arms[0].template;
            for (same, what) in [
                (m.mode == first.mode, "mode"),
                (m.goal == first.goal, "goal"),
                (m.sources == first.sources, "sources"),
                (
                    m.source_snapshots
                        .iter()
                        .map(|s| &s.sha256)
                        .eq(first.source_snapshots.iter().map(|s| &s.sha256)),
                    "source snapshots",
                ),
                (m.budget == first.budget, "budget"),
                (m.routing == first.routing, "routing and model"),
            ] {
                require(
                    same,
                    format!("arm '{name}': {what} differs from the first arm"),
                );
            }
            let instruction = |a: &Arm| a.template.task(&a.answer_task).map(|t| t.output.clone());
            require(
                instruction(arm) == instruction(&self.arms[0]),
                format!("arm '{name}': the answer task asks for a different output"),
            );
        }
        let names: BTreeSet<_> = self.cases.iter().map(|c| &c.name).collect();
        require(
            names.len() == self.cases.len(),
            "duplicate case name".into(),
        );
        // Listing the runs of an absurd repetition count would exhaust memory.
        let listed = s.repetitions <= MAX_REPETITIONS;
        for run in if listed { self.runs() } else { Vec::new() } {
            let id = &run.manifest.run_id;
            require(valid_id(id), format!("run id '{id}' is not valid"));
        }
        for case in &self.cases {
            // Otherwise a score would mean something else in each case.
            require(
                case.rubric.items.len() == self.cases[0].rubric.items.len(),
                format!("case '{}': rubric length differs", case.name),
            );
            // Found now, not after the earlier cases have been paid for.
            if let Some((snapshot, texts)) = &case.source {
                require(
                    texts
                        .iter()
                        .all(|t| sha256_hex(t.as_bytes()) == snapshot.sha256),
                    format!("case '{}': source does not match its sha256", case.name),
                );
            }
            let texts: Vec<_> = self
                .arms
                .iter()
                .flat_map(|a| case.texts(a))
                .map(|t| normalize(t))
                .collect();
            for problem in rubric_problems(&case.rubric, &texts) {
                require(false, problem);
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(Error::InvalidManifest(problems))
        }
    }

    pub fn mode(&self) -> Mode {
        self.arms[0].template.mode
    }

    pub fn model(&self) -> Option<&str> {
        self.arms[0].template.routing.model.as_deref()
    }

    /// Every run in execution order. The arm order rotates with each case and
    /// repetition, so drift over time does not favour one arm.
    pub fn runs(&self) -> Vec<PlannedRun<'_>> {
        let mut runs = Vec::new();
        for repetition in 1..=self.spec.repetitions {
            for (index, case) in self.cases.iter().enumerate() {
                let mut arms: Vec<&Arm> = self.arms.iter().collect();
                let shift = (repetition as usize - 1 + index) % arms.len().max(1);
                arms.rotate_left(shift);
                for arm in arms {
                    let mut manifest = case.apply(&arm.template);
                    let parts = [&self.spec.experiment_id, &case.name, &arm.name];
                    let parts: Vec<_> = parts.into_iter().filter(|p| !p.is_empty()).collect();
                    manifest.run_id = parts.iter().map(|p| format!("{p}-")).collect::<String>()
                        + &repetition.to_string();
                    runs.push(PlannedRun {
                        arm: &arm.name,
                        case: &case.name,
                        repetition,
                        manifest,
                        snapshots: case.texts(arm),
                        answer_task: &arm.answer_task,
                        rubric: &case.rubric,
                    });
                }
            }
        }
        runs
    }

    /// Everything the experiment has used or still has at risk.
    pub fn exposure(&self, ledger: &Ledger) -> Result<Usage> {
        let mut total = Usage::default();
        for run in self.runs() {
            match ledger.load(&run.manifest.run_id) {
                Ok(state) => total = total.plus(state.exposure()),
                Err(Error::RunNotFound(_)) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(total)
    }

    /// True if the run could use its whole budget without passing the total cap.
    pub fn can_afford(&self, ledger: &Ledger, run: &PlannedRun) -> Result<bool> {
        let limit = run.manifest.budget.limit();
        let remaining = match ledger.load(&run.manifest.run_id) {
            Ok(state) if state.status() == RunStatus::Active => limit.minus(state.exposure()),
            // Already settled: continuing the experiment spends nothing more on it.
            Ok(_) => return Ok(true),
            Err(Error::RunNotFound(_)) => limit,
            Err(e) => return Err(e),
        };
        Ok(self
            .exposure(ledger)?
            .plus(remaining)
            .fits_within(self.spec.budget.limit()))
    }

    pub fn plan_text(&self) -> String {
        let runs = self.runs();
        let per_run = self.arms[0].template.budget.limit();
        let mut out = format!(
            "Experiment: {}\nQuestion:   {}\nHash:       {}\nRubric:     {} items per case\nRuns:       {}\nTotal cap:  {}\nPer run:    {}\n",
            self.spec.experiment_id,
            clean(&self.spec.question),
            self.hash,
            self.cases[0].rubric.items.len(),
            runs.len(),
            self.spec.budget.limit(),
            per_run
        );
        for arm in &self.arms {
            let _ = writeln!(
                out,
                "Arm {}: {} task(s), {} for one attempt each",
                arm.name,
                arm.template.tasks.len(),
                arm.template.planned_usage()
            );
        }
        let order: Vec<_> = runs
            .iter()
            .map(|r| label(r.case, r.arm, r.repetition))
            .collect();
        let _ = writeln!(out, "Order:      {}", order.join(", "));
        if self.mode() == Mode::Live {
            let _ = writeln!(
                out,
                "Model:      {} (LIVE: sends task text and source snapshots to Anthropic)\n\
                 To approve every run and both caps, run with: --live --approve {}",
                self.model().unwrap_or("none"),
                self.hash
            );
        }
        out
    }
}

fn rubric_problems(rubric: &Rubric, texts: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    if rubric.items.is_empty() {
        problems.push("rubric has no items".into());
    }
    let ids: BTreeSet<_> = rubric.items.iter().map(|i| &i.id).collect();
    if ids.len() != rubric.items.len() {
        problems.push("duplicate rubric item id".into());
    }
    for item in &rubric.items {
        let usable =
            |group: &Vec<String>| !group.is_empty() && group.iter().all(|t| !fold(t).is_empty());
        if item.terms.is_empty() || !item.terms.iter().all(usable) {
            problems.push(format!(
                "rubric '{}': every term group needs a term",
                item.id
            ));
        }
        // Every expected fact must come from the source the arms are given.
        let evidence = normalize(&item.evidence);
        if evidence.is_empty() || !texts.iter().any(|t| t.contains(&evidence)) {
            problems.push(format!(
                "rubric '{}': evidence is not in the source",
                item.id
            ));
        }
    }
    problems
}

fn label(case: &str, arm: &str, repetition: u32) -> String {
    let gap = if case.is_empty() { "" } else { "/" };
    format!("{case}{gap}{arm}{repetition}")
}

fn meets(item: &RubricItem, folded: &str) -> bool {
    item.terms
        .iter()
        .all(|group| group.iter().any(|term| folded.contains(&fold(term))))
}

/// Rubric items met by an answer. Quotes never count: they are the source's
/// words, not something the worker said.
pub fn score<'a>(rubric: &'a Rubric, answer: &WorkerOutput) -> BTreeSet<&'a str> {
    let limitations = answer
        .limitations
        .iter()
        .filter(|_| rubric.score_limitations);
    let texts: Vec<String> = answer
        .claims
        .iter()
        .map(|c| &c.text)
        .chain(limitations)
        .map(|t| fold(t))
        .collect();
    rubric
        .items
        .iter()
        .filter(|item| texts.iter().any(|t| meets(item, t)))
        .map(|item| item.id.as_str())
        .collect()
}

/// Claims that meet no rubric item. Where every claim should report a rubric
/// item, these are possible false alarms, for a human to judge.
fn unmatched(rubric: &Rubric, answer: &WorkerOutput) -> usize {
    answer
        .claims
        .iter()
        .map(|c| fold(&c.text))
        .filter(|text| !rubric.items.iter().any(|item| meets(item, text)))
        .count()
}

fn fold(text: &str) -> String {
    normalize(text).to_lowercase().replace(
        [
            '\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2014}', '\u{2212}',
        ],
        "-",
    )
}

#[derive(Debug, Serialize)]
pub struct Comparison {
    pub experiment_id: String,
    pub hash: String,
    pub question: String,
    pub simulated: bool,
    pub planned_runs: usize,
    pub rubric_items: usize,
    pub runs: Vec<RunResult>,
    pub arms: Vec<ArmSummary>,
    pub items: Vec<ItemResult>,
}

#[derive(Debug, Serialize)]
pub struct RunResult {
    pub run_id: String,
    pub case: String,
    pub arm: String,
    pub repetition: u32,
    pub status: RunStatus,
    /// Zero if the run produced no accepted answer.
    pub score: usize,
    pub claims: usize,
    /// Claims that meet no rubric item.
    pub unmatched: usize,
    pub usage: Usage,
    /// Reserved amounts whose real use is unknown.
    pub unknown_usage: Usage,
    pub seconds: f64,
    pub revisions: u32,
    #[serde(skip)]
    met: BTreeSet<String>,
    #[serde(skip)]
    answer: Option<WorkerOutput>,
}

#[derive(Debug, Serialize)]
pub struct ArmSummary {
    pub name: String,
    pub started: usize,
    pub completed: usize,
    pub score: Spread,
    pub unmatched: Spread,
    pub paid_usd: Spread,
    pub tokens: Spread,
    pub seconds: Spread,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Spread {
    pub median: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Serialize)]
pub struct ItemResult {
    pub case: String,
    pub id: String,
    pub topic: String,
    /// Runs that met the item, per arm in `arms` order.
    pub met: Vec<usize>,
}

impl Comparison {
    /// Includes every started run: dropping failures would flatter an arm.
    pub fn new(experiment: &Experiment, ledger: &Ledger) -> Result<Self> {
        let planned = experiment.runs();
        let mut runs = Vec::new();
        for run in &planned {
            let state = match ledger.load(&run.manifest.run_id) {
                Ok(state) => state,
                Err(Error::RunNotFound(_)) => continue,
                Err(e) => return Err(e),
            };
            if state.scope_hash != run.manifest.scope_hash()? {
                return Err(Error::ScopeChanged(run.manifest.run_id.clone()));
            }
            let answer: Option<WorkerOutput> = match &state.tasks[run.answer_task].accepted_artifact
            {
                Some(hash) => Some(serde_json::from_str(&ledger.artifact(hash)?)?),
                None => None,
            };
            let met: BTreeSet<String> = answer
                .iter()
                .flat_map(|a| score(run.rubric, a))
                .map(str::to_owned)
                .collect();
            runs.push(RunResult {
                run_id: run.manifest.run_id.clone(),
                case: run.case.into(),
                arm: run.arm.into(),
                repetition: run.repetition,
                status: state.status(),
                score: met.len(),
                claims: answer.as_ref().map_or(0, |a| a.claims.len()),
                unmatched: answer.as_ref().map_or(0, |a| unmatched(run.rubric, a)),
                usage: state.committed,
                unknown_usage: state.held(),
                seconds: state.runtime_ms(ledger.now_ms()) as f64 / 1000.0,
                revisions: state.tasks.values().map(|t| t.revisions).sum(),
                met,
                answer,
            });
        }
        let of = |arm: &str| -> Vec<&RunResult> { runs.iter().filter(|r| r.arm == arm).collect() };
        let arms = experiment
            .arms
            .iter()
            .map(|arm| {
                let mine = of(&arm.name);
                let spread =
                    |f: fn(&RunResult) -> f64| Spread::of(mine.iter().map(|r| f(r)).collect());
                ArmSummary {
                    name: arm.name.clone(),
                    started: mine.len(),
                    completed: mine
                        .iter()
                        .filter(|r| r.status == RunStatus::Completed)
                        .count(),
                    score: spread(|r| r.score as f64),
                    unmatched: spread(|r| r.unmatched as f64),
                    paid_usd: spread(|r| r.usage.paid.0 as f64 / 1e6),
                    tokens: spread(|r| r.usage.tokens as f64),
                    seconds: spread(|r| r.seconds),
                }
            })
            .collect();
        let mut items = Vec::new();
        for case in &experiment.cases {
            for item in &case.rubric.items {
                let met = |arm: &Arm| {
                    of(&arm.name)
                        .iter()
                        .filter(|r| r.case == case.name && r.met.contains(&item.id))
                        .count()
                };
                items.push(ItemResult {
                    case: case.name.clone(),
                    id: item.id.clone(),
                    topic: item.topic.clone(),
                    met: experiment.arms.iter().map(met).collect(),
                });
            }
        }
        Ok(Self {
            experiment_id: experiment.spec.experiment_id.clone(),
            hash: experiment.hash.clone(),
            question: experiment.spec.question.clone(),
            simulated: experiment.mode() == Mode::DryRun,
            planned_runs: planned.len(),
            rubric_items: experiment.cases[0].rubric.items.len(),
            arms,
            items,
            runs,
        })
    }

    pub fn markdown(&self) -> String {
        let mut out = format!(
            "# Comparison: {}\n\n{}\n\n- Experiment hash: `{}`\n- Runs: {} of {} started\n\n",
            self.experiment_id,
            clean(&self.question),
            self.hash,
            self.runs.len(),
            self.planned_runs
        );
        if self.simulated {
            out.push_str("> SIMULATED: mock workers only. These numbers mean nothing.\n\n");
        }
        out.push_str(
            "> The score counts rubric items mentioned in the answer, found by keyword. Correct \
             wording the rubric did not foresee is missed. Unmatched claims meet no rubric item; \
             they are not necessarily wrong. \
             Read the blinded sheet before drawing a conclusion. USD figures are estimates by \
             the Claude CLI.\n\n## Arms\n\nMedian (min to max) over every started run, including failures.\n\n\
             | Arm | Completed | Score | Unmatched claims | USD | Tokens | Seconds |\n|---|---|---|---|---|---|---|\n",
        );
        for a in &self.arms {
            let _ = writeln!(
                out,
                "| {} | {}/{} | {} of {} | {} | {} | {} | {} |",
                a.name,
                a.completed,
                a.started,
                a.score.text(1),
                self.rubric_items,
                a.unmatched.text(1),
                a.paid_usd.text(3),
                a.tokens.text(0),
                a.seconds.text(0)
            );
        }
        let names: Vec<_> = self.arms.iter().map(|a| a.name.as_str()).collect();
        let cases: BTreeSet<_> = self.items.iter().map(|i| i.case.as_str()).collect();
        if cases.len() > 1 {
            let _ = write!(
                out,
                "\n## Cases\n\nMedian score (min to max).\n\n| Case | {} |\n|---|{}\n",
                names.join(" | "),
                "---|".repeat(names.len())
            );
            for case in cases {
                let cells: Vec<_> = names
                    .iter()
                    .map(|arm| {
                        let mine = self.runs.iter();
                        let mine = mine.filter(|r| r.arm == *arm && r.case == case);
                        Spread::of(mine.map(|r| r.score as f64).collect()).text(1)
                    })
                    .collect();
                let _ = writeln!(out, "| {case} | {} |", cells.join(" | "));
            }
        }
        out.push_str(
            "\n## Runs\n\n| Run | Status | Score | Claims | Unmatched | Calls | USD | Unknown USD | Revisions |\n\
             |---|---|---|---|---|---|---|---|---|\n",
        );
        for r in &self.runs {
            let usd = |m: MicroUsd| m.0 as f64 / 1e6;
            let _ = writeln!(
                out,
                "| {} | {:?} | {} | {} | {} | {} | {:.3} | {:.3} | {} |",
                label(&r.case, &r.arm, r.repetition),
                r.status,
                r.score,
                r.claims,
                r.unmatched,
                r.usage.external_calls,
                usd(r.usage.paid),
                usd(r.unknown_usage.paid),
                r.revisions
            );
        }
        if names.len() > 1 {
            out.push_str(
                "\n## Paired differences\n\nSame case and repetition.\n\n| Pair | Score | USD |\n|---|---|---|\n",
            );
        }
        for (n, first) in names.iter().enumerate() {
            for other in &names[n + 1..] {
                for b in self.runs.iter().filter(|r| r.arm == *other) {
                    let same = |a: &&RunResult| {
                        a.arm == *first && a.case == b.case && a.repetition == b.repetition
                    };
                    if let Some(a) = self.runs.iter().find(same) {
                        let _ = writeln!(
                            out,
                            "| {other} - {first} ({}) | {:+} | {:+.3} |",
                            label(&b.case, "", b.repetition),
                            b.score as i64 - a.score as i64,
                            (b.usage.paid.0 as f64 - a.usage.paid.0 as f64) / 1e6
                        );
                    }
                }
            }
        }
        let _ = write!(
            out,
            "\n## Rubric items\n\nNumber of runs that mentioned each item.\n\n| Item | Topic | {} |\n|---|---|{}\n",
            names.join(" | "),
            "---|".repeat(names.len())
        );
        for i in &self.items {
            let met: Vec<_> = i.met.iter().map(usize::to_string).collect();
            let _ = writeln!(
                out,
                "| {} | {} | {} |",
                clean_cell(format!("{} {}", i.case, i.id).trim()),
                clean_cell(&i.topic),
                met.join(" | ")
            );
        }
        out
    }

    /// Answers for a human to grade without knowing which arm wrote them.
    pub fn blinded_sheet(&self, experiment: &Experiment) -> String {
        let mut answers: Vec<_> = self
            .runs
            .iter()
            .filter_map(|r| {
                Some((
                    &r.case,
                    sha256_hex(format!("{}{}", self.hash, r.run_id).as_bytes()),
                    r.answer.as_ref()?,
                ))
            })
            .collect();
        answers.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        let mut out = format!(
            "# Blinded grading sheet: {}\n\nMark each item an answer states correctly, and note any wrong or unsupported claim.\n",
            self.experiment_id
        );
        for (n, (case, _, answer)) in answers.iter().enumerate() {
            let _ = write!(out, "\n## Answer {}", n + 1);
            if !case.is_empty() {
                let _ = write!(out, " ({case})");
            }
            out.push_str("\n\n");
            for c in &answer.claims {
                let _ = writeln!(out, "- {}", clean(&c.text));
                if let Some(q) = &c.quote {
                    let _ = writeln!(out, "  - Quote: \"{}\"", clean(q));
                }
            }
            for l in &answer.limitations {
                let _ = writeln!(out, "- Limitation: {}", clean(l));
            }
            out.push_str("\n### Items\n\n");
            let cases = experiment.cases.iter().filter(|c| c.name == **case);
            for i in cases.flat_map(|c| &c.rubric.items) {
                let _ = writeln!(out, "- [ ] {}: {}", i.id, clean(&i.description));
            }
            out.push_str("\nWrong or unsupported claims:\n");
        }
        out
    }
}

impl Spread {
    fn of(mut values: Vec<f64>) -> Self {
        values.sort_by(f64::total_cmp);
        let n = values.len();
        if n == 0 {
            return Self {
                median: 0.0,
                min: 0.0,
                max: 0.0,
            };
        }
        Self {
            median: (values[(n - 1) / 2] + values[n / 2]) / 2.0,
            min: values[0],
            max: values[n - 1],
        }
    }

    fn text(&self, digits: usize) -> String {
        format!(
            "{:.digits$} ({:.digits$} to {:.digits$})",
            self.median, self.min, self.max
        )
    }
}
