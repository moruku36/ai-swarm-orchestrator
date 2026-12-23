//! Control plane for multi-agent runs. M1 is a local simulation: no network
//! access, no paid calls, and the only adapter is a mock.

pub mod adapter;
pub mod claude;
pub mod clock;
pub mod error;
pub mod event;
pub mod experiment;
pub mod ledger;
pub mod manifest;
pub mod report;
pub mod scheduler;
pub mod state;
pub mod verifier;

pub use error::{Error, Result};

use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
