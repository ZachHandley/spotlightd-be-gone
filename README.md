# spotlightd-be-gone

A small macOS daemon that stops Spotlight from wasting CPU and disk I/O indexing
directories that have no business being searchable — `node_modules`, Rust
`target/`, `dist`/`build`, `__pycache__`, `.git`, caches, and friends.

macOS Spotlight has **no native pattern/glob exclusion**. The only mechanism it
honours is a `.metadata_never_index` marker file dropped *inside each directory*
you want skipped. Maintaining those by hand across hundreds of churning build
dirs is hopeless. This tool does it for you — and goes one step further: it
**watches Spotlight itself**, and when indexing spikes it samples `fs_usage` to
see exactly which directories are being hammered, classifies them, and excludes
the junk in real time.

> Why this exists: on a 128 GB machine that was bogging down under load, the
> culprit wasn't RAM — it was Spotlight re-indexing ~900 build/dependency
> directories (and 26k churning transcript files) over and over.

## What it does

- **Sweep** — walks your roots, classifies every directory, and drops a
  `.metadata_never_index` marker into each junk one. The walk *prunes*: it never
  descends into `node_modules`/`target`, so it's fast.
- **Watch** — a root LaunchDaemon that samples the CPU of Spotlight's processes
  (`corespotlightd`, `mds_stores`, `mdworker*`). On a sustained spike it runs
  `fs_usage` for a few seconds, finds the hottest directories, classifies them,
  and excludes the junk — confined to your configured roots.
- **Ledger** — every exclusion is recorded as JSONL so you can list and reverse
  them.

### Classification

| Class        | Examples                                                        |
|--------------|-----------------------------------------------------------------|
| `dependency` | `node_modules`, `.venv`, `vendor`, `Pods`, `site-packages`      |
| `build`      | `target`, `dist`, `build`, `__pycache__`, `DerivedData`, `.next`|
| `cache`      | `.cache`, anything under a `Caches/` directory                  |
| `tmp`        | `tmp`/`temp`, `/var/folders`                                    |
| `vcs`        | `.git` internals                                                |
| `configured` | matched one of your `junk_globs` but no structural category     |
| `protected`  | matched a `protect_glob` — **never excluded**                   |

`protect_globs` always win, so e.g. a `node_modules` under `~/Documents` is left
untouched. The markers only affect Spotlight — never git, builds, or your tools.

## Install

```sh
git clone https://github.com/ZachHandley/spotlightd-be-gone
cd spotlightd-be-gone
./install.sh        # builds, then `sudo` installs the LaunchDaemon
```

The daemon needs root because `fs_usage` (and `mds_stores`) require it.

## Usage

```sh
spotlightd-be-gone status              # Spotlight index state + live CPU sample
spotlightd-be-gone sweep --dry-run     # preview exclusions, write nothing
spotlightd-be-gone sweep               # exclude now (one-shot)
spotlightd-be-gone list                # every directory excluded so far
spotlightd-be-gone unmark <dir>        # reverse one exclusion
sudo spotlightd-be-gone install        # install + load the daemon
sudo spotlightd-be-gone uninstall      # unload + remove the daemon

tail -f /var/log/spotlightd-be-gone/watch.log
```

## Configuration

`/etc/spotlightd-be-gone/config.toml` — see [`config.example.toml`](config.example.toml).
Set `auto_apply = false` to run in monitor-only mode (logs what it *would*
exclude without writing markers).

## Undoing everything

Markers are plain files. To remove every one this tool created:

```sh
spotlightd-be-gone list | awk '{print $1}' | xargs -I{} spotlightd-be-gone unmark {}
```

or just delete `.metadata_never_index` files yourself — nothing else depends on
them.

## License

MIT OR Apache-2.0.
