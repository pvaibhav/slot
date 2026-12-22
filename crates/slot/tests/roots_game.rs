mod common;

use common::tmp_root_with_carts;
use slot::app::App;
use slot_ui::QuickRow;

fn booted_with(lines: &str) -> (tempfile::TempDir, App) {
    let d = tmp_root_with_carts(&["Emerald"]);
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!(
            "cart=\nbrightness=4\nvolume=60\nmuted=0\nclock_set=1\nzone=America/New_York\n{lines}"
        ),
    )
    .unwrap();
    let a = App::boot(d.path());
    (d, a)
}

#[test]
fn the_game_page_is_gone() {
    assert_eq!(
        QuickRow::MAIN,
        [
            QuickRow::General,
            QuickRow::Controls,
            QuickRow::Screen,
            QuickRow::Network,
            QuickRow::Apps,
            QuickRow::About,
        ]
    );
}

#[test]
fn saved_game_settings_are_ignored() {
    let (_d, mut a) =
        booted_with("ff_speed=2\nff_sound=1\nrewind=0\nrumble=0\nleft_stick_dpad=0\n");
    a.set_left_stick(true);
    assert_eq!(a.ff_speed(), slot_store::FF_SPEED_DEFAULT);
    assert!(!a.ff_sound());
    assert!(a.may_rewind());
    assert!(a.rumble_enabled());
    assert!(a.left_stick_dpad());
}
