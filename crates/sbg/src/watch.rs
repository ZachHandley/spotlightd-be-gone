//! The `watch` daemon loop: sample Spotlight CPU, and on a sustained spike run
//! `fs_usage` to find and exclude the hot junk directories. Also runs a full
//! sweep on start and periodically thereafter.

use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::Result;
use sbg_core::{Ledger, Rules, classify, tally_hot_dirs};
use tracing::{debug, info, warn};

use crate::config::Config;
use crate::{marker, spotlight, sweep};

/// Run the watch loop forever.
pub fn run(cfg: &Config) -> Result<()> {
    let rules = Rules::new(&cfg.junk_globs, &cfg.protect_globs)?;
    let ledger = Ledger::new(&cfg.ledger_path);

    info!(
        threshold = cfg.cpu_threshold,
        auto_apply = cfg.auto_apply,
        "spotlightd-be-gone watch starting"
    );

    run_sweep(cfg, &rules, &ledger);
    let mut last_sweep = Instant::now();
    let mut sustained_secs = 0u64;
    let poll = Duration::from_secs(cfg.poll_secs.max(1));

    loop {
        let cpu = spotlight::aggregate_cpu_percent(poll); // blocks ~poll
        debug!(cpu_percent = cpu, "spotlight cpu sample");

        if cpu >= cfg.cpu_threshold {
            sustained_secs += cfg.poll_secs.max(1);
            if sustained_secs >= cfg.sustain_secs {
                handle_spike(cfg, &rules, &ledger, cpu);
                sustained_secs = 0;
            }
        } else {
            sustained_secs = 0;
        }

        if last_sweep.elapsed().as_secs() >= cfg.sweep_interval_secs {
            run_sweep(cfg, &rules, &ledger);
            last_sweep = Instant::now();
        }
    }
}

fn handle_spike(cfg: &Config, rules: &Rules, ledger: &Ledger, cpu: f64) {
    let pids: Vec<i32> = spotlight::spotlight_pids()
        .into_iter()
        .map(|(pid, _)| pid)
        .collect();
    info!(
        cpu_percent = cpu,
        processes = pids.len(),
        "spotlight spike; sampling fs_usage"
    );

    let lines = match spotlight::run_fs_usage(&pids, Duration::from_secs(cfg.sample_secs.max(1))) {
        Ok(lines) => lines,
        Err(e) => {
            warn!(error = %e, "fs_usage failed (root required)");
            return;
        }
    };

    let hot = tally_hot_dirs(&lines, rules);
    if hot.is_empty() {
        info!(
            sampled_lines = lines.len(),
            "no actionable directories in sample"
        );
        return;
    }

    for (dir, hits) in hot {
        if !under_roots(&dir, cfg) {
            continue;
        }
        let verdict = classify(&dir, rules);
        match marker::mark(&dir, &verdict, "watch", ledger, cfg.auto_apply) {
            Ok(marker::Outcome::Marked) => {
                info!(dir = %dir.display(), class = verdict.class.as_str(), hits, "excluded");
            }
            Ok(marker::Outcome::WouldMark) => {
                info!(dir = %dir.display(), hits, "would exclude (auto_apply off)");
            }
            Ok(marker::Outcome::AlreadyMarked) => {}
            Err(e) => warn!(error = %e, dir = %dir.display(), "failed to mark"),
        }
    }
}

/// Run a full sweep across all configured roots, excluding what it finds.
pub fn run_sweep(cfg: &Config, rules: &Rules, ledger: &Ledger) {
    let mut newly = 0usize;
    for root in &cfg.roots {
        for hit in sweep::collect(root, rules) {
            match marker::mark(&hit.dir, &hit.verdict, "sweep", ledger, cfg.auto_apply) {
                Ok(marker::Outcome::Marked) => {
                    newly += 1;
                    info!(dir = %hit.dir.display(), class = hit.verdict.class.as_str(), "swept + excluded");
                }
                Ok(_) => {}
                Err(e) => warn!(error = %e, dir = %hit.dir.display(), "sweep mark failed"),
            }
        }
    }
    info!(newly_excluded = newly, "sweep complete");
}

fn under_roots(dir: &Path, cfg: &Config) -> bool {
    cfg.roots.iter().any(|root| dir.starts_with(root))
}
