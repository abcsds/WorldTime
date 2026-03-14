use chrono::{Duration, Local, NaiveDate};
use chrono_tz::Tz;
use crate::config::Location;
use crate::tz::parse_tz;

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
        }
    }

    pub fn next_day(&mut self) { self.display_date += Duration::days(1); }
    pub fn prev_day(&mut self) { self.display_date -= Duration::days(1); }
    pub fn jump_to_today(&mut self) { self.display_date = Local::now().date_naive(); }
    pub fn toggle_help(&mut self) { self.show_help = !self.show_help; }
    pub fn dismiss_help(&mut self) { self.show_help = false; }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_app() -> App {
        App::new_test(
            "America/Chicago",
            "Local (CST)",
            vec![
                Location { name: "Seoul".into(), timezone: "Asia/Seoul".into(), code: None },
                Location { name: "Mexico City".into(), timezone: "America/Mexico_City".into(), code: None },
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
}
