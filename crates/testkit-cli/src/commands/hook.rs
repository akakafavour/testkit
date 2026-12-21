//! `testkit hook <event>` — the host-agent lifecycle adapter.
//!
//! TestKit is not an agent; the host (Claude Code, ZCode, and other
//! agentic tools) is the operator. This command is how the host's hooks
//! consult the gate without bricking the session:
//!
//! - `pre-tool-use`: reads the host's hook JSON on stdin. Only ship
//!   commands (git commit/push/merge, PR create/merge, publish, deploy)
//!   are gated, and only inside a TestKit-governed project. A blocked
//!   gate exits 2, which is how Claude Code / ZCode hooks block a tool
//!   call; everything else exits 0 so the agent can keep working —
//!   including running the commands that fix the failure.
//! - `stop`: advisory. Prints a `systemMessage` JSON warning when the
//!   gate is blocked and always exits 0; it never traps the session.
//! - `pre-commit`: for a plain git hook. Exits 1 when the gate blocks
//!   in a governed project, 0 otherwise.
//!
//! A project without `.testkit/` is not governed: every event exits 0.
//! Installing the plugin must never break unrelated repositories.

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::exit;

use serde_json::Value;

use super::gate;

/// Which host lifecycle event to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookEvent {
    PreToolUse,
    Stop,
    PreCommit,
}

/// Serve one hook event. `path` overrides project-root discovery.
pub fn run(event: HookEvent, path: Option<PathBuf>) -> anyhow::Result<()> {
    // Git pre-commit has no JSON payload; never block waiting on stdin.
    let input = match event {
        HookEvent::PreCommit => None,
        HookEvent::PreToolUse | HookEvent::Stop => read_stdin_json(),
    };
    let start = path
        .or_else(|| {
            input
                .as_ref()
                .and_then(|value| value.get("cwd"))
                .and_then(Value::as_str)
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let Some(root) = find_governed_root(&start) else {
        return Ok(()); // Not a TestKit-governed project: never interfere.
    };
    let evaluation = gate::evaluate(&root);

    match event {
        HookEvent::PreToolUse => {
            let command = input
                .as_ref()
                .and_then(|value| value.get("tool_input"))
                .and_then(|tool_input| tool_input.get("command"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if evaluation.blocked() && is_ship_command(command) {
                eprintln!(
                    "TestKit gate blocked this ship command: {}",
                    evaluation.summary()
                );
                exit(2);
            }
            Ok(())
        }
        HookEvent::Stop => {
            if evaluation.blocked() {
                let message = format!(
                    "TestKit: the ship gate is currently blocked — {}",
                    evaluation.summary()
                );
                println!(
                    "{}",
                    serde_json::json!({ "systemMessage": message }).to_string()
                );
            }
            Ok(())
        }
        HookEvent::PreCommit => {
            if evaluation.blocked() {
                eprintln!("TestKit gate blocked this commit: {}", evaluation.summary());
                exit(1);
            }
            Ok(())
        }
    }
}

/// Read and parse the host's hook JSON from stdin. Any failure (no stdin,
/// empty, malformed) yields `None` and the hook fails open for non-ship
/// work rather than bricking the session.
fn read_stdin_json() -> Option<Value> {
    if std::io::stdin().is_terminal() {
        return None;
    }
    let mut buffer = String::new();
    std::io::stdin().read_to_string(&mut buffer).ok()?;
    if buffer.trim().is_empty() {
        return None;
    }
    serde_json::from_str(&buffer).ok()
}

/// Walk up from `start` looking for a `.testkit/` directory.
fn find_governed_root(start: &Path) -> Option<PathBuf> {
    let mut current: Option<&Path> = Some(start);
    while let Some(dir) = current {
        if dir.join(".testkit").is_dir() {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}

/// True when a shell command line ships something: commits, pushes,
/// merges, opens/merges a PR, publishes, or deploys. Compound commands
/// (`a && git commit`) are checked segment by segment.
pub(crate) fn is_ship_command(command: &str) -> bool {
    command
        .split(|c| c == ';' || c == '\n')
        .flat_map(|part| part.split("&&"))
        .flat_map(|part| part.split("||"))
        .flat_map(|part| part.split('|'))
        .any(segment_is_ship_command)
}

fn segment_is_ship_command(segment: &str) -> bool {
    let tokens: Vec<String> = segment
        .split_whitespace()
        .map(|token| token.trim_matches(|c| c == '"' || c == '\'').to_string())
        .collect();
    let mut index = 0;
    // Skip leading environment assignments and sudo.
    while index < tokens.len()
        && (tokens[index] == "sudo"
            || (tokens[index].contains('=')
                && tokens[index]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')))
    {
        index += 1;
    }
    let Some(program) = tokens.get(index) else {
        return false;
    };
    let program = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let args = &tokens[index + 1..];

    match program {
        "git" => git_subcommand(args)
            .is_some_and(|sub| matches!(sub, "commit" | "push" | "merge")),
        "gh" => {
            matches!(args.first().map(String::as_str), Some("pr"))
                && matches!(
                    args.get(1).map(String::as_str),
                    Some("create") | Some("merge")
                )
        }
        "npm" | "pnpm" | "yarn" | "cargo" => {
            matches!(args.first().map(String::as_str), Some("publish"))
        }
        "vercel" => args.iter().any(|arg| arg == "--prod" || arg == "deploy"),
        "fly" | "flyctl" | "railway" | "netlify" => {
            matches!(args.first().map(String::as_str), Some("deploy") | Some("up"))
        }
        "docker" => matches!(args.first().map(String::as_str), Some("push")),
        _ => false,
    }
}

/// The git subcommand, skipping global options (`-C dir`, `-c k=v`, flags).
fn git_subcommand(args: &[String]) -> Option<&str> {
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace" => index += 2,
            _ if arg.starts_with('-') => index += 1,
            _ => return Some(arg.as_str()),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ship_commands_are_detected() {
        for command in [
            "git commit -m 'feat: x'",
            "git push origin main",
            "git -C . commit --no-verify -m x",
            "cd app && git commit -m x",
            "npm test && git push",
            "gh pr create --fill",
            "gh pr merge 12",
            "npm publish",
            "cargo publish",
            "vercel --prod",
            "fly deploy",
            "docker push example/app:latest",
            "FOO=1 git commit -m x",
        ] {
            assert!(is_ship_command(command), "should ship: {command}");
        }
    }

    #[test]
    fn ordinary_commands_are_not_gated() {
        for command in [
            "git status",
            "git diff",
            "git add -A",
            "cargo test --workspace",
            "npm run build",
            "testkit verify",
            "testkit gate",
            "echo git commit",
            "ls -la",
            "",
        ] {
            assert!(!is_ship_command(command), "should not ship: {command}");
        }
    }
}
