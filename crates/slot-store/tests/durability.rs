mod common;

use common::tmp_root;
use slot_store::{
    atomic_write, read_slot_state, sweep_temps, write_slot_state, Appearance, Core, GbPalette,
    Platform, Recent, Shader, SlotState, WallpaperPick, WallpaperTint, Zone,
};
use tempfile::tempdir;

#[test]
fn atomic_write_leaves_no_partial_file_and_no_temp_behind() {
    let d = tempdir().unwrap();
    let p = d.path().join("x.bin");
    atomic_write(&p, b"first").unwrap();
    atomic_write(&p, &vec![7u8; 4_000_000]).unwrap();
    assert_eq!(std::fs::read(&p).unwrap().len(), 4_000_000);
    let strays: Vec<_> = std::fs::read_dir(d.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name() != "x.bin")
        .collect();
    assert!(strays.is_empty(), "temp files left behind: {strays:?}");
}

#[test]
fn a_temp_left_by_an_interrupted_write_is_swept_and_nothing_else() {
    let d = tempdir().unwrap();
    let deep = d.path().join("States/GBA/mgba/Emerald");
    std::fs::create_dir_all(&deep).unwrap();
    let stray = deep.join(".resume.state.4242.7.tmp");
    let mine = deep.join(format!(".resume.state.{}.0.tmp", std::process::id()));
    let keep = [
        deep.join("resume.state"),
        deep.join(".hidden.tmp"),
        deep.join("notes.4242.7.tmp"),
        d.path().join(".x.y.tmp"),
    ];
    for p in keep.iter().chain([&stray, &mine]) {
        std::fs::write(p, b"bytes").unwrap();
    }
    sweep_temps(d.path());
    assert!(
        !stray.exists(),
        "a temp from an earlier run was left behind"
    );
    assert!(mine.exists(), "swept a temp this run may still be writing");
    for p in &keep {
        assert!(p.exists(), "swept {}", p.display());
    }
}

#[test]
fn a_name_the_card_accepts_is_a_name_that_can_be_written() {
    let d = tempdir().unwrap();
    for len in [8usize, 100, 200, 239, 240, 245, 250, 251] {
        let p = d.path().join(format!("{}.sav", "a".repeat(len)));
        if std::fs::write(&p, b"control").is_err() {
            continue;
        }
        atomic_write(&p, b"save")
            .unwrap_or_else(|e| panic!("{len} character name: {e}, and a plain write took it"));
        assert_eq!(std::fs::read(&p).unwrap(), b"save");
    }
}

#[test]
fn a_long_multibyte_name_is_written_rather_than_panicking() {
    let d = tempdir().unwrap();
    for pad in 0..3 {
        let p = d
            .path()
            .join(format!("{}{}.sav", "x".repeat(pad), "ポ".repeat(82)));
        if std::fs::write(&p, b"control").is_err() {
            continue;
        }
        atomic_write(&p, b"save")
            .unwrap_or_else(|e| panic!("a Japanese cart name, pad {pad}: {e}"));
        assert_eq!(std::fs::read(&p).unwrap(), b"save");
    }
}

#[test]
fn corrupt_slot_state_reads_as_default_rather_than_panicking() {
    let d = tmp_root();
    std::fs::write(d.path().join("Config/slot.state"), b"\x00\xff not json").unwrap();
    assert_eq!(read_slot_state(d.path()), SlotState::default());
}

#[test]
fn slot_state_round_trips_including_a_stem_with_an_equals_sign() {
    let d = tmp_root();
    let s = SlotState {
        cart: Some("Cheats = On".into()),
        brightness: 0,
        dim: 2,
        volume: 71,
        muted: true,
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()), s);
}

#[test]
fn a_slot_state_missing_a_key_reads_as_default_not_half_populated() {
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nblue_light=1\n",
    )
    .unwrap();
    assert_eq!(read_slot_state(d.path()), SlotState::default());
}

#[test]
fn an_out_of_range_level_reads_as_default() {
    let d = tmp_root();
    for body in [
        "cart=\nbrightness=10\nblue_light=1\nvolume=50\n",
        "cart=\nbrightness=3\nblue_light=10\nvolume=50\n",
        "cart=\nbrightness=3\nblue_light=1\nvolume=101\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), body).unwrap();
        assert_eq!(
            read_slot_state(d.path()),
            SlotState::default(),
            "accepted {body:?}"
        );
    }
}

#[test]
fn a_first_boot_is_neither_dark_nor_silent() {
    let d = tmp_root();
    let s = read_slot_state(d.path());
    assert!(s.cart.is_none());
    assert!(s.brightness > 0, "boots with the backlight off");
    assert!(s.volume > 0, "boots muted");
}

#[test]
fn slot_state_round_trips_a_zone_west_of_utc() {
    let d = tmp_root();
    let s = SlotState {
        cart: None,
        brightness: 5,
        volume: 60,
        muted: false,
        clock_set: true,
        zone: Zone::parse("America/St_Johns").unwrap(),
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()).zone, s.zone);
}

#[test]
fn a_card_from_before_the_settings_keeps_all_its_values() {
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=1\nclock_set=1\nutc_offset_min=-300\n",
    )
    .unwrap();
    assert_eq!(
        read_slot_state(d.path()),
        SlotState {
            cart: Some("Emerald".into()),
            cart_platform: None,
            brightness: 3,
            blue_light: 1,
            dim: 0,
            volume: 40,
            volume_hp: 40,
            muted: true,
            muted_hp: true,
            clock_set: true,
            zone: Zone::for_offset(
                -300,
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64
            ),
            clock_24h: true,
            colour_correction_gba: false,
            colour_correction_gb: false,
            colour_correction_gbc: false,
            shader_gba: Shader::Grid,
            shader_gb: Shader::Simpletex,
            shader_gbc: Shader::Simpletex,
            gb_palettes: false,
            gb_palette: GbPalette::DEFAULT,
            appearance: Appearance::Dark,
            wallpaper: WallpaperPick::Default,
            wallpaper_tint: WallpaperTint::Off,
            show_recents: false,
            wifi_off: false,
            network_time: false,
            gb_core: Core::Mgba,
            recents: Vec::new(),
            favorites: Vec::new(),
            shelf: None,
            shelf_cart: None,
            ..SlotState::default()
        }
    );
}

#[test]
fn the_quick_menu_settings_round_trip_as_their_own_lines() {
    let d = tmp_root();
    let s = SlotState {
        clock_set: true,
        colour_correction_gba: true,
        colour_correction_gb: false,
        shader_gba: Shader::Dot,
        shader_gb: Shader::Off,
        gb_palettes: true,
        gb_palette: GbPalette::parse("GBC Dark Green →A").unwrap(),
        wallpaper_tint: WallpaperTint::Medium,
        colour_correction_gbc: true,
        shader_gbc: Shader::Shimmerless,
        shelf: Some("gba".into()),
        shelf_cart: Some(Recent {
            platform: Platform::Gba,
            stem: "Drill Dozer".into(),
        }),
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()), s);
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    for line in [
        "colour_correction_gba=1",
        "colour_correction_gb=0",
        "shader_gba=dot",
        "shader_gb=off",
        "gb_palettes=1",
        "gb_palette=GBC Dark Green →A",
        "appearance=dark",
        "wallpaper_tint=medium",
        "colour_correction_gbc=1",
        "shader_gbc=shimmerless",
        "shelf=gba",
        "shelf_cart=gba/Drill Dozer",
    ] {
        assert!(text.lines().any(|l| l == line), "no {line} in {text:?}");
    }
}

#[test]
fn a_card_that_still_carries_run_ahead_keeps_the_rest_of_its_values() {
    let d = tmp_root();
    let s = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    let path = d.path().join("Config/slot.state");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{text}runahead=1\n")).unwrap();
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("runahead=1"));
    assert_eq!(read_slot_state(d.path()), s);
}

#[test]
fn every_platform_round_trips_as_its_own_line() {
    for platform in Platform::ALL {
        let d = tmp_root();
        let s = SlotState {
            cart: Some("Tetris".into()),
            cart_platform: Some(platform),
            clock_set: true,
            ..SlotState::default()
        };
        write_slot_state(d.path(), &s).unwrap();
        assert_eq!(
            read_slot_state(d.path()),
            s,
            "{platform:?} did not come back"
        );
        let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
        let want = format!("cart_platform={}", platform.dir_name().to_lowercase());
        assert!(text.lines().any(|l| l == want), "no {want} in {text:?}");
    }
}

#[test]
fn an_empty_slot_writes_an_empty_platform() {
    let d = tmp_root();
    let s = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    assert!(
        text.lines().any(|l| l == "cart_platform="),
        "no empty cart_platform line in {text:?}"
    );
    assert_eq!(read_slot_state(d.path()).cart_platform, None);
}

fn ds_build() -> Option<Platform> {
    #[cfg(feature = "nds")]
    {
        Some(Platform::Nds)
    }
    #[cfg(not(feature = "nds"))]
    {
        None
    }
}

#[test]
fn an_unreadable_platform_reads_as_a_card_that_never_said() {
    let d = tmp_root();
    let known = "cart=Tetris\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for (line, want) in [
        ("cart_platform=\n", None),
        ("cart_platform=nes\n", None),
        ("cart_platform=gameboy\n", None),
        ("cart_platform=0\n", None),
        ("cart_platform=nds\n", ds_build()),
        ("cart_platform=GBA\n", Some(Platform::Gba)),
        ("cart_platform=Gbc\n", Some(Platform::Gbc)),
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{line}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(s.cart_platform, want, "read {line:?} wrong");
        assert_eq!(
            (s.cart.as_deref(), s.brightness, s.volume, s.clock_set),
            (Some("Tetris"), 3, 40, true),
            "{line:?} took the rest of the card with it"
        );
    }
}

#[test]
fn an_offset_outside_the_range_of_real_zones_reads_as_default() {
    let d = tmp_root();
    for body in [
        "cart=\nbrightness=5\nblue_light=0\nvolume=60\nmuted=0\nclock_set=1\nutc_offset_min=900\n",
        "cart=\nbrightness=5\nblue_light=0\nvolume=60\nmuted=0\nclock_set=1\nutc_offset_min=-780\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), body).unwrap();
        assert_eq!(read_slot_state(d.path()), SlotState::default(), "{body}");
    }
}

#[test]
fn a_missing_or_unknown_palette_falls_back_to_dmg_green() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for bad in [
        "",
        "gb_palette=\n",
        "gb_palette=Purple\n",
        "gb_palettes=2\ngb_palette=dmg green\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{bad}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(
            s.cart.as_deref(),
            Some("Emerald"),
            "{bad:?} lost the other settings"
        );
        assert!(!s.gb_palettes, "{bad:?} turned palettes on");
        assert_eq!(s.gb_palette, GbPalette::DEFAULT, "{bad:?}");
    }
}

#[test]
fn a_card_with_one_colour_correction_setting_starts_both_systems_from_it() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for (old, want) in [
        ("colour_correction=1\n", true),
        ("colour_correction=0\n", false),
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{old}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(
            (s.colour_correction_gba, s.colour_correction_gb),
            (want, want),
            "{old:?}"
        );
    }
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction=1\ncolour_correction_gb=0\n"),
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(
        (s.colour_correction_gba, s.colour_correction_gb),
        (true, false),
        "the old line overrode a system's own setting"
    );
}

#[test]
fn a_wallpaper_tint_it_does_not_know_reads_as_off() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for (line, want) in [
        ("wallpaper_tint=high", WallpaperTint::High),
        ("wallpaper_tint=blinding", WallpaperTint::Off),
    ] {
        std::fs::write(
            d.path().join("Config/slot.state"),
            format!("{known}wallpaper=a.png\n{line}\n"),
        )
        .unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(s.wallpaper, WallpaperPick::File("a.png".into()), "{line}");
        assert_eq!(s.wallpaper_tint, want, "{line}");
    }
}

#[test]
fn a_card_from_before_the_gbc_split_starts_gbc_from_the_gb_c_settings() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction_gb=1\nshader_gb=grid\n"),
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!((s.colour_correction_gb, s.shader_gb), (true, Shader::Grid));
    assert_eq!(
        (s.colour_correction_gbc, s.shader_gbc),
        (true, Shader::Grid)
    );
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction=1\n"),
    )
    .unwrap();
    assert!(read_slot_state(d.path()).colour_correction_gbc);
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction_gb=1\nshader_gb=grid\ncolour_correction_gbc=0\nshader_gbc=off\n"),
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(
        (s.colour_correction_gbc, s.shader_gbc),
        (false, Shader::Off),
        "the GB settings overrode GBC's own"
    );
}

#[test]
fn only_a_card_that_turned_turbo_off_reads_as_turbo_off() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    assert!(!slot_store::legacy_turbo_off(d.path()));
    for (text, off) in [
        ("rewind=1\nturbo=0\n", true),
        ("turbo=1\n", false),
        ("rewind=0\n", false),
        ("turbo=nope\n", false),
    ] {
        std::fs::write(d.path().join("Config/slot.state"), text).unwrap();
        assert_eq!(slot_store::legacy_turbo_off(d.path()), off, "{text:?}");
    }
    write_slot_state(d.path(), &read_slot_state(d.path())).unwrap();
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    assert!(
        !text.contains("turbo="),
        "slot.state still writes the turbo switch"
    );
}

#[test]
fn a_state_without_blue_light_still_loads() {
    let d = tmp_root();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=\nbrightness=3\nvolume=37\nmuted=0\nclock_set=1\nzone=America/New_York\nappearance=light\n",
    )
    .unwrap();
    let s = slot_store::read_slot_state(d.path());
    assert_eq!(s.volume, 37);
    assert_eq!(s.brightness, 3);
}

#[test]
fn a_v1_16_state_still_loads() {
    let d = tmp_root();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=\ncart_platform=\nbrightness=4\nblue_light=2\nvolume=41\nvolume_hp=60\nmuted=0\nmuted_hp=0\nclock_set=1\nzone=America/New_York\nclock_24h=1\nnetwork_time=1\nrumble=1\nff_speed=6\nff_sound=0\ncolour_correction_gba=0\ncolour_correction_gb=0\nshader_gba=dot\nshader_gb=simpletex\nrewind=1\ngb_palettes=0\ngb_palette=GB - DMG\nappearance=light\nwallpaper=default\ncolour_correction_gbc=0\nshader_gbc=simpletex\ndim=0\nsaturation=3\ncontrast=2\nwallpaper_tint=off\nwallpapers_given=1\nshow_recents=0\nshow_titles=0\nbattery_display=both\ngb_core=gambatte\nleft_stick_dpad=1\nresume_insert=1\nresume_power_on=1\nbezel_gba=ags102\nbezel_gb=ags102\nbezel_gbc=ags102\noverlay_gba=\noverlay_gb=\noverlay_gbc=\nscale_gba=fit\nscale_gb=spframe\nscale_gbc=spframe\nstretch_gb=classic\nstretch_gbc=classic\nblending_gba=mix\nblending_gb=off\nblending_gbc=off\nshelf=\nshelf_cart=\nshelf_mode=all\nkid_mode=off\nkid_shelf=all\ncollection=\ngba_video=0\n",
    )
    .unwrap();
    let s = slot_store::read_slot_state(d.path());
    assert_eq!(s.volume, 41);
    assert_eq!(s.brightness, 4);
    assert_eq!(s.appearance, slot_store::Appearance::Light);
}

#[test]
fn a_line_the_reader_does_not_know_is_skipped() {
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nfrom_a_later_build=7\nblue_light=1\nvolume=40\nmuted=1\n\
         no equals sign at all\nclock_set=1\nutc_offset_min=-300\n",
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(
        s.cart.as_deref(),
        Some("Emerald"),
        "the file was thrown away"
    );
    assert_eq!(
        (
            s.brightness,
            s.volume,
            s.muted,
            s.clock_set,
            s.zone.offset_min(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64
            )
        ),
        (3, 40, true, true, -300)
    );
}

#[test]
fn a_written_state_still_carries_the_key_v1_16_requires() {
    let d = tmp_root();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    write_slot_state(d.path(), &SlotState::default()).unwrap();
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    assert!(text.lines().any(|l| l == "blue_light=0"), "{text}");
}

#[test]
fn the_blue_light_level_survives_a_write_and_a_read() {
    let d = tmp_root();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    write_slot_state(
        d.path(),
        &SlotState {
            blue_light: 7,
            ..SlotState::default()
        },
    )
    .unwrap();
    assert_eq!(read_slot_state(d.path()).blue_light, 7);
}

#[test]
fn a_write_into_a_missing_folder_makes_the_folder() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("Config/slot.state");
    slot_store::atomic_write(&path, b"cart=").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"cart=");
}

#[test]
fn a_fresh_card_saves_its_state() {
    let d = tempfile::tempdir().unwrap();
    slot_store::write_slot_state(d.path(), &slot_store::SlotState::default()).unwrap();
    assert!(d.path().join("Config/slot.state").is_file());
}
