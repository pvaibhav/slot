use crate::plate::UndoFace;
use crate::text;

const HEADING_PX: f32 = 20.0;
const LAST_PX: f32 = 20.0;
const HEADING_INK: [u8; 3] = [0xc9, 0xc6, 0xbf];
const LAST_INK: [u8; 3] = [0xe6, 0xe3, 0xdd];
const PICKED_PX: f32 = 22.0;
const SIDE_PX: f32 = 15.0;
const PICKED_INK: [u8; 3] = [0xff, 0xff, 0xff];
const SIDE_INK: [u8; 3] = [0x9a, 0x97, 0x8f];

fn line(label: &str, px: f32, ink: [u8; 3]) -> UndoFace {
    text::line_face(
        label,
        f32::INFINITY,
        px,
        px,
        (px * 1.5).ceil() as u32,
        1,
        ink,
    )
}

pub fn heading_text_face(label: &str, large: bool) -> UndoFace {
    match large {
        true => line(label, LAST_PX, LAST_INK),
        false => line(label, HEADING_PX, HEADING_INK),
    }
}

pub fn stack_name_face(label: &str, picked: bool) -> UndoFace {
    match picked {
        true => line(label, PICKED_PX, PICKED_INK),
        false => line(label, SIDE_PX, SIDE_INK),
    }
}
