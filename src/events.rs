use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

pub enum Action {
    NextDay,
    PrevDay,
    Today,
    Help,
    Quit,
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
    fn test_action_enum_is_exhaustive() {
        // This test ensures all Action variants compile and can be matched.
        // If a variant is added or removed, this test will fail to compile.
        let a = Action::None;
        let _: &str = match a {
            Action::NextDay => "next_day",
            Action::PrevDay => "prev_day",
            Action::Today => "today",
            Action::Help => "help",
            Action::Quit => "quit",
            Action::ScrollUp => "scroll_up",
            Action::ScrollDown => "scroll_down",
            Action::ScrollLeft => "scroll_left",
            Action::ScrollRight => "scroll_right",
            Action::None => "none",
        };
    }
}
