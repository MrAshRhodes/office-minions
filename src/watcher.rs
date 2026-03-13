//! Filesystem watcher module.
//!
//! Monitors a directory recursively for new and modified `.jsonl` files.
//! Events are pre-filtered to only `.jsonl` paths before delivery, so the
//! consumer (App::tick) only ever sees clean PathBuf values — no raw notify
//! event matching required in the hot loop.
//!
//! # Lifecycle
//!
//! `spawn_watcher` returns a `(WatcherGuard, Receiver<PathBuf>)` pair.
//! **Keep the `WatcherGuard` alive** (store it in the App struct) or watching
//! stops immediately on drop (Pitfall 3 from RESEARCH.md).

use notify::{Config, EventKind, PollWatcher, RecursiveMode};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

/// Holds the filesystem watcher alive.
///
/// Dropping this value stops all filesystem watching. Store it in the App
/// struct for the duration of the program's lifetime.
pub struct WatcherGuard {
    _watcher: Box<dyn notify::Watcher + Send>,
}

/// Start a recursive filesystem watcher on `watch_path`.
///
/// Returns `(WatcherGuard, Receiver<PathBuf>)`. The receiver yields only
/// `.jsonl` file paths; all other events are silently dropped in a background
/// filter thread named `"fs-watcher-filter"`.
///
/// Falls back to a 2-second poll watcher if the platform's native watcher
/// fails (e.g., network filesystems, some minimal Linux environments).
///
/// # Errors
///
/// Returns an error if both `recommended_watcher` and `PollWatcher` fail, or
/// if watching the path itself fails (e.g., path does not exist).
pub fn spawn_watcher(
    watch_path: &Path,
) -> Result<(WatcherGuard, Receiver<PathBuf>), Box<dyn std::error::Error>> {
    // Channel for pre-filtered PathBuf events delivered to the consumer.
    let (filtered_tx, filtered_rx) = mpsc::channel::<PathBuf>();

    // Internal channel for raw notify results from the watcher backend.
    let (raw_tx, raw_rx) = mpsc::channel::<notify::Result<notify::Event>>();

    // Try the platform-recommended watcher first; fall back to PollWatcher.
    let mut boxed_watcher: Box<dyn notify::Watcher + Send> =
        match notify::recommended_watcher(raw_tx.clone()) {
            Ok(w) => Box::new(w),
            Err(_) => {
                let poll_cfg = Config::default()
                    .with_poll_interval(Duration::from_secs(2));
                Box::new(PollWatcher::new(raw_tx, poll_cfg)?)
            }
        };

    // Begin watching before spawning the filter thread so no events are missed.
    boxed_watcher.watch(watch_path, RecursiveMode::Recursive)?;

    // Background thread: drain raw events and forward only .jsonl paths.
    // The thread exits naturally when `raw_rx` is closed (watcher dropped).
    let _ = std::thread::Builder::new()
        .name("fs-watcher-filter".into())
        .spawn(move || {
            for raw_result in raw_rx {
                if let Ok(event) = raw_result {
                    // Accept Any, Create, and Modify events — macOS FSEvents
                    // may coalesce or use EventKind::Any for appended writes.
                    // Filtering too narrowly would cause missed updates (Pitfall 1).
                    let interesting = matches!(
                        event.kind,
                        EventKind::Any
                            | EventKind::Create(_)
                            | EventKind::Modify(_)
                    );
                    if interesting {
                        for path in event.paths {
                            if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                                let _ = filtered_tx.send(path);
                            }
                        }
                    }
                }
            }
        });

    Ok((WatcherGuard { _watcher: boxed_watcher }, filtered_rx))
}
