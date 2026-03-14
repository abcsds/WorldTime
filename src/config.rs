use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub home_timezone: Option<String>,
    pub home_name: Option<String>,
    /// Optional 2-char code shown in the home column header.
    pub home_code: Option<String>,
    #[serde(default)]
    pub locations: Vec<Location>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub name: String,
    pub timezone: String,
    #[serde(default)]
    pub code: Option<String>,
}

impl Location {
    pub fn new(name: impl Into<String>, timezone: impl Into<String>) -> Self {
        Self { name: name.into(), timezone: timezone.into(), code: None }
    }
}

impl Config {
    pub fn ensure_default(path: &std::path::Path) -> anyhow::Result<()> {
        if path.exists() {
            return Ok(());
        }
        std::fs::create_dir_all(
            path.parent().ok_or_else(|| anyhow::anyhow!("config path has no parent directory"))?
        )?;
        let default_content = r#"# worldtime configuration
# Optional: display name for the home (local) timezone row.
# If absent, the IANA timezone string is used.
# home_name = "Home"

# Optional: override auto-detected home timezone.
# home_timezone = "America/Chicago"

[[locations]]
name = "Seoul"
timezone = "Asia/Seoul"
# Optional: 2-char code for the column header (e.g. "SE").
# code = "SE"

[[locations]]
name = "Mexico City"
timezone = "America/Mexico_City"

[[locations]]
name = "Vienna"
timezone = "Europe/Vienna"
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
        assert!(content.contains("Seoul"));
        assert!(content.contains("Mexico City"));
        assert!(content.contains("Vienna"));
    }

    #[test]
    fn test_ensure_default_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worldtime").join("config.toml");
        Config::ensure_default(&path).unwrap();
        Config::ensure_default(&path).unwrap(); // second call should not error
        assert!(path.exists());
    }

    #[test]
    fn test_home_name_parsed() {
        let toml_str = r#"
home_name = "My Office"

[[locations]]
name = "Seoul"
timezone = "Asia/Seoul"
"#;
        let cfg: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(cfg.home_name, Some("My Office".to_string()));
    }

    #[test]
    fn test_home_code_parsed() {
        let toml_str = r#"
home_name = "Graz"
home_code = "GZ"

[[locations]]
name = "Kansas City"
timezone = "America/Chicago"
"#;
        let cfg: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(cfg.home_code, Some("GZ".to_string()));
    }

    #[test]
    fn test_location_code_field_parsed() {
        let toml_str = r#"
[[locations]]
name = "Seoul"
timezone = "Asia/Seoul"
code = "SE"

[[locations]]
name = "Mexico City"
timezone = "America/Mexico_City"
"#;
        let cfg: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(cfg.locations[0].code, Some("SE".to_string()));
        assert_eq!(cfg.locations[1].code, None);
    }

    #[test]
    fn test_default_scaffold_has_correct_locations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worldtime").join("config.toml");
        Config::ensure_default(&path).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("Seoul"), "should contain Seoul");
        assert!(content.contains("Mexico City"), "should contain Mexico City");
        assert!(content.contains("Vienna"), "should contain Vienna");
        assert!(!content.contains("Kansas City"), "must NOT contain Kansas City");
        assert!(!content.contains("León"), "must NOT contain León");
    }
}
