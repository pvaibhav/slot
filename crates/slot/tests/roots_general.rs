mod common;

use common::tmp_root_with_carts;
use slot::app::{App, Phase};
use slot_input::Action;
use slot_ui::QuickRow;

#[test]
fn the_general_page_holds_the_shelf_and_device_rows() {
    assert_eq!(
        QuickRow::GENERAL,
        [
            QuickRow::Theme,
            QuickRow::Wallpaper,
            QuickRow::WallpaperTint,
            QuickRow::ShelfMode,
            QuickRow::Recents,
            QuickRow::Wifi,
            QuickRow::DateTime,
        ]
    );
}

#[test]
fn a_card_left_in_kid_mode_opens_the_menu() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=\nbrightness=4\nvolume=60\nmuted=0\nclock_set=1\nzone=America/New_York\nkid_mode=one\nkid_shelf=gba\nshow_titles=1\n",
    )
    .unwrap();
    let mut a = App::boot(d.path());
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Shelf));
    a.apply(Action::QuickMenu);
    assert_eq!(a.quick_menu(), Some(QuickRow::General));
}
