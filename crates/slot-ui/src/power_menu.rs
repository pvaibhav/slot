use crate::plate::UndoFace;
use crate::text;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum PowerChoice {
    Restart,
    PowerOff,
    Repair,
}

impl PowerChoice {
    pub const ALL: [PowerChoice; 3] = [
        PowerChoice::Restart,
        PowerChoice::PowerOff,
        PowerChoice::Repair,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

pub(crate) const MENU_PX: f32 = 30.0;
pub(crate) const MENU_H: u32 = 40;
pub const MENU_PAD: u32 = 18;
pub(crate) const MENU_INK: [u8; 3] = [0xf6, 0xf4, 0xef];

pub fn menu_face(label: &str) -> UndoFace {
    text::line_face(
        label,
        f32::INFINITY,
        MENU_PX,
        MENU_PX,
        MENU_H,
        MENU_PAD,
        MENU_INK,
    )
}

const DETAIL_PX: f32 = 20.0;
const DETAIL_H: u32 = 28;

pub fn menu_detail_face(label: &str) -> UndoFace {
    text::line_face(
        label,
        f32::INFINITY,
        DETAIL_PX,
        DETAIL_PX,
        DETAIL_H,
        MENU_PAD,
        MENU_INK,
    )
}
