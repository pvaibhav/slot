use slot_ui::{sticker_lines, Maker, StickerFields};

fn fields() -> StickerFields<'static> {
    StickerFields {
        battery: Some(87),
        serial: "04738857",
        version: "0.1.0",
        baseos: None,
        model: "RG SP",
        maker: Maker::Anbernic,
    }
}

fn konkr() -> StickerFields<'static> {
    StickerFields {
        maker: Maker::Konkr,
        model: "",
        ..fields()
    }
}

#[test]
fn the_konkr_plate_reads_ags_002() {
    let all = sticker_lines(&konkr()).join("\n");
    assert!(all.contains("MODEL NO. AGS-002"), "{all}");
    assert!(!all.contains("AGS-102"), "{all}");
}

#[test]
fn the_konkr_plate_has_no_underlying_os_credit() {
    let all = sticker_lines(&konkr()).join("\n");
    assert!(!all.contains("UNDERLYING OS"), "{all}");
    assert!(!all.contains("BASEOS"), "{all}");
    assert!(
        all.contains("GPSP AND GAMBATTE. TYPE IS\nOPEN SANS"),
        "{all}"
    );
}

#[test]
fn the_konkr_wordmark_is_not_the_anbernic_one() {
    let anbernic = slot_ui::sticker_face(&fields());
    let konkr = slot_ui::sticker_face(&konkr());
    assert!(konkr.rgba != anbernic.rgba);
    assert!(
        wordmark_left_edge_of(&konkr) + 60 < wordmark_left_edge_of(&anbernic),
        "KONKR POCKET ADVANCE is no longer than ANBERNIC RG SP"
    );
}

#[test]
fn the_konkr_wordmark_ignores_the_baseos_model() {
    let plain = slot_ui::sticker_face(&konkr());
    let named = slot_ui::sticker_face(&StickerFields {
        model: "RG35XX SP",
        ..konkr()
    });
    assert!(plain.rgba == named.rgba);
}

#[test]
fn the_headline_rows_read_as_a_device_plate() {
    let all = sticker_lines(&fields()).join("\n");
    assert!(all.contains("AGS-102"), "{all}");
    assert!(all.contains("5V"), "{all}");
    assert!(all.contains("1.5A"), "{all}");
    assert!(all.contains("87"), "the gauge reading is missing: {all}");
    assert!(all.contains("0473885"), "the serial went missing: {all}");
}

#[test]
fn the_input_row_carries_the_real_dc_symbol() {
    let all = sticker_lines(&fields()).join("\n");
    assert!(all.contains(slot_ui::DC), "the rating row lost its symbol");
    assert_eq!(slot_ui::DC, '\u{2393}');
}

#[test]
fn a_missing_gauge_is_not_drawn_as_empty() {
    let mut f = fields();
    f.battery = None;
    let all = sticker_lines(&f).join("\n");
    assert!(
        !all.contains("0%"),
        "no gauge was drawn as a flat battery: {all}"
    );
    assert!(
        all.contains("BATTERY"),
        "the row should still be there: {all}"
    );
}

#[test]
fn the_compliance_block_is_the_credits() {
    let all = sticker_lines(&fields()).join("\n").to_uppercase();
    for owed in [
        "MGBA",
        "GPSP",
        "GAMBATTE",
        "BASEOS BY PVAIBHAV",
        "OPEN SANS",
        "NERD",
        "LCD3X",
        "MARKUS",
    ] {
        assert!(all.contains(owed), "the credits do not mention {owed}");
    }
}

#[test]
fn the_serial_row_matches_the_encoded_hash() {
    let all = sticker_lines(&fields()).join("\n");
    assert!(all.contains("0473885 7"), "{all}");
}

#[test]
fn every_line_is_already_upper_case() {
    for line in sticker_lines(&fields()) {
        assert_eq!(line, line.to_uppercase(), "{line}");
    }
}

#[test]
fn the_wordmarks_top_edge_is_antialiased_not_a_hard_step() {
    use slot_ui::sticker_face;
    const INK: [u8; 3] = [0xff, 0xff, 0xff];
    let face = sticker_face(&fields());
    let get = |x: u32, y: u32| -> [u8; 3] {
        let i = ((y * face.w + x) * 4) as usize;
        [face.rgba[i], face.rgba[i + 1], face.rgba[i + 2]]
    };
    let dark = |c: [u8; 3]| (c[0] as u32 + c[1] as u32 + c[2] as u32) < 120;
    let edges: Vec<[u8; 3]> = (400..413)
        .filter_map(|x| {
            (129..142).find_map(|y| {
                let above = get(x, y - 1);
                let here = get(x, y);
                (dark(above) && !dark(here)).then_some(here)
            })
        })
        .collect();
    assert!(
        edges.iter().any(|&e| e != INK),
        "every sampled column's top edge jumps straight from the ground to the ink: {edges:?}"
    );
}

#[test]
fn the_version_rides_above_the_readme_line() {
    let lines = sticker_lines(&fields());
    let home = lines.iter().position(|l| l == "SEE README.").unwrap();
    assert_eq!(lines[home - 1], "VERSION 0.1.0");
}

#[test]
fn the_baseos_version_sits_under_slots() {
    let lines = sticker_lines(&StickerFields {
        baseos: Some("1.5.2"),
        ..fields()
    });
    let home = lines.iter().position(|l| l == "SEE README.").unwrap();
    assert_eq!(lines[home - 2..home], ["VERSION 0.1.0", "BASEOS 1.5.2"]);
}

fn wordmark_left_edge(model: &str) -> u32 {
    wordmark_left_edge_of(&slot_ui::sticker_face(&StickerFields { model, ..fields() }))
}

fn wordmark_left_edge_of(face: &slot_ui::UndoFace) -> u32 {
    let lit = |x: u32, y: u32| {
        let i = ((y * face.w + x) * 4) as usize;
        face.rgba[i..i + 3].iter().all(|&c| c > 200)
    };
    (200..face.w)
        .find(|&x| (136..164).any(|y| lit(x, y)))
        .unwrap()
}

#[test]
fn a_longer_model_name_reaches_further_left_from_the_same_right_edge() {
    assert!(wordmark_left_edge("RG35XX SP") + 60 < wordmark_left_edge("RG SP"));
}

#[test]
fn a_model_the_face_cannot_set_falls_back_to_rg_sp() {
    let rg_sp = slot_ui::sticker_face(&fields()).rgba;
    for model in ["", "RG#SP"] {
        let face = slot_ui::sticker_face(&StickerFields { model, ..fields() });
        assert!(face.rgba == rg_sp, "{model:?} did not draw RG SP");
    }
}

#[test]
fn the_model_is_set_in_capitals_whatever_baseos_wrote() {
    let upper = slot_ui::sticker_face(&StickerFields {
        model: "RG35XX SP",
        ..fields()
    });
    let lower = slot_ui::sticker_face(&StickerFields {
        model: "rg35xx sp",
        ..fields()
    });
    assert!(upper.rgba == lower.rgba);
}

#[test]
fn a_model_baseos_gives_two_names_shows_the_first() {
    let both = slot_ui::sticker_face(&StickerFields {
        model: "RG35XX Plus / RG35XX 2024",
        ..fields()
    });
    let plus = slot_ui::sticker_face(&StickerFields {
        model: "RG35XX Plus",
        ..fields()
    });
    assert!(both.rgba == plus.rgba);
}

#[test]
fn the_ds_label_carries_the_same_facts_as_the_sp_label() {
    let all = slot_ui::ds_sticker_lines(&StickerFields {
        baseos: Some("0.0.1"),
        ..fields()
    })
    .join("\n");
    for owed in [
        "NTR-002",
        "5V",
        "1.5A",
        "87%",
        "0473885 7",
        "VERSION 0.1.0",
        "DSOS 0.0.1",
        "DSPERATE",
        "MARKUS",
        "LCD3X",
        "MADE IN ITHACA",
        "S/LOT-USA",
        "RUSS APPROVED",
        "FOR CONSUMER SERVICE: SLOT-CFW.FYI",
        "BRANDON T. KOWALSKI",
    ] {
        assert!(
            all.to_uppercase().contains(owed),
            "the DS label is missing {owed}: {all}"
        );
    }
    assert!(all.contains(slot_ui::DC));
    assert!(!all.contains("UNDERLYING OS"), "{all}");
}

#[test]
fn the_ds_label_is_its_own_shape() {
    let face = slot_ui::ds_sticker_face(&fields());
    assert_eq!(
        (face.w, face.h),
        (slot_ui::DS_STICKER_W, slot_ui::DS_STICKER_H)
    );
    let alpha = |x: u32, y: u32| face.rgba[((y * face.w + x) * 4 + 3) as usize];
    assert_eq!(alpha(0, 0), 0, "the corners are not rounded off");
    assert_eq!(alpha(face.w / 2, face.h / 2), 255);
}

#[test]
fn the_sp_label_is_not_the_ds_label() {
    assert_ne!(
        slot_ui::sticker_face(&fields()).w,
        slot_ui::ds_sticker_face(&fields()).w
    );
}
