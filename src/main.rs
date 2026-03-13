use clap::Parser;
use office_minions::app::{AppConfig, CliArgs};

fn main() -> std::io::Result<()> {
    let args = CliArgs::parse();
    let config = AppConfig {
        watch_dir: args.watch_dir,
        no_splash: args.no_splash,
        max_agents: args.max_agents,
        debug: args.debug,
    };
    ratatui::run(|terminal| office_minions::app::App::new(config).run(terminal))
}
