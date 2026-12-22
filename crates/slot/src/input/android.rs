use slot_input::{Btn, InputSource, Millis, RawEvent};

const KEYCODE_BACK: i32 = 4;
const SOURCE_CLASS_JOYSTICK: u32 = 0x10;
const SOURCE_GAMEPAD: u32 = 0x401;
const PRESSED: f32 = 0.5;

pub fn android_btn(keycode: i32) -> Option<Btn> {
    Some(match keycode {
        19 => Btn::Up,
        20 => Btn::Down,
        21 => Btn::Left,
        22 => Btn::Right,
        96 => Btn::A,
        97 | KEYCODE_BACK => Btn::B,
        99 => Btn::X,
        100 => Btn::Y,
        102 => Btn::L1,
        103 => Btn::R1,
        104 => Btn::L2,
        105 => Btn::R2,
        108 => Btn::Start,
        109 => Btn::Select,
        110 => Btn::Menu,
        24 => Btn::VolUp,
        25 => Btn::VolDown,
        _ => return None,
    })
}

pub fn consumes(keycode: i32) -> bool {
    android_btn(keycode).is_some()
}

pub fn takes_motion(source: u32) -> bool {
    source & SOURCE_CLASS_JOYSTICK != 0 || source & SOURCE_GAMEPAD == SOURCE_GAMEPAD
}

pub struct AndroidKeys {
    queue: Vec<RawEvent>,
    held: Vec<Btn>,
    axis_held: [Option<Btn>; 2],
    stick: bool,
    resumed: bool,
    focused: bool,
    closed: bool,
}

impl Default for AndroidKeys {
    fn default() -> Self {
        AndroidKeys {
            queue: Vec::new(),
            held: Vec::new(),
            axis_held: [None; 2],
            stick: false,
            resumed: true,
            focused: true,
            closed: false,
        }
    }
}

impl AndroidKeys {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key(&mut self, keycode: i32, down: bool, repeat: i32) {
        let Some(btn) = android_btn(keycode) else {
            return;
        };
        match down {
            true if repeat > 0 || self.held.contains(&btn) => {}
            true => {
                self.held.push(btn);
                self.queue.push(RawEvent::Down(btn));
            }
            false => {
                self.held.retain(|b| *b != btn);
                self.queue.push(RawEvent::Up(btn));
            }
        }
    }

    pub fn axes(&mut self, hat_x: f32, hat_y: f32, stick_x: f32, stick_y: f32) {
        let (x, y) = match self.stick {
            true if hat_x == 0.0 && hat_y == 0.0 => (stick_x, stick_y),
            _ => (hat_x, hat_y),
        };
        self.axis(0, x, Btn::Left, Btn::Right);
        self.axis(1, y, Btn::Up, Btn::Down);
    }

    fn axis(&mut self, index: usize, value: f32, low: Btn, high: Btn) {
        let now = match value {
            v if v <= -PRESSED => Some(low),
            v if v >= PRESSED => Some(high),
            _ => None,
        };
        let was = self.axis_held[index];
        if now == was {
            return;
        }
        if let Some(btn) = was {
            self.queue.push(RawEvent::Up(btn));
        }
        if let Some(btn) = now {
            self.queue.push(RawEvent::Down(btn));
        }
        self.axis_held[index] = now;
    }

    pub fn steer_with_stick(&mut self, on: bool) {
        self.stick = on;
    }

    pub fn set_resumed(&mut self, on: bool) {
        self.resumed = on;
        self.sync_lid();
    }

    pub fn set_focused(&mut self, on: bool) {
        self.focused = on;
        self.sync_lid();
    }

    fn sync_lid(&mut self) {
        let closed = !(self.resumed && self.focused);
        if closed == self.closed {
            return;
        }
        self.closed = closed;
        if !closed {
            self.queue.push(RawEvent::Up(Btn::Lid));
            return;
        }
        let released = self
            .held
            .drain(..)
            .chain(self.axis_held.iter_mut().filter_map(Option::take));
        self.queue.extend(released.map(RawEvent::Up));
        self.queue.push(RawEvent::Down(Btn::Lid));
    }
}

impl InputSource for AndroidKeys {
    fn poll(&mut self, _now: Millis) -> Vec<RawEvent> {
        std::mem::take(&mut self.queue)
    }
}
