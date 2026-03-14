use chrono::{Duration, Local, NaiveDate, Timelike};
use chrono_tz::Tz;
use crate::config::Location;
use crate::tz::parse_tz;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Transposed,
    Full,
}

pub struct App {
    /// The machine's local timezone (always row 0).
    pub home_tz: Tz,
    /// Display name for the home row. From config `home_name`, else IANA identifier.
    pub home_name: String,
    /// Non-home location rows (parsed).
    pub locations: Vec<(Location, Tz)>,
    pub display_date: NaiveDate,
    pub today: NaiveDate,
    pub show_help: bool,
    /// Current view mode. Default: Transposed.
    pub view_mode: ViewMode,
    /// Focused hour row in transposed view (0–23).
    pub focused_row: usize,
    /// Horizontal column scroll offset in transposed view.
    pub col_offset: usize,
}

impl App {
    /// Create App from config data.
    /// - `locations`: non-home locations from config (or defaults).
    /// - `home_name_override`: value of `config.home_name`.
    /// - `home_tz_override`: value of `config.home_timezone` (IANA string).
    pub fn new(
        locations: Vec<Location>,
        home_name_override: Option<String>,
        home_tz_override: Option<String>,
    ) -> anyhow::Result<Self> {
        let today = Local::now().date_naive();
        let focused_row = Local::now().hour() as usize;

        // Detect or override home timezone
        let (home_tz, home_tz_name) = if let Some(ref tz_str) = home_tz_override {
            let tz = parse_tz(tz_str)?;
            (tz, tz_str.clone())
        } else {
            let tz_name = iana_time_zone::get_timezone()
                .unwrap_or_else(|_| "UTC".to_string());
            let tz = parse_tz(&tz_name).unwrap_or(chrono_tz::UTC);
            (tz, tz_name)
        };

        let home_name = home_name_override.unwrap_or(home_tz_name);

        let parsed_locations = locations
            .into_iter()
            .map(|loc| {
                let tz = parse_tz(&loc.timezone)?;
                Ok((loc, tz))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        Ok(Self {
            home_tz,
            home_name,
            locations: parsed_locations,
            display_date: today,
            today,
            show_help: false,
            view_mode: ViewMode::Transposed,
            focused_row,
            col_offset: 0,
        })
    }

    /// Test constructor — takes home_tz as a string for reproducibility.
    #[cfg(test)]
    pub fn new_test(
        home_tz_str: &str,
        home_name: &str,
        locations: Vec<Location>,
        date: NaiveDate,
    ) -> Self {
        let home_tz = parse_tz(home_tz_str).unwrap();
        let parsed = locations
            .into_iter()
            .map(|loc| {
                let tz = parse_tz(&loc.timezone).unwrap();
                (loc, tz)
            })
            .collect();
        Self {
            home_tz,
            home_name: home_name.to_string(),
            locations: parsed,
            display_date: date,
            today: date,
            show_help: false,
            view_mode: ViewMode::Transposed,
            focused_row: 0,
            col_offset: 0,
        }
    }

    pub fn next_day(&mut self) { self.display_date += Duration::days(1); }
    pub fn prev_day(&mut self) { self.display_date -= Duration::days(1); }
    pub fn jump_to_today(&mut self) {
        self.display_date = Local::now().date_naive();
        self.focused_row = Local::now().hour() as usize;
    }
    pub fn toggle_help(&mut self) { self.show_help = !self.show_help; }
    pub fn dismiss_help(&mut self) { self.show_help = false; }

    pub fn toggle_view(&mut self) {
        self.view_mode = match self.view_mode {
            ViewMode::Transposed => ViewMode::Full,
            ViewMode::Full => ViewMode::Transposed,
        };
    }

    pub fn scroll_row_up(&mut self) {
        if self.focused_row > 0 {
            self.focused_row -= 1;
        }
    }

    pub fn scroll_row_down(&mut self) {
        if self.focused_row < 23 {
            self.focused_row += 1;
        }
    }

    pub fn scroll_col_left(&mut self) {
        if self.col_offset > 0 {
            self.col_offset -= 1;
        }
    }

    pub fn scroll_col_right(&mut self) {
        self.col_offset += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_app() -> App {
        App::new_test(
            "America/Chicago",
            "Local (CST)",
            vec![
                Location::new("Seoul", "Asia/Seoul"),
                Location::new("Mexico City", "America/Mexico_City"),
            ],
            chrono::NaiveDate::from_ymd_opt(2026, 3, 13).unwrap(),
        )
    }

    #[test]
    fn test_next_day() {
        let mut app = make_app();
        let orig = app.display_date;
        app.next_day();
        assert_eq!(app.display_date, orig + Duration::days(1));
    }

    #[test]
    fn test_prev_day() {
        let mut app = make_app();
        let orig = app.display_date;
        app.prev_day();
        assert_eq!(app.display_date, orig - Duration::days(1));
    }

    #[test]
    fn test_jump_to_today() {
        let mut app = make_app();
        app.next_day();
        app.jump_to_today();
        let today = Local::now().date_naive();
        assert_eq!(app.display_date, today);
    }

    #[test]
    fn test_home_tz_is_always_set() {
        let app = App::new(vec![], None, None).unwrap();
        let _ = app.home_tz;
    }

    #[test]
    fn test_home_name_uses_config_if_set() {
        let app = App::new(vec![], Some("My Home".into()), None).unwrap();
        assert_eq!(app.home_name, "My Home");
    }

    #[test]
    fn test_home_name_falls_back_to_iana_if_none() {
        let app = App::new(vec![], None, None).unwrap();
        assert!(!app.home_name.is_empty());
    }

    #[test]
    fn test_default_view_mode_is_transposed() {
        let app = make_app();
        assert!(matches!(app.view_mode, crate::app::ViewMode::Transposed));
    }

    #[test]
    fn test_toggle_view_cycles() {
        let mut app = make_app();
        // Transposed → Full
        app.toggle_view();
        assert!(matches!(app.view_mode, crate::app::ViewMode::Full));
        // Full → Transposed
        app.toggle_view();
        assert!(matches!(app.view_mode, crate::app::ViewMode::Transposed));
    }

    #[test]
    fn test_scroll_row_clamps_to_0_23() {
        let mut app = make_app();
        app.focused_row = 0;
        app.scroll_row_up();
        assert_eq!(app.focused_row, 0, "should not go below 0");
        app.focused_row = 23;
        app.scroll_row_down();
        assert_eq!(app.focused_row, 23, "should not go above 23");
    }

    #[test]
    fn test_scroll_col_clamps_at_zero() {
        let mut app = make_app();
        app.col_offset = 0;
        app.scroll_col_left();
        assert_eq!(app.col_offset, 0, "should not go below 0");
    }

    #[test]
    fn test_scroll_col_right_increments() {
        let mut app = make_app();
        app.col_offset = 0;
        app.scroll_col_right();
        assert_eq!(app.col_offset, 1);
    }

    #[test]
    fn test_jump_to_today_resets_focused_row() {
        use chrono::Timelike;
        let mut app = make_app();
        app.focused_row = 5;
        app.jump_to_today();
        let expected = chrono::Local::now().hour() as usize;
        assert_eq!(app.focused_row, expected);
    }
}
