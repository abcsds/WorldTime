use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

pub enum Action {
    NextDay,
    PrevDay,
    Today,
    Help,
    Quit,
    ToggleView,
    ScrollUp,
    ScrollDown,
    ScrollLeft,
    ScrollRight,
    None,
}

pub fn poll_event() -> anyhow::Result<Action> {
    if event::poll(Duration::from_millis(250))? {
        if let Event::Key(KeyEvent { code, modifiers, .. }) = event::read()? {
            return Ok(match (code, modifiers) {
                (KeyCode::Char('q'), _) => Action::Quit,
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => Action::Quit,
                (KeyCode::Right, _) => Action::ScrollRight,
                (KeyCode::Left, _) => Action::ScrollLeft,
                (KeyCode::Up, _) => Action::ScrollUp,
                (KeyCode::Down, _) => Action::ScrollDown,
                (KeyCode::Char(']'), _) => Action::NextDay,
                (KeyCode::Char('['), _) => Action::PrevDay,
                (KeyCode::Char('t'), _) => Action::Today,
                (KeyCode::Char('f'), _) => Action::ToggleView,
                (KeyCode::Char('h'), _) | (KeyCode::Char('?'), _) => Action::Help,
                _ => Action::None,
            });
        }
    }
    Ok(Action::None)
}

#[cfg(test)]
mod tests {
    use super::Action;

    #[test]
    fn test_action_variants_exist() {
        let _ = Action::NextDay;
        let _ = Action::PrevDay;
        let _ = Action::Today;
        let _ = Action::Help;
        let _ = Action::Quit;
        let _ = Action::ToggleView;
        let _ = Action::ScrollUp;
        let _ = Action::ScrollDown;
        let _ = Action::ScrollLeft;
        let _ = Action::ScrollRight;
        let _ = Action::None;
    }
}
