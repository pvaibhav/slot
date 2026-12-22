mod common;

use common::{tmp_root_with_carts, tmp_root_with_gb_carts, StubSnapshot};
use slot::app::{App, Phase};
use slot::video_mode::VideoMode;
use slot_gfx::ScreenEffect;
use slot_store::{write_slot_state, Platform, Shader, SlotState};
#[cfg(not(feature = "nds"))]
use slot_ui::QuickRow;
use tempfile::TempDir;

const GB_CROP: [f32; 4] = [40.0 / 240.0, 8.0 / 160.0, 160.0 / 240.0, 144.0 / 160.0];

fn playing(platform: Platform, state: SlotState) -> (TempDir, App) {
    let d = match platform {
        Platform::Gb => tmp_root_with_gb_carts(&["Game", "Zzz"]),
        _ => tmp_root_with_carts(&["Game", "Zzz"]),
    };
    write_slot_state(
        d.path(),
        &SlotState {
            cart: Some("Game".into()),
            cart_platform: Some(platform),
            clock_set: true,
            ..state
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    a.set_panel((720, 480));
    a.set_snapshot(StubSnapshot::boxed());
    a.on_core_ready();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    (d, a)
}

#[cfg(not(feature = "nds"))]
fn shown(a: &App, page: &[QuickRow]) -> Vec<QuickRow> {
    let hidden = a.hidden_rows();
    page.iter()
        .copied()
        .filter(|r| !hidden.contains(r))
        .collect()
}

#[test]
fn a_saved_shader_is_ignored() {
    let (_d, a) = playing(
        Platform::Gba,
        SlotState {
            shader_gba: Shader::Dot,
            ..SlotState::default()
        },
    );
    assert_eq!(a.screen_effect(), ScreenEffect::Lcd3x);
    let (_d, a) = playing(
        Platform::Gb,
        SlotState {
            shader_gb: Shader::Off,
            ..SlotState::default()
        },
    );
    assert_eq!(a.screen_effect(), ScreenEffect::Simpletex);
}

#[cfg(not(feature = "nds"))]
#[test]
fn the_main_menu_has_no_screen_row_since_its_settings_are_shortcuts() {
    let (_d, a) = playing(Platform::Gba, SlotState::default());
    assert_eq!(
        shown(&a, &QuickRow::MAIN),
        [
            QuickRow::General,
            QuickRow::Controls,
            QuickRow::Network,
            QuickRow::About,
        ]
    );
}

#[cfg(not(feature = "nds"))]
#[test]
fn the_brightness_shortcut_still_works_with_the_row_gone() {
    let (d, mut a) = playing(Platform::Gba, SlotState::default());
    let before = a.brightness();
    a.apply(slot_input::Action::BrightnessDown);
    a.flush_state();
    assert_eq!(slot_store::read_slot_state(d.path()).brightness, before - 1);
}

#[cfg(not(feature = "nds"))]
#[test]
fn the_colour_shortcut_still_flips_and_saves_with_the_rows_gone() {
    let (d, mut a) = playing(Platform::Gba, SlotState::default());
    let before = a.colour_correction();
    a.apply(slot_input::Action::ColourCorrectionToggle);
    assert_ne!(a.colour_correction(), before);
    a.flush_state();
    assert_eq!(
        slot_store::read_slot_state(d.path()).colour_correction_gba,
        !before
    );
}

#[test]
fn gb_stretch_is_full_screen() {
    let (_d, mut a) = playing(Platform::Gb, SlotState::default());
    a.set_video_mode(VideoMode::Stretch);
    assert_eq!(a.source_rect(), GB_CROP);
}
