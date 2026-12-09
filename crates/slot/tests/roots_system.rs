mod common;

use std::time::Duration;

use common::{app_playing_in, panel, tmp_root_with_carts};
use slot_input::Action;
use slot_ui::QuickRow;

#[test]
fn the_system_rows_moved_to_general_and_tools() {
    assert_eq!(
        &QuickRow::GENERAL[QuickRow::GENERAL.len() - 2..],
        [QuickRow::Wifi, QuickRow::DateTime]
    );
    assert_eq!(QuickRow::NETWORK.last(), Some(&QuickRow::CheckUpdates));
    assert_eq!(QuickRow::General.label(), "General");
    assert_eq!(QuickRow::Wifi.parent(), Some(QuickRow::General));
    assert_eq!(QuickRow::CheckUpdates.parent(), Some(QuickRow::Network));
    assert_eq!(QuickRow::WifiPower.parent(), Some(QuickRow::Wifi));
}

fn card_saying(line: &str) -> tempfile::TempDir {
    let d = tmp_root_with_carts(&["Emerald"]);
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!(
            "cart=Emerald\nbrightness=4\nvolume=60\nmuted=0\nclock_set=1\nzone=America/New_York\n{line}\n"
        ),
    )
    .unwrap();
    d
}

#[test]
fn saved_lid_off_is_ignored() {
    let d = card_saying("lid_off_min=30");
    let mut a = app_playing_in(d.path(), "Emerald");
    a.set_power(panel(d.path(), Duration::from_secs(2)).0);
    a.apply(Action::LidClose);
    for _ in 0..140 {
        a.update(1.0 / 60.0);
    }
    assert!(
        a.powering_off(),
        "a saved 30 minutes outlived the 2 s timeout"
    );
}

#[test]
fn saved_battery_display_is_ignored() {
    let d = card_saying("battery_display=percent");
    let s = slot_store::read_slot_state(d.path());
    slot_store::write_slot_state(d.path(), &s).unwrap();
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    assert!(!text.contains("battery_display"), "{text}");
}
