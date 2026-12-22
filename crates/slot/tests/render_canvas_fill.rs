#![cfg(target_os = "macos")]

mod common;

use std::collections::VecDeque;

use common::{clocked, tmp_root_with_carts, tmp_root_with_gb_carts, tmp_root_with_gbc_carts};
use slot::app::App;
use slot::frontend::Frontend;
use slot::video_mode::{write_video_mode, VideoMode};
use slot_gfx::{Compositor, HeadlessSurface};
use slot_gfx::{Draw, SRC_H, SRC_W};
use slot_input::Action;
use slot_input::{Btn, InputSource, Millis, RawEvent};
use slot_power::SimPlatform;

const DT: f32 = 1.0 / 60.0;
const STOPPED: i64 = 1_793_000_000;

struct Script(VecDeque<Vec<RawEvent>>);

impl InputSource for Script {
    fn poll(&mut self, _now: Millis) -> Vec<RawEvent> {
        self.0.pop_front().unwrap_or_default()
    }
}

struct Shown {
    w: usize,
    px: Vec<u8>,
}

impl Shown {
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let o = (y * self.w + x) * 4;
        [self.px[o], self.px[o + 1], self.px[o + 2], self.px[o + 3]]
    }

    fn dark(&self, x0: usize, y0: usize) -> bool {
        (y0..y0 + 8).all(|y| (x0..x0 + 8).all(|x| self.at(x, y)[..3].iter().all(|c| *c < 8)))
    }
}

fn write_png(name: &str, w: u32, h: u32, rgba: &[u8]) {
    let Ok(dir) = std::env::var("SCRATCH_PNG_DIR") else {
        return;
    };
    let file = std::fs::File::create(format!("{dir}/{name}.png")).expect("create png");
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()
        .expect("png header")
        .write_image_data(rgba)
        .expect("png data");
}

fn shelf(c: &mut Compositor, panel: (u32, u32), taps: &[Btn]) -> Shown {
    let d = tmp_root_with_carts(&["Emerald", "Zzz"]);
    clocked(d.path());
    let mut f = Frontend::boot(Box::new(
        SimPlatform::at(d.path().to_path_buf()).stopped_at(STOPPED),
    ));
    c.fit(panel);
    f.upload_faces(c);
    f.upload_bezel(c, panel);
    let mut input = Script(VecDeque::new());
    let mut now = 0;
    let mut step = |f: &mut Frontend, input: &mut Script| {
        now += 16;
        f.advance_at(input, now, DT);
    };
    for _ in 0..300 {
        step(&mut f, &mut input);
    }
    for btn in taps {
        input.0.push_back(vec![RawEvent::Down(*btn)]);
        step(&mut f, &mut input);
        input.0.push_back(vec![RawEvent::Up(*btn)]);
        for _ in 0..30 {
            step(&mut f, &mut input);
        }
    }
    for _ in 0..60 {
        step(&mut f, &mut input);
    }
    f.compose(c);
    let px = c.read_window(panel);
    let name = format!("fill-{}x{}-{}", panel.0, panel.1, taps.len());
    write_png(&name, panel.0, panel.1, &px);
    Shown {
        w: panel.0 as usize,
        px,
    }
}

fn compositor() -> Option<(HeadlessSurface, Compositor)> {
    let surface = HeadlessSurface::new().ok()?;
    let c = Compositor::new(&surface).ok()?;
    Some((surface, c))
}

#[test]
fn the_footer_reaches_both_edges_at_1024() {
    let Some((_s, mut c)) = compositor() else {
        return;
    };
    let wide = shelf(&mut c, (1024, 768), &[]);
    for x in [1, 1022] {
        let p = wide.at(x, 760);
        assert!(
            p[..3].iter().all(|c| *c < 0x40),
            "the footer does not reach x {x}: {p:?}"
        );
    }
}

#[test]
fn the_wallpaper_covers_every_corner() {
    let Some((_s, mut c)) = compositor() else {
        return;
    };
    for panel in [(1024, 768), (960, 640)] {
        let shown = shelf(&mut c, panel, &[]);
        let (w, h) = (panel.0 as usize, panel.1 as usize - 58);
        for (x, y) in [(0, 0), (w - 8, 0), (0, h - 8), (w - 8, h - 8)] {
            assert!(
                !shown.dark(x, y),
                "{panel:?}: the corner at ({x}, {y}) is bare"
            );
        }
    }
}

const LIME: [u8; 4] = [50, 205, 50, 255];

fn gba(c: &mut Compositor, panel: (u32, u32)) -> Shown {
    let d = tmp_root_with_carts(&["Emerald", "Zzz"]);
    clocked(d.path());
    let name = format!("game-{}x{}", panel.0, panel.1);
    played(c, panel, d.path(), &name)
}

fn played(c: &mut Compositor, panel: (u32, u32), root: &std::path::Path, name: &str) -> Shown {
    let mut a = App::boot(root);
    a.set_panel(panel);
    for _ in 0..300 {
        a.update(DT);
    }
    a.apply(Action::Insert);
    a.set_video_mode(slot::video_mode::video_mode_for(root, "Tetris"));
    a.on_core_ready();
    a.set_game_ready(true);
    for _ in 0..240 {
        a.update(DT);
    }
    c.fit(panel);
    c.set_picture(a.picture_rect());
    c.set_game_source_rect(a.source_rect());
    c.set_game_layout(a.game_layout());
    c.set_placeholder_bezel(a.placeholder_bezel());
    c.set_screen_power(a.screen_power());
    c.set_screen_footer(a.screen_footer());
    c.set_game_bezel(a.shown_game_bezel());
    c.begin_frame();
    c.upload_game(&[0xff, 0xff, 0xff, 0xff].repeat((SRC_W * SRC_H) as usize));
    let mut draws: Vec<Draw> = Vec::new();
    a.draw(&mut draws);
    c.draw_list(&draws);
    let px = c.read_window(panel);
    write_png(name, panel.0, panel.1, &px);
    Shown {
        w: panel.0 as usize,
        px,
    }
}

#[test]
fn gba_on_the_ds_plus_is_4x() {
    let Some((_s, mut c)) = compositor() else {
        return;
    };
    let shown = gba(&mut c, (1024, 768));
    assert_eq!(shown.at(10, 10), LIME);
    let cols: Vec<usize> = (0..1024).filter(|x| shown.at(*x, 384) != LIME).collect();
    assert_eq!((cols[0], cols[cols.len() - 1]), (32, 991));
}

#[test]
fn no_cart_shows_as_a_sliver_on_a_wide_panel() {
    let Some((_s, mut c)) = compositor() else {
        return;
    };
    let panel = (1024, 768);
    let d = tmp_root_with_gb_carts(&["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot"]);
    clocked(d.path());
    let mut f = Frontend::boot(Box::new(
        SimPlatform::at(d.path().to_path_buf()).stopped_at(STOPPED),
    ));
    c.fit(panel);
    f.upload_faces(&mut c);
    f.upload_bezel(&mut c, panel);
    let mut input = Script(VecDeque::new());
    for k in 0..300 {
        f.advance_at(&mut input, 16 * (k + 1), DT);
    }
    let mut draws = Vec::new();
    f.app().draw(&mut draws);
    let slivers: Vec<(f32, f32)> = draws
        .iter()
        .filter_map(|d| match d {
            Draw::Tex { x, w, h, alpha, .. } if *h > 200.0 && *w > 100.0 && *alpha > 0.0 => {
                let shown = (x + w).min(1024.0) - x.max(0.0);
                (shown < w * 0.25).then_some((*x, shown))
            }
            _ => None,
        })
        .collect();
    assert!(slivers.is_empty(), "carts showing as slivers: {slivers:?}");
}

fn label_run(shown: &Shown, y: usize) -> usize {
    let label = shown.at(shown.w / 2, y);
    let near = |p: [u8; 4]| {
        p[..3]
            .iter()
            .zip(&label[..3])
            .all(|(a, b)| a.abs_diff(*b) < 12)
    };
    let left = (0..shown.w / 2)
        .rev()
        .take_while(|x| near(shown.at(*x, y)))
        .count();
    let right = (shown.w / 2..shown.w)
        .take_while(|x| near(shown.at(*x, y)))
        .count();
    left + right
}

#[test]
fn the_ds_plus_draws_carts_at_1_28x() {
    let Some((_s, mut c)) = compositor() else {
        return;
    };
    let reference = shelf(&mut c, (720, 480), &[]);
    let ds = shelf(&mut c, (1024, 768), &[]);
    let (low, high) = (label_run(&reference, 200), label_run(&ds, 333));
    let ratio = high as f32 / low as f32;
    assert!(
        (ratio - 1.28).abs() < 0.03,
        "label {low} px at 720x480, {high} px on the RG DS+: {ratio}"
    );
}

#[test]
fn contact_sheet() {
    if std::env::var_os("SCRATCH_PNG_DIR").is_none() {
        return;
    }
    let Some((_s, mut c)) = compositor() else {
        return;
    };
    for panel in [(720, 720), (1024, 768), (960, 640)] {
        shelf(&mut c, panel, &[]);
        shelf(&mut c, panel, &[Btn::Menu]);
        shelf(&mut c, panel, &[Btn::Menu, Btn::A]);
        gba(&mut c, panel);
        for colour in [false, true] {
            for mode in [VideoMode::Actual, VideoMode::Stretch] {
                let d = match colour {
                    true => tmp_root_with_gbc_carts(&["Tetris", "Zzz"]),
                    false => tmp_root_with_gb_carts(&["Tetris", "Zzz"]),
                };
                clocked(d.path());
                write_video_mode(d.path(), "Tetris", mode).expect("write video mode");
                let system = if colour { "gbc" } else { "gb" };
                let name = format!("{system}-{}x{}-{mode:?}", panel.0, panel.1);
                played(&mut c, panel, d.path(), &name);
            }
        }
    }
}
