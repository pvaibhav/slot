use std::time::Duration;

use slot_gfx::{Canvas, Compositor, Draw, Surface, TexId};
use slot_input::{Btn, InputSource, RawEvent};
use slot_ui::text::{draw_centred, fit, label_font, Layout};

pub const MESSAGE: &str =
    "slot no longer supports this device.\nPlease downgrade manually to v1.16.1.";

const FACE_W: u32 = 560;
const FACE_H: u32 = 120;
const INK: [u8; 3] = [0xe8, 0xe8, 0xe8];
const POLL: Duration = Duration::from_millis(50);
const REDRAW_EVERY: u32 = 10;

pub fn supported_panel(panel: (u32, u32)) -> bool {
    panel == (720, 480) || (cfg!(feature = "nds") && panel == (1024, 768))
}

fn message_face() -> Vec<u8> {
    let mut rgba = vec![0u8; (FACE_W * FACE_H * 4) as usize];
    let Some(font) = label_font() else {
        return rgba;
    };
    let fitted: Vec<Layout> = MESSAGE
        .lines()
        .map(|line| fit(font, line, FACE_W as f32, 1, 30.0, 14.0))
        .collect();
    let px = fitted.iter().map(|l| l.px).fold(f32::INFINITY, f32::min);
    let tracking = fitted.first().map_or(0.0, |l| l.tracking);
    let layout = Layout {
        lines: fitted.into_iter().flat_map(|l| l.lines).collect(),
        px,
        tracking,
    };
    draw_centred(&mut rgba, FACE_W, FACE_H, &layout, INK);
    rgba
}

fn portrait(panel: (u32, u32)) -> bool {
    panel.1 > panel.0
}

fn turned(face: &[u8]) -> Vec<u8> {
    let (w, h) = (FACE_W as usize, FACE_H as usize);
    let mut out = vec![0u8; face.len()];
    for ry in 0..w {
        for rx in 0..h {
            let from = ((h - 1 - rx) * w + ry) * 4;
            let to = (ry * h + rx) * 4;
            out[to..to + 4].copy_from_slice(&face[from..from + 4]);
        }
    }
    out
}

pub fn message_texture(compositor: &mut Compositor, panel: (u32, u32)) -> TexId {
    match portrait(panel) {
        true => compositor.create_texture(FACE_H, FACE_W, &turned(&message_face())),
        false => compositor.create_texture(FACE_W, FACE_H, &message_face()),
    }
}

pub fn draw_unsupported(compositor: &mut Compositor, panel: (u32, u32)) {
    let tex = message_texture(compositor, panel);
    draw_face(compositor, panel, tex);
}

pub fn draw_face(compositor: &mut Compositor, panel: (u32, u32), tex: TexId) {
    let canvas = Canvas::of(panel);
    let (w, h) = match portrait(panel) {
        true => {
            let h = (FACE_W as f32).min(canvas.h - 32.0);
            (FACE_H as f32 * h / FACE_W as f32, h)
        }
        false => {
            let w = (FACE_W as f32).min(canvas.w - 32.0);
            (w, FACE_H as f32 * w / FACE_W as f32)
        }
    };
    compositor.fit(panel);
    compositor.begin_frame();
    compositor.draw_list(&[Draw::Tex {
        x: ((canvas.w - w) / 2.0).floor(),
        y: ((canvas.h - h) / 2.0).floor(),
        w,
        h,
        tex,
        alpha: 1.0,
    }]);
    compositor.end_frame(panel);
}

pub fn powers_off(events: &[RawEvent]) -> bool {
    events.contains(&RawEvent::Down(Btn::Power))
}

pub fn run_unsupported(
    surface: &mut dyn Surface,
    compositor: &mut Compositor,
    input: &mut dyn InputSource,
    power_off: impl FnOnce(),
) {
    let panel = surface.window_size();
    eprintln!("slot: panel {}x{} is not supported", panel.0, panel.1);
    let tex = message_texture(compositor, panel);
    let start = std::time::Instant::now();
    let mut tick = 0u32;
    loop {
        if tick.is_multiple_of(REDRAW_EVERY) {
            draw_face(compositor, panel, tex);
            if surface.swap().is_err() {
                return;
            }
        }
        tick = tick.wrapping_add(1);
        if powers_off(&input.poll(start.elapsed().as_millis() as u64)) {
            return power_off();
        }
        std::thread::sleep(POLL);
    }
}
