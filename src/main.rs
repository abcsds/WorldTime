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
    add: Vec<config::Location>,
    locations: Option<Vec<config::Location>>,
    date: Option<chrono::NaiveDate>,
}

/// Parses a comma-separated list of IANA timezone names into Locations.
/// Returns an error (with suggestions) if any timezone is unrecognized.
fn parse_tz_list(input: &str) -> anyhow::Result<Vec<config::Location>> {
    input
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|tz_str| {
            if tz_str.parse::<chrono_tz::Tz>().is_err() {
                let suggestions = suggest_timezones(tz_str);
                if suggestions.is_empty() {
                    anyhow::bail!("Unknown timezone '{}'. No close matches found.", tz_str);
                } else {
                    anyhow::bail!(
                        "Unknown timezone '{}'. Did you mean: {}?",
                        tz_str,
                        suggestions.join(", ")
                    );
                }
            }
            Ok(config::Location::new(tz_str, tz_str))
        })
        .collect()
}

/// Returns up to 3 IANA timezone names that case-insensitively contain `input`.
fn suggest_timezones(input: &str) -> Vec<&'static str> {
    let lower = input.to_lowercase();
    chrono_tz::TZ_VARIANTS
        .iter()
        .map(|tz| tz.name())
        .filter(|name| name.to_lowercase().contains(&lower))
        .take(3)
        .collect()
}

fn parse_args() -> anyhow::Result<Args> {
    let args: Vec<String> = std::env::args().collect();
    let mut result = Args {
        show_help: false,
        show_version: false,
        add: vec![],
        locations: None,
        date: None,
    };

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => result.show_help = true,
            "-V" | "--version" => result.show_version = true,
            "--add" => {
                i += 1;
                let val = args.get(i).ok_or_else(|| anyhow::anyhow!("--add requires a value"))?;
                result.add = parse_tz_list(val)?;
            }
            "--locations" => {
                i += 1;
                let val = args.get(i).ok_or_else(|| anyhow::anyhow!("--locations requires a value"))?;
                result.locations = Some(parse_tz_list(val)?);
            }
            "--date" => {
                i += 1;
                let val = args.get(i).ok_or_else(|| anyhow::anyhow!("--date requires a value (YYYY-MM-DD)"))?;
                result.date = Some(
                    chrono::NaiveDate::parse_from_str(val, "%Y-%m-%d")
                        .map_err(|_| anyhow::anyhow!("--date: invalid date '{}', expected YYYY-MM-DD", val))?
                );
            }
            other if other.starts_with("--add=") => {
                result.add = parse_tz_list(&other["--add=".len()..])?;
            }
            other if other.starts_with("--locations=") => {
                result.locations = Some(parse_tz_list(&other["--locations=".len()..])?);
            }
            other if other.starts_with("--date=") => {
                let val = &other["--date=".len()..];
                result.date = Some(
                    chrono::NaiveDate::parse_from_str(val, "%Y-%m-%d")
                        .map_err(|_| anyhow::anyhow!("--date: invalid date '{}', expected YYYY-MM-DD", val))?
                );
            }
            _ => {}
        }
        i += 1;
    }
    Ok(result)
}

fn main() -> anyhow::Result<()> {
    let args = parse_args().unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    });
    if args.show_version {
        println!("wt {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.show_help {
        println!("wt — World Time\n");
        println!("USAGE:");
        println!("  wt [OPTIONS]\n");
        println!("OPTIONS:");
        println!("  -h, --help                       Print this help");
        println!("  -V, --version                    Print version");
        println!("  --date <YYYY-MM-DD>              Start on a specific date");
        println!("  --add <TZ>[,<TZ>...]             Append timezones to the location list");
        println!("  --locations <TZ>[,<TZ>...]      Replace non-home location list entirely");
        println!("\nKEYS:");
        println!("  ↑ ↓        Scroll hour rows");
        println!("  ← →        Scroll location columns");
        println!("  [ ]        Previous/next day");
        println!("  t          Jump to today");
        println!("  q          Quit");
        println!("  ? h        Help overlay");
        println!("\nCONFIG: ~/.config/worldtime/config.toml");
        return Ok(());
    }

    let cfg = config::Config::load()?;
    let theme = theme::load_from_env();

    // Warn if --add is ignored due to --locations being specified
    if args.locations.is_some() && !args.add.is_empty() {
        eprintln!("wt: warning: --add is ignored when --locations is also specified");
    }

    // Apply CLI overrides per R-14
    let locations = if let Some(cli_locs) = args.locations {
        // --locations: replace everything
        cli_locs
    } else {
        let mut base = if cfg.locations.is_empty() {
            vec![
                config::Location::new("Seoul", "Asia/Seoul"),
                config::Location::new("Mexico City", "America/Mexico_City"),
                config::Location::new("Vienna", "Europe/Vienna"),
            ]
        } else {
            cfg.locations
        };
        // --add: append
        base.extend(args.add);
        base
    };

    let mut app = app::App::new(locations, cfg.home_name.clone(), cfg.home_timezone.clone(), cfg.home_code.clone())?;

    // Apply --date override if provided
    if let Some(d) = args.date {
        app.display_date = d;
    }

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

        let action = events::poll_event()?;
        if app.show_help {
            // Any key dismisses the help overlay
            if !matches!(action, events::Action::None) {
                app.dismiss_help();
            }
            continue;
        }
        match action {
            events::Action::Quit => return Ok(()),
            events::Action::Today => app.jump_to_today(),
            events::Action::Help => app.toggle_help(),
            events::Action::NextDay => app.next_day(),
            events::Action::PrevDay => app.prev_day(),
            events::Action::ScrollUp => app.scroll_row_up(),
            events::Action::ScrollDown => app.scroll_row_down(),
            events::Action::ScrollLeft => app.scroll_col_left(),
            events::Action::ScrollRight => app.scroll_col_right(),
            events::Action::None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_tz_list_valid() {
        let result = parse_tz_list("Asia/Seoul,Europe/Vienna").unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].name, "Asia/Seoul");
        assert_eq!(result[1].timezone, "Europe/Vienna");
    }

    #[test]
    fn test_parse_tz_list_invalid_returns_err() {
        let result = parse_tz_list("NotAZone");
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("NotAZone"), "error should mention the invalid TZ: {}", err);
    }

    #[test]
    fn test_suggest_timezones_finds_close_match() {
        let suggestions = suggest_timezones("Seoul");
        assert!(!suggestions.is_empty(), "should find a suggestion for 'Seoul'");
    }
}
