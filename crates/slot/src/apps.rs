use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

pub const SETTINGS_LABEL: &str = "Android Settings";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launchable {
    pub label: String,
    pub package: String,
    pub activity: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Settings,
    App(Launchable),
}

impl Target {
    pub fn label(&self) -> &str {
        match self {
            Target::Settings => SETTINGS_LABEL,
            Target::App(app) => &app.label,
        }
    }
}

pub trait Launcher: Send + Sync {
    fn own_package(&self) -> String;
    fn installed(&self) -> Vec<Launchable>;
    fn launch(&self, target: &Target);
}

pub fn listed(mut apps: Vec<Launchable>, own: &str) -> Vec<Launchable> {
    apps.retain(|a| a.package != own);
    apps.sort_by_cached_key(|a| {
        (
            a.label.to_lowercase(),
            a.package.clone(),
            a.activity.clone(),
        )
    });
    apps.dedup();
    apps
}

#[derive(Default)]
pub struct Apps {
    launcher: Option<Arc<dyn Launcher>>,
    listed: Vec<Launchable>,
    asking: Option<Receiver<Vec<Launchable>>>,
}

impl Apps {
    pub fn set_launcher(&mut self, launcher: Arc<dyn Launcher>) {
        self.launcher = Some(launcher);
    }

    pub fn available(&self) -> bool {
        self.launcher.is_some()
    }

    pub fn ask(&mut self) {
        let Some(launcher) = self.launcher.clone() else {
            return;
        };
        let (tx, rx) = channel();
        self.asking = Some(rx);
        std::thread::spawn(move || {
            let own = launcher.own_package();
            let _ = tx.send(listed(launcher.installed(), &own));
        });
    }

    pub fn poll(&mut self) {
        let Some(rx) = &self.asking else {
            return;
        };
        match rx.try_recv() {
            Ok(apps) => {
                self.listed = apps;
                self.asking = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.asking = None,
        }
    }

    pub fn targets(&self) -> Vec<Target> {
        std::iter::once(Target::Settings)
            .chain(self.listed.iter().cloned().map(Target::App))
            .collect()
    }

    pub fn launch(&self, target: &Target) {
        if let Some(launcher) = &self.launcher {
            launcher.launch(target);
        }
    }
}
