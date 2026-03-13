use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub home_timezone: Option<String>,
    #[serde(default)]
    pub locations: Vec<Location>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub name: String,
    pub timezone: String,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let path = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Cannot find config dir"))?
            .join("worldtime")
            .join("config.toml");

        if !path.exists() {
            return Ok(Self::default());
        }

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
}
