//! TestKit command-line interface.
//!
//! One binary, six verbs: `init` grounds a workspace, `map` orchestrates the
//! two-witness semantic map, `verify` executes scenarios, `gate` evaluates
//! the receipt ledger, and `receipt` inspects the signed artifacts. Every
//! command is deterministic and non-interactive so it can run identically
//! from a terminal, a hook, or CI.

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands {
    pub mod cloud;
    pub mod doctor;
    pub mod gate;
    pub mod hook;
    pub mod init;
    pub mod map;
    pub mod receipt;
    pub mod verify;
}

/// Top-level command-line surface.
#[derive(Debug, Parser)]
#[command(
    name = "testkit",
    version,
    about = "Deterministic verification, evidence, and tamper-evident receipts for agent-built software",
    long_about = None,
    propagate_version = true,
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

/// The TestKit verbs.
#[derive(Debug, Subcommand)]
enum Commands {
    /// Ground a project: create .testkit/, update .gitignore, and drop TESTKIT.md
    Init {
        /// Project directory (defaults to the current directory)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,
    },

    /// Build and reconcile the semantic map (machine extractor + agent tour)
    Map {
        /// Print the agent tour instructions instead of running orchestration
        #[arg(long)]
        agent_brief: bool,
    },

    /// Run deterministic scenarios and record evidence
    Verify {
        /// Project directory (defaults to the current directory)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,

        /// Run only the scenario with this id
        #[arg(long, value_name = "id")]
        scenario: Option<String>,

        /// Run only scenarios whose invariant tag contains this string
        #[arg(long, value_name = "tag")]
        tag: Option<String>,

        /// Override the CPU envelope ceiling (percent) for this run
        #[arg(long, value_name = "percent")]
        max_cpu: Option<f32>,

        /// Override the RAM envelope ceiling (MiB) for this run
        #[arg(long, value_name = "mb")]
        max_rss_mb: Option<u64>,

        /// Run at most the first N scenario files (incremental ramping)
        #[arg(long, value_name = "n")]
        limit: Option<usize>,

        /// Stop at the first failing scenario
        #[arg(long)]
        fail_fast: bool,

        /// Lift host safety caps on load generation (explicit opt-in;
        /// the load will run on this host)
        #[arg(long)]
        heavy: bool,

        /// Run verification in a disposable cloud sandbox (Daytona;
        /// requires DAYTONA_API_KEY) and fetch receipts back
        #[arg(long, conflicts_with = "local")]
        cloud: bool,

        /// Run verification on this machine (default)
        #[arg(long)]
        local: bool,

        /// Cloud sandbox timeout in seconds (default 600)
        #[arg(long, value_name = "secs")]
        cloud_timeout: Option<u64>,

        /// Refuse cloud runs whose estimated max cost exceeds this (USD)
        #[arg(long, value_name = "usd")]
        cloud_max_cost_usd: Option<f64>,
    },

    /// Measure this machine and report TestKit's safety limits for it
    Doctor {
        /// Emit the host profile as machine-readable JSON
        #[arg(long)]
        json: bool,
    },

    /// Evaluate receipts and block when invariants are not proven
    Gate {
        /// Project directory (defaults to the current directory)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,

        /// Emit the verdict as machine-readable JSON
        #[arg(long)]
        json: bool,

        /// Suppress human-readable output
        #[arg(long)]
        quiet: bool,

        /// Report blocking receipts but always exit 0 (advisory/hook mode)
        #[arg(long)]
        warn_only: bool,
    },

    /// Serve a host-agent lifecycle hook (Claude Code, ZCode, git)
    Hook {
        #[command(subcommand)]
        command: HookCommands,
    },

    /// Inspect and verify tamper-evident receipts
    Receipt {
        #[command(subcommand)]
        command: ReceiptCommands,
    },
}

/// Subcommands of `testkit hook`.
#[derive(Debug, Subcommand)]
enum HookCommands {
    /// Gate ship commands (commit/push/PR/deploy) before the host runs them
    PreToolUse {
        /// Project directory (defaults to the hook's cwd)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,
    },

    /// Warn at session end when the gate is blocked (advisory, never traps)
    Stop {
        /// Project directory (defaults to the hook's cwd)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,
    },

    /// Plain git pre-commit gate for hosts without lifecycle hooks
    PreCommit {
        /// Project directory (defaults to the current directory)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,
    },
}

/// Subcommands of `testkit receipt`.
#[derive(Debug, Subcommand)]
enum ReceiptCommands {
    /// List every receipt in the project ledger
    List {
        /// Project directory (defaults to the current directory)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,
    },

    /// Show the most recent receipt in the ledger
    Latest {
        /// Project directory (defaults to the current directory)
        #[arg(long, value_name = "dir")]
        path: Option<PathBuf>,
    },

    /// Verify one receipt file's signature
    Verify {
        /// Path to a run_XXXX.json receipt
        #[arg(value_name = "file")]
        file: PathBuf,
    },
}

fn main() -> Result<()> {
    match run() {
        Ok(()) => Ok(()),
        Err(error) => {
            eprintln!("error: {error:#}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { path } => commands::init::run(path),
        Commands::Map { agent_brief } => commands::map::run(agent_brief),
        Commands::Verify {
            path,
            scenario,
            tag,
            max_cpu,
            max_rss_mb,
            limit,
            fail_fast,
            heavy,
            cloud,
            local: _,
            cloud_timeout,
            cloud_max_cost_usd,
        } => {
            if cloud {
                let root = path.unwrap_or_else(|| PathBuf::from("."));
                commands::cloud::run(
                    &root,
                    commands::cloud::CloudOptions {
                        scenario,
                        tag,
                        limit,
                        fail_fast,
                        timeout_secs: cloud_timeout.unwrap_or(0),
                        max_cost_usd: cloud_max_cost_usd.unwrap_or(0.0),
                    },
                )
            } else {
                commands::verify::run(
                    path, scenario, tag, max_cpu, max_rss_mb, limit, fail_fast, heavy,
                )
            }
        }
        Commands::Doctor { json } => commands::doctor::run(json),
        Commands::Gate {
            path,
            json,
            quiet,
            warn_only,
        } => commands::gate::run(path, json, quiet, warn_only),
        Commands::Hook { command } => match command {
            HookCommands::PreToolUse { path } => {
                commands::hook::run(commands::hook::HookEvent::PreToolUse, path)
            }
            HookCommands::Stop { path } => {
                commands::hook::run(commands::hook::HookEvent::Stop, path)
            }
            HookCommands::PreCommit { path } => {
                commands::hook::run(commands::hook::HookEvent::PreCommit, path)
            }
        },
        Commands::Receipt { command } => match command {
            ReceiptCommands::List { path } => commands::receipt::list(path),
            ReceiptCommands::Latest { path } => commands::receipt::latest(path),
            ReceiptCommands::Verify { file } => commands::receipt::verify_file(file),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_accepts_an_optional_path() {
        let cli = Cli::try_parse_from(["testkit", "init"]).expect("init without path");
        assert!(matches!(cli.command, Commands::Init { path: None }));

        let cli = Cli::try_parse_from(["testkit", "init", "--path", "demo"])
            .expect("init with path");
        match cli.command {
            Commands::Init { path } => assert_eq!(path, Some(PathBuf::from("demo"))),
            other => panic!("expected init, got {other:?}"),
        }
    }

    #[test]
    fn map_command_defaults_to_orchestration() {
        let cli = Cli::try_parse_from(["testkit", "map"]).expect("map without flags");
        assert!(matches!(cli.command, Commands::Map { agent_brief: false }));

        let cli = Cli::try_parse_from(["testkit", "map", "--agent-brief"])
            .expect("map with agent brief");
        match cli.command {
            Commands::Map { agent_brief } => assert!(agent_brief),
            other => panic!("expected map, got {other:?}"),
        }
    }

    #[test]
    fn verify_flags_are_optional() {
        let cli = Cli::try_parse_from(["testkit", "verify", "--fail-fast"])
            .expect("verify with fail-fast");
        match cli.command {
            Commands::Verify {
                path,
                scenario,
                tag,
                max_cpu,
                max_rss_mb,
                limit,
                fail_fast,
                heavy,
                ..
            } => {
                assert_eq!(path, None);
                assert_eq!(scenario, None);
                assert_eq!(tag, None);
                assert_eq!(max_cpu, None);
                assert_eq!(max_rss_mb, None);
                assert_eq!(limit, None);
                assert!(fail_fast);
                assert!(!heavy);
            }
            other => panic!("expected verify, got {other:?}"),
        }
    }

    #[test]
    fn verify_accepts_tag_envelope_and_limit_overrides() {
        let cli = Cli::try_parse_from([
            "testkit",
            "verify",
            "--tag",
            "INV-012",
            "--max-cpu",
            "80",
            "--max-rss-mb",
            "256",
            "--limit",
            "10",
        ])
        .expect("verify with tag, envelope and limit overrides");
        match cli.command {
            Commands::Verify {
                tag,
                max_cpu,
                max_rss_mb,
                limit,
                ..
            } => {
                assert_eq!(tag.as_deref(), Some("INV-012"));
                assert_eq!(max_cpu, Some(80.0));
                assert_eq!(max_rss_mb, Some(256));
                assert_eq!(limit, Some(10));
            }
            other => panic!("expected verify, got {other:?}"),
        }
    }

    #[test]
    fn receipt_latest_takes_an_optional_path() {
        let cli = Cli::try_parse_from(["testkit", "receipt", "latest"]).expect("receipt latest");
        match cli.command {
            Commands::Receipt {
                command: ReceiptCommands::Latest { path },
            } => assert_eq!(path, None),
            other => panic!("expected receipt latest, got {other:?}"),
        }
    }

    #[test]
    fn receipt_verify_requires_a_file() {
        assert!(Cli::try_parse_from(["testkit", "receipt", "verify"]).is_err());

        let cli = Cli::try_parse_from(["testkit", "receipt", "verify", "run_1.json"])
            .expect("receipt verify with file");
        match cli.command {
            Commands::Receipt {
                command: ReceiptCommands::Verify { file },
            } => assert_eq!(file, PathBuf::from("run_1.json")),
            other => panic!("expected receipt verify, got {other:?}"),
        }
    }
}
