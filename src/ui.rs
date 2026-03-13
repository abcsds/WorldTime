use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};
use chrono::{Local, Timelike};
use crate::app::App;
use crate::tz::{day_period, hour_cells, weekend_conflicts, DayPeriod};

pub fn period_color(period: DayPeriod) -> Color {
    match period {
        DayPeriod::Night => Color::Rgb(10, 10, 40),
        DayPeriod::Dawn  => Color::Rgb(120, 60, 40),
        DayPeriod::Day   => Color::Rgb(200, 180, 80),
        DayPeriod::Dusk  => Color::Rgb(160, 70, 30),
    }
}

pub fn render(f: &mut Frame, app: &App) {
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
    let tzs: Vec<chrono_tz::Tz> = app.locations.iter().map(|(_, tz)| *tz).collect();
    let conflicts = weekend_conflicts(app.display_date, &tzs);

    // Build table header
    let header_cells: Vec<Cell> = std::iter::once(Cell::from("Location"))
        .chain(std::iter::once(Cell::from("Now")))
        .chain((0u32..24).map(|h| {
            let style = if h == current_hour && app.display_date == app.today {
                Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
            } else {
                Style::default()
            };
            Cell::from(format!("{:02}", h)).style(style)
        }))
        .collect();
    let header = Row::new(header_cells).style(Style::default().add_modifier(Modifier::BOLD));

    // Build table rows
    let rows: Vec<Row> = app.locations.iter().enumerate().map(|(i, (loc, tz))| {
        let cells_data = hour_cells(app.display_date, tz);
        let now_in_tz = Local::now().with_timezone(tz);
        let now_str = now_in_tz.format("%H:%M %Z").to_string();

        let name_cell = Cell::from(format!(
            "{}{}", loc.name, if i == 0 { " 🏠" } else { "" }
        ));
        let now_cell = Cell::from(now_str);

        let hour_cells_rendered: Vec<Cell> = cells_data.iter().enumerate().map(|(h, cell)| {
            let period = day_period(cell.local_hour);
            let bg = period_color(period);
            let mut style = Style::default().bg(bg).fg(Color::White);
            if cell.is_weekend {
                style = style.fg(Color::LightGreen);
            }
            if h as u32 == current_hour && app.display_date == app.today {
                style = style.add_modifier(Modifier::REVERSED);
            }
            let label = if conflicts[h] {
                "⚠ ".to_string()
            } else {
                format!("{:02}", cell.local_hour)
            };
            Cell::from(label).style(style)
        }).collect();

        let mut all_cells = vec![name_cell, now_cell];
        all_cells.extend(hour_cells_rendered);
        Row::new(all_cells)
    }).collect();

    let widths: Vec<Constraint> = std::iter::once(Constraint::Length(20))
        .chain(std::iter::once(Constraint::Length(10)))
        .chain((0..24).map(|_| Constraint::Length(3)))
        .collect();

    let table = Table::new(rows, widths)
        .header(header)
        .block(Block::default().borders(Borders::ALL).title(" Timezones "));

    f.render_widget(table, chunks[1]);

    // Calendar footer
    render_calendar_footer(f, app, chunks[2]);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_period_to_color_is_distinct() {
        let night = period_color(DayPeriod::Night);
        let day   = period_color(DayPeriod::Day);
        assert_ne!(night, day);
    }

    #[test]
    fn test_all_periods_have_color() {
        let periods = [DayPeriod::Night, DayPeriod::Dawn, DayPeriod::Day, DayPeriod::Dusk];
        let colors: Vec<Color> = periods.iter().map(|p| period_color(*p)).collect();
        // All four colors should be distinct
        for i in 0..colors.len() {
            for j in (i+1)..colors.len() {
                assert_ne!(colors[i], colors[j], "periods {:?} and {:?} have same color", periods[i], periods[j]);
            }
        }
    }
}
