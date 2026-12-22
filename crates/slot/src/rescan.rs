use std::path::Path;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use slot_store::Cart;

#[derive(Default)]
pub struct Rescan {
    wanted: bool,
    running: Option<Receiver<Vec<Cart>>>,
}

impl Rescan {
    pub fn want(&mut self) {
        self.wanted = true;
    }

    pub fn start(&mut self, root: &Path) {
        if !self.wanted || self.running.is_some() {
            return;
        }
        self.wanted = false;
        let (tx, rx) = channel();
        self.running = Some(rx);
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            if let Ok(carts) = slot_store::scan(&root) {
                let _ = tx.send(carts);
            }
        });
    }

    pub fn take(&mut self) -> Option<Vec<Cart>> {
        let rx = self.running.as_ref()?;
        match rx.try_recv() {
            Ok(carts) => {
                self.running = None;
                Some(carts)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.running = None;
                None
            }
        }
    }
}
