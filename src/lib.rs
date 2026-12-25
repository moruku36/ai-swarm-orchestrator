//! Control plane for multi-agent runs: a local simulation with mock workers,
//! and capped live runs in which Dots, reached through the owner's Agent Lounge,
//! leads and Claude, Gemini or Codex works.

pub mod adapter;
pub mod claude;
pub mod clock;
pub mod codex;
pub mod error;
pub mod event;
pub mod experiment;
pub mod gemini;
pub mod lead;
pub mod ledger;
pub mod lounge;
pub mod manifest;
pub mod report;
pub mod scheduler;
pub mod state;
pub mod verifier;
mod worker;

pub use error::{Error, Result};

use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
