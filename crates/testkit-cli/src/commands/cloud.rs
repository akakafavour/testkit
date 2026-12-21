//! `testkit verify --cloud` — run verification in a disposable sandbox.
//!
//! Provider-agnostic by design: [`SandboxProvider`] is the seam E2B / BYO
//! sandbox adapters implement later. Daytona is the first real adapter
//! (REST API for lifecycle + toolbox proxy for files/process). A local fake
//! provider (`TESTKIT_SANDBOX_PROVIDER=fake`) exercises the whole flow in a
//! temp directory for tests and offline smoke runs — it is labelled fake in
//! output and never presented as cloud proof.
//!
//! Safety contract:
//! - Snapshot respects `.gitignore` (via `git ls-files`) and always excludes
//!   secret-shaped files (`.env*`, keys, credentials), `.git`, build output,
//!   and prior receipts/evidence.
//! - Sandbox is destroyed on every path, success or failure (RAII guard).
//! - Timeout and estimated-cost caps are checked before creation.
//! - Missing `DAYTONA_API_KEY` fails loudly; nothing fakes success.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use reqwest::blocking::Client;
use serde_json::{json, Value};

pub const DEFAULT_TIMEOUT_SECS: u64 = 600;
pub const DEFAULT_MAX_COST_USD: f64 = 0.50;
/// Daytona list price for 2 vCPU / 4 GiB class, USD per hour (Dec 2026).
const DEFAULT_RATE_USD_PER_HOUR: f64 = 0.166;
const MAX_FILES: usize = 5_000;
const MAX_TOTAL_BYTES: u64 = 50 * 1024 * 1024;
const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;
const REMOTE_DIR: &str = "/tmp/testkit-project";
const REMOTE_TAR: &str = "/tmp/testkit-snapshot.tar";
const REMOTE_RECEIPTS_TAR: &str = "/tmp/testkit-receipts.tar";

#[derive(Debug, Clone)]
pub struct SandboxSpec {
    pub cpu: u32,
    pub memory_gib: u32,
    pub disk_gib: u32,
    pub timeout: Duration,
}

impl Default for SandboxSpec {
    fn default() -> Self {
        Self { cpu: 2, memory_gib: 4, disk_gib: 10, timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The provider seam. Implementations: Daytona (real), Fake (local temp dir).
/// E2B / bring-your-own-sandbox adapters implement this same trait.
pub trait SandboxProvider {
    fn name(&self) -> &'static str;
    fn create(&mut self, spec: &SandboxSpec) -> Result<String>;
    fn upload_file(&mut self, sandbox: &str, remote_path: &str, bytes: &[u8]) -> Result<()>;
    fn exec(&mut self, sandbox: &str, command: &str, timeout: Duration) -> Result<ExecOutput>;
    fn download_file(&mut self, sandbox: &str, remote_path: &str) -> Result<Vec<u8>>;
    fn destroy(&mut self, sandbox: &str) -> Result<()>;
}

/// RAII guard: destroy runs even when the flow errors or panics unwinds.
struct SandboxGuard<'a, P: SandboxProvider> {
    provider: &'a mut P,
    id: Option<String>,
}

impl<P: SandboxProvider> SandboxGuard<'_, P> {
    fn destroy_now(&mut self) -> Result<()> {
        match self.id.take() {
            Some(id) => self.provider.destroy(&id),
            None => Ok(()),
        }
    }
}

impl<P: SandboxProvider> Drop for SandboxGuard<'_, P> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            let _ = self.provider.destroy(&id);
        }
    }
}

// ---------------------------------------------------------------------------
// Snapshot
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotFile {
    pub rel_path: PathBuf,
    pub bytes: Vec<u8>,
    pub executable: bool,
}

fn is_secret_path(rel: &Path) -> bool {
    let name = rel.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    name == ".env"
        || name.starts_with(".env.")
        || name.ends_with(".pem")
        || name.ends_with(".key")
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
        || name.contains("credentials")
        || name.contains("secret")
        || rel.components().any(|c| {
            matches!(c.as_os_str().to_str(), Some(".git" | ".ssh" | ".aws" | ".gnupg"))
        })
}

fn is_excluded(rel: &Path) -> bool {
    if is_secret_path(rel) {
        return true;
    }
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    if parts.iter().any(|p| matches!(p.as_str(), "target" | "node_modules" | ".git")) {
        return true;
    }
    // Prior proof never uploads: receipts/evidence/scratch are outputs.
    if parts.len() >= 2
        && parts[0] == ".testkit"
        && matches!(parts[1].as_str(), "receipts" | "evidence" | "scratch")
    {
        return true;
    }
    parts.first().map(|p| p == ".testkit-bin").unwrap_or(false)
}

/// Collect project files respecting .gitignore when git is available.
pub fn collect_snapshot(root: &Path) -> Result<Vec<SnapshotFile>> {
    let listed = git_listed_files(root).unwrap_or_else(|| walk_files(root));
    let mut files = Vec::new();
    let mut total: u64 = 0;
    for rel in listed {
        if is_excluded(&rel) {
            continue;
        }
        let abs = root.join(&rel);
        let meta = match fs::metadata(&abs) {
            Ok(m) if m.is_file() => m,
            _ => continue,
        };
        if meta.len() > MAX_FILE_BYTES {
            bail!("snapshot file {} is {} bytes (cap {}); refusing to upload", rel.display(), meta.len(), MAX_FILE_BYTES);
        }
        total += meta.len();
        if total > MAX_TOTAL_BYTES {
            bail!("snapshot exceeds {} bytes cap; refusing to upload", MAX_TOTAL_BYTES);
        }
        if files.len() >= MAX_FILES {
            bail!("snapshot exceeds {} files cap; refusing to upload", MAX_FILES);
        }
        let bytes = fs::read(&abs).with_context(|| format!("reading {}", abs.display()))?;
        #[cfg(unix)]
        let executable = {
            use std::os::unix::fs::PermissionsExt;
            meta.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let executable = false;
        files.push(SnapshotFile { rel_path: rel, bytes, executable });
    }
    files.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Ok(files)
}

fn git_listed_files(root: &Path) -> Option<Vec<PathBuf>> {
    let out = Command::new("git")
        .args(["-C"])
        .arg(root)
        .args(["ls-files", "-co", "--exclude-standard", "-z"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut seen = BTreeSet::new();
    let mut files = Vec::new();
    for chunk in out.stdout.split(|b| *b == 0) {
        if chunk.is_empty() {
            continue;
        }
        let rel = PathBuf::from(String::from_utf8_lossy(chunk).to_string());
        if seen.insert(rel.clone()) {
            files.push(rel);
        }
    }
    Some(files)
}

fn walk_files(root: &Path) -> Vec<PathBuf> {
    fn rec(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(rel) = path.strip_prefix(root) else { continue };
            if is_excluded(rel) {
                continue;
            }
            if path.is_dir() {
                rec(&path, root, out);
            } else if path.is_file() {
                out.push(rel.to_path_buf());
            }
        }
    }
    let mut out = Vec::new();
    rec(root, root, &mut out);
    out
}

// ---------------------------------------------------------------------------
// Minimal ustar writer/reader (no new dependencies)
// ---------------------------------------------------------------------------

pub fn make_tar(files: &[SnapshotFile]) -> Vec<u8> {
    let mut tar = Vec::new();
    for f in files {
        let name = f.rel_path.to_string_lossy().replace('\\', "/");
        write_tar_entry(&mut tar, &name, &f.bytes, if f.executable { 0o755 } else { 0o644 });
    }
    tar.extend_from_slice(&[0u8; 1024]);
    tar
}

fn write_tar_entry(tar: &mut Vec<u8>, name: &str, bytes: &[u8], mode: u32) {
    let mut header = [0u8; 512];
    let name_bytes = name.as_bytes();
    let (prefix, short): (&[u8], &[u8]) = if name_bytes.len() > 100 {
        // ustar prefix split at a '/' within limits; snapshot paths are short
        // in practice, and collect_snapshot caps keep this sane.
        let split = name_bytes[..name_bytes.len().min(155)]
            .iter()
            .rposition(|b| *b == b'/')
            .unwrap_or(0);
        (&name_bytes[..split], &name_bytes[split + 1..])
    } else {
        (&[], name_bytes)
    };
    header[..short.len().min(100)].copy_from_slice(&short[..short.len().min(100)]);
    put_octal(&mut header[100..108], mode as u64);
    put_octal(&mut header[108..116], 0);
    put_octal(&mut header[116..124], 0);
    put_octal(&mut header[124..136], bytes.len() as u64);
    put_octal(&mut header[136..148], 0);
    header[156] = b'0';
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    if !prefix.is_empty() {
        header[345..345 + prefix.len().min(155)]
            .copy_from_slice(&prefix[..prefix.len().min(155)]);
    }
    for b in &mut header[148..156] {
        *b = b' ';
    }
    let checksum: u32 = header.iter().map(|b| *b as u32).sum();
    let cs = format!("{:06o}\0 ", checksum);
    header[148..156].copy_from_slice(cs.as_bytes());
    tar.extend_from_slice(&header);
    tar.extend_from_slice(bytes);
    let pad = (512 - (bytes.len() % 512)) % 512;
    tar.extend(std::iter::repeat(0u8).take(pad));
}

fn put_octal(field: &mut [u8], value: u64) {
    let s = format!("{:0width$o}\0", value, width = field.len() - 1);
    field.copy_from_slice(s.as_bytes());
}

/// Extract `run_*.json` receipts from a tar produced inside the sandbox.
pub fn extract_receipts(tar: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    while offset + 512 <= tar.len() {
        let header = &tar[offset..offset + 512];
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let name = cstr(&header[..100]);
        let prefix = cstr(&header[345..500]);
        let full = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        let size = usize::from_str_radix(cstr(&header[124..136]).trim(), 8).unwrap_or(0);
        let data_start = offset + 512;
        let data_end = (data_start + size).min(tar.len());
        let base = full.rsplit('/').next().unwrap_or("");
        if full.contains(".testkit/receipts/") && base.starts_with("run_") && base.ends_with(".json") {
            out.push((base.to_string(), tar[data_start..data_end].to_vec()));
        }
        offset = data_start + size.div_ceil(512) * 512;
    }
    out
}

fn cstr(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_string()
}

// ---------------------------------------------------------------------------
// Daytona adapter (REST lifecycle + toolbox proxy)
// ---------------------------------------------------------------------------

pub struct DaytonaProvider {
    client: Client,
    api_key: String,
    api_url: String,
    toolbox_url: Option<String>,
}

impl DaytonaProvider {
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("DAYTONA_API_KEY").map_err(|_| {
            anyhow::anyhow!(
                "DAYTONA_API_KEY is not set. Create a free Daytona account, \
                 generate an API key in the dashboard, and export DAYTONA_API_KEY. \
                 Or run `testkit verify --local`."
            )
        })?;
        if api_key.trim().is_empty() {
            bail!("DAYTONA_API_KEY is empty");
        }
        let api_url = std::env::var("DAYTONA_API_URL")
            .unwrap_or_else(|_| "https://app.daytona.io/api".to_string())
            .trim_end_matches('/')
            .to_string();
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .context("building HTTP client")?;
        Ok(Self { client, api_key, api_url, toolbox_url: None })
    }

    fn api(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
        self.client
            .request(method, format!("{}{}", self.api_url, path))
            .bearer_auth(&self.api_key)
    }

    fn toolbox(&mut self, sandbox: &str) -> Result<String> {
        if let Some(url) = &self.toolbox_url {
            return Ok(format!("{}/{}", url.trim_end_matches('/'), sandbox));
        }
        let resp = self
            .api(reqwest::Method::GET, &format!("/sandbox/{sandbox}/toolbox-proxy-url"))
            .send()
            .context("requesting Daytona toolbox proxy URL")?;
        let value = json_or_err(resp, "toolbox-proxy-url")?;
        let url = value
            .get("url")
            .and_then(Value::as_str)
            .context("Daytona toolbox-proxy-url response had no url")?
            .to_string();
        self.toolbox_url = Some(url.clone());
        Ok(format!("{}/{}", url.trim_end_matches('/'), sandbox))
    }
}

fn json_or_err(resp: reqwest::blocking::Response, what: &str) -> Result<Value> {
    let status = resp.status();
    let text = resp.text().unwrap_or_default();
    if !status.is_success() {
        bail!("Daytona {what} failed: HTTP {status}: {}", truncate(&text, 500));
    }
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(&text).with_context(|| format!("parsing Daytona {what} response"))
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max { s.to_string() } else { format!("{}…", &s[..max]) }
}

impl SandboxProvider for DaytonaProvider {
    fn name(&self) -> &'static str {
        "daytona"
    }

    fn create(&mut self, spec: &SandboxSpec) -> Result<String> {
        // Ephemeral + auto-delete on stop: even if this process dies, the
        // sandbox does not linger billing.
        let body = json!({
            "ephemeral": true,
            "autoDeleteInterval": 0,
            "autoStopInterval": (spec.timeout.as_secs() / 60).max(1),
            "labels": { "purpose": "testkit-verify" },
            "resources": { "cpu": spec.cpu, "memory": spec.memory_gib, "disk": spec.disk_gib },
        });
        let resp = self
            .api(reqwest::Method::POST, "/sandbox")
            .json(&body)
            .send()
            .context("creating Daytona sandbox")?;
        let value = json_or_err(resp, "create sandbox")?;
        let id = value
            .get("id")
            .and_then(Value::as_str)
            .context("Daytona create response had no sandbox id")?
            .to_string();
        // Poll until started (or error), bounded by the run timeout.
        let deadline = Instant::now() + spec.timeout.min(Duration::from_secs(180));
        loop {
            let resp = self
                .api(reqwest::Method::GET, &format!("/sandbox/{id}"))
                .send()
                .context("polling Daytona sandbox state")?;
            let value = json_or_err(resp, "get sandbox")?;
            match value.get("state").and_then(Value::as_str).unwrap_or("") {
                "started" => return Ok(id),
                "error" | "build_failed" => {
                    let reason = value.get("errorReason").and_then(Value::as_str).unwrap_or("unknown");
                    let _ = self.destroy(&id);
                    bail!("Daytona sandbox entered error state: {reason}");
                }
                _ if Instant::now() > deadline => {
                    let _ = self.destroy(&id);
                    bail!("Daytona sandbox did not start within timeout");
                }
                _ => std::thread::sleep(Duration::from_secs(1)),
            }
        }
    }

    fn upload_file(&mut self, sandbox: &str, remote_path: &str, bytes: &[u8]) -> Result<()> {
        let base = self.toolbox(sandbox)?;
        let boundary = "----testkit-boundary-7d1a";
        let mut body = Vec::new();
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"files[0].path\"\r\n\r\n{remote_path}\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"files[0].file\"; filename=\"snapshot.tar\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let resp = self
            .client
            .post(format!("{base}/files/bulk-upload"))
            .bearer_auth(&self.api_key)
            .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
            .body(body)
            .send()
            .context("uploading snapshot to Daytona sandbox")?;
        let value = json_or_err(resp, "bulk-upload")?;
        if let Some(errors) = value.get("errors").and_then(Value::as_array) {
            if !errors.is_empty() {
                bail!("Daytona bulk-upload errors: {errors:?}");
            }
        }
        Ok(())
    }

    fn exec(&mut self, sandbox: &str, command: &str, timeout: Duration) -> Result<ExecOutput> {
        let base = self.toolbox(sandbox)?;
        let resp = self
            .client
            .post(format!("{base}/process/execute"))
            .bearer_auth(&self.api_key)
            .timeout(timeout + Duration::from_secs(30))
            .json(&json!({ "command": command, "timeout": timeout.as_secs() }))
            .send()
            .context("executing command in Daytona sandbox")?;
        let value = json_or_err(resp, "process/execute")?;
        Ok(ExecOutput {
            exit_code: value.get("exitCode").and_then(Value::as_i64).unwrap_or(-1) as i32,
            stdout: value.get("result").and_then(Value::as_str).unwrap_or("").to_string(),
            stderr: String::new(),
        })
    }

    fn download_file(&mut self, sandbox: &str, remote_path: &str) -> Result<Vec<u8>> {
        let base = self.toolbox(sandbox)?;
        let resp = self
            .client
            .get(format!("{base}/files/download"))
            .query(&[("path", remote_path)])
            .bearer_auth(&self.api_key)
            .send()
            .context("downloading receipts from Daytona sandbox")?;
        let status = resp.status();
        if !status.is_success() {
            bail!("Daytona download failed: HTTP {status}: {}", truncate(&resp.text().unwrap_or_default(), 500));
        }
        Ok(resp.bytes().context("reading downloaded receipts")?.to_vec())
    }

    fn destroy(&mut self, sandbox: &str) -> Result<()> {
        let resp = self
            .api(reqwest::Method::DELETE, &format!("/sandbox/{sandbox}"))
            .send()
            .context("destroying Daytona sandbox")?;
        let status = resp.status();
        if status.is_success() || status.as_u16() == 404 {
            Ok(())
        } else {
            bail!("Daytona destroy failed: HTTP {status}: {}", truncate(&resp.text().unwrap_or_default(), 500))
        }
    }
}

// ---------------------------------------------------------------------------
// Fake provider: same flow in a local temp dir (tests / offline smoke)
// ---------------------------------------------------------------------------

pub struct FakeProvider {
    pub root: PathBuf,
    pub destroyed: Vec<String>,
    pub fail_exec: bool,
}

impl FakeProvider {
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!("testkit-fake-sandbox-{}", std::process::id()));
        Self { root, destroyed: Vec::new(), fail_exec: false }
    }
}

impl SandboxProvider for FakeProvider {
    fn name(&self) -> &'static str {
        "fake"
    }
    fn create(&mut self, _spec: &SandboxSpec) -> Result<String> {
        fs::create_dir_all(&self.root)?;
        Ok("fake-1".to_string())
    }
    fn upload_file(&mut self, _sandbox: &str, remote_path: &str, bytes: &[u8]) -> Result<()> {
        let dest = self.root.join(remote_path.trim_start_matches('/'));
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, bytes)?;
        Ok(())
    }
    fn exec(&mut self, _sandbox: &str, command: &str, _timeout: Duration) -> Result<ExecOutput> {
        if self.fail_exec {
            bail!("fake exec failure (injected)");
        }
        // Rewrite absolute /tmp paths into the fake root.
        let rewritten = command.replace("/tmp/", &format!("{}/tmp/", self.root.display()));
        let out = Command::new("sh").arg("-c").arg(&rewritten).output()?;
        Ok(ExecOutput {
            exit_code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        })
    }
    fn download_file(&mut self, _sandbox: &str, remote_path: &str) -> Result<Vec<u8>> {
        Ok(fs::read(self.root.join(remote_path.trim_start_matches('/')))?)
    }
    fn destroy(&mut self, sandbox: &str) -> Result<()> {
        self.destroyed.push(sandbox.to_string());
        let _ = fs::remove_dir_all(&self.root);
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Orchestration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct CloudOptions {
    pub scenario: Option<String>,
    pub tag: Option<String>,
    pub limit: Option<usize>,
    pub fail_fast: bool,
    pub timeout_secs: u64,
    pub max_cost_usd: f64,
}

pub fn estimated_max_cost_usd(timeout_secs: u64) -> f64 {
    let rate = std::env::var("TESTKIT_CLOUD_RATE_USD_PER_HOUR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_RATE_USD_PER_HOUR);
    rate * (timeout_secs as f64 / 3600.0)
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Full cloud flow against any provider. Returns the remote verify exit code.
pub fn run_cloud<P: SandboxProvider>(
    provider: &mut P,
    root: &Path,
    opts: &CloudOptions,
) -> Result<i32> {
    if !root.join(".testkit").is_dir() {
        bail!("TestKit not initialized here. Run `testkit init` first.");
    }
    let timeout_secs = if opts.timeout_secs == 0 { DEFAULT_TIMEOUT_SECS } else { opts.timeout_secs };
    let max_cost = if opts.max_cost_usd <= 0.0 { DEFAULT_MAX_COST_USD } else { opts.max_cost_usd };
    let estimate = estimated_max_cost_usd(timeout_secs);
    if estimate > max_cost {
        bail!(
            "estimated max sandbox cost ${estimate:.3} exceeds cap ${max_cost:.2}; \
             lower --cloud-timeout or raise --cloud-max-cost-usd"
        );
    }

    let mut files = collect_snapshot(root)?;
    if files.is_empty() {
        bail!("snapshot is empty — nothing to verify");
    }
    // Ship the same testkit binary into the sandbox so receipts are produced
    // by the identical engine version. (Linux x86_64/aarch64 sandboxes; a
    // Windows/macOS host binary will fail loudly inside, never fake-pass.)
    let exe = std::env::current_exe().context("locating current testkit binary")?;
    let exe_bytes = fs::read(&exe).context("reading current testkit binary")?;
    files.push(SnapshotFile {
        rel_path: PathBuf::from(".testkit-bin/testkit"),
        bytes: exe_bytes,
        executable: true,
    });
    let tar = make_tar(&files);
    println!(
        "Cloud verify via {}: {} files, {:.1} KiB snapshot, timeout {}s, max est. cost ${:.3}",
        provider.name(),
        files.len(),
        tar.len() as f64 / 1024.0,
        timeout_secs,
        estimate
    );

    let spec = SandboxSpec { timeout: Duration::from_secs(timeout_secs), ..Default::default() };
    let started = Instant::now();
    let id = provider.create(&spec).context("creating sandbox")?;
    let mut guard = SandboxGuard { provider, id: Some(id.clone()) };
    let result = run_in_sandbox(&mut *guard.provider, &id, &tar, root, opts, timeout_secs);
    let destroy_result = guard.destroy_now();
    let elapsed = started.elapsed();
    println!(
        "Sandbox {id} destroyed after {:.1}s (est. cost ${:.4})",
        elapsed.as_secs_f64(),
        estimated_max_cost_usd(elapsed.as_secs().max(1))
    );
    destroy_result.context("destroying sandbox (it is ephemeral and auto-deletes on stop)")?;
    result
}

fn run_in_sandbox<P: SandboxProvider>(
    provider: &mut P,
    id: &str,
    tar: &[u8],
    root: &Path,
    opts: &CloudOptions,
    timeout_secs: u64,
) -> Result<i32> {
    provider.upload_file(id, REMOTE_TAR, tar).context("uploading snapshot")?;
    let mut verify_args = String::from("verify --local --heavy");
    if let Some(s) = &opts.scenario {
        verify_args.push_str(&format!(" --scenario {}", shell_quote(s)));
    }
    if let Some(t) = &opts.tag {
        verify_args.push_str(&format!(" --tag {}", shell_quote(t)));
    }
    if let Some(n) = opts.limit {
        verify_args.push_str(&format!(" --limit {n}"));
    }
    if opts.fail_fast {
        verify_args.push_str(" --fail-fast");
    }
    let command = format!(
        "mkdir -p {REMOTE_DIR} && tar -xf {REMOTE_TAR} -C {REMOTE_DIR} && \
         chmod +x {REMOTE_DIR}/.testkit-bin/testkit && cd {REMOTE_DIR} && \
         ./.testkit-bin/testkit {verify_args}; code=$?; \
         tar -cf {REMOTE_RECEIPTS_TAR} -C {REMOTE_DIR} .testkit/receipts 2>/dev/null || true; \
         exit $code"
    );
    let out = provider
        .exec(id, &command, Duration::from_secs(timeout_secs))
        .context("running testkit verify in sandbox")?;
    print!("{}", out.stdout);
    eprint!("{}", out.stderr);

    // Fetch receipts even when verify failed: failed proof is still proof.
    match provider.download_file(id, REMOTE_RECEIPTS_TAR) {
        Ok(bytes) => {
            let receipts = extract_receipts(&bytes);
            let dir = root.join(".testkit").join("receipts");
            fs::create_dir_all(&dir)?;
            let mut written = 0;
            for (name, content) in &receipts {
                let mut dest = dir.join(name);
                if dest.exists() {
                    dest = dir.join(format!("run_cloud-{}-{}", id, name.trim_start_matches("run_")));
                }
                fs::write(&dest, content)?;
                written += 1;
            }
            println!("Fetched {written} receipt(s) into {}", dir.display());
        }
        Err(e) => {
            eprintln!("warning: could not fetch receipts from sandbox: {e:#}");
            if out.exit_code == 0 {
                bail!("sandbox verify passed but receipts could not be fetched — not proven locally");
            }
        }
    }
    Ok(out.exit_code)
}

/// CLI entry: provider from env (`fake` for offline smoke, else Daytona).
pub fn run(root: &Path, opts: CloudOptions) -> Result<()> {
    let exit = match std::env::var("TESTKIT_SANDBOX_PROVIDER").as_deref() {
        Ok("fake") => {
            eprintln!("note: TESTKIT_SANDBOX_PROVIDER=fake — local mock, not cloud proof");
            run_cloud(&mut FakeProvider::new(), root, &opts)?
        }
        _ => run_cloud(&mut DaytonaProvider::from_env()?, root, &opts)?,
    };
    if exit != 0 {
        std::process::exit(exit);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_project(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("testkit-cloud-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(".testkit/scenarios")).unwrap();
        fs::create_dir_all(dir.join(".testkit/receipts")).unwrap();
        fs::write(dir.join("app.txt"), "hello").unwrap();
        fs::write(dir.join(".env"), "SECRET=1").unwrap();
        fs::write(dir.join("key.pem"), "secret").unwrap();
        fs::write(dir.join(".testkit/scenarios/a.json"), "{}").unwrap();
        fs::write(dir.join(".testkit/receipts/run_old.json"), "{}").unwrap();
        dir
    }

    #[test]
    fn snapshot_excludes_secrets_and_prior_receipts() {
        let dir = temp_project("snapshot");
        let files = collect_snapshot(&dir).unwrap();
        let names: Vec<String> = files.iter().map(|f| f.rel_path.to_string_lossy().to_string()).collect();
        assert!(names.iter().any(|n| n == "app.txt"), "{names:?}");
        assert!(!names.iter().any(|n| n.contains(".env")), "{names:?}");
        assert!(!names.iter().any(|n| n.ends_with(".pem")), "{names:?}");
        assert!(!names.iter().any(|n| n.contains("receipts")), "{names:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tar_roundtrip_receipts() {
        let files = vec![SnapshotFile {
            rel_path: PathBuf::from(".testkit/receipts/run_1.json"),
            bytes: b"{\"ok\":true}".to_vec(),
            executable: false,
        }];
        let tar = make_tar(&files);
        let receipts = extract_receipts(&tar);
        assert_eq!(receipts.len(), 1);
        assert_eq!(receipts[0].0, "run_1.json");
        assert_eq!(receipts[0].1, b"{\"ok\":true}");
    }

    #[test]
    fn cost_cap_blocks_before_create() {
        let dir = temp_project("cost");
        let mut fake = FakeProvider::new();
        let opts = CloudOptions { timeout_secs: 3600, max_cost_usd: 0.01, ..Default::default() };
        let err = run_cloud(&mut fake, &dir, &opts).unwrap_err();
        assert!(err.to_string().contains("exceeds cap"), "{err}");
        assert!(fake.destroyed.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sandbox_destroyed_on_exec_failure() {
        let dir = temp_project("destroy");
        let mut fake = FakeProvider::new();
        fake.fail_exec = true;
        let opts = CloudOptions::default();
        assert!(run_cloud(&mut fake, &dir, &opts).is_err());
        assert_eq!(fake.destroyed, vec!["fake-1".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_daytona_key_fails_loudly() {
        std::env::remove_var("DAYTONA_API_KEY");
        let err = DaytonaProvider::from_env().err().unwrap();
        assert!(err.to_string().contains("DAYTONA_API_KEY"), "{err}");
    }
}
