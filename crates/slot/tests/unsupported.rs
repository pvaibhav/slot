use slot::unsupported::{draw_unsupported, supported_panel};

#[test]
fn three_by_two_panels_are_supported() {
    assert!(supported_panel((720, 480)));
}

#[test]
fn other_panels_are_not() {
    for panel in [(640, 480), (960, 640), (720, 720), (480, 640), (1280, 720)] {
        assert!(!supported_panel(panel), "{panel:?}");
    }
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

#[cfg(target_os = "macos")]
#[test]
fn the_message_runs_down_a_portrait_panel() {
    let Ok(surface) = slot_gfx::HeadlessSurface::new() else {
        return;
    };
    let Ok(mut c) = slot_gfx::Compositor::new(&surface) else {
        return;
    };
    let panel = (480, 640);
    draw_unsupported(&mut c, panel);
    let px = c.read_window(panel);
    if let Ok(dir) = std::env::var("SCRATCH_PNG_DIR") {
        let file = std::fs::File::create(format!("{dir}/unsupported-portrait.png")).unwrap();
        let mut e = png::Encoder::new(file, panel.0, panel.1);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&px).unwrap();
    }
    let w = panel.0 as usize;
    let lit: Vec<(usize, usize)> = (0..panel.1 as usize)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| px[(y * w + x) * 4] > 128)
        .collect();
    assert!(!lit.is_empty(), "no message drawn");
    let span = |f: fn(&(usize, usize)) -> usize| {
        lit.iter().map(f).max().unwrap() - lit.iter().map(f).min().unwrap()
    };
    assert!(
        span(|p| p.1) > 3 * span(|p| p.0),
        "the message lies across the portrait panel"
    );
}

#[test]
fn power_ends_the_unsupported_screen() {
    use slot_input::{Btn, RawEvent};
    assert!(slot::unsupported::powers_off(&[RawEvent::Down(Btn::Power)]));
    assert!(!slot::unsupported::powers_off(&[
        RawEvent::Down(Btn::A),
        RawEvent::Up(Btn::Power)
    ]));
}
