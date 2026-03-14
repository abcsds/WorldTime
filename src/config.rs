use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub home_timezone: Option<String>,
    pub home_name: Option<String>,
    #[serde(default)]
    pub locations: Vec<Location>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub name: String,
    pub timezone: String,
}

impl Config {
    pub fn ensure_default(path: &std::path::Path) -> anyhow::Result<()> {
        if path.exists() {
            return Ok(());
        }
        std::fs::create_dir_all(path.parent().unwrap())?;
        let default_content = r#"# worldtime configuration
# Uncomment to override auto-detected home timezone:
# home_timezone = "America/Chicago"

[[locations]]
name = "Kansas City"
timezone = "America/Chicago"

[[locations]]
name = "León, Mx"
timezone = "America/Mexico_City"
"#;
        std::fs::write(path, default_content)?;
        eprintln!("Created default config at {}", path.display());
        Ok(())
    }

    pub fn load() -> anyhow::Result<Self> {
        let path = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Cannot find config dir"))?
            .join("worldtime")
            .join("config.toml");

        Self::ensure_default(&path)?;

        let text = std::fs::read_to_string(&path)?;
        let cfg: Self = toml::from_str(&text)?;
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_config_toml() {
        let toml_str = r#"
[[locations]]
name = "Kansas City"
timezone = "America/Chicago"

[[locations]]
name = "León, Mx"
timezone = "America/Mexico_City"
"#;
        let cfg: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(cfg.locations.len(), 2);
        assert_eq!(cfg.locations[0].name, "Kansas City");
        assert_eq!(cfg.locations[1].timezone, "America/Mexico_City");
    }

    #[test]
    fn test_default_config() {
        let cfg = Config::default();
        assert!(cfg.locations.is_empty());
        assert!(cfg.home_timezone.is_none());
    }

    #[test]
    fn test_ensure_default_creates_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worldtime").join("config.toml");
        Config::ensure_default(&path).unwrap();
        assert!(path.exists());
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("Kansas City"));
        assert!(content.contains("León, Mx"));
    }

    #[test]
    fn test_ensure_default_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worldtime").join("config.toml");
        Config::ensure_default(&path).unwrap();
        Config::ensure_default(&path).unwrap(); // second call should not error
        assert!(path.exists());
    }
}
