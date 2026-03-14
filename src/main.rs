use std::path::PathBuf;

use clap::Parser;
use office_minions::app::{AppConfig, CliArgs, FilterMode};

fn main() -> std::io::Result<()> {
    let args = CliArgs::parse();

    // Build FilterMode from CLI flags, with canonicalization at startup.
    let filter_mode = if args.all {
        FilterMode::All
    } else if let Some(dir) = args.project_dir {
        match std::fs::canonicalize(&dir) {
            Ok(canonical) => FilterMode::Cwd(canonical),
            Err(e) => {
                eprintln!(
                    "error: --project-dir '{}' could not be resolved: {e}",
                    dir.display()
                );
                std::process::exit(1);
            }
        }
    } else {
        // Default: filter to current working directory
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let canonical = std::fs::canonicalize(&cwd).unwrap_or(cwd);
        FilterMode::Cwd(canonical)
    };

    let config = AppConfig {
        watch_dir: args.watch_dir,
        no_splash: args.no_splash,
        max_agents: args.max_agents,
        debug: args.debug,
        filter_mode,
    };
    ratatui::run(|terminal| office_minions::app::App::new(config).run(terminal))
}
