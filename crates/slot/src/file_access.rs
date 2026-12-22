use slot_gfx::{Canvas, Compositor, Draw, TexId};
use slot_ui::{footer_ink, prompt_legends, HINT_EDGE, MOUTH_H};

use crate::unsupported::{draw_with, face_size, text_face};

pub const MESSAGE: &str = "slot needs access to your files.";
pub const ALLOW: &str = "Allow";

#[derive(Clone, Copy, Debug)]
pub struct AccessFaces {
    message: TexId,
    legend: (TexId, u32, u32),
}

pub fn upload(compositor: &mut Compositor) -> AccessFaces {
    let (w, h) = face_size();
    let message = compositor.create_texture(w, h, &text_face(MESSAGE));
    let [_, allow] = prompt_legends(footer_ink(false), "", ALLOW);
    let legend = (
        compositor.create_texture(allow.w, allow.h, &allow.rgba),
        allow.w,
        allow.h,
    );
    AccessFaces { message, legend }
}

pub fn legend_draw(canvas: Canvas, (tex, w, h): (TexId, u32, u32)) -> Draw {
    let seen = w.saturating_sub(HINT_EDGE) as f32;
    Draw::Tex {
        x: (canvas.w - seen).round(),
        y: (canvas.h - MOUTH_H + (MOUTH_H - h as f32) / 2.0).round(),
        w: w as f32,
        h: h as f32,
        tex,
        alpha: 1.0,
    }
}

pub fn draw_access(compositor: &mut Compositor, panel: (u32, u32), faces: AccessFaces) {
    let legend = legend_draw(Canvas::of(panel), faces.legend);
    draw_with(compositor, panel, faces.message, &[legend]);
}
