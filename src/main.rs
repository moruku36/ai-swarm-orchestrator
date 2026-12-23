use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use clap::{Parser, Subcommand, ValueEnum};
use swarm_orchestrator::adapter::MockAdapter;
use swarm_orchestrator::clock::SystemClock;
use swarm_orchestrator::event::Resolution;
use swarm_orchestrator::ledger::{CreateOutcome, Ledger};
use swarm_orchestrator::manifest::Manifest;
use swarm_orchestrator::report::{PlanReport, RunReport};
use swarm_orchestrator::scheduler::{DEFAULT_LEASE_MS, Scheduler, Settled};
use swarm_orchestrator::state::RunStatus;
use swarm_orchestrator::{Error, Result};

/// The run stopped without completing: blocked, failed, cancelled or waiting.
const EXIT_INCOMPLETE: u8 = 3;

/// Multi-agent run controller (M1: local simulation only)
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
        /// Required: live runs are not available
        #[arg(long)]
        dry_run: bool,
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
            let plan = PlanReport::new(&read_manifest(&manifest)?)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&plan)?);
            } else {
                print!("{}", plan.text());
            }
        }
        Command::Run {
            manifest,
            dry_run,
            mock_delay_ms,
        } => {
            if !dry_run {
                return Err(Error::Refused(
                    "live runs are not available; pass --dry-run to simulate".into(),
                ));
            }
            let manifest = read_manifest(&manifest)?;
            let clock = Rc::new(SystemClock);
            let mut ledger = Ledger::open(&cli.db, clock.clone())?;
            if ledger.create_run(&manifest)? == CreateOutcome::Resumed {
                eprintln!("Continuing existing run '{}'", manifest.run_id);
            }
            let mut adapter = MockAdapter::new(clock, mock_delay_ms);
            let worker = format!("local-{}", std::process::id());
            let settled = Scheduler::new(
                &mut ledger,
                &mut adapter,
                &manifest.run_id,
                &worker,
                DEFAULT_LEASE_MS,
            )
            .run(std::thread::sleep)?;
            print!(
                "{}",
                RunReport::new(&ledger, &manifest.run_id)?.status_text()
            );
            if settled == Settled::WaitingForResource {
                eprintln!("An exclusive resource is held by another run; run again later.");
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
    }
    Ok(ExitCode::SUCCESS)
}

fn read_manifest(path: &Path) -> Result<Manifest> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::Refused(format!("cannot read {}: {e}", path.display())))?;
    Manifest::from_json(&text)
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
