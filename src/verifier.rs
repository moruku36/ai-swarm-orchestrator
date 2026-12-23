use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::manifest::Manifest;

const MAX_OUTPUT_BYTES: usize = 1024 * 1024;

/// What a worker returns. This is untrusted data: it can only be stored,
/// checked and quoted, and has no field that affects policy or budget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerOutput {
    pub claims: Vec<EvidenceClaim>,
    #[serde(default)]
    pub limitations: Vec<String>,
    #[serde(default)]
    pub open_questions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceClaim {
    pub text: String,
    /// A manifest source, or `artifact:<sha256>` of a direct dependency.
    pub sources: Vec<String>,
}

/// Deterministic evidence gate. Passing means the output is well formed and
/// traceable to permitted sources, not that its claims are true.
pub fn check(
    manifest: &Manifest,
    dependencies: &BTreeMap<String, String>,
    output: &str,
) -> Result<WorkerOutput, String> {
    if output.len() > MAX_OUTPUT_BYTES {
        return Err(format!("output exceeds {MAX_OUTPUT_BYTES} bytes"));
    }
    let parsed: WorkerOutput = serde_json::from_str(output)
        .map_err(|e| format!("output does not match the evidence schema: {e}"))?;
    if parsed.claims.is_empty() {
        return Err("no claims returned".into());
    }
    for (i, claim) in parsed.claims.iter().enumerate() {
        let n = i + 1;
        if claim.text.trim().is_empty() {
            return Err(format!("claim {n} is empty"));
        }
        if claim.sources.is_empty() {
            return Err(format!("claim {n} cites no source"));
        }
        for source in &claim.sources {
            let known = manifest.sources.contains(source)
                || source
                    .strip_prefix("artifact:")
                    .is_some_and(|hash| dependencies.values().any(|d| d == hash));
            if !known {
                return Err(format!(
                    "claim {n} cites a source outside the approved scope: {source}"
                ));
            }
        }
    }
    Ok(parsed)
}
