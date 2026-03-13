use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

pub enum Action {
    NextDay,
    PrevDay,
    Today,
    Help,
    Quit,
    None,
}

pub fn poll_event() -> anyhow::Result<Action> {
    if event::poll(Duration::from_millis(250))? {
        if let Event::Key(KeyEvent { code, modifiers, .. }) = event::read()? {
            return Ok(match (code, modifiers) {
                (KeyCode::Char('q'), _) => Action::Quit,
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => Action::Quit,
                (KeyCode::Right, _) => Action::NextDay,
                (KeyCode::Left, _) => Action::PrevDay,
                (KeyCode::Char('t'), _) => Action::Today,
                (KeyCode::Char('h'), _) | (KeyCode::Char('?'), _) => Action::Help,
                _ => Action::None,
            });
        }
    }
    Ok(Action::None)
}
