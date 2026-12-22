use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use libloading::Library;

use super::ring::Ring;
use super::sink::{AudioError, AudioSink};

const AAUDIO_OK: i32 = 0;
const AAUDIO_FORMAT_PCM_I16: i32 = 1;
const AAUDIO_PERFORMANCE_MODE_LOW_LATENCY: i32 = 12;
const AAUDIO_CALLBACK_RESULT_CONTINUE: i32 = 0;
const CHANNELS: i32 = 2;
const AAUDIO_ERROR_DISCONNECTED: i32 = -899;

type Ptr = *mut c_void;
type DataCallback = unsafe extern "C" fn(Ptr, Ptr, Ptr, i32) -> i32;
type ErrorCallback = unsafe extern "C" fn(Ptr, Ptr, i32);

struct AAudio {
    create_builder: unsafe extern "C" fn(*mut Ptr) -> i32,
    set_sample_rate: unsafe extern "C" fn(Ptr, i32),
    set_channel_count: unsafe extern "C" fn(Ptr, i32),
    set_format: unsafe extern "C" fn(Ptr, i32),
    set_performance_mode: unsafe extern "C" fn(Ptr, i32),
    set_data_callback: unsafe extern "C" fn(Ptr, DataCallback, Ptr),
    set_error_callback: unsafe extern "C" fn(Ptr, ErrorCallback, Ptr),
    open_stream: unsafe extern "C" fn(Ptr, *mut Ptr) -> i32,
    delete_builder: unsafe extern "C" fn(Ptr) -> i32,
    request_start: unsafe extern "C" fn(Ptr) -> i32,
    request_stop: unsafe extern "C" fn(Ptr) -> i32,
    close: unsafe extern "C" fn(Ptr) -> i32,
    sample_rate: unsafe extern "C" fn(Ptr) -> i32,
    _lib: Library,
}

impl AAudio {
    fn load() -> Result<Self, AudioError> {
        let lib = unsafe { Library::new("libaaudio.so") }
            .map_err(|e| AudioError::Device(format!("libaaudio: {e}")))?;
        macro_rules! get {
            ($name:literal) => {
                *lib.get(concat!($name, "\0").as_bytes())
                    .map_err(|e| AudioError::Device(format!("{}: {e}", $name)))?
            };
        }
        unsafe {
            Ok(AAudio {
                create_builder: get!("AAudio_createStreamBuilder"),
                set_sample_rate: get!("AAudioStreamBuilder_setSampleRate"),
                set_channel_count: get!("AAudioStreamBuilder_setChannelCount"),
                set_format: get!("AAudioStreamBuilder_setFormat"),
                set_performance_mode: get!("AAudioStreamBuilder_setPerformanceMode"),
                set_data_callback: get!("AAudioStreamBuilder_setDataCallback"),
                set_error_callback: get!("AAudioStreamBuilder_setErrorCallback"),
                open_stream: get!("AAudioStreamBuilder_openStream"),
                delete_builder: get!("AAudioStreamBuilder_delete"),
                request_start: get!("AAudioStream_requestStart"),
                request_stop: get!("AAudioStream_requestStop"),
                close: get!("AAudioStream_close"),
                sample_rate: get!("AAudioStream_getSampleRate"),
                _lib: lib,
            })
        }
    }
}

struct Stream {
    handle: Ptr,
    user: *const Shared,
}

unsafe impl Send for Stream {}

struct Shared {
    api: AAudio,
    ring: Arc<Ring>,
    stream: Mutex<Option<Stream>>,
    rate: AtomicU32,
    wanted: AtomicBool,
}

impl Shared {
    fn start(self: &Arc<Self>) -> Result<(), AudioError> {
        let api = &self.api;
        let mut slot = self.stream.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            let mut builder: Ptr = std::ptr::null_mut();
            check(
                (api.create_builder)(&mut builder),
                "AAudio_createStreamBuilder",
            )?;
            (api.set_sample_rate)(builder, self.rate.load(Ordering::Relaxed) as i32);
            (api.set_channel_count)(builder, CHANNELS);
            (api.set_format)(builder, AAUDIO_FORMAT_PCM_I16);
            (api.set_performance_mode)(builder, AAUDIO_PERFORMANCE_MODE_LOW_LATENCY);
            let user = Arc::into_raw(self.clone());
            (api.set_data_callback)(builder, fill, user as Ptr);
            (api.set_error_callback)(builder, disconnected, user as Ptr);
            let mut handle: Ptr = std::ptr::null_mut();
            let opened = check((api.open_stream)(builder, &mut handle), "openStream");
            (api.delete_builder)(builder);
            if let Err(e) = opened {
                drop(Arc::from_raw(user));
                return Err(e);
            }
            self.ring.reopen((api.sample_rate)(handle) as u32);
            *slot = Some(Stream { handle, user });
            check((api.request_start)(handle), "requestStart")
        }
    }

    fn stop(&self) {
        let taken = self.stream.lock().unwrap_or_else(|e| e.into_inner()).take();
        let Some(stream) = taken else {
            return;
        };
        unsafe {
            (self.api.request_stop)(stream.handle);
            (self.api.close)(stream.handle);
            drop(Arc::from_raw(stream.user));
        }
    }
}

pub struct AAudioSink {
    ring: Arc<Ring>,
    shared: Option<Arc<Shared>>,
}

impl AAudioSink {
    pub fn new() -> Self {
        AAudioSink {
            ring: Arc::new(Ring::new(0)),
            shared: None,
        }
    }
}

impl Default for AAudioSink {
    fn default() -> Self {
        AAudioSink::new()
    }
}

impl Drop for AAudioSink {
    fn drop(&mut self) {
        self.close();
    }
}

unsafe extern "C" fn fill(_stream: Ptr, user: Ptr, data: Ptr, frames: i32) -> i32 {
    let shared = &*(user as *const Shared);
    let out = std::slice::from_raw_parts_mut(data as *mut i16, frames as usize * CHANNELS as usize);
    shared.ring.fill(out);
    AAUDIO_CALLBACK_RESULT_CONTINUE
}

unsafe extern "C" fn disconnected(_stream: Ptr, user: Ptr, error: i32) {
    if error != AAUDIO_ERROR_DISCONNECTED {
        return;
    }
    Arc::increment_strong_count(user as *const Shared);
    let shared = Arc::from_raw(user as *const Shared);
    let _ = std::thread::Builder::new()
        .name("slot-audio-reopen".into())
        .spawn(move || {
            if !shared.wanted.load(Ordering::Relaxed) {
                return;
            }
            shared.stop();
            match shared.start() {
                Ok(()) => eprintln!("slot: audio: reopened after the output changed"),
                Err(e) => eprintln!("slot: audio: reopen: {e}"),
            }
        });
}

fn check(code: i32, what: &str) -> Result<(), AudioError> {
    match code {
        AAUDIO_OK => Ok(()),
        _ => Err(AudioError::Device(format!("{what}: {code}"))),
    }
}

impl AudioSink for AAudioSink {
    fn open(&mut self, sample_rate: u32) -> Result<(), AudioError> {
        if self.shared.is_none() {
            self.shared = Some(Arc::new(Shared {
                api: AAudio::load()?,
                ring: self.ring.clone(),
                stream: Mutex::new(None),
                rate: AtomicU32::new(sample_rate),
                wanted: AtomicBool::new(false),
            }));
        }
        let Some(shared) = &self.shared else {
            return Err(AudioError::NoDevice);
        };
        shared.stop();
        shared.rate.store(sample_rate, Ordering::Relaxed);
        shared.wanted.store(true, Ordering::Relaxed);
        shared.start()
    }

    fn ring(&self) -> Arc<Ring> {
        self.ring.clone()
    }

    fn close(&mut self) {
        if let Some(shared) = &self.shared {
            shared.wanted.store(false, Ordering::Relaxed);
            shared.stop();
        }
    }
}
