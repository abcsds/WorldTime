mod app;
mod config;
mod tz;
mod ui;

use app::App;
use config::Config;

fn main() -> anyhow::Result<()> {
    let cfg = Config::load()?;
    let locations = if cfg.locations.is_empty() {
        vec![
            config::Location { name: "Kansas City".into(), timezone: "America/Chicago".into() },
            config::Location { name: "León, Mx".into(), timezone: "America/Mexico_City".into() },
        ]
    } else {
        cfg.locations
    };
    let _app = App::new(locations)?;
    println!("worldtime loaded {} locations", _app.locations.len());
    Ok(())
}
