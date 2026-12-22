#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Step {
    Pause,
    Resume,
    Save,
    Detach,
    Attach,
    Quit,
    Start,
    Unfocus,
    Focus,
    Nothing,
}

pub fn step_for(event: &str) -> Step {
    match event {
        "Pause" => Step::Pause,
        "Resume" => Step::Resume,
        "Stop" => Step::Save,
        "Start" => Step::Start,
        "TerminateWindow" => Step::Detach,
        "InitWindow" => Step::Attach,
        "Destroy" => Step::Quit,
        "LostFocus" => Step::Unfocus,
        "GainedFocus" => Step::Focus,
        _ => Step::Nothing,
    }
}
