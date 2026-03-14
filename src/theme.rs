use ratatui::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    /// base16 palette: base00–base0F (16 colors)
    pub palette: Vec<Color>,
}

/// BT.601 luminance of an Rgb color (0–255). Non-Rgb colors return 0.
pub fn luma(c: Color) -> f32 {
    match c {
        Color::Rgb(r, g, b) => 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32,
        _ => 0.0,
    }
}

impl Theme {
    /// Returns true if the theme has a light background (base00 luminance > 128).
    pub fn is_light(&self) -> bool {
        luma(self.palette[0]) > 128.0
    }

    /// Returns the correct foreground for accent-background cells (Dawn/Day/Dusk).
    /// Dark themes (base00 ≈ black) → base00 gives dark text on bright accent.
    /// Light themes (base00 ≈ white) → base07 (dark end of palette) gives dark text on bright accent.
    pub fn accent_fg(&self) -> Color {
        if self.is_light() {
            self.palette[7]  // base07 — dark end in light themes
        } else {
            self.palette[0]  // base00 — dark end in dark themes
        }
    }

    /// Returns the weekend foreground (base0B green) adjusted for contrast against `bg`.
    /// If base0B has less than 50 luma units of contrast against `bg`, it blends in;
    /// in that case we use base02 (a dark accent distinct from base00) so weekend cells
    /// remain visually distinguishable from weekday cells while still being readable.
    pub fn weekend_fg(&self, bg: Color) -> Color {
        let green = self.palette[11]; // base0B
        let green_contrast = (luma(green) - luma(bg)).abs();
        if green_contrast >= 50.0 {
            green
        } else {
            self.palette[2]  // base02 — dark accent, distinct from base00 weekday text
        }
    }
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

    #[test]
    fn test_is_light_dark_theme() {
        let t = Theme::default(); // Catppuccin Mocha — very dark base00
        assert!(!t.is_light(), "Catppuccin Mocha should be detected as dark");
    }

    #[test]
    fn test_is_light_light_theme() {
        let mut t = Theme::default();
        t.palette[0] = Color::Rgb(0xff, 0xff, 0xff); // pure white background
        assert!(t.is_light(), "White base00 should be detected as light");
    }

    #[test]
    fn test_is_light_boundary() {
        // luma = 128.0 exactly — not > 128.0, so dark
        let mut t = Theme::default();
        t.palette[0] = Color::Rgb(128, 128, 128);
        assert!(!t.is_light(), "Luma exactly 128 should be dark (not strictly greater)");
        // luma slightly > 128 — light
        t.palette[0] = Color::Rgb(129, 129, 129);
        assert!(t.is_light(), "Luma > 128 should be light");
    }

    #[test]
    fn test_accent_fg_dark_theme_uses_base00() {
        let t = Theme::default(); // Catppuccin Mocha dark
        assert_eq!(t.accent_fg(), t.palette[0], "Dark theme accent fg must be base00");
    }

    #[test]
    fn test_accent_fg_light_theme_uses_base07() {
        let mut t = Theme::default();
        t.palette[0] = Color::Rgb(0xff, 0xff, 0xff); // white bg → light theme
        assert_eq!(t.accent_fg(), t.palette[7], "Light theme accent fg must be base07");
    }

    #[test]
    fn test_weekend_fg_falls_back_when_green_blends_into_bg() {
        // Catppuccin Mocha: base0B (#a6e3a1, luma≈201) on base0A (#f9e2af, luma≈227)
        // contrast = |201-227| = 26 < 50 → falls back to base02 (dark accent)
        let t = Theme::default();
        let bg = t.palette[10]; // base0A — day yellow
        let fg = t.weekend_fg(bg);
        assert_eq!(fg, t.palette[2], "Weekend fg must fall back to base02 when green has poor contrast on yellow");
        assert_ne!(fg, t.accent_fg(), "Fallback must be distinct from plain weekday accent_fg");
    }

    #[test]
    fn test_weekend_fg_uses_green_when_contrast_is_sufficient() {
        // Set base0B to pure black (luma=0) on a bright bg (luma≈255) → contrast = 255 ≥ 50
        let mut t = Theme::default();
        t.palette[11] = Color::Rgb(0x00, 0x00, 0x00); // pure black green
        let bg = Color::Rgb(0xff, 0xff, 0xff); // pure white bg
        let fg = t.weekend_fg(bg);
        assert_eq!(fg, t.palette[11], "Weekend fg must use base0B when contrast is sufficient");
    }
}
