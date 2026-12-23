#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid manifest:\n{}", .0.iter().map(|p| format!("  - {p}")).collect::<Vec<_>>().join("\n"))]
    InvalidManifest(Vec<String>),
    #[error("run '{0}' not found")]
    RunNotFound(String),
    #[error(
        "run '{0}' already exists with a different manifest; approved scope is immutable, use a new run_id"
    )]
    ScopeChanged(String),
    #[error("event ledger for run '{run_id}' is corrupt at seq {seq}: {reason}")]
    Corrupt {
        run_id: String,
        seq: u64,
        reason: String,
    },
    #[error("illegal transition for task '{task}': {reason}")]
    IllegalTransition { task: String, reason: String },
    #[error("{0}")]
    Refused(String),
    #[error("database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
