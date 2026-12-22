use slot::unsupported::{draw_unsupported, supported_panel};

#[test]
fn three_by_two_panels_are_supported() {
    assert!(supported_panel((720, 480)));
}

#[test]
fn other_panels_are_not() {
    for panel in [(640, 480), (720, 720), (480, 640), (1280, 720)] {
        assert!(!supported_panel(panel), "{panel:?}");
    }
}

#[test]
fn the_konkr_panel_is_supported_only_on_android() {
    assert_eq!(supported_panel((960, 640)), cfg!(feature = "android"));
}

#[cfg(target_os = "macos")]
#[test]
fn the_message_is_drawn_on_a_4_by_3_panel() {
    let Ok(surface) = slot_gfx::HeadlessSurface::new() else {
        return;
    };
    let Ok(mut c) = slot_gfx::Compositor::new(&surface) else {
        return;
    };
    let panel = (640, 480);
    draw_unsupported(&mut c, panel);
    let px = c.read_window(panel);
    let lit = |y0: usize, y1: usize| {
        (y0..y1).any(|y| (0..panel.0 as usize).any(|x| px[(y * panel.0 as usize + x) * 4] > 128))
    };
    assert!(lit(200, 280), "no message in the middle of the panel");
    assert!(!lit(0, 40), "the top of the panel is not blank");
}

#[test]
fn the_message_breaks_where_it_was_written() {
    assert_eq!(
        slot::unsupported::MESSAGE.lines().collect::<Vec<_>>(),
        [
            "slot no longer supports this device.",
            "Please downgrade manually to v1.16.1."
        ]
    );
}
