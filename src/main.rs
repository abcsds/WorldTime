mod config;
mod tz;
use config::Config;

fn main() -> anyhow::Result<()> {
    let _cfg = Config::load()?;
    println!("worldtime loaded");
    Ok(())
}
