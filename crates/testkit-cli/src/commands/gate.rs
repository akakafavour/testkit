//! `testkit gate` — evaluate the receipt ledger and decide pass/block.
//!
//! The gate is the consequence layer: it passes only when at least one
//! receipt exists and no blocking receipt is open. An empty ledger blocks —
//! no receipt means not proven, and not proven may not ship.

use std::path::{Path, PathBuf};
use std::process::exit;

use serde_json::{json, Value};

use testkit_core::receipt::{Receipt, ReceiptStatus, Severity};

/// One blocking entry in the gate result. Owned data only, so an
/// [`Evaluation`] can be shared with the host-agent hooks without lifetimes.
enum Blocker {
    /// A parsed receipt that is blocking or carries an invalid integrity hash.
    Receipt {
        id: String,
        status: String,
        severity: String,
        violations: Vec<Value>,
        replay_hint: String,
    },
    /// A file that could not be parsed at all.
    Malformed { file: String },
    /// No receipts at all: nothing has been proven, so nothing may ship.
    NoReceipts,
}

/// The gate verdict for one project, shared by `testkit gate` and the
/// host-agent hooks (`testkit hook ...`) so they can never disagree.
pub(crate) struct Evaluation {
    pub(crate) total: usize,
    blockers: Vec<Blocker>,
}

impl Evaluation {
    pub(crate) fn blocked(&self) -> bool {
        !self.blockers.is_empty()
    }

    /// One-line reason suitable for a hook blocking message.
    pub(crate) fn summary(&self) -> String {
        if self.total == 0 {
            return "no receipts — nothing has been verified yet. Run `testkit verify` first."
                .to_string();
        }
        format!(
            "{} blocker(s) across {} receipt(s). Run `testkit gate` for detail, fix the app (never the invariant), then re-run `testkit verify`.",
            self.blockers.len(),
            self.total
        )
    }
}

/// Evaluate the receipt ledger under `root` without printing or exiting.
/// The caller must have checked that `root/.testkit` exists.
pub(crate) fn evaluate(root: &Path) -> Evaluation {
    let receipts_dir = root.join(".testkit").join("receipts");
    let (receipts, malformed) = load_receipts(&receipts_dir);
    let total = receipts.len() + malformed.len();
    let blockers = collect_blockers(&receipts, &malformed);
    Evaluation { total, blockers }
}

/// Run the gate check against a project root.
///
/// Prints a report in JSON or human form. Returns `Ok(())` on graceful paths
/// and terminates with `exit(1)` when the gate blocks, `exit(2)` when the
/// project is not initialized.
pub fn run(
    path: Option<PathBuf>,
    json: bool,
    quiet: bool,
    warn_only: bool,
) -> anyhow::Result<()> {
    let root = resolve_root(path);
    if !root.join(".testkit").is_dir() {
        eprintln!("error: TestKit not initialized here. Run `testkit init` first.");
        exit(2);
    }

    let evaluation = evaluate(&root);
    let total = evaluation.total;
    let blocked = evaluation.blocked();

    if json {
        emit_json(&evaluation.blockers, total, blocked);
    } else if blocked {
        if !quiet {
            emit_human(&evaluation.blockers);
        }
    } else if !quiet {
        println!("GATE PASSED — {total} receipt(s) verified.");
    }

    if blocked {
        if warn_only {
            if !json && !quiet {
                println!(
                    "WARN (warn-only mode): gate would fail — {}",
                    evaluation.summary()
                );
            }
            return Ok(());
        }
        exit(1);
    }

    Ok(())
}

/// Resolve the project root, preferring an explicit path over the cwd.
fn resolve_root(path: Option<PathBuf>) -> PathBuf {
    path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

/// Build the blocker list from parsed receipts plus malformed filenames.
///
/// A receipt blocks when it is inherently blocking (FAILED, BLOCKED, or
/// NOT_PROVEN at P0/HIGH) or when its integrity hash does not verify;
/// hash failures are always reported, regardless of status. An empty
/// ledger blocks as [`Blocker::NoReceipts`].
fn collect_blockers(receipts: &[Receipt], malformed: &[String]) -> Vec<Blocker> {
    let mut blockers: Vec<Blocker> = Vec::new();

    for receipt in receipts {
        let tampered = !receipt.verify();
        if tampered || (receipt.is_blocking() && !is_superseded(receipt, receipts)) {
            let mut violations: Vec<Value> = receipt
                .violations
                .iter()
                .map(|violation| {
                    json!({
                        "invariant": violation.invariant,
                        "message": violation.message,
                        "evidence_ref": violation.evidence_ref,
                    })
                })
                .collect();
            if tampered {
                violations.push(json!({
                    "invariant": "signature",
                    "message": "integrity hash invalid — receipt modified",
                    "evidence_ref": Value::Null,
                }));
            }
            let (status, severity) = blocker_labels(receipt, tampered);
            blockers.push(Blocker::Receipt {
                id: receipt.id.clone(),
                status,
                severity,
                violations,
                replay_hint: scenario_hint(receipt),
            });
        }
    }

    for file in malformed {
        blockers.push(Blocker::Malformed { file: file.clone() });
    }

    if receipts.is_empty() && malformed.is_empty() {
        blockers.push(Blocker::NoReceipts);
    }

    blockers
}

/// A blocking receipt is superseded when every invariant it failed has
/// since passed in a later, integrity-valid receipt. Receipts are never
/// edited or deleted; the ledger keeps the failure, the gate reads the
/// latest verdict per invariant. Tampered receipts never supersede and
/// are never superseded.
fn is_superseded(receipt: &Receipt, receipts: &[Receipt]) -> bool {
    if !receipt.verify() {
        return false;
    }
    let mut failed: Vec<&str> = receipt
        .invariants_checked
        .iter()
        .filter(|check| !check.passed)
        .map(|check| check.name.as_str())
        .collect();
    for violation in &receipt.violations {
        if !failed.contains(&violation.invariant.as_str()) {
            failed.push(violation.invariant.as_str());
        }
    }
    let later = |other: &Receipt| {
        other.id != receipt.id
            && other.verify()
            && (other.timestamp, &other.id) > (receipt.timestamp, &receipt.id)
    };
    if failed.is_empty() {
        return receipts
            .iter()
            .any(|other| later(other) && other.status == ReceiptStatus::Passed);
    }
    failed.iter().all(|name| {
        receipts.iter().any(|other| {
            later(other)
                && other
                    .invariants_checked
                    .iter()
                    .any(|check| check.name == *name && check.passed)
        })
    })
}

/// Report the effective status/severity pair for a blocking receipt.
fn blocker_labels(receipt: &Receipt, tampered: bool) -> (String, String) {
    if tampered {
        return ("BLOCKED".to_string(), "P0".to_string());
    }
    (status_label(&receipt.status), severity_label(&receipt.severity))
}

/// Render the gate outcome as pretty JSON.
fn emit_json(blockers: &[Blocker], total: usize, blocked: bool) {
    let blocking: Vec<Value> = blockers
        .iter()
        .map(|blocker| match blocker {
            Blocker::Receipt {
                id,
                status,
                severity,
                violations,
                ..
            } => json!({
                "id": id,
                "status": status,
                "severity": severity,
                "violations": violations,
            }),
            Blocker::Malformed { file } => json!({
                "id": file,
                "status": "BLOCKED",
                "severity": "MEDIUM",
                "violations": [{
                    "invariant": "receipt",
                    "message": "malformed receipt file",
                    "evidence_ref": Value::Null,
                }],
            }),
            Blocker::NoReceipts => json!({
                "id": "no-receipts",
                "status": "NOT_PROVEN",
                "severity": "P0",
                "violations": [{
                    "invariant": "receipt",
                    "message": "no receipts found — nothing has been verified yet",
                    "evidence_ref": Value::Null,
                }],
            }),
        })
        .collect();

    let payload = json!({
        "blocked": blocked,
        "total": total,
        "blocking": blocking,
    });

    match serde_json::to_string_pretty(&payload) {
        Ok(text) => println!("{text}"),
        Err(error) => eprintln!("error: failed to render gate report: {error}"),
    }
}

/// Render the gate outcome for terminals.
fn emit_human(blockers: &[Blocker]) {
    for blocker in blockers {
        match blocker {
            Blocker::Receipt {
                id,
                status,
                severity,
                violations,
                replay_hint,
            } => {
                println!("BLOCKED {id} [{status}/{severity}]");
                for violation in violations {
                    let invariant = violation["invariant"].as_str().unwrap_or("?");
                    let message = violation["message"].as_str().unwrap_or("");
                    println!("  - {invariant}: {message}");
                }
                println!("  replay: testkit verify --scenario {replay_hint}");
            }
            Blocker::Malformed { file } => {
                println!("BLOCKED {file} [BLOCKED/MEDIUM]");
                println!("  - receipt: malformed receipt file");
                println!("  replay: testkit verify --scenario {file}");
            }
            Blocker::NoReceipts => {
                println!("BLOCKED no-receipts [NOT_PROVEN/P0]");
                println!("  - receipt: no receipts found — nothing has been verified yet");
                println!("  run: testkit verify");
            }
        }
    }

    println!(
        "Gate failed: {} blocker(s). Run: testkit verify",
        blockers.len()
    );
}

/// Pick a scenario identifier for the replay suggestion.
fn scenario_hint(receipt: &Receipt) -> String {
    for check in &receipt.invariants_checked {
        if !check.passed {
            return check.name.clone();
        }
    }

    receipt
        .violations
        .first()
        .map(|violation| violation.invariant.clone())
        .unwrap_or_else(|| receipt.id.clone())
}

/// Load and parse every `run_*.json` receipt in `dir`.
///
/// Returns the parsed receipts and the filenames that failed to parse.
fn load_receipts(dir: &Path) -> (Vec<Receipt>, Vec<String>) {
    let mut receipts: Vec<Receipt> = Vec::new();
    let mut malformed: Vec<String> = Vec::new();

    if !dir.is_dir() {
        return (receipts, malformed);
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return (receipts, malformed),
    };

    for entry in entries.flatten() {
        let file_name = entry.file_name().to_string_lossy().to_string();
        if !file_name.starts_with("run_") || !file_name.ends_with(".json") {
            continue;
        }

        let contents = match std::fs::read_to_string(entry.path()) {
            Ok(contents) => contents,
            Err(_) => {
                malformed.push(file_name);
                continue;
            }
        };

        match serde_json::from_str::<Receipt>(&contents) {
            Ok(receipt) => receipts.push(receipt),
            Err(_) => malformed.push(file_name),
        }
    }

    receipts.sort_by(|a, b| a.id.cmp(&b.id));
    malformed.sort();
    (receipts, malformed)
}

/// Render a receipt status as an upper-case label matching the wire format.
fn status_label(status: &ReceiptStatus) -> String {
    match status {
        ReceiptStatus::Passed => "PASSED".to_string(),
        ReceiptStatus::Failed => "FAILED".to_string(),
        ReceiptStatus::NotProven => "NOT_PROVEN".to_string(),
        ReceiptStatus::Blocked => "BLOCKED".to_string(),
    }
}

/// Render a severity as an upper-case label.
fn severity_label(severity: &Severity) -> String {
    format!("{severity:?}").to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_ledger_blocks_the_gate() {
        let blockers = collect_blockers(&[], &[]);
        assert_eq!(blockers.len(), 1);
        assert!(matches!(blockers[0], Blocker::NoReceipts));
    }

    fn receipt(id: &str, status: ReceiptStatus, checks: &[(&str, bool)], secs: i64) -> Receipt {
        use testkit_core::receipt::ReceiptBuilder;
        let mut builder = ReceiptBuilder::new(Severity::High).id(id).status(status);
        for (name, passed) in checks {
            builder = builder.add_invariant_check(name, *passed, "");
        }
        let mut receipt = builder.build().expect("builds");
        receipt.timestamp += chrono::Duration::seconds(secs);
        receipt.sign();
        receipt
    }

    #[test]
    fn later_pass_supersedes_old_failure() {
        let old = receipt("r1", ReceiptStatus::Failed, &[("INV-A", false)], 0);
        let new = receipt("r2", ReceiptStatus::Passed, &[("INV-A", true)], 60);
        assert!(collect_blockers(&[old, new], &[]).is_empty());
    }

    #[test]
    fn partial_pass_still_blocks() {
        let old = receipt(
            "r1",
            ReceiptStatus::Failed,
            &[("INV-A", false), ("INV-B", false)],
            0,
        );
        let new = receipt("r2", ReceiptStatus::Passed, &[("INV-A", true)], 60);
        assert_eq!(collect_blockers(&[old, new], &[]).len(), 1);
    }

    #[test]
    fn earlier_pass_does_not_supersede() {
        let pass = receipt("r1", ReceiptStatus::Passed, &[("INV-A", true)], 0);
        let fail = receipt("r2", ReceiptStatus::Failed, &[("INV-A", false)], 60);
        assert_eq!(collect_blockers(&[pass, fail], &[]).len(), 1);
    }

    #[test]
    fn tampered_receipt_never_superseded() {
        let mut old = receipt("r1", ReceiptStatus::Failed, &[("INV-A", false)], 0);
        old.duration_ms += 1;
        let new = receipt("r2", ReceiptStatus::Passed, &[("INV-A", true)], 60);
        assert_eq!(collect_blockers(&[old, new], &[]).len(), 1);
    }

    #[test]
    fn status_labels_match_wire_format() {
        assert_eq!(status_label(&ReceiptStatus::NotProven), "NOT_PROVEN");
        assert_eq!(status_label(&ReceiptStatus::Passed), "PASSED");
    }
}
