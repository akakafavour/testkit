//! `testkit doctor` — measure the host and state the safety limits.
//!
//! The user never declares RAM, CPU, or storage capacity. Doctor measures
//! the machine TestKit is running on — low-end laptop, mid-range desktop,
//! high-end workstation, VPS, or CI runner — and reports how hard TestKit
//! may push it, plus where heavier work should run instead.

use testkit_core::telemetry::HostProfile;

pub fn run(json: bool) -> anyhow::Result<()> {
    let host = HostProfile::detect();
    let envelope = host.default_envelope();

    if json {
        let payload = serde_json::json!({
            "host_class": host.class.label(),
            "cpu_cores": host.cpu_cores,
            "total_ram_mb": host.total_ram_mb,
            "available_ram_mb": host.available_ram_mb,
            "safe_load_workers_local": host.max_local_load_workers,
            "safe_load_workers_remote": host.max_remote_load_workers,
            "max_load_seconds": host.max_load_seconds,
            "process_timeout_seconds": host.process_timeout_seconds,
            "host_rss_ceiling_mb": host.host_rss_ceiling_mb,
            "default_envelope": {
                "max_cpu_percent": envelope.max_cpu_percent,
                "max_rss_mb": envelope.max_rss_mb,
            },
        });
        println!("{}", serde_json::to_string_pretty(&payload)?);
        return Ok(());
    }

    println!("TestKit doctor — measured host profile");
    println!(
        "  machine: {} ({} cores, {} MB RAM, {} MB available)",
        host.class.label(),
        host.cpu_cores,
        host.total_ram_mb,
        host.available_ram_mb
    );
    println!(
        "  safe load generation: {} workers against this machine, {} against a remote target, {}s windows",
        host.max_local_load_workers, host.max_remote_load_workers, host.max_load_seconds
    );
    println!(
        "  process safety: {}s timeout, stopped above {} MB RSS",
        host.process_timeout_seconds, host.host_rss_ceiling_mb
    );
    println!(
        "  default envelope: {:.0}% CPU, {} MB RAM (lowered to fit this host)",
        envelope.max_cpu_percent, envelope.max_rss_mb
    );
    println!(
        "  heavier proof belongs in the TestKit Cloud sandbox — or pass `testkit verify --heavy` to accept the load here explicitly."
    );
    Ok(())
}
