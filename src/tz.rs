use chrono::{Datelike, NaiveDate, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Tz;

#[derive(Debug, Clone)]
pub struct HourCell {
    pub local_hour: u32,
    pub is_weekend: bool,
}

pub fn parse_tz(s: &str) -> anyhow::Result<Tz> {
    s.parse::<Tz>().map_err(|e| anyhow::anyhow!("Unknown timezone '{}': {}", s, e))
}

/// Returns 24 HourCell values for the given date in the given timezone.
pub fn hour_cells(date: NaiveDate, tz: &Tz) -> Vec<HourCell> {
    (0u32..24)
        .map(|h| {
            let dt = tz
                .with_ymd_and_hms(date.year(), date.month(), date.day(), h, 0, 0)
                .single()
                .expect("valid datetime");
            let local_date = dt.date_naive();
            HourCell {
                local_hour: dt.hour(),
                is_weekend: is_weekend(local_date),
            }
        })
        .collect()
}

pub fn is_weekend(date: NaiveDate) -> bool {
    matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPeriod {
    Night,
    Dawn,
    Day,
    Dusk,
}

pub fn day_period(hour: u32) -> DayPeriod {
    match hour {
        0..=4 => DayPeriod::Night,
        5..=6 => DayPeriod::Dawn,
        7..=17 => DayPeriod::Day,
        18..=19 => DayPeriod::Dusk,
        _ => DayPeriod::Night,
    }
}

/// For each of the 24 hours of the given date (interpreted as UTC hours), returns true if the
/// timezones disagree on weekend/weekday status (i.e. some are on a weekend day and others are not).
pub fn weekend_conflicts(date: NaiveDate, tzs: &[Tz]) -> Vec<bool> {
    (0u32..24).map(|h| {
        // Treat h as a UTC hour on the given date
        let naive_dt = date.and_hms_opt(h, 0, 0).expect("valid time");
        let utc_dt = Utc.from_utc_datetime(&naive_dt);
        let statuses: Vec<bool> = tzs.iter().map(|tz| {
            let local_dt = utc_dt.with_timezone(tz);
            is_weekend(local_dt.date_naive())
        }).collect();
        statuses.windows(2).any(|w| w[0] != w[1])
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_iana_zone() {
        let tz = parse_tz("America/Chicago").unwrap();
        assert_eq!(format!("{tz}"), "America/Chicago");
    }

    #[test]
    fn test_parse_invalid_zone() {
        assert!(parse_tz("Not/AZone").is_err());
    }

    #[test]
    fn test_hour_cells_count() {
        let tz = parse_tz("America/Chicago").unwrap();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 13).unwrap();
        let cells = hour_cells(date, &tz);
        assert_eq!(cells.len(), 24);
        assert_eq!(cells[0].local_hour, 0);
    }

    #[test]
    fn test_is_weekend() {
        // 2026-03-14 is a Saturday
        let sat = chrono::NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        assert!(is_weekend(sat));
        let fri = chrono::NaiveDate::from_ymd_opt(2026, 3, 13).unwrap();
        assert!(!is_weekend(fri));
    }

    #[test]
    fn test_day_period() {
        assert_eq!(day_period(0), DayPeriod::Night);
        assert_eq!(day_period(5), DayPeriod::Dawn);
        assert_eq!(day_period(12), DayPeriod::Day);
        assert_eq!(day_period(18), DayPeriod::Dusk);
        assert_eq!(day_period(23), DayPeriod::Night);
    }

    #[test]
    fn test_weekend_conflicts_no_conflict() {
        // Both UTC and Chicago are the same weekday-type on 2026-03-14 (Saturday)
        let utc = parse_tz("UTC").unwrap();
        let chicago = parse_tz("America/Chicago").unwrap();
        // At UTC midnight Saturday, Chicago is still Friday (UTC-6)
        // So there IS a conflict for hour 0-5 of UTC Saturday
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        let conflicts = weekend_conflicts(date, &[utc, chicago]);
        assert_eq!(conflicts.len(), 24);
        // Hour 0 UTC = Friday for Chicago (UTC-6) → conflict
        assert!(conflicts[0]);
        // Hour 7 UTC = Saturday for both → no conflict
        assert!(!conflicts[7]);
    }
}
