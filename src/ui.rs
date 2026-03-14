use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};
use crate::app::App;
use crate::tz::{day_period, home_anchored_row, weekend_conflicts, DayPeriod};

/// Returns the style for column header cells (both name row and sub-header row) per R-11.
///
/// When `viewing_today` is true (display_date == today), all column headers are highlighted
/// with `base0D` (blue accent) as background and `base00` as foreground, plus `BOLD`.
/// This applies to ALL location columns because in the transposed layout every location column
/// contains the current-hour row, so every column "is in the same column as the current hour".
///
/// When not viewing today, returns plain `BOLD` (no color override).
pub fn column_header_style(viewing_today: bool, theme: &crate::theme::Theme) -> Style {
    if viewing_today {
        Style::default()
            .bg(theme.palette[13]) // base0D — blue accent (R-11)
            .fg(theme.palette[0])  // base00 — contrast foreground (R-11)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::BOLD)
    }
}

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

/// Returns the 2-char display code for a location.
/// Uses `loc.code` if set; otherwise first 2 chars of `loc.name`, uppercased.
pub fn location_code(name: &str, code: &Option<String>) -> String {
    if let Some(c) = code {
        c.chars().take(2).collect::<String>().to_uppercase()
    } else {
        name.chars().take(2).collect::<String>().to_uppercase()
    }
}

/// Returns the 2-char display code for the home column.
pub fn home_code(home_name: &str) -> String {
    let code: String = home_name.chars().take(2).collect::<String>().to_uppercase();
    if code.is_empty() { "HO".to_string() } else { code }
}

pub fn render(f: &mut Frame, app: &App, theme: &crate::theme::Theme) {
    render_transposed(f, app, theme);
}

fn render_transposed(f: &mut Frame, app: &App, theme: &crate::theme::Theme) {
    use chrono::{Local, Offset, Timelike};

    let current_hour = Local::now().hour() as usize;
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

    // Geometry
    // Hr column = 4 chars wide; each location column = 6 chars wide
    let hr_width: u16 = 4;
    let col_width: u16 = 6;
    // -2 for table borders, -1 separator column
    let available_w = chunks[1].width.saturating_sub(hr_width + 3);
    let visible_cols = ((available_w) / col_width) as usize;
    let visible_cols = visible_cols.max(1); // always show at least 1 column

    // Total columns = home (index 0) + all locations
    let total_cols = 1 + app.locations.len();
    // Clamp col_offset so we never scroll past the last column
    let col_offset = app.col_offset.min(total_cols.saturating_sub(1));

    // Which column indices to show
    let col_range: Vec<usize> = (col_offset..total_cols).take(visible_cols).collect();
    let show_right_overflow = col_offset + col_range.len() < total_cols;
    let show_left_overflow = col_offset > 0;

    // Pre-compute weekend conflicts (indexed by home hour 0..24)
    let mut all_tzs: Vec<chrono_tz::Tz> = vec![app.home_tz];
    all_tzs.extend(app.locations.iter().map(|(_, tz)| *tz));
    let conflicts = weekend_conflicts(app.display_date, app.home_tz, &all_tzs);

    // Per-column metadata
    struct ColData {
        code: String,
        delta_str: String,
        now_str: String,
        cells: Vec<crate::tz::HourCell>,
    }

    let now = Local::now();
    let home_offset_secs = now.with_timezone(&app.home_tz).offset().fix().local_minus_utc();

    let col_data: Vec<ColData> = col_range.iter().map(|&ci| {
        if ci == 0 {
            let cells = home_anchored_row(app.display_date, app.home_tz, app.home_tz);
            let home_now = now.with_timezone(&app.home_tz);
            let code = if let Some(ref c) = app.home_code {
                c.chars().take(2).collect::<String>().to_uppercase()
            } else {
                home_code(&app.home_name)
            };
            ColData {
                code: format!("🏠{}", code),
                delta_str: " ±0h".to_string(),
                now_str: home_now.format("%H:%M").to_string(),
                cells,
            }
        } else {
            let (loc, tz) = &app.locations[ci - 1];
            let cells = home_anchored_row(app.display_date, app.home_tz, *tz);
            let now_in_tz = now.with_timezone(tz);
            let indicator = date_indicator(app.display_date, now_in_tz.date_naive());
            let loc_offset_secs = now_in_tz.offset().fix().local_minus_utc();
            let delta_h = (loc_offset_secs - home_offset_secs) / 3600;
            ColData {
                code: location_code(&loc.name, &loc.code),
                delta_str: format_offset(delta_h),
                now_str: format!("{}{}", now_in_tz.format("%H:%M"), indicator),
                cells,
            }
        }
    }).collect();

    // R-11: when viewing today, column headers get base0D bg / base00 fg / BOLD
    let viewing_today = app.display_date == app.today;
    let header_style = column_header_style(viewing_today, theme);

    // Header row 1: "Hr" + location codes (with overflow indicators)
    let mut name_cells: Vec<Cell> = vec![
        Cell::from("Hr").style(header_style)
    ];
    for (i, cd) in col_data.iter().enumerate() {
        let label = if i == 0 && show_left_overflow {
            "◀…".to_string()
        } else if i == col_data.len() - 1 && show_right_overflow {
            format!("{}▶", &cd.code)
        } else {
            cd.code.clone()
        };
        name_cells.push(Cell::from(label).style(header_style));
    }
    let header_row1 = Row::new(name_cells).height(1);

    // Header row 2: blank Hr + delta/now subheader per col (same base0D/BOLD per R-11)
    let mut sub_cells: Vec<Cell> = vec![Cell::from("").style(header_style)];
    for cd in &col_data {
        let sub = format!("{} {}", cd.delta_str.trim(), cd.now_str);
        sub_cells.push(Cell::from(sub).style(header_style));
    }
    let header_row2 = Row::new(sub_cells).height(1);

    // Vertical scroll: keep focused_row visible
    // Available data rows = inner height minus borders (2) and 2 header rows
    let table_inner_h = chunks[1].height.saturating_sub(4) as usize;
    let table_inner_h = table_inner_h.max(1);
    let focused = app.focused_row.min(23);

    let scroll_start = if focused < table_inner_h {
        0
    } else {
        focused - table_inner_h + 1
    };
    let row_range: Vec<usize> = (scroll_start..24).take(table_inner_h).collect();

    // Data rows
    let data_rows: Vec<Row> = row_range.iter().map(|&h| {
        let is_focused = h == focused;
        let is_current = h == current_hour && app.display_date == app.today;

        // Hr cell
        let hr_label = format!("{:02}", h);
        let hr_style = if is_focused || is_current {
            Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            Style::default()
        };
        let hr_cell = Cell::from(hr_label).style(hr_style);

        // Location cells
        let loc_cells: Vec<Cell> = col_data.iter().map(|cd| {
            let cell = &cd.cells[h];
            let period = day_period(cell.local_hour);
            let bg = period_color(period, theme);
            let fg = period_fg(period, theme);
            let mut style = Style::default().bg(bg).fg(fg);
            if cell.is_weekend {
                style = style.fg(theme.weekend_fg(bg));
            }
            if conflicts[h] {
                style = style.fg(theme.palette[8]); // base08 — red for ⚠ conflict
            }
            if is_current {
                style = style.add_modifier(Modifier::REVERSED);
            }
            let label = if conflicts[h] {
                "⚠ ".to_string()
            } else {
                format!("{:02}", cell.local_hour)
            };
            Cell::from(label).style(style)
        }).collect();

        let mut all_cells = vec![hr_cell];
        all_cells.extend(loc_cells);
        Row::new(all_cells).height(1)
    }).collect();

    // Assemble table
    let mut all_rows: Vec<Row> = vec![header_row1, header_row2];
    all_rows.extend(data_rows);

    let mut widths: Vec<Constraint> = vec![Constraint::Length(hr_width)];
    for _ in &col_data {
        widths.push(Constraint::Length(col_width));
    }

    let block_title = if show_left_overflow || show_right_overflow {
        format!(" Timezones [{}/{}] ", col_offset + 1, total_cols)
    } else {
        " Timezones ".to_string()
    };

    let table = Table::new(all_rows, widths)
        .block(Block::default().borders(Borders::ALL).title(block_title));
    f.render_widget(table, chunks[1]);

    // Footer
    render_calendar_footer(f, app, chunks[2]);

    if app.show_help {
        render_help_overlay(f, app, theme);
    }
}

fn render_calendar_footer(f: &mut Frame, app: &App, area: Rect) {
    use chrono::{Datelike, Duration};
    let dates: Vec<chrono::NaiveDate> = (-2i64..=2)
        .map(|d| app.display_date + Duration::days(d))
        .collect();
    let mut spans: Vec<Span> = vec![Span::raw(" ◀  ")];
    for d in &dates {
        let is_current = *d == app.display_date;
        let is_today = *d == app.today;
        let label = format!(
            " {} {:02} {} ",
            d.format("%a"),
            d.day(),
            if is_today { "★" } else { " " }
        );
        if is_current {
            spans.push(Span::styled(
                label,
                Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD),
            ));
        } else {
            spans.push(Span::raw(label));
        }
    }
    spans.push(Span::raw("  ▶   []:day  ↑↓:row  ←→:col  t:today  q:quit  ?:help"));

    let line = Line::from(spans);
    let block = Block::default().borders(Borders::ALL).title(" Calendar ");
    let para = Paragraph::new(line).block(block);
    f.render_widget(para, area);
}

fn render_help_overlay(f: &mut Frame, app: &App, theme: &crate::theme::Theme) {
    use ratatui::widgets::Clear;

    // Build the location legend lines first so we know how many there are.
    // Home column + each configured location.
    let mut legend_lines: Vec<Line> = Vec::new();
    let home_c = if let Some(ref c) = app.home_code {
        c.chars().take(2).collect::<String>().to_uppercase()
    } else {
        home_code(&app.home_name)
    };
    legend_lines.push(Line::from(format!("  🏠{}  {}", home_c, app.home_name)));
    for (loc, _tz) in &app.locations {
        let c = location_code(&loc.name, &loc.code);
        legend_lines.push(Line::from(format!("  {}   {}", c, loc.name)));
    }

    // Fixed lines count: title(1) + blank(1) + LOCATIONS header(1) + legend + blank(1)
    //   + KEYS header(1) + 6 key lines + blank(1) + config(1) + blank(1) + close(1) = 15 fixed lines
    let fixed_lines: u16 = 15;
    let h = fixed_lines + legend_lines.len() as u16;

    let area = f.area();
    let w = 52u16;
    let x = area.width.saturating_sub(w) / 2;
    let y = area.height.saturating_sub(h) / 2;
    let overlay = Rect::new(x, y, w.min(area.width), h.min(area.height));

    f.render_widget(Clear, overlay);

    let mut text: Vec<Line> = vec![
        Line::from(Span::styled(" wt — World Time  Help ", Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(Span::styled("  LOCATIONS", Style::default().add_modifier(Modifier::BOLD))),
    ];
    text.extend(legend_lines);
    text.extend(vec![
        Line::from(""),
        Line::from(Span::styled("  KEYS", Style::default().add_modifier(Modifier::BOLD))),
        Line::from("  ↑ / ↓        Move focused hour row"),
        Line::from("  ← / →        Scroll location columns"),
        Line::from("  [ / ]        Previous / next day"),
        Line::from("  t            Jump to today"),
        Line::from("  q / Ctrl+C   Quit"),
        Line::from("  ? / h        Show / hide this help"),
        Line::from(""),
        Line::from("  Config: ~/.config/worldtime/config.toml"),
        Line::from(""),
        Line::from(Span::styled("  Press any key to close", Style::default().fg(theme.palette[4]))),
    ]);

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

    #[test]
    fn test_location_code_uses_code_field() {
        assert_eq!(location_code("Seoul", &Some("SE".to_string())), "SE");
    }

    #[test]
    fn test_location_code_falls_back_to_name() {
        assert_eq!(location_code("Vienna", &None), "VI");
    }

    #[test]
    fn test_location_code_uppercases() {
        assert_eq!(location_code("berlin", &None), "BE");
    }

    #[test]
    fn test_home_code_two_chars() {
        assert_eq!(home_code("Local (CST)"), "LO");
        assert_eq!(home_code("HO"), "HO");
    }

    #[test]
    #[allow(non_snake_case)]
    fn test_home_code_empty_falls_back_to_HO() {
        assert_eq!(home_code(""), "HO");
    }

    /// R-11: column_header_style returns base0D bg + base00 fg + BOLD when viewing today,
    /// and plain BOLD (no bg/fg override) when not viewing today.
    #[test]
    fn test_r11_column_header_style_viewing_today() {
        let theme = crate::theme::Theme::default();
        let style = column_header_style(true, &theme);

        // Background must be base0D (palette[13])
        assert_eq!(
            style.bg, Some(theme.palette[13]),
            "header bg must be base0D (palette[13]) when viewing today"
        );
        // Foreground must be base00 (palette[0])
        assert_eq!(
            style.fg, Some(theme.palette[0]),
            "header fg must be base00 (palette[0]) when viewing today"
        );
        // Must include BOLD
        assert!(
            style.add_modifier.contains(Modifier::BOLD),
            "header style must include BOLD when viewing today"
        );
    }

    #[test]
    fn test_r11_column_header_style_not_today() {
        let theme = crate::theme::Theme::default();
        let style = column_header_style(false, &theme);

        // No bg/fg override when not viewing today
        assert_eq!(style.bg, None, "header bg must be None when not viewing today");
        assert_eq!(style.fg, None, "header fg must be None when not viewing today");
        // Still BOLD
        assert!(
            style.add_modifier.contains(Modifier::BOLD),
            "header style must always include BOLD"
        );
    }

    #[test]
    fn test_r11_base0d_and_base00_are_distinct() {
        // Sanity check: the two colors used in R-11 must differ for readable contrast.
        let theme = crate::theme::Theme::default();
        assert_ne!(
            theme.palette[13], theme.palette[0],
            "base0D (palette[13]) must differ from base00 (palette[0])"
        );
    }

    #[test]
    fn test_conflict_fg_uses_base08() {
        // R-22: conflict ⚠ cells must use base08 (red) as foreground,
        // which is palette[8] in the base16 scheme.
        // Verify that palette[8] is visually distinct from palette[5] (the normal fg)
        // so the conflict color is not accidentally the same as any regular period fg.
        let theme = crate::theme::Theme::default();
        // palette[8] is base08 — the red/error accent used for conflict cells
        let conflict_fg = theme.palette[8];
        // palette[5] is base05 — the default body text / normal fg
        let normal_fg = theme.palette[5];
        assert_ne!(
            conflict_fg, normal_fg,
            "base08 (conflict fg, palette[8]) must be distinct from base05 (palette[5])"
        );
        // Also verify it is a valid Color (non-Reset) by checking it is Rgb
        match conflict_fg {
            ratatui::style::Color::Rgb(_, _, _) => {}
            other => panic!("expected palette[8] to be Color::Rgb, got {:?}", other),
        }
    }
}
