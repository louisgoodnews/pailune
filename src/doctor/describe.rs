//! Text and JSON renderings of findings for people and for programs.

use super::Finding;

/// One line per finding, for the command line.
pub fn describe(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|finding| format!("- {}", line(finding)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The findings as a JSON array; each entry has a `kind`, its `repairable` flag and its paths or details.
pub fn to_json(findings: &[Finding]) -> serde_json::Value {
    serde_json::Value::Array(findings.iter().map(finding_json).collect())
}

/// One human-readable sentence for `finding`.
fn line(finding: &Finding) -> String {
    match finding {
        Finding::OrphanLink { target, source } => format!(
            "orphan link {} points to missing {}",
            target.display(),
            source.display()
        ),
        Finding::DanglingLink { target } => {
            format!(
                "dangling link {} is not recorded by Pailune",
                target.display()
            )
        }
        Finding::StaleBak { path, reason } => {
            format!("stale backup {}: {reason}", path.display())
        }
        Finding::PapgtMismatch { problems } => {
            format!("0.papgt: {}", problems.join("; "))
        }
    }
}

/// The JSON object for `finding`.
fn finding_json(finding: &Finding) -> serde_json::Value {
    let mut value = match finding {
        Finding::OrphanLink { target, source } => serde_json::json!({
            "kind": "orphan_link",
            "target": target.display().to_string(),
            "source": source.display().to_string(),
        }),
        Finding::DanglingLink { target } => serde_json::json!({
            "kind": "dangling_link",
            "target": target.display().to_string(),
        }),
        Finding::StaleBak { path, reason } => serde_json::json!({
            "kind": "stale_bak",
            "path": path.display().to_string(),
            "reason": reason,
        }),
        Finding::PapgtMismatch { problems } => serde_json::json!({
            "kind": "papgt_mismatch",
            "problems": problems,
        }),
    };
    value["repairable"] = serde_json::Value::Bool(finding.repairable());
    value
}
