//! Talking to macOS Spotlight: enumerate its processes, sample their CPU, run
//! `fs_usage` to see what they are touching, and read index status.
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

use std::collections::HashMap;
use std::io::BufRead;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use libproc::proc_pid;
use libproc::processes::{ProcFilter, pids_by_type};
use libproc::task_info::TaskAllInfo;

/// Process names that make up Spotlight's indexing pipeline.
pub const SPOTLIGHT_PROCS: &[&str] = &[
    "corespotlightd",
    "mds",
    "mds_stores",
    "mdworker",
    "mdworker_shared",
    "mdbulkimport",
    "mdsync",
];

/// A Spotlight process and its instantaneous CPU usage.
#[derive(Debug, Clone)]
pub struct ProcCpu {
    pub pid: i32,
    pub name: String,
    pub cpu_percent: f64,
}

fn comm_of(info: &TaskAllInfo) -> String {
    let bytes: Vec<u8> = info
        .pbsd
        .pbi_comm
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn cpu_ns(pid: i32) -> Option<u64> {
    let info = proc_pid::pidinfo::<TaskAllInfo>(pid, 0).ok()?;
    Some(info.ptinfo.pti_total_user + info.ptinfo.pti_total_system)
}

/// Current Spotlight pids paired with their process names.
#[must_use]
pub fn spotlight_pids() -> Vec<(i32, String)> {
    let Ok(pids) = pids_by_type(ProcFilter::All) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for pid in pids {
        let pid = pid as i32;
        if pid <= 0 {
            continue;
        }
        if let Ok(info) = proc_pid::pidinfo::<TaskAllInfo>(pid, 0) {
            let name = comm_of(&info);
            if SPOTLIGHT_PROCS.contains(&name.as_str()) {
                out.push((pid, name));
            }
        }
    }
    out
}

fn snapshot() -> HashMap<i32, (String, u64)> {
    spotlight_pids()
        .into_iter()
        .filter_map(|(pid, name)| cpu_ns(pid).map(|ns| (pid, (name, ns))))
        .collect()
}

/// Sample per-process Spotlight CPU over `interval`. Blocks for `interval`.
///
/// Returns one [`ProcCpu`] per process that used measurable CPU, sorted
/// busiest-first. A process that appeared mid-interval has its contribution
/// capped at the wall-clock window so a freshly spawned worker cannot report an
/// absurd percentage.
#[must_use]
pub fn sample(interval: Duration) -> Vec<ProcCpu> {
    let first = snapshot();
    let start = Instant::now();
    thread::sleep(interval);
    let wall_ns = start.elapsed().as_nanos().max(1) as u64;
    let second = snapshot();

    let mut out = Vec::new();
    for (pid, (name, end_ns)) in second {
        let delta = first.get(&pid).map_or_else(
            || end_ns.min(wall_ns),
            |(_, start_ns)| end_ns.saturating_sub(*start_ns),
        );
        if delta == 0 {
            continue;
        }
        out.push(ProcCpu {
            pid,
            name,
            cpu_percent: (delta as f64 / wall_ns as f64) * 100.0,
        });
    }
    out.sort_by(|a, b| b.cpu_percent.total_cmp(&a.cpu_percent));
    out
}

/// Aggregate Spotlight CPU percent over `interval` (sum across all processes).
#[must_use]
pub fn aggregate_cpu_percent(interval: Duration) -> f64 {
    sample(interval).iter().map(|p| p.cpu_percent).sum()
}

/// `mdutil -s /` index status, trimmed.
#[must_use]
pub fn mdutil_status() -> String {
    Command::new("mdutil")
        .args(["-s", "/"])
        .output()
        .map_or_else(
            |_| "(mdutil unavailable)".into(),
            |o| String::from_utf8_lossy(&o.stdout).trim().to_string(),
        )
}

/// Run `fs_usage` filtered to `pids` for `dur`, returning captured stdout lines.
///
/// Requires root; on a non-root process the spawn fails with EPERM and the
/// error is surfaced to the caller.
pub fn run_fs_usage(pids: &[i32], dur: Duration) -> Result<Vec<String>> {
    if pids.is_empty() {
        return Ok(Vec::new());
    }
    let mut cmd = Command::new("fs_usage");
    cmd.arg("-w").arg("-f").arg("filesys");
    for pid in pids {
        cmd.arg(pid.to_string());
    }
    cmd.stdout(Stdio::piped())
        .stderr(Stdio::null())
        .stdin(Stdio::null());

    let mut child = cmd.spawn().context("spawning fs_usage (requires root)")?;
    let stdout = child.stdout.take().context("capturing fs_usage stdout")?;

    let (tx, rx) = mpsc::channel();
    let reader = thread::spawn(move || {
        let buf = std::io::BufReader::new(stdout);
        for line in buf.lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });

    thread::sleep(dur);
    let _ = child.kill();
    let _ = child.wait();
    let _ = reader.join();

    let mut lines = Vec::new();
    while let Ok(line) = rx.try_recv() {
        lines.push(line);
    }
    Ok(lines)
}
