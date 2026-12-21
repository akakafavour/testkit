//! `testkit map` — orchestrate the two-witness semantic map.
//!
//! The flow, fully deterministic on the engine side:
//! 1. **Detect** the stack from dependency manifests (never the agent's
//!    guess) and record it in `.testkit/brain/stack.json`.
//! 2. **Machine map**: run `extractor-<framework>` from
//!    `.testkit/extractors/` or `~/.testkit/extractors/` when one exists.
//!    When none exists, the agent is the mapper — TestKit works with any
//!    framework from day one.
//! 3. **Agent map**: when `.testkit/brain/map.agent.json` is present it is
//!    validated; otherwise `testkit map --agent-brief` prints the standing
//!    tour instructions.
//! 4. **Reconcile**: compare both witnesses and write
//!    `.testkit/brain/map.reconciliation.json`. Agreement is proof;
//!    disagreement is a finding for whichever witness missed it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use serde::Serialize;

use testkit_core::semantic_map::{Reconciliation, SemanticMap, MAP_VERSION};

/// The detected stack, recorded for audit: the engine's guess, with the
/// evidence of what it guessed from.
#[derive(Debug, Clone, Serialize)]
struct StackProfile {
    schema: String,
    language: String,
    framework: Option<String>,
    detected_from: Vec<String>,
}

/// Run the map orchestration. `agent_brief` prints only the standing tour
/// instructions for the operator agent.
pub fn run(agent_brief: bool) -> Result<()> {
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let brain = root.join(".testkit").join("brain");
    if !root.join(".testkit").is_dir() || !brain.is_dir() {
        eprintln!("TestKit not initialized here. Run `testkit init` first.");
        std::process::exit(2);
    }

    if agent_brief {
        print_agent_brief(&root);
        return Ok(());
    }

    // 1. Detect the stack deterministically.
    let stack = detect_stack(&root);
    let stack_path = brain.join("stack.json");
    fs::write(
        &stack_path,
        serde_json::to_vec_pretty(&stack).context("serializing the stack profile")?,
    )
    .with_context(|| format!("writing {}", stack_path.display()))?;
    println!(
        "Stack: {} ({})",
        stack.framework.as_deref().unwrap_or(&stack.language),
        stack.detected_from.join(", ")
    );

    // 2. Machine map: dedicated extractor binaries first, then the bundled
    //    grammar-driven mapper, then the agent.
    let mut machine_map = run_machine_mapper(&root, &stack)?;
    if machine_map.is_none() {
        machine_map = run_native_mapper(&root);
    }
    if machine_map.is_none() {
        machine_map = run_generic_mapper(&root);
    }
    match &machine_map {
        Some(map) => {
            let path = brain.join("map.machine.json");
            fs::write(&path, serde_json::to_vec_pretty(map).context("serializing machine map")?)
                .with_context(|| format!("writing {}", path.display()))?;
            println!(
                "Machine map: {} nodes (extractor {}), {} unresolved",
                map.nodes.len(),
                match &map.author {
                    testkit_core::MapAuthor::Machine { extractor, .. } => extractor.as_str(),
                    _ => "unknown",
                },
                map.coverage.unresolved.len(),
            );
        }
        None => {
            println!(
                "No machine map was produced. Two ways to fix that:\n\
                 1. Grammar-driven (preferred): the agent installs the Tree-sitter grammar\n\
                    once for this project — `npm install --save-dev web-tree-sitter tree-sitter-wasms`\n\
                    — then re-runs `testkit map` to drive .testkit/extractors/generic-mapper.mjs.\n\
                 2. Agent-authored: run `testkit map --agent-brief`, follow the tour, and\n\
                    write .testkit/brain/map.agent.json."
            );
        }
    }

    // 3. Agent map, when the tour has been performed.
    let agent_path = brain.join("map.agent.json");
    if !agent_path.exists() {
        println!(
            "No agent map yet at {}. Run `testkit map --agent-brief`, perform the tour, \
             then re-run `testkit map` to reconcile.",
            agent_path.display()
        );
        return Ok(());
    }
    let agent_map = SemanticMap::load(&agent_path)
        .context("the agent map failed validation; fix it and re-run `testkit map`")?;

    // 4. Reconcile whatever witnesses exist.
    let reconciliation = match &machine_map {
        Some(machine) => reconcile_and_write(&brain, machine, &agent_map)?,
        None => {
            println!("Agent map: {} nodes (single witness; no machine map to reconcile against). Run again once a machine mapper exists.", agent_map.nodes.len());
            return Ok(());
        }
    };

    println!(
        "Reconciliation: {} agreed, {} machine-only, {} agent-only",
        reconciliation.agreed,
        reconciliation.machine_only.len(),
        reconciliation.agent_only.len()
    );
    if !reconciliation.agent_only.is_empty() {
        println!(
            "The agent found doors the extractor missed — candidates for the next \
             extractor fix or new invariants."
        );
    }
    if !reconciliation.machine_only.is_empty() {
        println!(
            "The extractor found doors the agent's tour missed — the tour should \
             revisit them."
        );
    }
    Ok(())
}

/// Attempt the machine extractor for the detected framework. Returns `None`
/// when no extractor is installed — never an error: the agent fallback keeps
/// every framework supported.
fn run_machine_mapper(
    root: &Path,
    stack: &StackProfile,
) -> Result<Option<SemanticMap>> {
    let framework = match &stack.framework {
        Some(framework) => framework.clone(),
        None => return Ok(None),
    };

    let mut search_dirs = vec![root.join(".testkit").join("extractors")];
    if let Some(home) = dirs::home_dir() {
        search_dirs.push(home.join(".testkit").join("extractors"));
    }

    for dir in &search_dirs {
        for candidate in [format!("extractor-{framework}"), format!("extractor-{framework}.exe")] {
            let extractor = dir.join(&candidate);
            if !extractor.is_file() {
                continue;
            }
            let output = Command::new(extractor)
                .arg(root)
                .output()
                .with_context(|| format!("running extractor {candidate}"))?;
            if !output.status.success() {
                anyhow::bail!(
                    "extractor {candidate} failed (exit {:?}): {}",
                    output.status.code(),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            let map = SemanticMap::from_json(&String::from_utf8_lossy(&output.stdout))
                .context("the extractor emitted an invalid semantic map")?;
            return Ok(Some(map));
        }
    }
    Ok(None)
}

/// Try the bundled grammar-driven mapper (`testkit init` drops it into
/// `.testkit/extractors/`). TestKit builds no per-framework parsers: the
/// community's Tree-sitter grammars do the parsing (the agent installs
/// `web-tree-sitter` + `tree-sitter-wasms` once), this script applies the
/// per-framework convention rules and emits the map. Any failure here is
/// advisory — the agent fallback keeps mapping available for every stack.
fn run_generic_mapper(root: &Path) -> Option<SemanticMap> {
    let script = root
        .join(".testkit")
        .join("extractors")
        .join("generic-mapper.mjs");
    if !script.is_file() {
        return None;
    }
    let output = match Command::new("node").arg(&script).arg("--root").arg(root).output() {
        Ok(output) => output,
        Err(error) => {
            eprintln!("Generic mapper not run (is node on PATH?): {error}");
            return None;
        }
    };
    if !output.status.success() {
        eprintln!(
            "Generic mapper could not map this stack:\n{}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        );
        return None;
    }
    match SemanticMap::from_json(&String::from_utf8_lossy(&output.stdout)) {
        Ok(map) => Some(map),
        Err(error) => {
            eprintln!("Generic mapper emitted an invalid map: {error}");
            None
        }
    }
}

/// Validate both maps and write the reconciliation artifact.
fn reconcile_and_write(
    brain: &Path,
    machine: &SemanticMap,
    agent: &SemanticMap,
) -> Result<Reconciliation> {
    let report = testkit_core::semantic_map::reconcile(machine, agent);
    let path = brain.join("map.reconciliation.json");
    fs::write(
        &path,
        serde_json::to_vec_pretty(&report).context("serializing the reconciliation")?,
    )
    .with_context(|| format!("writing {}", path.display()))?;
    Ok(report)
}

/// Print the standing tour instructions for the operator agent.
fn print_agent_brief(root: &Path) {
    let root = root.display();
    println!(
        r#"AGENT TOUR BRIEF — write .testkit/brain/map.agent.json

You are the second witness of the codebase at {root}. A machine map may
already exist at .testkit/brain/map.machine.json — do NOT read it, do NOT
correct it, and do NOT copy from it. Draw your own floor plan first;
reconciliation compares the two.

Walk the codebase yourself and list every surface the application exposes,
translated into whatever this platform calls them:
  - web/API projects: every HTTP route and handler, every form/button and
    the API it calls, every database model
  - mobile projects: every screen, intent, deep link, and local store
  - CLIs: every command, flag, and exit code contract

Schema: {MAP_VERSION} (see testkit-core/src/semantic_map.rs for the full
contract). Required honesty rules:
  - author: {{"type": "agent"}}
  - nodes: [{{ "id", "kind", "name", "path", "detail" }}] — path is
    project-relative and must be exact; ids unique
  - edges: [{{ "from", "to", "kind" }}] referencing declared ids
  - coverage: files_scanned, files_parsed, unresolved: [{{ path, reason }}]
    — every file you could not interpret goes in `unresolved`, with why.

When done, re-run `testkit map` to validate your map and reconcile it
against the machine map (if one exists)."#
    );
}

// ---------------------------------------------------------------------------
// Stack detection — file-based, deterministic, never the agent's guess
// ---------------------------------------------------------------------------

/// Ordered candidate signatures; more specific frameworks first so a Next.js
/// monorepo that also uses Express reports Next.js.
fn detect_stack(root: &Path) -> StackProfile {
    let mut detected_from = Vec::new();

    // A bare package.json (no framework) must not shadow a real stack:
    // TestKit itself ships package.json for plugin metadata beside
    // Cargo.toml, and polyglot repos are normal. Framework-bearing
    // candidates win; otherwise the language with the most source files.
    let mut candidates: Vec<StackProfile> = Vec::new();
    for detect in [
        detect_from_package_json,
        detect_from_python,
        detect_from_cargo,
        detect_from_go,
        detect_from_gradle,
    ] {
        let mut from = Vec::new();
        if let Some(profile) = detect(root, &mut from) {
            candidates.push(profile);
        }
    }
    if let Some(profile) = candidates.iter().find(|c| c.framework.is_some()) {
        return profile.clone();
    }
    if candidates.len() > 1 {
        let counts = source_counts(root);
        candidates.sort_by_key(|c| {
            std::cmp::Reverse(counts.get(c.language.as_str()).copied().unwrap_or(0))
        });
    }
    if let Some(profile) = candidates.into_iter().next() {
        return profile;
    }
    if has_extension_dir(root, "xcodeproj") {
        detected_from.push("*.xcodeproj".to_string());
        return StackProfile {
            schema: "testkit.stack/1".to_string(),
            language: "swift".to_string(),
            framework: Some("ios".to_string()),
            detected_from,
        };
    }
    StackProfile {
        schema: "testkit.stack/1".to_string(),
        language: "unknown".to_string(),
        framework: None,
        detected_from: vec!["no recognized manifest".to_string()],
    }
}

fn read_manifest(root: &Path, name: &str) -> Option<String> {
    fs::read_to_string(root.join(name)).ok()
}

/// A dependency present in a parsed package.json `dependencies` or
/// `devDependencies` block.
fn has_dependency(manifest: &str, package: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(manifest)
        .ok()
        .map(|value| {
            ["dependencies", "devDependencies", "peerDependencies"]
                .iter()
                .any(|section| {
                    value
                        .get(section)
                        .and_then(|deps| deps.get(package))
                        .is_some()
                })
        })
        .unwrap_or(false)
}

fn detect_from_package_json(root: &Path, detected_from: &mut Vec<String>) -> Option<StackProfile> {
    let manifest = read_manifest(root, "package.json")?;
    detected_from.push("package.json".to_string());
    const JS_SIGS: [(&str, &str, &str); 9] = [
        ("@nestjs/core", "nestjs", "typescript"),
        ("next", "nextjs", "typescript"),
        ("nuxt", "nuxt", "typescript"),
        ("@angular/core", "angular", "typescript"),
        ("@sveltejs/kit", "sveltekit", "typescript"),
        ("vue", "vue", "typescript"),
        ("react", "react", "typescript"),
        ("express", "express", "javascript"),
        ("fastify", "fastify", "javascript"),
    ];
    for (package, framework, language) in JS_SIGS {
        if has_dependency(&manifest, package) {
            detected_from.push(format!("{package} declared"));
            return Some(StackProfile {
                schema: "testkit.stack/1".to_string(),
                language: language.to_string(),
                framework: Some(framework.to_string()),
                detected_from: detected_from.clone(),
            });
        }
    }
    Some(StackProfile {
        schema: "testkit.stack/1".to_string(),
        language: "javascript".to_string(),
        framework: None,
        detected_from: detected_from.clone(),
    })
}

fn detect_from_python(root: &Path, detected_from: &mut Vec<String>) -> Option<StackProfile> {
    let manifest = read_manifest(root, "pyproject.toml")
        .or_else(|| read_manifest(root, "requirements.txt"))?;
    detected_from.push("python manifest".to_string());
    const PY_SIGS: [(&str, &str); 3] = [
        ("fastapi", "fastapi"),
        ("django", "django"),
        ("flask", "flask"),
    ];
    for (needle, framework) in PY_SIGS {
        if manifest.contains(needle) {
            detected_from.push(format!("{needle} declared"));
            return Some(StackProfile {
                schema: "testkit.stack/1".to_string(),
                language: "python".to_string(),
                framework: Some(framework.to_string()),
                detected_from: detected_from.clone(),
            });
        }
    }
    Some(StackProfile {
        schema: "testkit.stack/1".to_string(),
        language: "python".to_string(),
        framework: None,
        detected_from: detected_from.clone(),
    })
}

fn detect_from_cargo(root: &Path, detected_from: &mut Vec<String>) -> Option<StackProfile> {
    let manifest = read_manifest(root, "Cargo.toml")?;
    detected_from.push("Cargo.toml".to_string());
    const RUST_SIGS: [(&str, &str); 3] = [
        ("actix-web", "actix"),
        ("axum", "axum"),
        ("rocket", "rocket"),
    ];
    for (needle, framework) in RUST_SIGS {
        if manifest.contains(needle) {
            detected_from.push(format!("{needle} declared"));
            return Some(StackProfile {
                schema: "testkit.stack/1".to_string(),
                language: "rust".to_string(),
                framework: Some(framework.to_string()),
                detected_from: detected_from.clone(),
            });
        }
    }
    Some(StackProfile {
        schema: "testkit.stack/1".to_string(),
        language: "rust".to_string(),
        framework: None,
        detected_from: detected_from.clone(),
    })
}

fn detect_from_go(root: &Path, detected_from: &mut Vec<String>) -> Option<StackProfile> {
    let manifest = read_manifest(root, "go.mod")?;
    detected_from.push("go.mod".to_string());
    const GO_SIGS: [(&str, &str); 3] = [
        ("gin-gonic", "gin"),
        ("labstack/echo", "echo"),
        ("go-chi", "chi"),
    ];
    for (needle, framework) in GO_SIGS {
        if manifest.contains(needle) {
            detected_from.push(format!("{needle} declared"));
            return Some(StackProfile {
                schema: "testkit.stack/1".to_string(),
                language: "go".to_string(),
                framework: Some(framework.to_string()),
                detected_from: detected_from.clone(),
            });
        }
    }
    Some(StackProfile {
        schema: "testkit.stack/1".to_string(),
        language: "go".to_string(),
        framework: None,
        detected_from: detected_from.clone(),
    })
}

fn detect_from_gradle(root: &Path, detected_from: &mut Vec<String>) -> Option<StackProfile> {
    let manifest = read_manifest(root, "build.gradle")
        .or_else(|| read_manifest(root, "build.gradle.kts"))?;
    detected_from.push("gradle build script".to_string());
    if manifest.contains("com.android") {
        detected_from.push("com.android plugin".to_string());
        return Some(StackProfile {
            schema: "testkit.stack/1".to_string(),
            language: "kotlin/java".to_string(),
            framework: Some("android".to_string()),
            detected_from: detected_from.clone(),
        });
    }
    if manifest.contains("spring-boot") || manifest.contains("org.springframework.boot") {
        detected_from.push("spring-boot declared".to_string());
        return Some(StackProfile {
            schema: "testkit.stack/1".to_string(),
            language: "java/kotlin".to_string(),
            framework: Some("spring".to_string()),
            detected_from: detected_from.clone(),
        });
    }
    Some(StackProfile {
        schema: "testkit.stack/1".to_string(),
        language: "java/kotlin".to_string(),
        framework: None,
        detected_from: detected_from.clone(),
    })
}

fn has_extension_dir(root: &Path, extension: &str) -> bool {
    fs::read_dir(root)
        .map(|entries| {
            entries
                .flatten()
                .any(|entry| {
                    entry
                        .path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| ext == extension)
                        .unwrap_or(false)
                })
        })
        .unwrap_or(false)
}


// ---------------------------------------------------------------------------
// Native machine mapper — bundled, no installs
// ---------------------------------------------------------------------------
//
// The grammars ship inside the binary as deterministic line/structure
// rules for the common stacks (Rust, TypeScript/JavaScript, Python, Go).
// No node, no web-tree-sitter, no per-project install: `testkit map`
// works on a fresh clone. It extracts surfaces (routes, handlers,
// commands, models, exported functions) AND findings — the bug-shaped
// patterns a pass/fail scenario never sees: empty catch blocks,
// swallowed errors, mock/fake/sample data in production paths, TODO
// stubs, empty function bodies, panic paths (unwrap/expect) outside
// tests. Findings are map nodes of kind `finding`; the agent triages
// them into invariants or fixes. A clean scenario run over dirty code
// is not proof, and the map now says so.

use std::collections::BTreeMap;

use testkit_core::semantic_map::{MapCoverage, MapNode, UnresolvedPath};
use testkit_core::MapAuthor;

const SKIP_DIRS: [&str; 10] = [
    ".git", ".testkit", "target", "node_modules", ".next", "dist", "build",
    "__pycache__", ".venv", "vendor",
];
const SOURCE_EXTS: [&str; 9] = ["rs", "ts", "tsx", "js", "jsx", "mjs", "py", "go", "java"];

fn walk_source_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if !SKIP_DIRS.contains(&name.as_str()) && !name.starts_with('.') {
                    stack.push(path);
                }
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| SOURCE_EXTS.contains(&e))
                .unwrap_or(false)
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn source_counts(root: &Path) -> BTreeMap<&'static str, usize> {
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for file in walk_source_files(root) {
        let lang = match file.extension().and_then(|e| e.to_str()) {
            Some("rs") => "rust",
            Some("ts") | Some("tsx") => "typescript",
            Some("js") | Some("jsx") | Some("mjs") => "javascript",
            Some("py") => "python",
            Some("go") => "go",
            _ => continue,
        };
        *counts.entry(lang).or_default() += 1;
    }
    counts
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn is_test_path(rel_path: &str) -> bool {
    rel_path.contains("test")
        || rel_path.contains("spec")
        || rel_path.contains("__tests__")
        || rel_path.contains("fixtures")
        || rel_path.contains("examples/")
}

/// Run the bundled native mapper. `None` only when the project has no
/// recognizable source files at all.
fn run_native_mapper(root: &Path) -> Option<SemanticMap> {
    let files = walk_source_files(root);
    if files.is_empty() {
        return None;
    }
    let mut nodes: Vec<MapNode> = Vec::new();
    let mut unresolved: Vec<UnresolvedPath> = Vec::new();
    let mut parsed = 0usize;
    let mut seq = 0usize;
    fn push(nodes: &mut Vec<MapNode>, seq: &mut usize, kind: &str, name: String, path: &str, detail: String) {
        *seq += 1;
        nodes.push(MapNode {
            id: format!("n{seq}"),
            kind: kind.to_string(),
            name,
            path: Some(path.to_string()),
            detail,
        });
    }

    for file in &files {
        let path = rel(root, file);
        let Ok(text) = fs::read_to_string(file) else {
            unresolved.push(UnresolvedPath {
                path: path.clone(),
                reason: "unreadable or non-UTF8".to_string(),
            });
            continue;
        };
        parsed += 1;
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        let test = is_test_path(&path);

        // File-convention routes (Next.js app/pages, SvelteKit).
        if (path.contains("/app/") || path.starts_with("app/"))
            && (path.ends_with("route.ts") || path.ends_with("route.js"))
        {
            push(&mut nodes, &mut seq, "route", path.clone(), &path, "route handler file".into());
        }
        if path.contains("pages/api/") {
            push(&mut nodes, &mut seq, "route", path.clone(), &path, "pages api route".into());
        }

        for (index, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            let lineno = index + 1;
            let at = format!("{path}:{lineno}");

            // --- surfaces ---
            match ext {
                "rs" => {
                    if let Some(name) = capture_after(trimmed, "pub fn ")
                        .or_else(|| capture_after(trimmed, "pub async fn "))
                    {
                        push(&mut nodes, &mut seq, "handler", name, &path, at.clone());
                    } else if let Some(name) = capture_after(trimmed, "pub struct ")
                        .or_else(|| capture_after(trimmed, "pub enum "))
                    {
                        push(&mut nodes, &mut seq, "model", name, &path, at.clone());
                    }
                }
                "ts" | "tsx" | "js" | "jsx" | "mjs" => {
                    if let Some(name) = capture_after(trimmed, "export async function ")
                        .or_else(|| capture_after(trimmed, "export function "))
                        .or_else(|| capture_after(trimmed, "export const "))
                    {
                        let kind = if ["GET", "POST", "PUT", "PATCH", "DELETE"].contains(&name.as_str()) {
                            "route"
                        } else {
                            "handler"
                        };
                        push(&mut nodes, &mut seq, kind, name, &path, at.clone());
                    }
                    if trimmed.contains("app.get(") || trimmed.contains("app.post(")
                        || trimmed.contains("router.get(") || trimmed.contains("router.post(")
                    {
                        push(&mut nodes, &mut seq, "route", trimmed.chars().take(80).collect(), &path, at.clone());
                    }
                }
                "py" => {
                    if let Some(name) = capture_after(trimmed, "def ")
                        .or_else(|| capture_after(trimmed, "async def "))
                    {
                        push(&mut nodes, &mut seq, "handler", name, &path, at.clone());
                    } else if let Some(name) = capture_after(trimmed, "class ") {
                        push(&mut nodes, &mut seq, "model", name, &path, at.clone());
                    }
                    if trimmed.starts_with("@app.") || trimmed.starts_with("@router.") {
                        push(&mut nodes, &mut seq, "route", trimmed.to_string(), &path, at.clone());
                    }
                }
                "go" => {
                    if let Some(name) = capture_after(trimmed, "func ") {
                        push(&mut nodes, &mut seq, "handler", name, &path, at.clone());
                    }
                }
                _ => {}
            }

            // --- findings: bug-shaped code scenarios don't catch ---
            if test {
                continue;
            }
            let lower = trimmed.to_lowercase();
            let finding = |nodes: &mut Vec<MapNode>, what: &str, seq: &mut usize| {
                *seq += 1;
                nodes.push(MapNode {
                    id: format!("n{seq}"),
                    kind: "finding".to_string(),
                    name: format!("{what} at {at}"),
                    path: Some(path.clone()),
                    detail: trimmed.chars().take(120).collect(),
                });
            };
            if (trimmed.contains("catch") && (trimmed.ends_with("{}") || trimmed.contains("catch {}") || trimmed.contains("catch { }")))
                || trimmed == "except:"
                || trimmed.starts_with("except Exception: pass")
                || lower.contains("catch (e) {}")
            {
                finding(&mut nodes, "empty catch / swallowed error", &mut seq);
            }
            if trimmed.contains(".catch(() => {})") || trimmed.contains(".catch(() => null)") {
                finding(&mut nodes, "promise error swallowed", &mut seq);
            }
            if lower.contains("todo") || lower.contains("fixme") || lower.contains("unimplemented!()") || lower.contains("todo!()") {
                finding(&mut nodes, "unfinished stub (TODO/FIXME)", &mut seq);
            }
            if ["mockdata","sampledata","fakedata","dummydata", "fake data", "sample data", "dummy data", "placeholder data", "lorem ipsum"]
                .iter().any(|needle| lower.contains(needle))
            {
                finding(&mut nodes, "mock/fake/sample data in production path", &mut seq);
            }
            if ext == "rs" && (trimmed.contains(".unwrap()") || trimmed.contains(".expect("))
                && !path.contains("main.rs")
            {
                finding(&mut nodes, "panic path (unwrap/expect) outside tests", &mut seq);
            }
            if (trimmed.contains("=> {}") || trimmed.ends_with("() {}") || trimmed == "pass")
                && !trimmed.starts_with("//")
            {
                finding(&mut nodes, "empty body — loop/function that does nothing", &mut seq);
            }
            // Broader bug-shape table: fake surfaces, security holes,
            // iteration/perf traps, type-safety escapes, debug leftovers.
            const PATTERNS: &[(&[&str], &str)] = &[
                (&["jsonplaceholder", "reqres.in", "mockapi", "faker.", "example.com/api", "localhost:", "127.0.0.1:"], "fake/hardcoded API endpoint in production path"),
                (&["settimeout(() => {},", "settimeout(resolve", "await sleep(", "await new promise(r => settimeout"], "fake async delay simulating work"),
                (&["return [];", "return {};", "return null; //", "return true; //"], "stub return — handler may fake success"),
                (&["eval(", "new function(", "dangerouslysetinnerhtml", ".innerhtml =", "document.write("], "code/HTML injection sink"),
                (&["access-control-allow-origin: *", "cors({ origin: true", "origin: '*'", "origin: \"*\""], "permissive CORS"),
                (&["rejectunauthorized: false", "verify=false", "ssl_verify=false", "insecureskipverify"], "TLS verification disabled"),
                (&["md5(", "sha1(", "math.random()"], "weak crypto/randomness (check if security-relevant)"),
                (&["password =", "api_key =", "apikey =", "secret =", "token = \"", "bearer "], "possible hardcoded secret"),
                (&["query(`", "execute(f\"", "execute(\"select", "+ req.", "${req."], "SQL built by string interpolation"),
                (&["await "], "placeholder-never"), // replaced below for loop check
                (&["console.log(", "console.debug(", "dbg!(", "println!(\"debug", "print("], "debug output left in production path"),
                (&[": any", "as any", "@ts-ignore", "@ts-nocheck", "eslint-disable", "# type: ignore", "unsafe {"], "type/lint safety escape"),
                (&["setinterval("], "interval without visible cleanup (check clearInterval)"),
                (&[".findmany(", ".find_all(", "select * from"], "unbounded query — no limit/pagination visible"),
                (&["while (true)", "while true:", "loop {"], "unbounded loop — check exit condition"),
                (&["process.exit(", "os._exit"], "hard process exit in library/handler path"),
                (&["catch (err) { console", "catch (e) { console"], "error logged and swallowed — caller sees success"),
                (&["res.json({ success: true", "return { success: true", "status: \"ok\" }"], "hardcoded success response — verify real work happened"),
                (&["// temporary", "// hack", "// workaround", "// for now", "hardcoded"], "temporary/hardcoded marker"),
                (&["fetch(\"/api/", "fetch('/api/", "axios.get(\"/api/", "axios.post(\"/api/"], "client calls API route — cross-check route exists"),
            ];
            for (needles, what) in PATTERNS {
                if *what == "placeholder-never" {
                    continue;
                }
                if needles.iter().any(|n| lower.contains(n)) {
                    // print( is idiomatic in Python CLIs; only flag JS/Rust debug.
                    if *what == "debug output left in production path" && ext == "py" {
                        continue;
                    }
                    finding(&mut nodes, what, &mut seq);
                }
            }
            // Iteration traps need line context: await inside a loop body
            // (serial N+1) and unbounded recursion hints.
            if trimmed.starts_with("await ") || trimmed.contains("= await ") {
                let prev = text.lines().nth(index.saturating_sub(1)).unwrap_or("");
                if prev.contains("for (") || prev.contains("for ") || prev.contains(".map(")
                    || prev.contains("while") || prev.trim().ends_with('{') && prev.contains("for")
                {
                    finding(&mut nodes, "await inside loop — serial N+1 iteration", &mut seq);
                }
            }
        }
    }

    // Cross-file checks no single line can see: client calls to routes
    // that don't exist (fake routes), auth endpoints with no rate limit
    // or auth guard anywhere in the file.
    {
        let route_files: Vec<String> = files.iter().map(|f| rel(root, f)).collect();
        for file in &files {
            let path = rel(root, file);
            if is_test_path(&path) {
                continue;
            }
            let Ok(text) = fs::read_to_string(file) else { continue };
            let lower_text = text.to_lowercase();
            for cap in text.split("/api/").skip(1) {
                let segment: String = cap.chars().take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_').collect();
                if segment.is_empty() {
                    continue;
                }
                let exists = route_files.iter().any(|r| {
                    (r.contains(&format!("api/{segment}/")) || r.contains(&format!("api/{segment}.")))
                        && (r.ends_with("route.ts") || r.ends_with("route.js") || r.contains("pages/api/"))
                });
                if !exists && (path.ends_with(".tsx") || path.ends_with(".ts") || path.ends_with(".jsx")) {
                    seq += 1;
                    nodes.push(MapNode {
                        id: format!("n{seq}"),
                        kind: "finding".to_string(),
                        name: format!("fake route — client calls /api/{segment} but no route file exists (called from {path})"),
                        path: Some(path.clone()),
                        detail: format!("/api/{segment}"),
                    });
                }
            }
            let is_route = path.ends_with("route.ts") || path.ends_with("route.js") || path.contains("pages/api/");
            if is_route
                && (path.contains("auth") || path.contains("login") || path.contains("signup") || path.contains("password"))
                && !lower_text.contains("ratelimit")
                && !lower_text.contains("rate-limit")
                && !lower_text.contains("rate_limit")
                && !lower_text.contains("limiter")
            {
                seq += 1;
                nodes.push(MapNode {
                    id: format!("n{seq}"),
                    kind: "finding".to_string(),
                    name: format!("auth endpoint with no rate limiting visible at {path}"),
                    path: Some(path.clone()),
                    detail: "brute-force surface".to_string(),
                });
            }
            if is_route
                && !lower_text.contains("auth")
                && !lower_text.contains("session")
                && !lower_text.contains("token")
                && !lower_text.contains("public")
            {
                seq += 1;
                nodes.push(MapNode {
                    id: format!("n{seq}"),
                    kind: "finding".to_string(),
                    name: format!("route with no auth/session check visible at {path}"),
                    path: Some(path.clone()),
                    detail: "verify this route is meant to be public".to_string(),
                });
            }
        }
    }

    let findings = nodes.iter().filter(|n| n.kind == "finding").count();
    if findings > 0 {
        println!("Findings: {findings} bug-shaped pattern(s) — empty catches, stubs, mock data, panic paths. See kind=finding nodes in map.machine.json; triage into invariants or fixes.");
    }
    Some(SemanticMap {
        schema: MAP_VERSION.to_string(),
        author: MapAuthor::Machine {
            extractor: "testkit-native".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
        generated_at: chrono::Utc::now(),
        nodes,
        edges: Vec::new(),
        coverage: MapCoverage {
            files_scanned: files.len(),
            files_parsed: parsed,
            unresolved,
        },
    })
}

/// First identifier after `prefix`, when the line starts with it.
fn capture_after(line: &str, prefix: &str) -> Option<String> {
    let rest = line.strip_prefix(prefix)?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_project(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "testkit-map-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn detects_nextjs_from_package_json() {
        let root = temp_project("next");
        fs::write(
            root.join("package.json"),
            r#"{ "dependencies": { "next": "15.1.0", "react": "19.0.0" } }"#,
        )
        .unwrap();
        let stack = detect_stack(&root);
        assert_eq!(stack.framework.as_deref(), Some("nextjs"));
        assert!(stack.detected_from.iter().any(|line| line.contains("next declared")));
    }

    #[test]
    fn prefers_the_most_specific_framework_signature() {
        let root = temp_project("nest");
        fs::write(
            root.join("package.json"),
            r#"{ "dependencies": { "@nestjs/core": "10.0.0", "express": "4.19.0" } }"#,
        )
        .unwrap();
        let stack = detect_stack(&root);
        assert_eq!(stack.framework.as_deref(), Some("nestjs"));
    }

    #[test]
    fn detects_fastapi_from_python_manifest() {
        let root = temp_project("fastapi");
        fs::write(
            root.join("requirements.txt"),
            "fastapi==0.115.0\nuvicorn==0.30.0\n",
        )
        .unwrap();
        let stack = detect_stack(&root);
        assert_eq!(stack.framework.as_deref(), Some("fastapi"));
        assert_eq!(stack.language, "python");
    }

    #[test]
    fn bare_package_json_does_not_shadow_cargo() {
        let root = temp_project("polyglot");
        fs::write(root.join("package.json"), r#"{ "name": "meta" }"#).unwrap();
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn go() {}").unwrap();
        let stack = detect_stack(&root);
        assert_eq!(stack.language, "rust");
    }

    #[test]
    fn native_mapper_finds_surfaces_and_findings() {
        let root = temp_project("native");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"),
            "pub fn run() { let x: Option<i32> = None; x.unwrap(); }\n// TODO: finish\npub struct Thing;\n").unwrap();
        fs::write(root.join("src/app.ts"),
            "export async function GET() { try { go(); } catch {} }\nconst mockData = [];\n").unwrap();
        let map = run_native_mapper(&root).expect("map");
        assert!(map.nodes.iter().any(|n| n.kind == "handler" && n.name == "run"));
        assert!(map.nodes.iter().any(|n| n.kind == "route" && n.name == "GET"));
        let findings: Vec<_> = map.nodes.iter().filter(|n| n.kind == "finding").collect();
        assert!(findings.len() >= 3, "findings: {findings:?}");
        assert_eq!(map.coverage.files_parsed, 2);
    }

    #[test]
    fn unknown_stack_reports_no_framework_without_failing() {
        let root = temp_project("empty");
        let stack = detect_stack(&root);
        assert_eq!(stack.framework, None);
        assert_eq!(stack.language, "unknown");
    }
}
