use office_minions::app;

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| app::App::default().run(terminal))
}
