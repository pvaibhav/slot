mod common;

use common::{
    app_booting_at, app_booting_with_clock, app_playing_in, tmp_root_with_carts, Clock,
    CLOCK_IS_SET,
};
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{read_slot_state, write_slot_state, Appearance, SlotState, WallpaperPick, Zone};
#[cfg(feature = "nds")]
use slot_store::{GbColors, GbPalette};
use slot_ui::{
    Draw, Icon, QuickMenuFaces, QuickRow, QuickValue, TexId, Toast, HINT_EDGE, MENU_PAD, MOUTH_H,
    OUT_H, OUT_W,
};
use tempfile::TempDir;

fn on_carousel_with(state: SlotState) -> (TempDir, App, Clock) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..state
        },
    )
    .expect("write slot.state");
    let (a, clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(
        matches!(a.phase(), Phase::Shelf),
        "not on the carousel: {:?}",
        a.phase()
    );
    (d, a, clock)
}

fn on_carousel() -> (TempDir, App, Clock) {
    on_carousel_with(SlotState::default())
}

fn new_york() -> Zone {
    Zone::parse("America/New_York").expect("New York is on the list")
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn open_at(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    let mut path = vec![row];
    while let Some(parent) = path.last().and_then(|r| r.parent()) {
        path.push(parent);
    }
    for (depth, step) in path.iter().rev().enumerate() {
        if depth > 0 {
            press(a, Btn::A);
        }
        for _ in 0..step.position(&a.hidden_rows()) {
            press(a, Btn::Down);
        }
    }
    assert_eq!(a.quick_menu(), Some(row), "the bar never reached {row:?}");
}

#[test]
fn menu_opens_the_quick_menu_with_its_top_row_selected_every_time() {
    let (_d, mut a, _) = on_carousel();
    a.apply(Action::QuickMenu);
    assert_eq!(a.quick_menu(), Some(QuickRow::MAIN[0]));
    press(&mut a, Btn::Down);
    a.apply(Action::QuickMenu);
    a.apply(Action::QuickMenu);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::MAIN[0]),
        "the menu opened where it was last left"
    );
}

#[test]
fn menu_or_b_closes_it_back_onto_the_carousel_where_you_were() {
    for close in [Action::QuickMenu, Action::GbaDown(Btn::B)] {
        let (_d, mut a, _) = on_carousel();
        press(&mut a, Btn::Right);
        assert_eq!(
            a.selected_stem(),
            Some("Fusion"),
            "the carousel never moved"
        );
        a.apply(Action::QuickMenu);
        a.apply(close);
        assert!(
            matches!(a.phase(), Phase::Shelf),
            "{close:?} left {:?}",
            a.phase()
        );
        assert_eq!(a.selected_stem(), Some("Fusion"), "{close:?} lost the cart");
    }
}

#[test]
fn the_quick_menu_is_only_on_the_carousel() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    a.apply(Action::QuickMenu);
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "MENU raised the quick menu over a game: {:?}",
        a.phase()
    );
    assert_eq!(a.quick_menu(), None);
}

#[test]
fn wallpaper_cycles_none_random_per_shelf_then_the_folder_and_saves() {
    let (d, mut a, _) = on_carousel();
    let dir = d.path().join("Wallpapers");
    for name in ["b.png", "Crt.png", "a.png", "Default.png"] {
        std::fs::write(dir.join(name), b"png").unwrap();
    }
    open_at(&mut a, QuickRow::Wallpaper);
    assert_eq!(a.quick_menu(), Some(QuickRow::Wallpaper));
    assert_eq!(
        a.resolved_wallpaper(),
        WallpaperPick::File("Slot.png".into()),
        "a new card did not start on Slot.png"
    );
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::None);
    assert_eq!(read_slot_state(d.path()).wallpaper, WallpaperPick::None);
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::Random);
    assert_eq!(a.resolved_wallpaper().label(), "Random");
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::Shelf);
    assert_eq!(a.resolved_wallpaper().label(), "Per Shelf");
    assert_eq!(read_slot_state(d.path()).wallpaper, WallpaperPick::Shelf);
    for name in [
        "a.png",
        "b.png",
        "Crt.png",
        "Default.png",
        "Slot Blur.png",
        "Slot.png",
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.resolved_wallpaper(), WallpaperPick::File(name.into()));
    }
    press(&mut a, Btn::Left);
    assert_eq!(
        a.resolved_wallpaper(),
        WallpaperPick::File("Slot Blur.png".into())
    );
    press(&mut a, Btn::A);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::Wallpaper),
        "wallpaper opened a page"
    );
}

fn random_card(names: &[&str]) -> TempDir {
    let (d, _, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::Random,
        wallpapers_given: true,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    for name in names {
        std::fs::write(dir.join(name), b"png").unwrap();
    }
    d
}

#[test]
fn random_shows_one_of_the_folder_and_keeps_it_for_the_boot() {
    let d = random_card(&["a.png", "b.png", "c.png"]);
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    let first = a.shown_wallpaper().expect("random showed nothing");
    assert!(
        ["a.png", "b.png", "c.png"].contains(&first.as_str()),
        "{first}"
    );
    for _ in 0..5 {
        assert_eq!(a.shown_wallpaper().as_deref(), Some(first.as_str()));
    }
}

#[test]
fn random_deals_every_wallpaper_once_before_a_repeat_across_boots() {
    let names = ["a.png", "b.png", "c.png"];
    let d = random_card(&names);
    let mut seen: Vec<String> = (0..names.len())
        .map(|_| {
            let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
            a.shown_wallpaper().expect("random showed nothing")
        })
        .collect();
    seen.sort();
    assert_eq!(seen, names);
}

#[test]
fn random_with_an_empty_folder_shows_the_default() {
    let d = random_card(&[]);
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::Random);
    assert_eq!(a.shown_wallpaper(), None);
}

#[test]
fn theme_switches_between_dark_and_light_and_saves() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Theme);
    assert_eq!(a.quick_menu(), Some(QuickRow::Theme));
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Dark));
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Light));
    assert_eq!(read_slot_state(d.path()).appearance, Appearance::Light);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::Theme), "theme opened a page");
    press(&mut a, Btn::Left);
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Dark));
    assert_eq!(read_slot_state(d.path()).appearance, Appearance::Dark);
}

#[test]
fn up_and_down_move_the_bar_and_wrap_at_the_ends() {
    let (_d, mut a, _) = on_carousel();
    a.apply(Action::QuickMenu);
    press(&mut a, Btn::Up);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::About),
        "up from the top did not wrap to the bottom"
    );
    let hidden = a.hidden_rows();
    for want in [
        QuickRow::General,
        QuickRow::Controls,
        QuickRow::Screen,
        QuickRow::Network,
        QuickRow::About,
        QuickRow::General,
    ]
    .into_iter()
    .filter(|r| !hidden.contains(r))
    {
        press(&mut a, Btn::Down);
        assert_eq!(a.quick_menu(), Some(want));
    }
}

#[cfg(feature = "nds")]
#[test]
fn each_systems_colour_correction_flips_on_either_arrow_and_saves_alone() {
    let saved = |d: &TempDir| {
        let s = read_slot_state(d.path());
        (
            s.colour_correction_gba,
            s.colour_correction_gb,
            s.colour_correction_gbc,
        )
    };
    for row in [
        QuickRow::GbaColourCorrection,
        QuickRow::GbColourCorrection,
        QuickRow::GbcColourCorrection,
    ] {
        let (d, mut a, _) = on_carousel();
        open_at(&mut a, row);
        assert_eq!(
            a.quick_value(row),
            Some(QuickValue::Off),
            "{row:?} did not open on the default, which is off"
        );
        for (btn, want) in [
            (Btn::Right, true),
            (Btn::Left, false),
            (Btn::Left, true),
            (Btn::Right, false),
        ] {
            press(&mut a, btn);
            let both = match row {
                QuickRow::GbaColourCorrection => (want, false, false),
                QuickRow::GbColourCorrection => (false, want, false),
                _ => (false, false, want),
            };
            assert_eq!(saved(&d), both, "{row:?} {btn:?}");
            assert_eq!(a.quick_value(row), Some(QuickValue::flag(want)));
        }
    }
}

#[cfg(feature = "nds")]
#[test]
fn colour_correction_leaves_the_settings_around_it_alone() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::GbaColourCorrection);
    press(&mut a, Btn::Right);
    let s = read_slot_state(d.path());
    assert!(s.colour_correction_gba, "the row never took");
    assert!(!s.colour_correction_gb, "the Game Boy picture changed too");
    assert_eq!(
        s.appearance,
        SlotState::default().appearance,
        "the row reached a setting that is not its own"
    );
}

#[test]
fn the_arrows_change_nothing_on_a_row_that_opens() {
    let (d, mut a, _) = on_carousel();
    let before = std::fs::read(d.path().join("Config/slot.state")).expect("read slot.state");
    for row in [QuickRow::General, QuickRow::DateTime, QuickRow::About] {
        open_at(&mut a, row);
        press(&mut a, Btn::Left);
        press(&mut a, Btn::Right);
        assert_eq!(a.quick_menu(), Some(row), "an arrow left {row:?}");
        while a.quick_menu().is_some() {
            press(&mut a, Btn::B);
        }
    }
    assert_eq!(
        std::fs::read(d.path().join("Config/slot.state")).expect("read slot.state"),
        before,
        "an arrow on a row that opens wrote the card"
    );
}

#[test]
fn a_on_about_opens_the_label_and_b_comes_back_to_the_menu() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::About), "{:?}", a.phase());
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::About));
}

#[test]
fn x_on_about_restarts() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(!a.restarting(), "opening About restarted");
    press(&mut a, Btn::X);
    assert!(
        a.restarting() && !a.powering_off(),
        "X on About did not restart"
    );
}

#[test]
fn select_start_on_about_still_restarts() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(a.restart_chord());
    a.apply(Action::Restart);
    assert!(a.restarting() && !a.powering_off());
}

#[test]
fn tools_and_apps_sit_between_screen_and_about() {
    let at = |row| QuickRow::MAIN.iter().position(|r| *r == row);
    assert_eq!(at(QuickRow::Network), at(QuickRow::Screen).map(|i| i + 1));
    assert_eq!(at(QuickRow::Apps), at(QuickRow::Network).map(|i| i + 1));
    assert_eq!(at(QuickRow::About), at(QuickRow::Apps).map(|i| i + 1));
    assert_eq!(QuickRow::Network.label(), "Tools");
    assert_eq!(QuickRow::General.label(), "General");
    assert_eq!(QuickRow::WIFI, [QuickRow::WifiPower, QuickRow::Networks]);
    assert_eq!(QuickRow::GENERAL.last(), Some(&QuickRow::DateTime));
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    open_at(&mut a, QuickRow::Network);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::Server));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::Network));
}

#[test]
fn tools_holds_the_online_tools() {
    assert_eq!(
        QuickRow::NETWORK,
        [
            QuickRow::Server,
            QuickRow::Romm,
            QuickRow::FetchArt,
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt,
            QuickRow::CheckUpdates,
        ]
    );
    assert_eq!(
        QuickRow::NETWORK.map(QuickRow::label),
        [
            "Gamebit",
            "RomM",
            "Fetch Missing Art",
            #[cfg(feature = "nds")]
            "Fetch Box Art",
            "Check for Updates",
        ]
    );
    assert_eq!(QuickRow::WIFI.map(QuickRow::label), ["Wi-Fi", "Network"]);
    assert!(!QuickRow::GENERAL.contains(&QuickRow::FetchArt));
    assert_eq!(QuickRow::FetchArt.parent(), Some(QuickRow::Network));
    assert_eq!(QuickRow::Wifi.parent(), Some(QuickRow::General));
    assert_eq!(QuickRow::CheckUpdates.parent(), Some(QuickRow::Network));
    assert_eq!(QuickRow::WifiPower.parent(), Some(QuickRow::Wifi));
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    for row in QuickRow::NETWORK {
        let shown =
            (row != QuickRow::Romm || cfg!(feature = "romm")) && row.label() != "Fetch Box Art";
        assert_eq!(!a.hidden_rows().contains(&row), shown, "{row:?}");
    }
}

const NO_NETWORK: &str = "Not connected";

#[test]
fn tools_opens_without_wifi_and_its_rows_show_the_message() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Network);
    press(&mut a, Btn::A);
    assert!(a
        .quick_menu()
        .is_some_and(|r| r.page() == QuickRow::NETWORK));
    assert!(a.update_text().is_none());
    for row in [QuickRow::Server, QuickRow::Romm, QuickRow::FetchArt] {
        let (_d, mut a, _) = on_carousel();
        if a.hidden_rows().contains(&row) {
            continue;
        }
        open_at(&mut a, row);
        press(&mut a, Btn::A);
        assert_eq!(a.quick_menu(), Some(row), "{row:?}");
        assert_eq!(
            a.update_text().map(|t| t.0),
            Some(NO_NETWORK.to_string()),
            "{row:?}"
        );
        press(&mut a, Btn::B);
        assert!(a.update_text().is_none(), "{row:?}");
        assert_eq!(a.quick_menu(), Some(row), "{row:?}");
    }
}

#[test]
fn tools_stays_put_when_wifi_drops() {
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    open_at(&mut a, QuickRow::FetchArt);
    assert_eq!(a.quick_menu(), Some(QuickRow::FetchArt));
    a.wifi_send(slot::wifi::Cmd::Disconnect);
    for _ in 0..3 {
        a.tick_ms(a.now() + 1_000);
    }
    assert!(!a.wifi_up());
    assert_eq!(a.quick_menu(), Some(QuickRow::FetchArt));
    assert!(a.update_text().is_none());
}

#[test]
fn no_wifi_hardware_hides_tools_and_wifi() {
    let (d, mut a, _) = on_carousel();
    a.set_wifi_probe(d.path().join("net/wlan0"));
    a.tick_ms(a.now() + 1);
    let hidden = a.hidden_rows();
    assert!(hidden.contains(&QuickRow::Network));
    assert!(hidden.contains(&QuickRow::Wifi));
    assert!(!QuickRow::MAIN.iter().any(|r| *r != QuickRow::Network
        && *r != QuickRow::Apps
        && (cfg!(feature = "nds") || *r != QuickRow::Screen)
        && hidden.contains(r)));
}

#[test]
fn wifi_row_toggles_with_a_and_left_right() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::WifiPower);
    assert_eq!(a.quick_value(QuickRow::WifiPower), Some(QuickValue::On));
    for (btn, off) in [
        (Btn::A, true),
        (Btn::A, false),
        (Btn::Left, true),
        (Btn::Right, false),
        (Btn::Right, true),
    ] {
        press(&mut a, btn);
        assert_eq!(a.wifi_is_off(), off, "{btn:?}");
        assert_eq!(
            a.quick_value(QuickRow::WifiPower),
            Some(QuickValue::flag(!off)),
            "{btn:?}"
        );
        assert_eq!(
            a.quick_menu(),
            Some(QuickRow::WifiPower),
            "{btn:?} moved the bar"
        );
    }
    assert!(read_slot_state(d.path()).wifi_off, "Off was not saved");
}

#[test]
fn wifi_off_leaves_only_the_wifi_row_on_the_wifi_page() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::WifiPower);
    press(&mut a, Btn::A);
    assert!(a.wifi_is_off());
    assert_eq!(
        QuickRow::WifiPower.shown(&a.hidden_rows()),
        [QuickRow::WifiPower]
    );
    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::WifiPower));
    press(&mut a, Btn::A);
    assert!(QuickRow::WifiPower
        .shown(&a.hidden_rows())
        .contains(&QuickRow::Networks));
}

#[test]
fn the_network_row_waits_for_wlan0() {
    let (d, mut a, _) = on_carousel();
    let wlan0 = d.path().join("net/wlan0");
    a.set_wifi_probe(wlan0.clone());
    a.tick_ms(a.now() + 1);
    assert!(a.hidden_rows().contains(&QuickRow::Network));
    std::fs::create_dir_all(&wlan0).unwrap();
    a.tick_ms(a.now() + 1100);
    assert!(!a.hidden_rows().contains(&QuickRow::Network));
    std::fs::remove_dir(&wlan0).unwrap();
    a.tick_ms(a.now() + 1100);
    assert!(!a.hidden_rows().contains(&QuickRow::Network));
}

#[test]
fn the_networks_row_says_off_or_not_connected() {
    let (_d, mut a, _) = on_carousel();
    assert_eq!(a.networks_value(), "Not Connected");
    a.set_wifi_off(true);
    assert_eq!(a.networks_value(), "Off");
}

#[test]
fn fetch_missing_art_waits_for_a_connection() {
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    open_at(&mut a, QuickRow::FetchArt);
    press(&mut a, Btn::A);
    assert!(a.fetch_art().is_some(), "fetch did not open");
}

#[test]
fn a_on_date_and_time_opens_the_clock_at_the_time_it_already_has() {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        zone: new_york(),
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    let picker = a.picker().expect("A on Date & Time did not open the clock");
    assert_eq!(picker.zone(), new_york(), "the city started over");
    assert_eq!(
        picker.secs(),
        CLOCK_IS_SET - CLOCK_IS_SET % 60,
        "the picker does not show the minute the clock is in"
    );
}

#[test]
fn b_on_the_clock_from_the_menu_saves_it_and_comes_back_to_the_menu() {
    let (d, mut a, clock) = on_carousel_with(SlotState {
        zone: new_york(),
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::A);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::A);
    let changed = a.picker().expect("not on the clock").secs() - (CLOCK_IS_SET - CLOCK_IS_SET % 60);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::DateTime), "{:?}", a.phase());
    assert_eq!(
        clock.get(),
        CLOCK_IS_SET + changed,
        "the platform clock was not set"
    );
    let s = read_slot_state(d.path());
    assert_eq!(s.zone, new_york().east(), "the city was not saved");
    assert!(s.clock_set);
}

#[test]
fn b_on_the_first_boot_clock_saves_it_and_goes_on() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut a, _) = app_booting_with_clock(d.path());
    press(&mut a, Btn::B);
    assert!(
        !matches!(a.phase(), Phase::SetClock { .. }),
        "B did not leave the first boot clock"
    );
    assert!(
        read_slot_state(d.path()).clock_set,
        "B did not save the clock"
    );
}

#[test]
fn brightness_and_volume_still_answer_over_the_quick_menu() {
    let (d, mut a, _) = on_carousel();
    let icons: Vec<TexId> = (0..Icon::ALL.len())
        .map(|i| TexId::from_raw(700 + i))
        .collect();
    a.set_icon_faces(icons.clone());
    open_at(&mut a, QuickRow::Theme);
    let before = read_slot_state(d.path());
    a.apply(Action::BrightnessUp);
    a.apply(Action::VolumeDown);
    a.flush_state();
    let after = read_slot_state(d.path());
    assert_eq!(
        (after.brightness, after.volume),
        (before.brightness + 1, before.volume - 5)
    );
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::Theme),
        "a level moved the menu"
    );
    let out = frame(&a);
    assert!(
        out.iter()
            .any(|d| matches!(*d, Draw::Tex { tex, .. } if icons.contains(&tex))),
        "the level's bar is not drawn over the menu"
    );
}

fn fake_faces(a: &mut App) {
    let id = TexId::from_raw;
    a.set_quick_menu_faces(QuickMenuFaces {
        labels: (0..QuickRow::ALL.len())
            .map(|i| [(id(1000 + i), 200, 40), (id(1500 + i), 200, 40)])
            .collect(),
        pointer: (id(700), 32, 48),
        values: (0..QuickValue::ALL.len())
            .map(|i| [(id(2000 + i), 60, 40), (id(2100 + i), 60, 40)])
            .collect(),
        legend: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        legend_light: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        descriptions: [(id(410), 300, 44), (id(411), 340, 44)],
    });
    a.set_quick_clock_faces((id(500), 150, 40), (id(501), 150, 40));
    a.set_clock_legend_faces(
        [[
            (id(420), 80),
            (id(421), 110),
            (id(422), 90),
            (id(423), 100),
            (id(424), 100),
            (id(425), 80),
        ]; 2],
    );
    a.set_clock_title_face((id(430), 260, 40));
}

fn label(row: QuickRow, lit: bool) -> usize {
    if lit {
        1500 + row.index()
    } else {
        1000 + row.index()
    }
}

fn frame(a: &App) -> Vec<Draw> {
    let mut out = Vec::new();
    a.draw(&mut out);
    out
}

fn placed(out: &[Draw], id: usize) -> Option<[f32; 4]> {
    out.iter().find_map(|d| match *d {
        Draw::Tex {
            x, y, w, h, tex, ..
        } if tex == TexId::from_raw(id) => Some([x, y, w, h]),
        _ => None,
    })
}

fn drawn(out: &[Draw], id: usize) -> bool {
    placed(out, id).is_some()
}

#[test]
fn the_carousel_menu_keeps_the_empty_footer_where_the_shelf_left_it() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    for shelf in 0..6 {
        for index in 0..8 {
            a.set_cart_face(shelf, index, TexId::from_raw(79));
        }
    }
    a.set_slot_faces(TexId::from_raw(77), TexId::from_raw(78));
    let shelf = frame(&a);
    assert!(
        drawn(&shelf, 79),
        "the carousel lost its cart before the menu opened"
    );
    let shelf_mouth = strip_y(&a, 78);
    a.apply(Action::QuickMenu);
    let opened = strip_y(&a, 78);
    assert!(
        (opened - shelf_mouth).abs() < 1.0,
        "the carousel menu slid the footer: {shelf_mouth} -> {opened}"
    );
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    let parked = strip_y(&a, 78);
    assert!(
        (parked - (OUT_H as f32 - MOUTH_H)).abs() < 1.0,
        "the empty mouth is not the carousel strip: {parked}"
    );
    let open = frame(&a);
    assert!(
        open.iter()
            .any(|d| matches!(*d, Draw::Part { tex, .. } if tex == TexId::from_raw(77))),
        "the slot back is missing"
    );
    assert!(
        !drawn(&open, 79),
        "a cart is inserted in the footer while no game is playing"
    );
    let (lx, ly, _) = legend_box(&open, 400);
    let (rx, ry, rw) = legend_box(&open, 402);
    let footer = OUT_H as f32 - MOUTH_H;
    assert_eq!((ly, ry), (footer, footer));
    assert!(lx.abs() < 1.0, "Back is not on the left: {lx}");
    let right = rx + rw - HINT_EDGE as f32;
    assert!(
        (right - OUT_W as f32).abs() < 1.0,
        "Open is not on the right: {right}"
    );
    assert!(!drawn(&open, 403), "Resume is on the carousel menu");
    common::reach(
        &mut a,
        QuickRow::General,
        |a| a.quick_menu(),
        |a| press(a, Btn::Down),
    );
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::Theme));
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    let values = frame(&a);
    let (lx, ly, _) = legend_box(&values, 400);
    let (rx, ry, rw) = legend_box(&values, 401);
    let footer = OUT_H as f32 - MOUTH_H;
    assert_eq!((ly, ry), (footer, footer));
    assert!(lx.abs() < 1.0, "Back left the left edge: {lx}");
    let right = rx + rw - HINT_EDGE as f32;
    assert!(
        (right - OUT_W as f32).abs() < 1.0,
        "Change is not on the right: {right}"
    );
    assert!(!drawn(&values, 79), "the value page seated a cart");
}

fn strip_y(a: &App, id: usize) -> f32 {
    frame(a)
        .into_iter()
        .find_map(|d| match d {
            Draw::Part { y, tex, .. } if tex == TexId::from_raw(id) => Some(y),
            _ => None,
        })
        .unwrap_or_else(|| panic!("slot strip {id} is not drawn"))
}

fn legend_box(out: &[Draw], id: usize) -> (f32, f32, f32) {
    placed(out, id)
        .map(|b| (b[0], b[1], b[2]))
        .unwrap_or_else(|| panic!("legend {id} is not drawn"))
}

#[test]
fn the_legend_says_change_on_a_value_row_and_open_on_a_row_that_opens() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    a.apply(Action::QuickMenu);
    for row in QuickRow::General.shown(&a.hidden_rows()) {
        assert_eq!(a.quick_menu(), Some(row));
        let out = frame(&a);
        assert!(drawn(&out, 400), "no B BACK on {row:?}");
        assert_eq!(drawn(&out, 401), !row.opens(), "CHANGE on {row:?}");
        assert_eq!(drawn(&out, 402), row.opens(), "OPEN on {row:?}");
        press(&mut a, Btn::Down);
    }
}

#[test]
fn the_pointer_stands_left_of_the_selected_row_and_only_it_is_lit() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    a.apply(Action::QuickMenu);
    let main = QuickRow::General.shown(&a.hidden_rows());
    for &row in &main {
        let out = frame(&a);
        let pointers: Vec<_> = out
            .iter()
            .filter(|d| matches!(d, Draw::Tex { tex, .. } if *tex == TexId::from_raw(700)))
            .collect();
        assert_eq!(pointers.len(), 1, "{row:?}: {} pointers", pointers.len());
        let [px, py, pw, ph] = placed(&out, 700).expect("the pointer");
        let [lx, ly, _, lh] = placed(&out, label(row, true)).expect("the lit label");
        assert!(
            px + pw <= lx + MENU_PAD as f32,
            "{row:?}: the pointer runs into its label"
        );
        assert_eq!(
            py + ph / 2.0,
            ly + lh / 2.0,
            "{row:?}: the pointer is off the row"
        );
        for other in main.iter().copied().filter(|r| *r != row) {
            assert!(drawn(&out, label(other, false)), "{other:?} is not grey");
            assert!(!drawn(&out, label(other, true)), "{other:?} is lit");
        }
        press(&mut a, Btn::Down);
    }
}

#[test]
fn only_the_first_boot_clock_says_set_the_clock() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut first, _) = app_booting_with_clock(d.path());
    fake_faces(&mut first);
    assert!(
        drawn(&frame(&first), 430),
        "first boot has no SET THE CLOCK"
    );

    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    assert!(
        a.picker().is_some() && !drawn(&frame(&a), 430),
        "the clock from the menu says SET THE CLOCK"
    );
}

#[test]
fn the_clock_offers_b_back_and_never_a_set() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut first, _) = app_booting_with_clock(d.path());
    fake_faces(&mut first);
    for (way, app, back) in [("the menu", &mut a, 400), ("first boot", &mut first, 425)] {
        let out = frame(app);
        assert!(drawn(&out, 423), "{way}: the date does not offer A CHANGE");
        assert!(!drawn(&out, 402), "{way}: the date still says A OPEN");
        assert!(drawn(&out, back), "{way}: no B BACK or B DONE");
        assert!(
            back == 400 || !drawn(&out, 400),
            "{way}: says B BACK where B saves and goes on"
        );
        press(app, Btn::Down);
        press(app, Btn::Down);
        let out = frame(app);
        assert!(drawn(&out, 402), "{way}: the city lost A OPEN");
        press(app, Btn::A);
        let out = frame(app);
        assert!(
            drawn(&out, 424),
            "{way}: the city list does not offer A SELECT"
        );
        assert!(!drawn(&out, 420), "{way}: the city list still says A DONE");
        press(app, Btn::B);
        let out = frame(app);
        assert!(!drawn(&out, 405), "{way}: the city still offers A SET");
        press(app, Btn::Down);
        let out = frame(app);
        assert!(drawn(&out, 401), "{way}: the 12/24 row lost CHANGE");
    }
}

#[cfg(feature = "nds")]
#[test]
fn brightness_steps_from_zero_to_fifteen_through_the_dim_steps() {
    let (d, mut a, _) = on_carousel_with(SlotState {
        brightness: 3,
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::Brightness);
    assert_eq!(
        a.quick_value(QuickRow::Brightness),
        Some(QuickValue::Level9)
    );
    for (btn, want) in [
        (Btn::Left, 2),
        (Btn::Left, 1),
        (Btn::Left, 0),
        (Btn::Left, 0),
    ] {
        press(&mut a, btn);
        assert_eq!(a.brightness(), want, "{btn:?}");
    }
    assert_eq!(
        a.quick_value(QuickRow::Brightness),
        Some(QuickValue::Level5)
    );
    for _ in 0..5 {
        press(&mut a, Btn::Left);
    }
    assert_eq!(
        a.quick_value(QuickRow::Brightness),
        Some(QuickValue::Level0)
    );
    for _ in 0..20 {
        press(&mut a, Btn::Right);
    }
    assert_eq!(a.brightness(), 9);
    a.flush_state();
    assert_eq!(read_slot_state(d.path()).brightness, 9);
}

#[test]
fn no_row_in_hand_runs_its_value_into_its_label() {
    let (_d, mut a) = on_own_wallpaper(slot_store::WallpaperTint::Off);
    let id = TexId::from_raw;
    a.set_quick_menu_faces(QuickMenuFaces {
        labels: QuickRow::ALL
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let w = slot_ui::quick_label_face(*r, true).w;
                [(id(1000 + i), w, 40), (id(1500 + i), w, 40)]
            })
            .collect(),
        pointer: (id(700), 32, 48),
        values: QuickValue::ALL
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let w = slot_ui::quick_value_face(v.text(), true).w;
                [(id(2000 + i), w, 40), (id(2100 + i), w, 40)]
            })
            .collect(),
        legend: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        legend_light: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        descriptions: [(id(410), 300, 44), (id(411), 340, 44)],
    });
    for page in [
        &QuickRow::SCREEN_GBA[..],
        &QuickRow::SCREEN_GBC[..],
        &QuickRow::SCREEN_GB[..],
        &QuickRow::GENERAL[..],
    ] {
        for &row in page {
            if row.opens() || a.hidden_rows().contains(&row) {
                continue;
            }
            open_at(&mut a, row);
            let out = frame(&a);
            let [lx, _, lw, _] = placed(&out, 1500 + row.index()).expect("the lit label");
            let label_ends = lx + lw - MENU_PAD as f32;
            let lit_value = QuickValue::ALL
                .iter()
                .enumerate()
                .find_map(|(i, _)| placed(&out, 2100 + i));
            if let Some([vx, ..]) = lit_value {
                assert!(
                    vx + MENU_PAD as f32 - label_ends >= 16.0,
                    "{row:?} in hand puts its value {} px from its label",
                    vx + MENU_PAD as f32 - label_ends
                );
            }
            while a.quick_menu().is_some() {
                press(&mut a, Btn::B);
            }
        }
    }
}

fn on_own_wallpaper(tint: slot_store::WallpaperTint) -> (TempDir, App) {
    let (d, _, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::File("bright.png".into()),
        wallpaper_tint: tint,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bright.png"), b"png").unwrap();
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    a.set_ground(TexId::from_raw(800));
    a.set_wallpaper(TexId::from_raw(802));
    (d, a)
}

fn black_washes(draws: &[Draw]) -> Vec<f32> {
    draws
        .iter()
        .filter_map(|d| match d {
            Draw::Rect { x, y, w, h, colour }
                if *x == 0.0
                    && *y == 0.0
                    && *w == OUT_W as f32
                    && *h == slot_ui::OUT_H as f32
                    && colour[..3] == [0.0; 3] =>
            {
                Some(colour[3])
            }
            _ => None,
        })
        .collect()
}

#[test]
fn wallpaper_tint_hides_until_a_wallpaper_of_your_own_is_picked() {
    let (d, mut a, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::None,
        wallpapers_given: true,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.png"), b"png").unwrap();
    open_at(&mut a, QuickRow::Wallpaper);
    press(&mut a, Btn::Down);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::ShelfMode),
        "the tint row showed with no wallpaper"
    );
    press(&mut a, Btn::Up);
    for (pick, shown) in [
        (WallpaperPick::Random, true),
        (WallpaperPick::Shelf, true),
        (WallpaperPick::File("a.png".into()), true),
        (WallpaperPick::None, false),
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.resolved_wallpaper(), pick);
        press(&mut a, Btn::Down);
        let below = if shown {
            QuickRow::WallpaperTint
        } else {
            QuickRow::ShelfMode
        };
        assert_eq!(a.quick_menu(), Some(below), "below {pick:?}");
        press(&mut a, Btn::Up);
    }
}

#[test]
fn wallpaper_tint_steps_off_low_medium_high_and_saves() {
    use slot_store::WallpaperTint;
    let (d, mut a) = on_own_wallpaper(WallpaperTint::Off);
    open_at(&mut a, QuickRow::WallpaperTint);
    assert_eq!(
        a.quick_value(QuickRow::WallpaperTint),
        Some(QuickValue::Off)
    );
    for (value, tint) in [
        (QuickValue::Low, WallpaperTint::Low),
        (QuickValue::Medium, WallpaperTint::Medium),
        (QuickValue::High, WallpaperTint::High),
        (QuickValue::Off, WallpaperTint::Off),
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.quick_value(QuickRow::WallpaperTint), Some(value));
        assert_eq!(read_slot_state(d.path()).wallpaper_tint, tint);
    }
    press(&mut a, Btn::Left);
    assert_eq!(
        a.quick_value(QuickRow::WallpaperTint),
        Some(QuickValue::High)
    );
}

#[test]
fn the_tint_darkens_your_own_wallpaper_on_the_shelf() {
    use slot_store::WallpaperTint;
    let (_d, a) = on_own_wallpaper(WallpaperTint::Off);
    assert_eq!(black_washes(&frame(&a)), Vec::<f32>::new());
    let mut seen = Vec::new();
    for tint in [
        WallpaperTint::Low,
        WallpaperTint::Medium,
        WallpaperTint::High,
    ] {
        let (_d, a) = on_own_wallpaper(tint);
        let draws = frame(&a);
        let wall = draws
            .iter()
            .position(|d| matches!(d, Draw::Part { tex, .. } if *tex == TexId::from_raw(802)))
            .expect("the wallpaper was not drawn");
        let washes = black_washes(&draws[wall..]);
        assert_eq!(washes.len(), 1, "{tint:?}: {washes:?}");
        seen.push(washes[0]);
    }
    assert!(
        seen.windows(2).all(|w| w[0] < w[1]),
        "each step is not darker than the last: {seen:?}"
    );
}

#[test]
fn the_tint_darkens_the_menu_as_you_change_it() {
    use slot_store::WallpaperTint;
    let (_d, mut a) = on_own_wallpaper(WallpaperTint::Off);
    open_at(&mut a, QuickRow::WallpaperTint);
    let menu_washes = |a: &App| {
        let draws = frame(a);
        let wall = draws
            .iter()
            .position(|d| matches!(d, Draw::Part { tex, .. } if *tex == TexId::from_raw(802)))
            .expect("the menu is not over the wallpaper");
        black_washes(&draws[wall..])
            .into_iter()
            .fold(1.0, |lit, alpha| lit * (1.0 - alpha))
    };
    let mut lit = vec![menu_washes(&a)];
    for _ in 0..3 {
        press(&mut a, Btn::Right);
        a.tick_ms(a.now() + 5_000);
        lit.push(menu_washes(&a));
    }
    assert!(
        lit.windows(2).all(|w| w[1] < w[0]),
        "the menu does not darken with each step: {lit:?}"
    );
    press(&mut a, Btn::Right);
    a.tick_ms(a.now() + 5_000);
    assert_eq!(menu_washes(&a), lit[0], "Off does not bring the menu back");
}

#[test]
fn changing_the_tint_peeks_at_the_shelf_then_fades_back() {
    use slot_store::WallpaperTint;
    let (_d, mut a) = on_own_wallpaper(WallpaperTint::Off);
    open_at(&mut a, QuickRow::WallpaperTint);
    let at = a.now();
    assert_eq!(
        a.tint_peek_alpha(at + 500),
        0.0,
        "it peeked before a change"
    );
    press(&mut a, Btn::Right);
    assert!(a.tint_peek_alpha(at + 60) > 0.0 && a.tint_peek_alpha(at + 60) < 1.0);
    assert_eq!(a.tint_peek_alpha(at + 300), 1.0);
    assert_eq!(a.tint_peek_alpha(at + 2_000), 0.0, "the peek never ended");
    assert_eq!(a.toast(), Some(Toast::TintLow), "the new tint is not said");
    a.tick_ms(at + 300);
    let draws = frame(&a);
    let peek = draws
        .iter()
        .rposition(|d| matches!(d, Draw::Part { tex, alpha, .. } if *tex == TexId::from_raw(802) && *alpha == 1.0))
        .expect("no peek at the wallpaper");
    assert!(
        draws[..peek]
            .iter()
            .any(|d| matches!(d, Draw::Part { tex, .. } if *tex == TexId::from_raw(802))),
        "the peek is the menu's own ground, not a layer over it"
    );
    assert_eq!(
        black_washes(&draws[peek..]),
        vec![0.25],
        "the peek is not tinted Low"
    );
    press(&mut a, Btn::Right);
    assert_eq!(
        a.tint_peek_alpha(a.now()),
        1.0,
        "a second change dipped the peek"
    );
    assert_eq!(
        a.toast(),
        Some(Toast::TintMedium),
        "the toast kept the old tint"
    );
    press(&mut a, Btn::Down);
    assert_eq!(
        a.tint_peek_alpha(a.now()),
        0.0,
        "moving off the row kept the peek"
    );
    assert_eq!(a.toast(), None, "moving off the row kept the toast");
}

#[test]
fn the_tint_leaves_the_default_wallpaper_alone() {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        wallpaper_tint: slot_store::WallpaperTint::High,
        ..SlotState::default()
    });
    a.set_ground(TexId::from_raw(800));
    assert_eq!(black_washes(&frame(&a)), Vec::<f32>::new());
}

fn slot_ground_drawn(wallpaper: WallpaperPick, menu: bool) -> bool {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        wallpaper,
        wallpapers_given: true,
        ..SlotState::default()
    });
    a.set_ground(TexId::from_raw(800));
    a.set_blur(TexId::from_raw(801));
    if menu {
        open_at(&mut a, QuickRow::Wallpaper);
    }
    frame(&a).iter().any(|d| {
        matches!(d, Draw::Part { tex, .. }
            if *tex == TexId::from_raw(800) || *tex == TexId::from_raw(801))
    })
}

#[test]
fn slot_wallpaper_shows_only_when_picked() {
    for menu in [false, true] {
        assert!(
            slot_ground_drawn(WallpaperPick::Default, menu),
            "menu {menu}"
        );
        assert!(slot_ground_drawn(WallpaperPick::Blur, menu), "menu {menu}");
        assert!(
            !slot_ground_drawn(WallpaperPick::Shelf, menu),
            "menu {menu}"
        );
        assert!(
            !slot_ground_drawn(WallpaperPick::Random, menu),
            "menu {menu}"
        );
        assert!(
            !slot_ground_drawn(WallpaperPick::File("gone.png".into()), menu),
            "menu {menu}"
        );
    }
}

#[cfg(feature = "nds")]
#[test]
fn ds_keeps_its_own_overlay_pick() {
    let (d, a, _) = on_carousel_with(SlotState {
        overlay_nds: Some("grid".into()),
        ..SlotState::default()
    });
    overlay_png(d.path(), "NDS", "grid_tile.png", 4, 4);
    assert_eq!(
        a.resolved_overlay(slot_store::Platform::Nds)
            .map(|e| e.name)
            .as_deref(),
        Some("grid")
    );
    assert_eq!(a.resolved_overlay(slot_store::Platform::Gba), None);
}

#[test]
fn android_about_has_no_restart() {
    let (_d, mut a, _) = on_carousel();
    a.set_on_android(true);
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::About), "{:?}", a.phase());
    press(&mut a, Btn::X);
    assert!(!a.restarting(), "X restarted on Android");
    a.apply(slot_input::Action::Restart);
    assert!(!a.restarting(), "the chord restarted on Android");
    assert!(!a.restart_chord());
}

#[cfg(feature = "nds")]
#[test]
fn screen_opens_a_page_of_its_own_and_b_comes_back_to_it() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Screen);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenGeneral));
    for want in [
        QuickRow::ScreenGba,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
        QuickRow::ScreenGeneral,
        QuickRow::ScreenGba,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
    ] {
        press(&mut a, Btn::Down);
        assert_eq!(
            a.quick_menu(),
            Some(want),
            "the page did not wrap on itself"
        );
    }
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::GbColourCorrection));
    for want in [QuickRow::GbPalette, QuickRow::GbColourCorrection] {
        press(&mut a, Btn::Down);
        assert_eq!(
            a.quick_menu(),
            Some(want),
            "the page did not wrap on itself"
        );
    }
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenGb));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::Screen));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), None);
}

#[cfg(feature = "nds")]
#[test]
fn the_game_boy_page_steps_the_palette_from_auto() {
    let (d, mut a, _) = on_carousel();
    assert_eq!(
        QuickRow::SCREEN_GB,
        [
            QuickRow::GbShader,
            QuickRow::GbColourCorrection,
            QuickRow::GbPalette,
        ]
    );
    open_at(&mut a, QuickRow::GbPalette);
    assert_eq!(a.gb_colors(), GbColors::Auto);
    assert_eq!(a.gb_colors_label(), "Auto");
    let grey = GbColors::Palette(GbPalette::parse("Grayscale").unwrap());
    let last = GbColors::Palette(GbPalette::parse("SGB 4-H").unwrap());
    for (btn, want) in [
        (Btn::Right, grey),
        (Btn::Left, GbColors::Auto),
        (Btn::Left, last),
    ] {
        press(&mut a, btn);
        assert_eq!(a.gb_colors(), want, "{btn:?}");
        assert_eq!(
            read_slot_state(d.path()).gb_colors(),
            want,
            "{btn:?} never reached the card"
        );
    }
}

#[cfg(feature = "nds")]
fn overlay_png(root: &std::path::Path, dir: &str, name: &str, w: u32, h: u32) {
    let dir = root.join("Overlays").join(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    let mut writer = enc.write_header().unwrap();
    writer
        .write_image_data(&vec![0u8; (w * h * 4) as usize])
        .unwrap();
    drop(writer);
    std::fs::write(dir.join(name), out).unwrap();
}

#[test]
fn the_menu_corners_print_in_white_in_light_mode() {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        appearance: Appearance::Light,
        ..SlotState::default()
    });
    assert_eq!(a.status_ink(), slot_ui::footer_ink(true));
    a.apply(Action::QuickMenu);
    assert!(a.quick_menu().is_some());
    assert_eq!(a.status_ink(), slot_ui::footer_ink(false));
}
