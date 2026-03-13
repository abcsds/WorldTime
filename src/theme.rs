use ratatui::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    /// base16 palette: base00–base0F (16 colors)
    pub palette: Vec<Color>,
}

impl Default for Theme {
    fn default() -> Self {
        // Catppuccin Mocha base16 palette
        Self {
            palette: vec![
                Color::Rgb(0x1e, 0x1e, 0x2e), // base00 - background
                Color::Rgb(0x18, 0x18, 0x25), // base01 - darker bg
                Color::Rgb(0x31, 0x32, 0x44), // base02 - selection bg
                Color::Rgb(0x45, 0x47, 0x5a), // base03 - comments
                Color::Rgb(0x58, 0x5b, 0x70), // base04 - dark foreground
                Color::Rgb(0xcd, 0xd6, 0xf4), // base05 - foreground
                Color::Rgb(0xf5, 0xe0, 0xdc), // base06 - light foreground
                Color::Rgb(0xb4, 0xbe, 0xfe), // base07 - light background
                Color::Rgb(0xf3, 0x8b, 0xa8), // base08 - red (variables)
                Color::Rgb(0xfa, 0xb3, 0x87), // base09 - orange (numbers)
                Color::Rgb(0xf9, 0xe2, 0xaf), // base0A - yellow (classes)
                Color::Rgb(0xa6, 0xe3, 0xa1), // base0B - green (strings)
                Color::Rgb(0x94, 0xe2, 0xd5), // base0C - teal (escape chars)
                Color::Rgb(0x89, 0xb4, 0xfa), // base0D - blue (functions)
                Color::Rgb(0xcb, 0xa6, 0xf7), // base0E - mauve (keywords)
                Color::Rgb(0xf2, 0xcd, 0xcd), // base0F - flamingo (deprecated)
            ],
        }
    }
}

pub fn parse_hex(s: &str) -> anyhow::Result<Color> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        anyhow::bail!("hex color must be 6 chars, got: '{}'", s);
    }
    let r = u8::from_str_radix(&s[0..2], 16)?;
    let g = u8::from_str_radix(&s[2..4], 16)?;
    let b = u8::from_str_radix(&s[4..6], 16)?;
    Ok(Color::Rgb(r, g, b))
}

/// Load theme from BASE16_COLOR_00..0F environment variables.
/// Each var should be a 6-char hex string (with or without '#').
/// Falls back to default palette for any missing or invalid entries.
pub fn load_from_env() -> Theme {
    let default = Theme::default();
    let palette = (0..16u8)
        .map(|i| {
            let key = format!("BASE16_COLOR_{:02X}", i);
            std::env::var(&key)
                .ok()
                .and_then(|val| parse_hex(val.trim()).ok())
                .unwrap_or(default.palette[i as usize])
        })
        .collect();
    Theme { palette }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_theme_palette_length() {
        let t = Theme::default();
        assert_eq!(t.palette.len(), 16);
    }

    #[test]
    fn test_parse_hex_valid() {
        let c = parse_hex("1a2b3c").unwrap();
        assert_eq!(c, Color::Rgb(0x1a, 0x2b, 0x3c));
    }

    #[test]
    fn test_parse_hex_with_hash() {
        let c = parse_hex("#aabbcc").unwrap();
        assert_eq!(c, Color::Rgb(0xaa, 0xbb, 0xcc));
    }

    #[test]
    fn test_parse_hex_invalid_length() {
        assert!(parse_hex("fff").is_err());
    }

    #[test]
    fn test_load_from_env_uses_defaults_when_no_vars() {
        // Remove any BASE16 vars from env for this test
        let theme = load_from_env();
        let default = Theme::default();
        assert_eq!(theme.palette.len(), 16);
        // Without env vars set, should match default
        assert_eq!(theme.palette[0], default.palette[0]);
    }
}
