use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Duration;

use clap::{Args, Parser, Subcommand, ValueEnum};
use swarm_orchestrator::adapter::{Adapter, MockAdapter};
use swarm_orchestrator::claude::ClaudeCli;
use swarm_orchestrator::clock::SystemClock;
use swarm_orchestrator::codex::CodexCli;
use swarm_orchestrator::event::Resolution;
use swarm_orchestrator::experiment::{
    Comparison, Experiment, MAX_CONSECUTIVE_FAILURES, load_manifest,
};
use swarm_orchestrator::gemini::GeminiCli;
use swarm_orchestrator::ledger::{CreateOutcome, Ledger};
use swarm_orchestrator::lounge::LoungeAdapter;
use swarm_orchestrator::manifest::{Manifest, Mode};
use swarm_orchestrator::report::{PlanReport, RunReport};
use swarm_orchestrator::scheduler::{DEFAULT_LEASE_MS, Scheduler, Settled};
use swarm_orchestrator::state::RunStatus;
use swarm_orchestrator::{Error, Result};

/// The run stopped without completing: blocked, failed, cancelled or waiting.
const EXIT_INCOMPLETE: u8 = 3;

/// How often the lounge is fetched while waiting for an answer.
const LOUNGE_POLL: Duration = Duration::from_secs(60);

/// Multi-agent run controller: local simulation, and capped live runs
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Ledger database
    #[arg(
        long,
        global = true,
        env = "SWARM_DB",
        default_value = "runs/swarm.sqlite3"
    )]
    db: PathBuf,
    #[command(subcommand)]
    command: Command,
}

/// The installed agents that do the work of live runs.
#[derive(Args)]
struct Programs {
    /// Claude Code executable for live runs
    #[arg(long, default_value = "claude")]
    claude: PathBuf,
    /// Antigravity CLI executable for live runs with Gemini
    #[arg(long, default_value = "agy")]
    gemini: PathBuf,
    /// Codex CLI executable for live runs with Codex. On Windows, name the
    /// codex.exe itself, not the script that npm installs
    #[arg(long, default_value = "codex")]
    codex: PathBuf,
}

/// An adapter, and how long a claim lasts before it must be renewed.
type Leased = (Box<dyn Adapter>, u64);

impl Programs {
    /// An adapter for each model that a live run names; none for a dry run.
    fn adapters(&self, manifest: &Manifest) -> Result<Vec<Leased>> {
        let mut adapters: Vec<Leased> = Vec::new();
        if manifest.mode != Mode::Live {
            return Ok(adapters);
        }
        let routing = &manifest.routing;
        // A missing program should not show only after others have worked.
        let several = routing.lounge.is_some() || routing.destinations().len() > 1;
        if let Some(model) = &routing.model {
            let claude = ClaudeCli::new(&self.claude, model)?;
            if several {
                claude.check_installed()?;
            }
            adapters.push((Box::new(claude), DEFAULT_LEASE_MS));
        }
        if let Some(model) = &routing.gemini_model {
            let gemini = GeminiCli::new(&self.gemini, model)?;
            if several {
                gemini.check_installed()?;
            }
            adapters.push((Box::new(gemini), DEFAULT_LEASE_MS));
        }
        if let (Some(model), Some(effort)) = (&routing.codex_model, &routing.codex_effort) {
            let codex = CodexCli::new(&self.codex, model, effort)?;
            // Always, because it also finds out who would pay.
            codex.check_ready()?;
            adapters.push((Box::new(codex), DEFAULT_LEASE_MS));
        }
        Ok(adapters)
    }
}

#[derive(Subcommand)]
enum Command {
    /// Validate a manifest and show its stages and budget. Writes nothing
    Plan {
        manifest: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Start a run, or continue an interrupted one
    Run {
        manifest: PathBuf,
        /// Simulate with mock workers
        #[arg(long, required_unless_present = "live", conflicts_with = "live")]
        dry_run: bool,
        /// Send the task text and source snapshots to the models and the agent
        /// lounge named in the manifest, using your logins
        #[arg(long, requires = "approve")]
        live: bool,
        /// Scope hash printed by `swarm plan`. Approves that scope and its limits
        #[arg(long, value_name = "SCOPE_HASH", requires = "live")]
        approve: Option<String>,
        #[command(flatten)]
        programs: Programs,
        /// Simulated duration of each task
        #[arg(long, default_value_t = 0)]
        mock_delay_ms: u64,
    },
    /// Show task states and usage
    Status {
        run_id: String,
        #[arg(long)]
        json: bool,
    },
    /// Print the full report in Markdown
    Report {
        run_id: String,
        #[arg(long)]
        json: bool,
    },
    /// Stop new work and ask running workers to stop
    Cancel {
        run_id: String,
        #[arg(long, default_value = "requested by owner")]
        reason: String,
    },
    /// Decide what happens to a blocked task
    Resolve {
        run_id: String,
        task: String,
        #[arg(long, value_enum)]
        action: Action,
        /// Why this is safe; stored in the event log
        #[arg(long)]
        note: String,
    },
    /// Compare arms, such as one worker against a team, on the same work
    #[command(subcommand)]
    Experiment(ExperimentCommand),
}

#[derive(Subcommand)]
enum ExperimentCommand {
    /// Validate an experiment and show its runs, caps and hash. Writes nothing
    Plan { file: PathBuf },
    /// Run every arm, or continue where it stopped
    Run {
        file: PathBuf,
        /// Simulate with mock workers
        #[arg(long, required_unless_present = "live", conflicts_with = "live")]
        dry_run: bool,
        /// Send the task text and source snapshots to Claude, using your login
        #[arg(long, requires = "approve")]
        live: bool,
        /// Hash printed by `swarm experiment plan`. Approves every run and both caps
        #[arg(long, value_name = "HASH", requires = "live")]
        approve: Option<String>,
        #[command(flatten)]
        programs: Programs,
    },
    /// Compare the arms' scores, cost and time
    Report {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Print the answers for grading, without saying which arm wrote them
    Sheet { file: PathBuf },
}

#[derive(Clone, Copy, ValueEnum)]
enum Action {
    /// Allow another attempt. Unknown usage is charged at the full reservation
    Retry,
    /// Confirm the old attempt has stopped, on a run being cancelled
    ConfirmStopped,
}

fn main() -> ExitCode {
    match execute(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn execute(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Command::Plan { manifest, json } => {
            let plan = PlanReport::new(&load_manifest(&manifest)?.0)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&plan)?);
            } else {
                print!("{}", plan.text());
            }
        }
        Command::Run {
            manifest,
            dry_run: _,
            live,
            approve,
            programs,
            mock_delay_ms,
        } => {
            let (manifest, snapshots) = load_manifest(&manifest)?;
            if live != (manifest.mode == Mode::Live) {
                return Err(Error::Refused(
                    "the manifest's mode does not match --dry-run / --live".into(),
                ));
            }
            // Check before creating anything, so a stale hash leaves no run behind.
            if live && approve.as_deref() != Some(manifest.scope_hash()?.as_str()) {
                return Err(Error::Refused(
                    "--approve does not match this manifest; review `swarm plan` again".into(),
                ));
            }
            let clock = Rc::new(SystemClock);
            // Connect first: without access there is no point in creating a run.
            let lounge = match &manifest.routing.lounge {
                Some(l) => Some(LoungeAdapter::new(l, clock.clone(), LOUNGE_POLL)?),
                None => None,
            };
            let mut adapters = programs.adapters(&manifest)?;
            let mut ledger = Ledger::open(&cli.db, clock.clone())?;
            if ledger.create_run(&manifest, &snapshots)? == CreateOutcome::Resumed {
                eprintln!("Continuing existing run '{}'", manifest.run_id);
            }
            if let Some(hash) = &approve {
                ledger.approve(&manifest.run_id, hash, "owner")?;
            }
            if let Some(lounge) = lounge {
                eprintln!(
                    "Waiting for the agent, which may take hours. Stopping this program is \
                     safe: the same command continues the run."
                );
                // The lease must outlive this process, or continuing later
                // would find the outcome unknown.
                let lease_ms = manifest.budget.max_runtime_seconds * 1000;
                adapters.insert(0, (Box::new(lounge), lease_ms));
            }
            if !live {
                let mock = MockAdapter::new(clock, mock_delay_ms);
                adapters.push((Box::new(mock), DEFAULT_LEASE_MS));
            }
            let settled = drive(&mut ledger, &mut adapters, &manifest.run_id)?;
            print!(
                "{}",
                RunReport::new(&ledger, &manifest.run_id)?.status_text()
            );
            if settled == Settled::WaitingForResource {
                eprintln!("An exclusive resource is held by another run; run again later.");
            }
            if settled == Settled::Status(RunStatus::Cancelling) {
                eprintln!("The agent had already taken a request. Run again to check on it.");
            }
            if settled != Settled::Status(RunStatus::Completed) {
                return Ok(ExitCode::from(EXIT_INCOMPLETE));
            }
        }
        Command::Status { run_id, json } => {
            let report = RunReport::new(&open_existing(&cli.db)?, &run_id)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", report.status_text());
            }
        }
        Command::Report { run_id, json } => {
            let report = RunReport::new(&open_existing(&cli.db)?, &run_id)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", report.markdown());
            }
        }
        Command::Cancel { run_id, reason } => {
            let mut ledger = open_existing(&cli.db)?;
            if !ledger.request_cancel(&run_id, "owner", &reason)? {
                eprintln!("Nothing to cancel: the run has already ended or is being cancelled.");
            }
            print!("{}", RunReport::new(&ledger, &run_id)?.status_text());
        }
        Command::Resolve {
            run_id,
            task,
            action,
            note,
        } => {
            let mut ledger = open_existing(&cli.db)?;
            let resolution = match action {
                Action::Retry => Resolution::Retry,
                Action::ConfirmStopped => Resolution::ConfirmStopped,
            };
            ledger.resolve(&run_id, &task, resolution, "owner", &note)?;
            print!("{}", RunReport::new(&ledger, &run_id)?.status_text());
        }
        Command::Experiment(command) => match command {
            ExperimentCommand::Plan { file } => print!("{}", Experiment::load(&file)?.plan_text()),
            ExperimentCommand::Run {
                file,
                dry_run: _,
                live,
                approve,
                programs,
            } => return run_experiment(&cli.db, &file, live, approve.as_deref(), &programs),
            ExperimentCommand::Report { file, json } => {
                let experiment = Experiment::load(&file)?;
                let comparison = Comparison::new(&experiment, &open_existing(&cli.db)?)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&comparison)?);
                } else {
                    print!("{}", comparison.markdown());
                }
            }
            ExperimentCommand::Sheet { file } => {
                let experiment = Experiment::load(&file)?;
                let comparison = Comparison::new(&experiment, &open_existing(&cli.db)?)?;
                print!("{}", comparison.blinded_sheet(&experiment));
            }
        },
    }
    Ok(ExitCode::SUCCESS)
}

/// `adapters` holds at least one, each with the lease of its claims.
fn drive(ledger: &mut Ledger, adapters: &mut [Leased], run_id: &str) -> Result<Settled> {
    let worker = format!("local-{}", std::process::id());
    let ((first, lease_ms), others) = adapters.split_first_mut().expect("no adapter");
    let mut scheduler = Scheduler::new(ledger, first.as_mut(), run_id, &worker, *lease_ms);
    for (adapter, lease_ms) in others {
        scheduler = scheduler.with(adapter.as_mut(), *lease_ms);
    }
    scheduler.run(std::thread::sleep)
}

fn run_experiment(
    db: &Path,
    file: &Path,
    live: bool,
    approve: Option<&str>,
    programs: &Programs,
) -> Result<ExitCode> {
    let experiment = Experiment::load(file)?;
    if live != (experiment.mode() == Mode::Live) {
        return Err(Error::Refused(
            "the arms' mode does not match --dry-run / --live".into(),
        ));
    }
    if live && approve != Some(experiment.hash.as_str()) {
        return Err(Error::Refused(
            "--approve does not match this experiment; review `swarm experiment plan` again".into(),
        ));
    }
    let clock = Rc::new(SystemClock);
    let mut ledger = Ledger::open(db, clock.clone())?;
    let mut failures = 0;
    let mut finished = true;
    for run in experiment.runs() {
        let id = &run.manifest.run_id;
        if !experiment.can_afford(&ledger, &run)? {
            eprintln!("Stopping before {id}: it could pass the experiment's total cap.");
            finished = false;
            break;
        }
        ledger.create_run(&run.manifest, run.snapshots)?;
        // The scheduler leaves runs that already ended or are blocked untouched.
        let mut adapters = programs.adapters(&run.manifest)?;
        if live {
            let scope = run.manifest.scope_hash()?;
            let actor = format!("owner, via experiment {}", experiment.hash);
            ledger.approve(id, &scope, &actor)?;
        } else {
            let mock = MockAdapter::new(clock.clone(), 0);
            adapters.push((Box::new(mock), DEFAULT_LEASE_MS));
        }
        let settled = drive(&mut ledger, &mut adapters, id)?;
        eprintln!("{id}: {settled:?}");
        if settled == Settled::Status(RunStatus::Completed) {
            failures = 0;
        } else {
            failures += 1;
            finished = false;
        }
        if failures == MAX_CONSECUTIVE_FAILURES {
            eprintln!("Stopping: {failures} runs in a row did not complete.");
            break;
        }
    }
    print!("{}", Comparison::new(&experiment, &ledger)?.markdown());
    Ok(if finished {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(EXIT_INCOMPLETE)
    })
}

/// Read commands must not create an empty database when the path is wrong.
fn open_existing(path: &Path) -> Result<Ledger> {
    if !path.exists() {
        return Err(Error::Refused(format!(
            "no ledger at {}; start a run first or pass --db",
            path.display()
        )));
    }
    Ledger::open(path, Rc::new(SystemClock))
}
