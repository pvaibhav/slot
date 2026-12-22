#[cfg(all(feature = "android", target_os = "android"))]
mod aaudio;
mod alsa;
#[cfg(feature = "host")]
mod host;
mod jack;
mod pacer;
mod ring;
mod sfx;
mod silence;
mod sink;
mod stub;
mod usb;
pub mod volume;

#[cfg(all(feature = "android", target_os = "android"))]
pub use aaudio::AAudioSink;
pub use alsa::AlsaSink;
#[cfg(feature = "host")]
pub use host::HostAudio;
pub use jack::{Jack, RouteWatch};
pub use pacer::Pacer;
pub use ring::{ring_capacity, Ring};
pub use sfx::Sfx;
pub use silence::Silence;
pub use sink::{AudioError, AudioSink};
pub use stub::StubSink;
pub use usb::devices;

pub const OUTPUT_HZ: u32 = 48_000;

pub fn opened_sink() -> Box<dyn AudioSink> {
    let mut sink = open_sink();
    if let Err(e) = sink.open(OUTPUT_HZ) {
        eprintln!("slot: audio: {e}");
    }
    sink
}

#[cfg(feature = "host")]
pub fn open_sink() -> Box<dyn AudioSink> {
    if std::env::var("SLOT_SILENT").as_deref() == Ok("1") {
        return Box::new(StubSink::draining());
    }
    Box::new(HostAudio::new())
}

#[cfg(all(feature = "android", target_os = "android"))]
pub fn open_sink() -> Box<dyn AudioSink> {
    Box::new(AAudioSink::new())
}

#[cfg(not(any(feature = "host", all(feature = "android", target_os = "android"))))]
pub fn open_sink() -> Box<dyn AudioSink> {
    Box::new(AlsaSink::new())
}
