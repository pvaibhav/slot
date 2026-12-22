use std::time::Duration;

use slot_gfx::{Canvas, Compositor, Draw, Surface, TexId};
use slot_ui::text::{draw_centred, fit, label_font, Layout};

pub const MESSAGE: &str =
    "slot no longer supports this device.\nPlease downgrade manually to v1.16.1.";

const FACE_W: u32 = 560;
const FACE_H: u32 = 120;
const INK: [u8; 3] = [0xe8, 0xe8, 0xe8];
const REDRAW: Duration = Duration::from_millis(500);

pub fn supported_panel(panel: (u32, u32)) -> bool {
    panel == (720, 480)
        || (cfg!(feature = "android") && panel == (960, 640))
        || (cfg!(feature = "nds") && panel == (1024, 768))
}

pub fn text_face(text: &str) -> Vec<u8> {
    let mut rgba = vec![0u8; (FACE_W * FACE_H * 4) as usize];
    let Some(font) = label_font() else {
        return rgba;
    };
    let fitted: Vec<Layout> = text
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

pub fn message_texture(compositor: &mut Compositor) -> TexId {
    compositor.create_texture(FACE_W, FACE_H, &text_face(MESSAGE))
}

pub fn draw_unsupported(compositor: &mut Compositor, panel: (u32, u32)) {
    let tex = message_texture(compositor);
    draw_face(compositor, panel, tex);
}

pub fn draw_face(compositor: &mut Compositor, panel: (u32, u32), tex: TexId) {
    draw_with(compositor, panel, tex, &[]);
}

pub fn draw_with(compositor: &mut Compositor, panel: (u32, u32), tex: TexId, more: &[Draw]) {
    let canvas = Canvas::of(panel);
    let w = (FACE_W as f32).min(canvas.w - 32.0);
    let h = FACE_H as f32 * w / FACE_W as f32;
    compositor.fit(panel);
    compositor.begin_frame();
    let mut list = vec![Draw::Tex {
        x: ((canvas.w - w) / 2.0).floor(),
        y: ((canvas.h - h) / 2.0).floor(),
        w,
        h,
        tex,
        alpha: 1.0,
    }];
    list.extend_from_slice(more);
    compositor.draw_list(&list);
    compositor.end_frame(panel);
}

pub fn face_size() -> (u32, u32) {
    (FACE_W, FACE_H)
}

pub fn run_unsupported(surface: &mut dyn Surface, compositor: &mut Compositor) {
    let panel = surface.window_size();
    eprintln!("slot: panel {}x{} is not supported", panel.0, panel.1);
    let tex = message_texture(compositor);
    loop {
        draw_face(compositor, panel, tex);
        if surface.swap().is_err() {
            return;
        }
        std::thread::sleep(REDRAW);
    }
}
