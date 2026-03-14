use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Tz;

#[derive(Debug, Clone)]
pub struct HourCell {
    pub local_hour: u32,
    pub is_weekend: bool,
}

pub fn parse_tz(s: &str) -> anyhow::Result<Tz> {
    s.parse::<Tz>().map_err(|e| anyhow::anyhow!("Unknown timezone '{}': {}", s, e))
}

/// Converts "h:00 in home_tz on display_date" to a UTC instant.
/// Handles DST: fall-back uses earliest occurrence; spring-forward gap
/// uses the moment just after the gap (h+1 latest per R-02).
pub fn home_to_utc(display_date: NaiveDate, h: u32, home_tz: Tz) -> DateTime<Utc> {
    let Some(naive) = display_date.and_hms_opt(h, 0, 0) else {
        // h is always 0-23; this branch is unreachable in practice
        return display_date.and_hms_opt(0, 0, 0)
            .and_then(|n| home_tz.from_local_datetime(&n).earliest())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);
    };
    let mapped = home_tz.from_local_datetime(&naive);
    let local_dt = match mapped {
        // Normal case: one unambiguous mapping
        chrono::MappedLocalTime::Single(dt) => dt,
        // DST fall-back: two possibilities — spec says use earliest
        chrono::MappedLocalTime::Ambiguous(earliest, _) => earliest,
        // DST spring-forward: this local time doesn't exist.
        // Use the moment just after the gap: (h+1):00, or 00:00 next day if h==23.
        // Spec R-02: use .latest() for the fallback mapping.
        chrono::MappedLocalTime::None => {
            let (fallback_date, fallback_h) = if h < 23 {
                (display_date, h + 1)
            } else {
                // h==23: succ_opt() is None only for NaiveDate::MAX (year 262142)
                (display_date.succ_opt().unwrap_or(display_date), 0)
            };
            fallback_date
                .and_hms_opt(fallback_h, 0, 0)
                .and_then(|n| home_tz.from_local_datetime(&n).latest())
                .unwrap_or_else(|| {
                    // Absolute fallback: use UNIX epoch (unreachable in practice)
                    home_tz.from_local_datetime(
                        &NaiveDate::from_ymd_opt(1970, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap()
                    ).single().unwrap_or_else(|| {
                        chrono::DateTime::<Utc>::from(std::time::SystemTime::UNIX_EPOCH)
                            .with_timezone(&home_tz)
                    })
                })
        }
    };
    local_dt.with_timezone(&Utc)
}

/// Returns 24 HourCell values for loc_tz, where each cell corresponds to the
/// UTC instant when it is h:00 in home_tz on display_date.
/// This replaces the old `hour_cells()` function entirely.
pub fn home_anchored_row(display_date: NaiveDate, home_tz: Tz, loc_tz: Tz) -> Vec<HourCell> {
    (0u32..24)
        .map(|h| {
            let utc = home_to_utc(display_date, h, home_tz);
            let local_dt = utc.with_timezone(&loc_tz);
            HourCell {
                local_hour: local_dt.hour(),
                is_weekend: is_weekend(local_dt.date_naive()),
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

/// For each of the 24 columns (home-TZ hours), returns true if any timezone
/// in `all_tzs` disagrees on weekend/weekday status at that UTC instant.
/// `all_tzs` should include the home TZ (as first element) plus all location TZs.
pub fn weekend_conflicts(display_date: NaiveDate, home_tz: Tz, all_tzs: &[Tz]) -> Vec<bool> {
    (0u32..24)
        .map(|h| {
            let utc = home_to_utc(display_date, h, home_tz);
            let statuses: Vec<bool> = all_tzs
                .iter()
                .map(|tz| {
                    let local_dt = utc.with_timezone(tz);
                    is_weekend(local_dt.date_naive())
                })
                .collect();
            statuses.windows(2).any(|w| w[0] != w[1])
        })
        .collect()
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
        let utc = parse_tz("UTC").unwrap();
        let chicago = parse_tz("America/Chicago").unwrap();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        // home_tz = UTC; col 0 = 00:00 UTC = 06:00 CST (still Sat) → no conflict
        let conflicts = weekend_conflicts(date, utc, &[utc, chicago]);
        assert_eq!(conflicts.len(), 24);
        assert!(!conflicts[7]); // 07:00 UTC = 01:00 CST Sat → both weekend
    }

    #[test]
    fn test_home_anchored_row_same_tz_is_zero_to_23() {
        // When home_tz == loc_tz, the row must always be 0..23
        let tz = parse_tz("America/Chicago").unwrap();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 13).unwrap();
        let cells = home_anchored_row(date, tz, tz);
        assert_eq!(cells.len(), 24);
        for (h, cell) in cells.iter().enumerate() {
            assert_eq!(cell.local_hour, h as u32, "home row must be 0..23");
        }
    }

    #[test]
    fn test_home_anchored_row_seoul_offset() {
        // Home = CST (UTC-6), Seoul = KST (UTC+9), offset = +15h
        // Use winter date to avoid DST complications
        // Column 0 (home 00:00 CST = 06:00 UTC) → Seoul 15:00 KST
        // Column 14 (home 14:00 CST = 20:00 UTC) → Seoul 05:00 KST (next day)
        let home = parse_tz("America/Chicago").unwrap();
        let seoul = parse_tz("Asia/Seoul").unwrap();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 1, 9).unwrap(); // Winter date (Friday)
        let cells = home_anchored_row(date, home, seoul);
        assert_eq!(cells.len(), 24);
        // col 0: 06:00 UTC → KST 15:00
        assert_eq!(cells[0].local_hour, 15, "col 0 Seoul");
        // col 14: 20:00 UTC → KST 05:00 (next day)
        assert_eq!(cells[14].local_hour, 5, "col 14 Seoul");
    }

    #[test]
    fn test_weekend_conflicts_uses_home_tz_anchor() {
        // Home = CST (UTC-6). display_date = 2026-03-14 (Saturday in CST).
        // Column 0 = 00:00 CST = 06:00 UTC.
        // UTC at 06:00 is Saturday; Seoul (UTC+9) at 06:00 UTC is 15:00 Sat → both weekend.
        // So no conflict for col 0 when both timezones are on Saturday.
        let home = parse_tz("America/Chicago").unwrap();
        let seoul = parse_tz("Asia/Seoul").unwrap();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 14).unwrap(); // Saturday
        let conflicts = weekend_conflicts(date, home, &[home, seoul]);
        // col 0: home = Sat, Seoul = Sat → no conflict
        assert!(!conflicts[0], "both Saturday → no conflict at col 0");
    }

    #[test]
    fn test_weekend_conflicts_detects_crossing() {
        // Home = CST (UTC-6). display_date = 2026-03-14 (Saturday in CST).
        // col 0 = 00:00 CST = 06:00 UTC = 06:00 Sat UTC = 15:00 Sat Seoul → same, no conflict.
        // For a conflict: need a TZ that is on Friday at the same UTC instant.
        // UTC-8 (PST) at 06:00 UTC = 22:00 Fri PST → weekday vs CST Saturday → conflict at col 0.
        let home = parse_tz("America/Chicago").unwrap();  // CST UTC-6
        let la   = parse_tz("America/Los_Angeles").unwrap(); // PST UTC-8 (no DST on 2026-03-14? actually DST starts 2026-03-08, so LA is PDT UTC-7 on 2026-03-14)
        // Let's use a known always-UTC-8 scenario — pick a winter date to ensure no DST
        let date = chrono::NaiveDate::from_ymd_opt(2026, 1, 10).unwrap(); // Saturday
        // col 0: 00:00 CST (UTC-6) = 06:00 UTC. LA (UTC-8 in Jan) = 22:00 Fri Jan 9 → weekday
        // CST col 0 = Saturday, LA col 0 = Friday → conflict
        let conflicts = weekend_conflicts(date, home, &[home, la]);
        assert!(conflicts[0], "CST=Sat but LA=Fri at col 0 → conflict expected");
        // col 8: 08:00 CST = 14:00 UTC. LA (UTC-8) = 06:00 Sat → both weekend → no conflict
        assert!(!conflicts[8], "both Saturday at col 8 → no conflict");
    }

    #[test]
    fn test_home_to_utc_is_correct() {
        // 14:00 CST (UTC-6) = 20:00 UTC. Use winter date to ensure CST (not CDT)
        use chrono::Timelike;
        let home = parse_tz("America/Chicago").unwrap();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 1, 9).unwrap(); // Winter (CST not CDT)
        let utc = home_to_utc(date, 14, home);
        assert_eq!(utc.hour(), 20, "14:00 CST = 20:00 UTC");
    }

    #[test]
    fn test_home_to_utc_spring_forward_h23_does_not_panic() {
        // Regression test: home_to_utc(date, 23, tz) must not panic when the local
        // h=23:00 falls inside a spring-forward gap.
        //
        // America/Godthab (Nuuk, Greenland) springs forward by 1 hour at 23:00 local
        // time on 2026-03-28: clocks jump from 23:00 WGT directly to 00:00 WGST,
        // making 23:00 local non-existent (MappedLocalTime::None).
        // The old code did `and_hms_opt(h + 1, 0, 0)` which returns None for h=23
        // (24:00 is invalid) and then `.expect()` would panic.
        //
        // The fix: when h==23, fall back to 00:00 of the next day instead.
        use chrono::Timelike;
        let home = parse_tz("America/Godthab").unwrap(); // WGT/WGST, spring-forward at 23:00 WGT
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 28).unwrap(); // spring-forward date
        // h=23 is in the gap (23:00 doesn't exist on this date in this TZ)
        let utc = home_to_utc(date, 23, home);
        // Fallback: 00:00 WGST on 2026-03-29 = 01:00 UTC.
        assert_eq!(utc.hour(), 1, "00:00 WGST (UTC-1) on 2026-03-29 = 01:00 UTC");
    }

}
