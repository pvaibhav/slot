use slot_store::{parse_stamp, Zone, FF_SPEEDS};
use slot_ui::{
    date_time_text, quick_label_face, quick_value_face, ClockPicker, ClockRow, QuickRow,
    QuickValue, UndoFace, MENU_PAD,
};

fn inked(f: &UndoFace, x: u32, y: u32) -> bool {
    f.rgba[((y * f.w + x) * 4 + 3) as usize] > 128
}

fn ink_columns(f: &UndoFace) -> (u32, u32) {
    let cols: Vec<u32> = (0..f.w)
        .filter(|&x| (0..f.h).any(|y| inked(f, x, y)))
        .collect();
    (
        *cols.first().expect("an empty face"),
        *cols.last().expect("an empty face"),
    )
}

#[test]
fn the_type_sits_exactly_menu_pad_in_from_both_sides_of_its_face() {
    for f in [
        quick_label_face(QuickRow::WallpaperTint, true),
        quick_label_face(QuickRow::Theme, true),
        quick_value_face("Off", false),
        quick_value_face(QuickValue::Speed6.text(), true),
        quick_value_face("SEP 15 16:35", true),
    ] {
        let (first, last) = ink_columns(&f);
        let right = f.w - 1 - MENU_PAD;
        assert!(
            (MENU_PAD..MENU_PAD + 4).contains(&first),
            "ink starts at {first} of {}",
            f.w
        );
        assert!(
            (right - 4..=right).contains(&last),
            "ink ends at {last} of {}",
            f.w
        );
    }
}

#[test]
fn a_long_label_is_set_as_large_as_a_short_one() {
    let tall = |f: &UndoFace| {
        (0..f.h)
            .filter(|&y| (0..f.w).any(|x| inked(f, x, y)))
            .count()
    };
    let long = tall(&quick_label_face(QuickRow::WallpaperTint, true));
    let short = tall(&quick_label_face(QuickRow::Theme, true));
    assert!(long + 1 >= short, "{long} rows of ink against {short}");
}

#[test]
fn the_fast_forward_row_offers_off_a_slow_speed_and_the_four_ceilings() {
    assert_eq!(FF_SPEEDS, [0, 6, 8, 12, 16, 24]);
    assert_eq!(
        FF_SPEEDS.map(QuickValue::speed),
        [
            Some(QuickValue::Off),
            Some(QuickValue::Speed1_5),
            Some(QuickValue::Speed2),
            Some(QuickValue::Speed3),
            Some(QuickValue::Speed4),
            Some(QuickValue::Speed6),
        ]
    );
    assert_eq!(QuickValue::Speed1_5.text(), "1.5×");
    for other in [1, 2, 3, 4, 5, 7, 9, 28, 255] {
        assert_eq!(
            QuickValue::speed(other),
            None,
            "{other} quarters is not a value the row has"
        );
    }
}

#[test]
fn the_rows_run_in_the_order_the_user_chose() {
    assert_eq!(
        QuickRow::MAIN.map(QuickRow::label),
        ["General", "Controls", "Screen", "Tools", "About"]
    );
    assert_eq!(
        QuickRow::GENERAL.map(QuickRow::label),
        [
            "Theme",
            "Wallpaper",
            "Wallpaper Tint",
            "Shelf Mode",
            "Recents",
            "Wi-Fi",
            "Date & Time"
        ]
    );
    assert_eq!(
        QuickRow::NETWORK.map(QuickRow::label).to_vec(),
        tools_labels()
    );
    assert_eq!(
        QuickRow::CONTROL_PAGES.map(QuickRow::label),
        ["Shelf", "Collections", "In-Game", "Shortcuts"]
    );
    assert_eq!(
        QuickRow::SHELF_KEYS.map(QuickRow::label),
        ["Previous Shelf", "Next Shelf", "Favorite", "Remove Recent"]
    );
    assert_eq!(
        QuickRow::SCREEN.map(QuickRow::label),
        ["General", "Game Boy Advance", "Game Boy Color", "Game Boy"]
    );
    assert_eq!(
        QuickRow::SCREEN_GENERAL.map(QuickRow::label),
        ["Brightness"]
    );
    assert_eq!(
        QuickRow::SCREEN_GBA.map(QuickRow::label),
        ["Shader", "Color Correction"]
    );
    assert_eq!(
        QuickRow::SCREEN_GBC.map(QuickRow::label),
        ["Shader", "Color Correction"]
    );
    assert_eq!(
        QuickRow::SCREEN_GB.map(QuickRow::label),
        ["Shader", "Color Correction", "Palette"]
    );
    let opens: Vec<QuickRow> = QuickRow::ALL.into_iter().filter(|r| r.opens()).collect();
    assert_eq!(
        opens,
        [
            QuickRow::Screen,
            QuickRow::DateTime,
            QuickRow::About,
            QuickRow::Resume,
            QuickRow::States,
            QuickRow::Screenshots,
            QuickRow::Settings,
            QuickRow::ExitGame,
            QuickRow::UndoReset,
            QuickRow::ScreenGba,
            QuickRow::ScreenGbc,
            QuickRow::ScreenGb,
            QuickRow::General,
            QuickRow::Shortcuts,
            QuickRow::FetchArt,
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt,
            QuickRow::Controls,
            QuickRow::ControlsShelf,
            QuickRow::ControlsCollections,
            QuickRow::ControlsInGame,
            QuickRow::ScreenGeneral,
            QuickRow::UndoSave,
            QuickRow::UndoLoad,
            QuickRow::Guide,
            QuickRow::Network,
            QuickRow::Wifi,
            QuickRow::Networks,
            QuickRow::CheckUpdates,
            QuickRow::Server,
            QuickRow::Romm,
            QuickRow::RommServer,
            QuickRow::RommPort,
            QuickRow::RommPair,
            QuickRow::RommDisconnect
        ]
    );
    for page in [
        &QuickRow::MAIN[..],
        &QuickRow::SCREEN[..],
        &QuickRow::SCREEN_GENERAL[..],
        &QuickRow::GENERAL[..],
        &QuickRow::NETWORK[..],
        &QuickRow::ROMM[..],
        &QuickRow::PLAY[..],
        &QuickRow::PLAY_SCREEN[..],
        &QuickRow::SCREEN_GBA[..],
        &QuickRow::SCREEN_GBC[..],
        &QuickRow::SCREEN_GB[..],
    ] {
        for &row in page {
            assert_eq!(row.page(), page, "{row:?}");
        }
    }
}

#[test]
fn a_hidden_row_is_stepped_over_and_takes_no_place() {
    let hidden = [QuickRow::WallpaperTint, QuickRow::DateTime];
    assert_eq!(QuickRow::Wallpaper.down(&hidden), QuickRow::ShelfMode);
    assert_eq!(QuickRow::ShelfMode.up(&hidden), QuickRow::Wallpaper);
    assert_eq!(QuickRow::Theme.up(&hidden), QuickRow::Wifi);
    assert_eq!(QuickRow::ShelfMode.position(&hidden), 2);
    assert_eq!(QuickRow::Wallpaper.down(&[]), QuickRow::WallpaperTint);
    assert_eq!(QuickRow::ShelfMode.position(&[]), 3);
    assert_eq!(
        slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::ShelfMode, &hidden)
            - slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::Wallpaper, &hidden),
        slot_ui::QUICK_PITCH
    );
}

#[test]
fn the_values_read_as_the_menu_prints_them() {
    assert_eq!(
        QuickValue::ALL.map(QuickValue::text),
        [
            "1.5×",
            "2×",
            "3×",
            "4×",
            "6×",
            "On",
            "Off",
            "LCD",
            "Grid",
            "Dot",
            "Simpletex",
            "Shimmerless",
            "Dark",
            "Light",
            "Show",
            "Hide",
            "25%",
            "45%",
            "65%",
            "0",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
            "10",
            "11",
            "12",
            "13",
            "14",
            "15",
            "SP Screen",
            "Integer",
            "Fit",
            "Classic",
            "Full Screen",
            "Mix",
            "Ghosting",
            "HTTPS",
            "HTTP",
            "All",
            "Collections",
        ]
    );
    assert_eq!(QuickValue::flag(true), QuickValue::On);
    assert_eq!(QuickValue::flag(false), QuickValue::Off);
}

#[test]
fn the_date_and_time_read_as_a_month_a_day_and_the_carousels_clock() {
    let at = |stamp: &str, h24| date_time_text(parse_stamp(stamp).expect("a stamp"), h24);
    assert_eq!(at("2026-09-15_16-35-00", true), "SEP 15 16:35");
    assert_eq!(at("2027-01-05_04-07-59", true), "JAN 5 04:07");
    assert_eq!(at("2026-09-15_16-35-00", false), "SEP 15 4:35 PM");
}

#[test]
fn a_picker_for_a_set_clock_starts_at_the_local_time_in_its_city() {
    let utc = parse_stamp("2026-09-15_21-35-42").expect("a stamp");
    let ny = Zone::parse("America/New_York").expect("New York");
    let p = ClockPicker::new(utc, ny, true);
    assert_eq!(p.zone(), ny);
    assert_eq!(
        p.secs(),
        utc - 42,
        "the picker does not show the minute it was opened in"
    );
    assert_eq!(p.value_text(ClockRow::Date), "SEP 15 2026");
    assert_eq!(p.value_text(ClockRow::Time), "17:35");
}

#[test]
fn a_value_is_grey_until_its_row_is_in_hand() {
    let inkiest = |lit| {
        let f = quick_value_face("4×", lit);
        f.rgba
            .chunks(4)
            .max_by_key(|p| p[3])
            .map(|p| [p[0], p[1], p[2]])
            .expect("an empty face")
    };
    assert_eq!(inkiest(true), [0xf6, 0xf4, 0xef]);
    assert_eq!(inkiest(false), [0x9a, 0x9a, 0xa4]);
}

#[test]
fn the_pointer_is_a_crisp_pixel_arrow_in_the_menus_ink() {
    let p = slot_ui::quick_pointer_face();
    assert_eq!(p.w, 18);
    let opaque: Vec<&[u8]> = p.rgba.chunks(4).filter(|c| c[3] > 0).collect();
    assert!(!opaque.is_empty(), "an empty pointer");
    assert!(
        opaque.iter().all(|c| c == &[0xf6, 0xf4, 0xef, 0xff]),
        "the pointer is not one solid colour"
    );
    assert!(
        p.rgba.chunks(4).all(|c| c[3] == 0 || c[3] == 0xff),
        "the arrow was smoothed, not drawn in pixels"
    );
}

#[test]
fn a_label_is_grey_until_its_row_is_in_hand() {
    let inkiest = |lit| {
        let f = quick_label_face(QuickRow::Theme, lit);
        f.rgba
            .chunks(4)
            .max_by_key(|p| p[3])
            .map(|p| [p[0], p[1], p[2]])
            .expect("an empty face")
    };
    assert_eq!(inkiest(true), [0xf6, 0xf4, 0xef]);
    assert_eq!(inkiest(false), [0x9a, 0x9a, 0xa4]);
}

#[test]
fn in_game_pages_climb_back_through_settings() {
    assert_eq!(QuickRow::Settings.child(), Some(QuickRow::Shader));
    assert_eq!(QuickRow::PlayBrightness.parent(), Some(QuickRow::Settings));
    assert_eq!(QuickRow::Shader.parent(), Some(QuickRow::Settings));
}

#[test]
fn the_thumb_reaches_the_bottom_only_on_the_last_row() {
    let rows = QuickRow::CONTROLS;
    let mut last_y = f32::MIN;
    for (i, row) in rows.iter().enumerate() {
        let bar = slot_ui::quick_scroll(slot_ui::Canvas::FRAMED, *row, &[])
            .expect("the controls page scrolls");
        let at_bottom = (bar.thumb_y + bar.thumb_h - (bar.y + bar.h)).abs() < 0.5;
        assert_eq!(at_bottom, i == rows.len() - 1, "{row:?} at {i}");
        assert!(bar.thumb_y > last_y, "{row:?}: the thumb did not move down");
        last_y = bar.thumb_y;
    }
}

#[test]
fn screen_opens_a_page_per_console_and_each_backs_out_to_its_console() {
    assert_eq!(QuickRow::Screen.child(), Some(QuickRow::ScreenGeneral));
    assert_eq!(QuickRow::ScreenGeneral.child(), Some(QuickRow::Brightness));
    assert!(QuickRow::ScreenGeneral.opens());
    assert!(QuickRow::ScreenGeneral.centred());
    assert!(!QuickRow::Brightness.centred());
    assert!(!QuickRow::Brightness.opens());
    for (console, page) in [
        (QuickRow::ScreenGeneral, &QuickRow::SCREEN_GENERAL[..]),
        (QuickRow::ScreenGba, &QuickRow::SCREEN_GBA[..]),
        (QuickRow::ScreenGbc, &QuickRow::SCREEN_GBC[..]),
        (QuickRow::ScreenGb, &QuickRow::SCREEN_GB[..]),
    ] {
        assert_eq!(console.parent(), Some(QuickRow::Screen));
        assert_eq!(console.child(), Some(page[0]));
        for &row in page {
            assert_eq!(row.parent(), Some(console), "{row:?}");
        }
    }
    assert!(QuickRow::ScreenGb.centred());
    assert!(!QuickRow::GbShader.centred());
}

#[test]
fn screen_rows_in_game_sit_in_a_panel_at_the_bottom() {
    let hidden = [QuickRow::Palette];
    let shader = slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::Shader, &hidden);
    let overlay = slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::Overlay, &hidden);
    assert_eq!(overlay - shader, slot_ui::QUICK_PITCH);
    assert!(
        shader > slot_ui::OUT_H as f32 / 2.0,
        "the panel starts at {shader}, covering more than three rows of the game"
    );
    assert!(slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::Theme, &[]) < shader);
}

#[test]
fn the_wallpaper_tint_reads_as_how_much_it_darkens() {
    assert_eq!(
        [QuickValue::Low, QuickValue::Medium, QuickValue::High].map(QuickValue::text),
        ["25%", "45%", "65%"]
    );
}

#[test]
fn fetch_legends_are_built_like_the_other_prompts() {
    let ink = [240, 240, 232];
    let [cancel, pick] = slot_ui::fetch_choice_legends(ink);
    let [want_cancel, _] = slot_ui::prompt_legends(ink, "Cancel", "Start");
    assert_eq!((cancel.w, cancel.h), (want_cancel.w, want_cancel.h));
    assert_eq!(cancel.rgba, want_cancel.rgba);
    assert_eq!(pick.h, cancel.h);
    let [want_stop, _] = slot_ui::prompt_legends(ink, "Stop", "Start");
    assert_eq!(slot_ui::fetch_legends(ink).rgba, want_stop.rgba);
}

#[test]
fn fetch_art_sits_below_romm_on_the_tools_page() {
    assert_eq!(
        slot_ui::QuickRow::NETWORK.last(),
        Some(&slot_ui::QuickRow::CheckUpdates)
    );
    assert_eq!(slot_ui::QuickRow::NETWORK[2], slot_ui::QuickRow::FetchArt);
    assert_eq!(slot_ui::QuickRow::FetchArt.label(), "Fetch Missing Art");
    assert!(slot_ui::QuickRow::FetchArt.opens());
}

#[test]
fn the_tools_page_is_centred_like_the_screen_page() {
    for row in slot_ui::QuickRow::NETWORK {
        assert!(row.centred(), "{row:?}");
    }
    assert!(!slot_ui::QuickRow::RommProtocol.centred());
}

#[test]
fn skip_keeps_its_button_on_the_outer_edge() {
    let ink = [240, 240, 232];
    let [_, want] = slot_ui::prompt_legends(ink, "No", "Skip");
    assert_eq!(slot_ui::fetch_skip_legend(ink).w, want.w);
}

#[test]
fn server_sits_first_on_the_tools_page() {
    assert_eq!(QuickRow::NETWORK[0], QuickRow::Server);
    assert_eq!(QuickRow::Network.child(), Some(QuickRow::Server));
    assert!(!QuickRow::MAIN.contains(&QuickRow::Server));
    assert_eq!(QuickRow::Server.parent(), Some(QuickRow::Network));
    assert_eq!(QuickRow::MAIN.len(), 5);
    assert_eq!(QuickRow::NETWORK.len(), tools_labels().len());
    assert_eq!(QuickRow::Server.label(), "Gamebit");
    assert!(QuickRow::Server.opens());
    assert!(QuickRow::Server.page() == QuickRow::NETWORK);
    assert!(QuickRow::ALL.contains(&QuickRow::Server));
    assert_eq!(QuickRow::ALL[QuickRow::Server.index()], QuickRow::Server);
}

#[test]
fn the_wifi_row_holds_its_place_when_the_tools_page_hides() {
    let all = slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::WifiPower, &[]);
    let off: Vec<QuickRow> = QuickRow::NETWORK.to_vec();
    assert_eq!(
        slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::WifiPower, &off),
        all
    );
    assert_eq!(
        slot_ui::quick_row_top(
            slot_ui::Canvas::FRAMED,
            QuickRow::WifiPower,
            &[QuickRow::Server]
        ),
        all
    );
}

#[test]
fn the_romm_page_holds_both_sets_in_row_order() {
    assert_eq!(QuickRow::ROMM[..5], QuickRow::ROMM_SETUP);
    assert_eq!(QuickRow::ROMM[5..], QuickRow::ROMM_PAIRED);
    assert_eq!(QuickRow::RommProtocol.parent(), Some(QuickRow::Romm));
    for row in QuickRow::ROMM {
        assert!(row.page() == QuickRow::ROMM);
        assert_eq!(QuickRow::ALL[row.index()], row);
    }
    assert_eq!(QuickRow::ALL[QuickRow::Romm.index()], QuickRow::Romm);
}

#[test]
fn collections_sits_after_shelf_in_controls() {
    assert_eq!(
        QuickRow::CONTROL_PAGES,
        [
            QuickRow::ControlsShelf,
            QuickRow::ControlsCollections,
            QuickRow::ControlsInGame,
            QuickRow::Shortcuts,
        ]
    );
    assert_eq!(QuickRow::ControlsCollections.label(), "Collections");
    assert_eq!(
        QuickRow::ControlsCollections.child(),
        Some(QuickRow::CollPrev)
    );
    assert_eq!(
        QuickRow::CollNext.parent(),
        Some(QuickRow::ControlsCollections)
    );
}

#[test]
fn the_collections_page_lists_previous_and_next() {
    let labels: Vec<&str> = QuickRow::COLLECTION_KEYS
        .iter()
        .map(|r| r.label())
        .collect();
    assert_eq!(labels, ["Previous", "Next"]);
    assert_eq!(QuickRow::CollNext.page(), &QuickRow::COLLECTION_KEYS[..]);
}

#[test]
fn a_taller_canvas_shows_more_rows_at_the_same_height() {
    let short = slot_ui::visible_rows(slot_ui::Canvas { w: 720.0, h: 480.0 });
    let tall = slot_ui::visible_rows(slot_ui::Canvas { w: 720.0, h: 720.0 });
    let ds = slot_ui::visible_rows(slot_ui::Canvas {
        w: 1024.0,
        h: 768.0,
    });
    assert_eq!(short, slot_ui::QUICK_VISIBLE);
    assert!(tall > short && ds > tall, "{short} {tall} {ds}");
}

fn tools_labels() -> Vec<&'static str> {
    let mut labels = vec!["Gamebit", "RomM", "Fetch Missing Art"];
    if cfg!(feature = "nds") {
        labels.push("Fetch Box Art");
    }
    labels.push("Check for Updates");
    labels
}

#[test]
fn every_row_sits_in_all_at_its_own_index() {
    for (i, row) in QuickRow::ALL.iter().enumerate() {
        assert_eq!(
            row.index(),
            i,
            "{row:?} is declared out of step with QuickRow::ALL, so it would draw another row's label"
        );
    }
}

#[test]
fn the_blue_light_shortcuts_sit_under_brightness() {
    let at = |row| QuickRow::SHORTCUTS.iter().position(|r| *r == row);
    assert_eq!(
        at(QuickRow::ScBlueDown),
        at(QuickRow::ScBrightUp).map(|i| i + 1)
    );
    assert_eq!(
        at(QuickRow::ScBlueUp),
        at(QuickRow::ScBlueDown).map(|i| i + 1)
    );
    assert_eq!(QuickRow::ScBlueDown.label(), "Blue Light Down");
    assert_eq!(QuickRow::ScBlueUp.label(), "Blue Light Up");
    assert_eq!(
        QuickRow::ScBlueUp.shortcut(),
        Some(slot_store::Shortcut::BlueLightUp)
    );
}
