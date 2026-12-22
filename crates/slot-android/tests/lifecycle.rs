use slot_android::lifecycle::{step_for, Step};

#[test]
fn stop_saves_without_quitting() {
    assert_eq!(step_for("Stop"), Step::Save);
}

#[test]
fn pause_and_resume_close_and_open_the_lid() {
    assert_eq!(step_for("Pause"), Step::Pause);
    assert_eq!(step_for("Resume"), Step::Resume);
}

#[test]
fn window_loss_detaches_and_a_new_window_attaches() {
    assert_eq!(step_for("TerminateWindow"), Step::Detach);
    assert_eq!(step_for("InitWindow"), Step::Attach);
}

#[test]
fn destroy_quits() {
    assert_eq!(step_for("Destroy"), Step::Quit);
}

#[test]
fn anything_else_does_nothing() {
    assert_eq!(step_for("LowMemory"), Step::Nothing);
    assert_eq!(step_for("SaveState"), Step::Nothing);
}

#[test]
fn start_brings_the_sound_back() {
    assert_eq!(step_for("Start"), Step::Start);
}

#[test]
fn focus_comes_and_goes() {
    assert_eq!(step_for("LostFocus"), Step::Unfocus);
    assert_eq!(step_for("GainedFocus"), Step::Focus);
}
