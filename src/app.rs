use chrono::{Duration, Local, NaiveDate};
use crate::config::Location;
use crate::tz::parse_tz;
use chrono_tz::Tz;

pub struct App {
    pub locations: Vec<(Location, Tz)>,
    pub display_date: NaiveDate,
    pub today: NaiveDate,
}

impl App {
    pub fn new(locations: Vec<Location>) -> anyhow::Result<Self> {
        let today = Local::now().date_naive();
        let parsed = locations
            .into_iter()
            .map(|loc| {
                let tz = parse_tz(&loc.timezone)?;
                Ok((loc, tz))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        Ok(Self { locations: parsed, display_date: today, today })
    }

    #[cfg(test)]
    pub fn new_test(locations: Vec<Location>, date: NaiveDate) -> Self {
        let parsed = locations
            .into_iter()
            .map(|loc| {
                let tz = parse_tz(&loc.timezone).unwrap();
                (loc, tz)
            })
            .collect();
        Self { locations: parsed, display_date: date, today: date }
    }

    pub fn next_day(&mut self) { self.display_date += Duration::days(1); }
    pub fn prev_day(&mut self) { self.display_date -= Duration::days(1); }
    pub fn jump_to_today(&mut self) { self.display_date = Local::now().date_naive(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_app() -> App {
        App::new_test(
            vec![
                Location { name: "Kansas City".into(), timezone: "America/Chicago".into() },
                Location { name: "León, Mx".into(), timezone: "America/Mexico_City".into() },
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
    fn test_today_resets() {
        let mut app = make_app();
        app.next_day();
        app.next_day();
        app.jump_to_today();
        let today = Local::now().date_naive();
        assert_eq!(app.display_date, today);
    }

    #[test]
    fn test_new_parses_locations() {
        let locs = vec![
            Location { name: "Kansas City".into(), timezone: "America/Chicago".into() },
        ];
        let app = App::new(locs).unwrap();
        assert_eq!(app.locations.len(), 1);
        assert_eq!(app.locations[0].0.name, "Kansas City");
    }

    #[test]
    fn test_new_invalid_timezone() {
        let locs = vec![
            Location { name: "Bad".into(), timezone: "Not/AZone".into() },
        ];
        assert!(App::new(locs).is_err());
    }
}
