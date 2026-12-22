#![cfg(target_os = "macos")]

use slot_gfx::{Canvas, Compositor, Draw, HeadlessSurface, SRC_H, SRC_W};
use std::sync::{Mutex, MutexGuard, PoisonError};

static GL: Mutex<()> = Mutex::new(());

fn compositor() -> Option<(MutexGuard<'static, ()>, HeadlessSurface, Compositor)> {
    let guard = GL.lock().unwrap_or_else(PoisonError::into_inner);
    let surface = HeadlessSurface::new().ok()?;
    let compositor = Compositor::new(&surface).ok()?;
    Some((guard, surface, compositor))
}

fn pattern() -> Vec<u8> {
    (0..SRC_W * SRC_H)
        .flat_map(|i| {
            let (x, y) = (i % SRC_W, i / SRC_W);
            [(x * 7) as u8, (y * 11) as u8, ((x + y) * 3) as u8, 255]
        })
        .collect()
}

#[test]
fn the_canvas_on_a_4_by_3_panel_is_the_panel_at_480_lines() {
    assert_eq!(Canvas::of((640, 480)), Canvas { w: 640.0, h: 480.0 });
    assert_eq!(Canvas::of((1280, 960)), Canvas { w: 640.0, h: 480.0 });
}

#[test]
fn the_canvas_is_720_by_480_on_a_panel_that_is_not_4_by_3() {
    for panel in [(720, 480), (1440, 960), (0, 0)] {
        assert_eq!(Canvas::of(panel), Canvas::FRAMED);
    }
}

#[test]
fn the_konkr_panel_draws_the_720_by_480_layout() {
    assert_eq!(Canvas::of((960, 640)), Canvas { w: 720.0, h: 480.0 });
}

#[test]
fn the_window_of_a_wider_texture_is_its_centre_and_a_fitting_one_is_whole() {
    let native = Canvas { w: 640.0, h: 480.0 };
    assert_eq!(
        native.window(720.0),
        [40.0 / 720.0, 0.0, 640.0 / 720.0, 1.0]
    );
    assert_eq!(Canvas::FRAMED.window(720.0), [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(native.centred(100.0), 270.0);
}

#[test]
fn a_part_draws_only_its_window_of_the_texture() {
    let Some((_g, _s, mut c)) = compositor() else {
        return;
    };
    let mut rgba = Vec::new();
    for _y in 0..2 {
        rgba.extend_from_slice(&[255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255]);
    }
    let tex = c.create_texture_nearest(3, 2, &rgba);
    c.fit((720, 480));
    c.begin_frame();
    c.draw_list(&[Draw::Part {
        x: 0.0,
        y: 0.0,
        w: 720.0,
        h: 480.0,
        tex,
        alpha: 1.0,
        uv: [1.0 / 3.0, 0.0, 1.0 / 3.0, 1.0],
    }]);
    let frame = c.read_frame();
    let at = |x: usize, y: usize| {
        let o = (y * 720 + x) * 4;
        [frame[o], frame[o + 1], frame[o + 2]]
    };
    assert_eq!(
        at(10, 240),
        [0, 255, 0],
        "the left of the part is not the middle texel"
    );
    assert_eq!(
        at(710, 240),
        [0, 255, 0],
        "the right of the part is not the middle texel"
    );
}

#[test]
fn a_native_frame_on_a_4_by_3_panel_is_the_whole_panel() {
    let Some((_g, _s, mut c)) = compositor() else {
        return;
    };
    c.fit((640, 480));
    c.begin_frame();
    c.draw_list(&[Draw::Rect {
        x: 630.0,
        y: 0.0,
        w: 10.0,
        h: 10.0,
        colour: [1.0, 1.0, 1.0, 1.0],
    }]);
    assert_eq!(c.frame_size(), (640, 480));
    let frame = c.read_frame();
    let o = (5 * 640 + 635) * 4;
    assert_eq!(
        &frame[o..o + 3],
        &[255, 255, 255],
        "x 635 is not 1:1 in a native frame"
    );
}

#[test]
fn a_frame_reaches_a_4_by_3_panel_one_to_one() {
    let Some((_g, _s, mut c)) = compositor() else {
        return;
    };
    c.fit((640, 480));
    c.begin_frame();
    c.draw_list(&[Draw::Rect {
        x: 0.0,
        y: 0.0,
        w: 640.0,
        h: 1.0,
        colour: [1.0, 1.0, 1.0, 1.0],
    }]);
    let canvas = c.read_frame();
    let panel = c.read_window((640, 480));
    assert_eq!(
        panel, canvas,
        "the frame was moved or scaled on its way out"
    );
}

#[test]
fn every_panel_gets_its_own_canvas() {
    for (panel, canvas) in [
        ((720, 480), (720.0, 480.0)),
        ((640, 480), (640.0, 480.0)),
        ((720, 720), (720.0, 720.0)),
        ((1024, 768), (800.0, 600.0)),
        ((1440, 960), (720.0, 480.0)),
        ((1280, 960), (640.0, 480.0)),
        ((1440, 1440), (720.0, 720.0)),
        ((2048, 1536), (800.0, 600.0)),
        ((1920, 1080), (960.0, 540.0)),
        ((1000, 700), (1000.0, 700.0)),
    ] {
        let c = Canvas::of(panel);
        assert_eq!((c.w, c.h), canvas, "{panel:?}");
    }
}

#[test]
fn a_panel_smaller_than_640_by_480_keeps_the_fitted_reference() {
    assert_eq!(Canvas::of((600, 400)), Canvas::FRAMED);
}

#[test]
fn the_host_scale_is_whole() {
    assert_eq!(slot_gfx::canvas_scale((1440, 960)), 2);
    assert_eq!(slot_gfx::canvas_scale((2048, 1536)), 2);
    assert_eq!(slot_gfx::canvas_scale((1024, 768)), 1);
}

#[test]
fn fitting_a_panel_sizes_the_frame_once() {
    let Some((_g, _s, mut c)) = compositor() else {
        return;
    };
    for panel in [(720, 720), (1024, 768), (640, 480)] {
        c.fit(panel);
        let fitted = c.frame_size();
        c.begin_frame();
        assert_eq!(fitted, c.frame_size(), "{panel:?}");
    }
}

fn placeholder_frame(c: &mut Compositor, power: f32) -> Vec<u8> {
    c.fit((720, 720));
    c.set_game_layout(slot_gfx::game_layout(
        (720, 720),
        (240, 160),
        slot_gfx::Sizing::Integer,
    ));
    c.set_placeholder_bezel(Some([50.0 / 255.0, 205.0 / 255.0, 50.0 / 255.0, 1.0]));
    c.set_screen_power(power);
    c.begin_frame();
    c.upload_game(&pattern());
    c.draw_list(&[Draw::Game]);
    c.read_frame()
}

#[test]
fn the_placeholder_bezel_collapses_with_the_screen() {
    let Some((_g, _s, mut c)) = compositor() else {
        return;
    };
    let at = |px: &[u8], y: usize| {
        let o = (y * 720 + 360) * 4;
        [px[o], px[o + 1], px[o + 2]]
    };
    let lime = [50, 205, 50];
    let on = placeholder_frame(&mut c, 1.0);
    assert_eq!(at(&on, 30), lime);
    let opening = placeholder_frame(&mut c, 0.5);
    assert_ne!(
        at(&opening, 30),
        lime,
        "lime shows outside the opening screen"
    );
    assert_eq!(
        at(&opening, 130),
        lime,
        "lime is missing around the opening picture"
    );
}

#[test]
fn the_ds_plus_draws_its_800_by_600_layout_on_the_whole_panel() {
    assert_eq!(slot_gfx::panel_pixels((1024, 768)), (1024, 768));
    assert_eq!(slot_gfx::panel_pixels((2048, 1536)), (1024, 768));
    assert_eq!(slot_gfx::panel_pixels((720, 720)), (720, 720));
    let Some((_g, _s, mut c)) = compositor() else {
        return;
    };
    c.fit((1024, 768));
    c.begin_frame();
    assert_eq!(c.frame_size(), (1024, 768));
}
