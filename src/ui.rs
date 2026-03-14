use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};
use chrono::{Local, Timelike, Offset};
use crate::app::App;
use crate::tz::{day_period, home_anchored_row, weekend_conflicts, DayPeriod};

pub fn period_color(period: DayPeriod, theme: &crate::theme::Theme) -> Color {
    match period {
        DayPeriod::Night => theme.palette[1],  // base01 — slightly off-background
        DayPeriod::Dawn  => theme.palette[9],  // base09 — orange accent
        DayPeriod::Day   => theme.palette[10], // base0A — yellow accent
        DayPeriod::Dusk  => theme.palette[8],  // base08 — red accent
    }
}

pub fn period_fg(period: DayPeriod, theme: &crate::theme::Theme) -> Color {
    match period {
        DayPeriod::Night => theme.palette[4],  // base04 — muted foreground (visible on base01)
        _                => theme.accent_fg(),  // base00 on dark, base07 on light
    }
}

/// Formats a UTC offset difference in whole hours as a 4-char string.
/// e.g. +15 → "+15h", -3 → " -3h", 0 → " ±0h"
pub fn format_offset(hours: i32) -> String {
    if hours == 0 {
        " ±0h".to_string()
    } else if hours > 0 {
        format!("+{:2}h", hours)
    } else {
        format!("{:3}h", hours)
    }
}

/// Returns a date difference indicator string.
/// "" when same day, " ↑" when +1 day, " ↓" when -1 day, " +N" or " -N" for larger.
pub fn date_indicator(display_date: chrono::NaiveDate, loc_date: chrono::NaiveDate) -> String {
    let diff = (loc_date - display_date).num_days();
    match diff {
        0 => "".to_string(),
        1 => " ↑".to_string(),
        -1 => " ↓".to_string(),
        n if n > 0 => format!(" +{}", n),
        n => format!(" {}", n),
    }
}

pub fn render(f: &mut Frame, app: &App, theme: &crate::theme::Theme) {
    let current_hour = Local::now().hour();
    let area = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(3),
        ])
        .split(area);

    // Title bar
    let title_line = Line::from(vec![
        Span::styled(" wt — World Time  ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(format!("  {}  ", app.display_date.format("%Y-%m-%d %A"))),
    ]);
    f.render_widget(Paragraph::new(title_line), chunks[0]);

    // Compute weekend conflicts across all timezones
    let mut all_tzs: Vec<chrono_tz::Tz> = vec![app.home_tz];
    all_tzs.extend(app.locations.iter().map(|(_, tz)| *tz));
    let conflicts = weekend_conflicts(app.display_date, app.home_tz, &all_tzs);

    // Build table header
    let header_cells: Vec<Cell> = std::iter::once(Cell::from("Location"))
        .chain(std::iter::once(Cell::from("Δ")))
        .chain(std::iter::once(Cell::from("Now")))
        .chain((0u32..24).map(|h| {
            let style = if h == current_hour && app.display_date == app.today {
                Style::default().bg(theme.palette[13]).fg(theme.palette[0]).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.palette[5])
            };
            Cell::from(format!("{:02}", h)).style(style)
        }))
        .collect();
    let header = Row::new(header_cells).style(Style::default().add_modifier(Modifier::BOLD));

    // Build home row (row 0)
    let home_cells_data = home_anchored_row(app.display_date, app.home_tz, app.home_tz);
    let home_now = Local::now().with_timezone(&app.home_tz);
    let home_now_str = home_now.format("%H:%M %Z").to_string();
    let home_name_cell = Cell::from(format!("{} 🏠", app.home_name));
    let home_delta_cell = Cell::from(" ±0h");
    let home_now_cell = Cell::from(home_now_str);
    let home_hour_cells: Vec<Cell> = home_cells_data.iter().enumerate().map(|(h, cell)| {
        let period = day_period(cell.local_hour);
        let bg = period_color(period, theme);
        let fg = period_fg(period, theme);
        let mut style = Style::default().bg(bg).fg(fg);
        if cell.is_weekend {
            style = style.fg(theme.weekend_fg(bg)); // base0B green, contrast-adjusted
        }
        if h as u32 == current_hour && app.display_date == app.today {
            style = style.add_modifier(Modifier::REVERSED);
        }
        let label = if conflicts[h] { "⚠ ".to_string() } else { format!("{:02}", cell.local_hour) };
        Cell::from(label).style(style)
    }).collect();
    let mut home_row_cells = vec![home_name_cell, home_delta_cell, home_now_cell];
    home_row_cells.extend(home_hour_cells);
    let home_row = Row::new(home_row_cells);

    // Build location rows
    let loc_rows: Vec<Row> = app.locations.iter().map(|(loc, tz)| {
        let cells_data = home_anchored_row(app.display_date, app.home_tz, *tz);
        let now_in_tz = Local::now().with_timezone(tz);
        let indicator = date_indicator(app.display_date, now_in_tz.date_naive());
        let now_str = format!("{}{}", now_in_tz.format("%H:%M %Z"), indicator);

        // Compute offset: loc_tz UTC offset minus home_tz UTC offset at current moment
        let loc_offset_secs = Local::now().with_timezone(tz).offset().fix().local_minus_utc();
        let home_offset_secs = Local::now().with_timezone(&app.home_tz).offset().fix().local_minus_utc();
        let delta_hours = (loc_offset_secs - home_offset_secs) / 3600;
        let delta_str = format_offset(delta_hours);

        let name_cell = Cell::from(loc.name.clone());
        let delta_cell = Cell::from(delta_str);
        let now_cell = Cell::from(now_str);
        let hour_cells_rendered: Vec<Cell> = cells_data.iter().enumerate().map(|(h, cell)| {
            let period = day_period(cell.local_hour);
            let bg = period_color(period, theme);
            let fg = period_fg(period, theme);
            let mut style = Style::default().bg(bg).fg(fg);
            if cell.is_weekend {
                style = style.fg(theme.weekend_fg(bg)); // base0B green, contrast-adjusted
            }
            if h as u32 == current_hour && app.display_date == app.today {
                style = style.add_modifier(Modifier::REVERSED);
            }
            let label = if conflicts[h] { "⚠ ".to_string() } else { format!("{:02}", cell.local_hour) };
            Cell::from(label).style(style)
        }).collect();
        let mut all_cells = vec![name_cell, delta_cell, now_cell];
        all_cells.extend(hour_cells_rendered);
        Row::new(all_cells)
    }).collect();

    let mut rows: Vec<Row> = vec![home_row];
    rows.extend(loc_rows);

    let widths: Vec<Constraint> = std::iter::once(Constraint::Length(20))  // Location
        .chain(std::iter::once(Constraint::Length(5)))   // Δ
        .chain(std::iter::once(Constraint::Length(12)))  // Now
        .chain((0..24).map(|_| Constraint::Length(3)))   // Hour cells
        .collect();

    let table = Table::new(rows, widths)
        .header(header)
        .block(Block::default().borders(Borders::ALL).title(" Timezones "));

    f.render_widget(table, chunks[1]);

    // Calendar footer
    render_calendar_footer(f, app, chunks[2]);

    if app.show_help {
        render_help_overlay(f, theme);
    }
}

fn render_calendar_footer(f: &mut Frame, app: &App, area: Rect) {
    use chrono::{Datelike, Duration};
    let dates: Vec<chrono::NaiveDate> = (-2i64..=2).map(|d| app.display_date + Duration::days(d)).collect();
    let mut spans: Vec<Span> = vec![Span::raw(" ◀  ")];
    for d in &dates {
        let is_current = *d == app.display_date;
        let is_today   = *d == app.today;
        let label = format!(
            " {} {:02} {} ",
            d.format("%a"),
            d.day(),
            if is_today { "★" } else { " " }
        );
        if is_current {
            spans.push(Span::styled(label, Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)));
        } else {
            spans.push(Span::raw(label));
        }
    }
    spans.push(Span::raw("  ▶   q:quit  t:today  ?:help"));

    let line = Line::from(spans);
    let block = Block::default().borders(Borders::ALL).title(" Calendar ");
    let para = Paragraph::new(line).block(block);
    f.render_widget(para, area);
}

fn render_help_overlay(f: &mut Frame, theme: &crate::theme::Theme) {
    use ratatui::widgets::Clear;

    let area = f.area();
    // Center a box 44 wide × 14 tall
    let w = 44u16;
    let h = 14u16;
    let x = area.width.saturating_sub(w) / 2;
    let y = area.height.saturating_sub(h) / 2;
    let overlay = Rect::new(x, y, w.min(area.width), h.min(area.height));

    f.render_widget(Clear, overlay);

    let text = vec![
        Line::from(Span::styled(" wt — World Time  Help ", Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from("  ← / →       Previous / next day"),
        Line::from("  t            Jump to today"),
        Line::from("  q / Ctrl+C   Quit"),
        Line::from("  ? / h        Show / hide this help"),
        Line::from(""),
        Line::from("  --add <TZ>       Append timezones"),
        Line::from("  --locations <TZ> Replace timezone list"),
        Line::from(""),
        Line::from("  Config: ~/.config/worldtime/config.toml"),
        Line::from(""),
        Line::from(Span::styled("  Press any key to close", Style::default().fg(theme.palette[4]))),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Help ")
        .style(Style::default().bg(theme.palette[0]).fg(theme.palette[5]));

    let para = Paragraph::new(text).block(block);
    f.render_widget(para, overlay);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_period_to_color_is_distinct() {
        let theme = crate::theme::Theme::default();
        let night = period_color(DayPeriod::Night, &theme);
        let day   = period_color(DayPeriod::Day, &theme);
        assert_ne!(night, day);
    }

    #[test]
    fn test_all_periods_have_color() {
        let theme = crate::theme::Theme::default();
        let periods = [DayPeriod::Night, DayPeriod::Dawn, DayPeriod::Day, DayPeriod::Dusk];
        let colors: Vec<Color> = periods.iter().map(|p| period_color(*p, &theme)).collect();
        for i in 0..colors.len() {
            for j in (i+1)..colors.len() {
                assert_ne!(colors[i], colors[j], "periods {:?} and {:?} have same color", periods[i], periods[j]);
            }
        }
    }

    #[test]
    fn test_night_uses_base01_not_base00() {
        let theme = crate::theme::Theme::default();
        let night_bg = period_color(DayPeriod::Night, &theme);
        assert_ne!(night_bg, theme.palette[0], "Night must use base01, not base00 (the default bg)");
        assert_eq!(night_bg, theme.palette[1], "Night must use base01");
    }

    #[test]
    fn test_period_fg_night_uses_base04() {
        let theme = crate::theme::Theme::default();
        let fg = period_fg(DayPeriod::Night, &theme);
        assert_eq!(fg, theme.palette[4], "Night FG must be base04");
    }

    #[test]
    fn test_period_fg_day_dark_theme_uses_base00() {
        // Default theme (Catppuccin Mocha) is dark: base00 luma ≈ 30, well below 128.
        let theme = crate::theme::Theme::default();
        assert!(!theme.is_light(), "default theme should be dark");
        let fg = period_fg(DayPeriod::Day, &theme);
        assert_eq!(fg, theme.palette[0], "Day FG on dark theme must be base00");
    }

    #[test]
    fn test_period_fg_day_light_theme_uses_base07() {
        use ratatui::style::Color;
        // Build a light theme: base00 = near-white, base07 = near-black.
        let mut theme = crate::theme::Theme::default();
        theme.palette[0] = Color::Rgb(0xff, 0xff, 0xff); // light background
        theme.palette[7] = Color::Rgb(0x00, 0x00, 0x00); // dark text
        assert!(theme.is_light(), "theme with white base00 should be light");
        let fg = period_fg(DayPeriod::Day, &theme);
        assert_eq!(fg, theme.palette[7], "Day FG on light theme must be base07");
    }

    #[test]
    fn test_format_offset_positive() {
        assert_eq!(format_offset(15), "+15h");
    }

    #[test]
    fn test_format_offset_negative() {
        assert_eq!(format_offset(-3), " -3h");
    }

    #[test]
    fn test_format_offset_zero() {
        assert_eq!(format_offset(0), " ±0h");
    }

    #[test]
    fn test_date_indicator_same_day() {
        use chrono::NaiveDate;
        let display = NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        let loc_date = NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        assert_eq!(date_indicator(display, loc_date), "");
    }

    #[test]
    fn test_date_indicator_next_day() {
        use chrono::NaiveDate;
        let display = NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        let loc_date = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
        assert_eq!(date_indicator(display, loc_date), " ↑");
    }

    #[test]
    fn test_date_indicator_prev_day() {
        use chrono::NaiveDate;
        let display = NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        let loc_date = NaiveDate::from_ymd_opt(2026, 3, 13).unwrap();
        assert_eq!(date_indicator(display, loc_date), " ↓");
    }

    #[test]
    fn test_date_indicator_two_days_ahead() {
        use chrono::NaiveDate;
        let display = NaiveDate::from_ymd_opt(2026, 3, 14).unwrap();
        let loc_date = NaiveDate::from_ymd_opt(2026, 3, 16).unwrap();
        assert_eq!(date_indicator(display, loc_date), " +2");
    }
}
