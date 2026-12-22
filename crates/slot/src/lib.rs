macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

pub mod app;
pub mod apps;
pub mod art;
pub mod audio;
pub mod baseos;
pub mod boot_time;
pub mod bootlogo;
pub mod box_art;
pub mod build_info;
pub mod cable;
pub mod card_log;
pub mod cart_faces;
pub mod core;
pub mod core_picker;
#[cfg(all(unix, not(target_os = "android")))]
pub mod crash;
#[cfg(any(not(unix), target_os = "android"))]
pub mod crash {
    pub fn install() {}

    pub fn stopping() -> bool {
        false
    }
}
pub mod drc;
pub mod ds_view;
pub mod editing;
pub mod emu;
pub mod face_builder;
pub mod fetch_art;
pub mod fetch_faces;
pub mod file_access;
pub mod frames;
pub mod frontend;
pub mod input;
pub mod label_cache;
pub mod latency;
pub mod link_art_builder;
pub mod link_kind;
pub mod link_net;
pub mod link_radio;
pub mod link_screen;
pub mod link_start;
pub mod link_state;
pub mod loading_mark;
pub mod network_faces;
pub mod networks;
pub mod overlay;
pub mod pacer;
pub mod persist;
pub mod prefetch;
pub mod print_scene;
pub mod resample;
pub mod rescan;
pub mod rewind;
pub mod romm;
pub mod root;
pub mod screen;
pub mod server;
pub mod session;
pub mod shot_loader;
pub mod shot_writer;
pub mod state_writer;
pub mod studio;
pub mod studio_faces;
pub mod studio_view;
pub mod thumb;
pub mod unsupported;
pub mod unwrap_scene;
pub mod update;
pub mod video_mode;
pub mod wallpaper;
pub mod web_install;
pub mod wifi;
