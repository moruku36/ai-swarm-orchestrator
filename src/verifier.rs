use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const MAX_OUTPUT_BYTES: usize = 1024 * 1024;
/// Shorter quotes match almost any text and so prove nothing.
const MIN_QUOTE_CHARS: usize = 20;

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
    /// Verbatim passage from a cited source. Required when the source has a snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
}

/// Deterministic evidence gate. Passing means the output is well formed and
/// traceable to permitted sources, not that its claims are true.
/// `sources` are those the task may cite. `snapshots` maps a source to its frozen text.
pub fn check(
    sources: &[String],
    snapshots: &BTreeMap<String, String>,
    dependencies: &BTreeMap<String, String>,
    output: &str,
) -> Result<WorkerOutput, String> {
    check_size(output)?;
    let parsed: WorkerOutput = serde_json::from_str(output)
        .map_err(|e| format!("output does not match the evidence schema: {e}"))?;
    check_claims(sources, snapshots, dependencies, &parsed)?;
    Ok(parsed)
}

pub(crate) fn check_size(output: &str) -> Result<(), String> {
    if output.len() > MAX_OUTPUT_BYTES {
        return Err(format!("output exceeds {MAX_OUTPUT_BYTES} bytes"));
    }
    Ok(())
}

pub(crate) fn check_claims(
    sources: &[String],
    snapshots: &BTreeMap<String, String>,
    dependencies: &BTreeMap<String, String>,
    parsed: &WorkerOutput,
) -> Result<(), String> {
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
            let known = sources.contains(source)
                || source
                    .strip_prefix("artifact:")
                    .is_some_and(|hash| dependencies.values().any(|d| d == hash));
            if !known {
                return Err(format!(
                    "claim {n} cites a source outside the approved scope: {source}"
                ));
            }
        }
        let cited: Vec<&String> = claim
            .sources
            .iter()
            .filter_map(|s| snapshots.get(s))
            .collect();
        if !cited.is_empty() {
            let quote = normalize(claim.quote.as_deref().unwrap_or_default());
            let length = quote.chars().count();
            if length == 0 {
                return Err(format!(
                    "claim {n} has no quote; it needs a verbatim one of at least {MIN_QUOTE_CHARS} characters"
                ));
            }
            // Say how to fix it: a short table row cannot reach the minimum alone.
            if length < MIN_QUOTE_CHARS {
                return Err(format!(
                    "claim {n}: the quote has {length} characters but needs at least \
                     {MIN_QUOTE_CHARS}; extend it into the text or table row before or after it"
                ));
            }
            if !cited.iter().any(|text| normalize(text).contains(&quote)) {
                return Err(format!(
                    "claim {n}: the quote does not appear in the cited source"
                ));
            }
        }
    }
    Ok(())
}

/// Ignores line wrapping and typographic quotes, nothing else.
pub(crate) fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201c}', '\u{201d}'], "\"")
}
