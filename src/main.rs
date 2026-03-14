mod app;
mod config;
mod events;
mod theme;
mod tz;
mod ui;

use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

struct Args {
    show_help: bool,
    show_version: bool,
}

fn parse_args() -> Args {
    let args: Vec<String> = std::env::args().collect();
    Args {
        show_help: args.iter().any(|a| a == "--help" || a == "-h"),
        show_version: args.iter().any(|a| a == "--version" || a == "-V"),
    }
}

fn main() -> anyhow::Result<()> {
    let args = parse_args();
    if args.show_version {
        println!("wt {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.show_help {
        println!("wt — World Time\n");
        println!("USAGE:");
        println!("  wt [OPTIONS]\n");
        println!("OPTIONS:");
        println!("  -h, --help       Print this help");
        println!("  -V, --version    Print version");
        println!("\nKEYS:");
        println!("  ← →    Previous/next day");
        println!("  t      Jump to today");
        println!("  q      Quit");
        println!("  ? h    Help overlay");
        println!("\nCONFIG: ~/.config/worldtime/config.toml");
        return Ok(());
    }

    let cfg = config::Config::load()?;
    let theme = theme::load_from_env();

    let locations = if cfg.locations.is_empty() {
        vec![
            config::Location { name: "Seoul".into(), timezone: "Asia/Seoul".into() },
            config::Location { name: "Mexico City".into(), timezone: "America/Mexico_City".into() },
            config::Location { name: "Vienna".into(), timezone: "Europe/Vienna".into() },
        ]
    } else {
        cfg.locations
    };

    let mut app = app::App::new(locations, cfg.home_name.clone(), cfg.home_timezone.clone())?;

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal, &mut app, &theme);

    // Restore terminal — always run even if error
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut app::App,
    theme: &theme::Theme,
) -> anyhow::Result<()> {
    loop {
        terminal.draw(|f| ui::render(f, app, theme))?;

        match events::poll_event()? {
            events::Action::Quit => return Ok(()),
            events::Action::NextDay => app.next_day(),
            events::Action::PrevDay => app.prev_day(),
            events::Action::Today => app.jump_to_today(),
            events::Action::Help => { /* TODO: help overlay in future task */ }
            events::Action::None => {}
        }
    }
}
