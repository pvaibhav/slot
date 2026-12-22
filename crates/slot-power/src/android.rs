use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::device::{charge_at, first_dir, is_battery, read_number};
use crate::{Battery, Charge, LedState, Platform};

pub type BatteryReader = Box<dyn Fn() -> Option<Battery> + Send>;
pub type VolumeSetter = Box<dyn FnMut(u8) + Send>;
pub type OnlineCheck = Box<dyn Fn() -> bool + Send>;

const ONLINE_EVERY: Duration = Duration::from_secs(1);

pub struct AndroidPlatform {
    root: PathBuf,
    battery: Option<PathBuf>,
    reader: Option<BatteryReader>,
    volume: Option<VolumeSetter>,
    online: Option<OnlineCheck>,
    seen: Mutex<Option<(Instant, bool)>>,
}

impl AndroidPlatform {
    pub fn new(root: PathBuf, sysfs: PathBuf) -> Self {
        let battery = first_dir(&sysfs.join("class/power_supply"), is_battery);
        AndroidPlatform {
            root,
            battery,
            reader: None,
            volume: None,
            online: None,
            seen: Mutex::new(None),
        }
    }

    pub fn with_online(mut self, check: OnlineCheck) -> Self {
        self.online = Some(check);
        self
    }

    pub fn with_volume(mut self, setter: VolumeSetter) -> Self {
        self.volume = Some(setter);
        self
    }

    pub fn with_battery(mut self, reader: BatteryReader) -> Self {
        self.reader = Some(reader);
        self
    }
}

impl Platform for AndroidPlatform {
    fn set_backlight(&mut self, _step: u8) {}

    fn battery(&self) -> Option<Battery> {
        if let Some(read) = &self.reader {
            return read();
        }
        let dir = self.battery.as_ref()?;
        let percent = read_number(&dir.join("capacity"))?;
        Some(Battery {
            percent: percent.min(100) as u8,
            charge: charge_at(dir),
        })
    }

    fn charge(&self) -> Charge {
        if let Some(read) = &self.reader {
            return read().map_or(Charge::Unknown, |b| b.charge);
        }
        self.battery
            .as_ref()
            .map_or(Charge::Unknown, |dir| charge_at(dir))
    }

    fn set_led(&mut self, _state: LedState) {}

    fn poweroff(&mut self) -> ! {
        std::process::exit(0)
    }

    fn restart(&mut self) -> ! {
        std::process::exit(0)
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    fn set_clock(&mut self, _secs: i64) {}

    fn set_rumble(&mut self, _strength: u16) {}

    fn set_volume(&mut self, percent: u8) {
        if let Some(set) = &mut self.volume {
            set(percent);
        }
    }

    fn online(&self) -> Option<bool> {
        let check = self.online.as_ref()?;
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        match *seen {
            Some((at, online)) if at.elapsed() < ONLINE_EVERY => Some(online),
            _ => {
                let online = check();
                *seen = Some((Instant::now(), online));
                Some(online)
            }
        }
    }

    fn card_log(&self) -> Option<PathBuf> {
        Some(self.root.join("Logs/slot.log"))
    }
}
