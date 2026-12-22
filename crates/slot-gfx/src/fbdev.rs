use std::ffi::{c_char, c_void, CString};

use libloading::Library;

use crate::surface::{GfxError, Surface};

const FALLBACK_PANEL: (u32, u32) = (720, 480);

const FB0: &str = "/sys/class/graphics/fb0";

pub(crate) const EGL_SUCCESS: i32 = 0x3000;
pub(crate) const EGL_NONE: i32 = 0x3038;
pub(crate) const EGL_ALPHA_SIZE: i32 = 0x3021;
pub(crate) const EGL_BLUE_SIZE: i32 = 0x3022;
pub(crate) const EGL_GREEN_SIZE: i32 = 0x3023;
pub(crate) const EGL_RED_SIZE: i32 = 0x3024;
pub(crate) const EGL_SURFACE_TYPE: i32 = 0x3033;
const EGL_HEIGHT: i32 = 0x3056;
const EGL_WIDTH: i32 = 0x3057;
pub(crate) const EGL_RENDERABLE_TYPE: i32 = 0x3040;
pub(crate) const EGL_CONTEXT_CLIENT_VERSION: i32 = 0x3098;
pub(crate) const EGL_OPENGL_ES_API: u32 = 0x30A0;
pub(crate) const EGL_WINDOW_BIT: i32 = 0x0004;
pub(crate) const EGL_OPENGL_ES2_BIT: i32 = 0x0004;

pub(crate) type Ptr = *mut c_void;
type GetDisplay = unsafe extern "C" fn(Ptr) -> Ptr;
type Initialize = unsafe extern "C" fn(Ptr, *mut i32, *mut i32) -> u32;
type BindApi = unsafe extern "C" fn(u32) -> u32;
type ChooseConfig = unsafe extern "C" fn(Ptr, *const i32, *mut Ptr, i32, *mut i32) -> u32;
type GetConfigAttrib = unsafe extern "C" fn(Ptr, Ptr, i32, *mut i32) -> u32;
type CreateWindowSurface = unsafe extern "C" fn(Ptr, Ptr, Ptr, *const i32) -> Ptr;
type CreateContext = unsafe extern "C" fn(Ptr, Ptr, Ptr, *const i32) -> Ptr;
type MakeCurrent = unsafe extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> u32;
type QuerySurface = unsafe extern "C" fn(Ptr, Ptr, i32, *mut i32) -> u32;
type SwapBuffers = unsafe extern "C" fn(Ptr, Ptr) -> u32;
type SwapInterval = unsafe extern "C" fn(Ptr, i32) -> u32;
type GetProcAddress = unsafe extern "C" fn(*const c_char) -> *const c_void;
type GetError = unsafe extern "C" fn() -> i32;
type Terminate = unsafe extern "C" fn(Ptr) -> u32;
type DestroySurface = unsafe extern "C" fn(Ptr, Ptr) -> u32;

pub(crate) struct Egl {
    pub(crate) get_display: GetDisplay,
    pub(crate) initialize: Initialize,
    pub(crate) bind_api: BindApi,
    pub(crate) choose_config: ChooseConfig,
    pub(crate) get_config_attrib: GetConfigAttrib,
    pub(crate) create_window_surface: CreateWindowSurface,
    pub(crate) create_context: CreateContext,
    pub(crate) make_current: MakeCurrent,
    pub(crate) query_surface: QuerySurface,
    pub(crate) swap_buffers: SwapBuffers,
    pub(crate) swap_interval: SwapInterval,
    pub(crate) get_proc_address: GetProcAddress,
    pub(crate) get_error: GetError,
    pub(crate) terminate: Terminate,
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub(crate) destroy_surface: DestroySurface,
    pub(crate) lib: Library,
}

#[repr(C)]
struct FbdevWindow {
    width: u16,
    height: u16,
}

pub struct FbdevSurface {
    egl: Egl,
    gles: Library,
    display: Ptr,
    surface: Ptr,
    context: Ptr,
    size: (u32, u32),
    _window: Box<FbdevWindow>,
}

#[cfg(unix)]
const FBIOGET_VSCREENINFO: std::ffi::c_ulong = 0x4600;

#[cfg(unix)]
extern "C" {
    fn ioctl(fd: i32, request: std::ffi::c_ulong, ...) -> i32;
}

fn visible_size() -> Option<(u32, u32)> {
    #[cfg(not(unix))]
    {
        None
    }
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd;
        let fb = std::fs::File::open("/dev/fb0").ok()?;
        let mut info = [0u32; 40];
        let rc = unsafe { ioctl(fb.as_raw_fd(), FBIOGET_VSCREENINFO, info.as_mut_ptr()) };
        (rc == 0 && info[0] > 0 && info[1] > 0).then_some((info[0], info[1]))
    }
}

pub fn panel_mode(text: &str) -> Option<(u32, u32)> {
    let body = text.lines().next()?.rsplit(':').next()?;
    let (w, rest) = body.split_once('x')?;
    let h: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let (w, h) = (w.trim().parse().ok()?, h.parse().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

pub fn panel_size(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.trim().split_once(',')?;
    let (w, h) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

pub fn egl_error(what: &str, code: i32) -> GfxError {
    match code {
        EGL_SUCCESS => GfxError::Context(format!("{what}: refused, egl flagged nothing")),
        _ => GfxError::Context(format!("{what}: egl error 0x{code:x}")),
    }
}

pub(crate) fn open(name: &str) -> Result<Library, GfxError> {
    unsafe { Library::new(name) }.map_err(|e| GfxError::Context(format!("{name}: {e}")))
}

pub(crate) unsafe fn sym<T: Copy>(lib: &Library, name: &str) -> Result<T, GfxError> {
    lib.get::<T>(name.as_bytes())
        .map(|s| *s)
        .map_err(|e| GfxError::Context(format!("{name}: {e}")))
}

impl Egl {
    pub(crate) fn load() -> Result<Self, GfxError> {
        let lib = open("libEGL.so.1").or_else(|_| open("libEGL.so"))?;
        unsafe {
            Ok(Egl {
                get_display: sym(&lib, "eglGetDisplay")?,
                initialize: sym(&lib, "eglInitialize")?,
                bind_api: sym(&lib, "eglBindAPI")?,
                choose_config: sym(&lib, "eglChooseConfig")?,
                get_config_attrib: sym(&lib, "eglGetConfigAttrib")?,
                create_window_surface: sym(&lib, "eglCreateWindowSurface")?,
                create_context: sym(&lib, "eglCreateContext")?,
                make_current: sym(&lib, "eglMakeCurrent")?,
                query_surface: sym(&lib, "eglQuerySurface")?,
                swap_buffers: sym(&lib, "eglSwapBuffers")?,
                swap_interval: sym(&lib, "eglSwapInterval")?,
                get_proc_address: sym(&lib, "eglGetProcAddress")?,
                get_error: sym(&lib, "eglGetError")?,
                terminate: sym(&lib, "eglTerminate")?,
                destroy_surface: sym(&lib, "eglDestroySurface")?,
                lib,
            })
        }
    }

    pub(crate) fn fail(&self, what: &str) -> GfxError {
        egl_error(what, unsafe { (self.get_error)() })
    }
}

impl FbdevSurface {
    pub fn new() -> Result<Self, GfxError> {
        let attr = |name: &str| std::fs::read_to_string(format!("{FB0}/{name}")).ok();
        let hint = attr("mode")
            .as_deref()
            .and_then(panel_mode)
            .or_else(|| attr("modes").as_deref().and_then(panel_mode))
            .or_else(visible_size)
            .or_else(|| attr("virtual_size").as_deref().and_then(panel_size))
            .unwrap_or(FALLBACK_PANEL);
        eprintln!("slot: fb0 hint {}x{}", hint.0, hint.1);
        FbdevSurface::open(hint)
    }

    fn open(hint: (u32, u32)) -> Result<Self, GfxError> {
        let egl = Egl::load()?;
        let gles = open_gles()?;
        unsafe {
            let (display, config) = egl_config(&egl)?;
            let mut window = Box::new(FbdevWindow {
                width: hint.0 as u16,
                height: hint.1 as u16,
            });
            let native = &mut *window as *mut FbdevWindow as Ptr;
            let mut surface =
                (egl.create_window_surface)(display, config, native, std::ptr::null());
            if surface.is_null() {
                surface = (egl.create_window_surface)(
                    display,
                    config,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                );
            }
            if surface.is_null() {
                return Err(egl.fail("eglCreateWindowSurface"));
            }
            let context = egl_context(&egl, display, config)?;
            if (egl.make_current)(display, surface, surface, context) == 0 {
                return Err(egl.fail("eglMakeCurrent"));
            }
            (egl.swap_interval)(display, 1);
            let size = query_size(&egl, display, surface).unwrap_or(hint);
            Ok(FbdevSurface {
                egl,
                gles,
                display,
                surface,
                context,
                size,
                _window: window,
            })
        }
    }
}

pub(crate) const CONFIG_ATTRS: [i32; 13] = [
    EGL_SURFACE_TYPE,
    EGL_WINDOW_BIT,
    EGL_RED_SIZE,
    8,
    EGL_GREEN_SIZE,
    8,
    EGL_BLUE_SIZE,
    8,
    EGL_ALPHA_SIZE,
    0,
    EGL_RENDERABLE_TYPE,
    EGL_OPENGL_ES2_BIT,
    EGL_NONE,
];

pub(crate) fn open_gles() -> Result<Library, GfxError> {
    open("libGLESv2.so.2").or_else(|_| open("libGLESv2.so"))
}

pub(crate) unsafe fn egl_init(egl: &Egl, display: Ptr) -> Result<(), GfxError> {
    if (egl.initialize)(display, std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
        return Err(egl.fail("eglInitialize"));
    }
    if (egl.bind_api)(EGL_OPENGL_ES_API) == 0 {
        return Err(egl.fail("eglBindAPI"));
    }
    Ok(())
}

pub(crate) unsafe fn egl_config(egl: &Egl) -> Result<(Ptr, Ptr), GfxError> {
    let display = (egl.get_display)(std::ptr::null_mut());
    if display.is_null() {
        return Err(egl.fail("eglGetDisplay"));
    }
    egl_init(egl, display)?;
    let mut config: Ptr = std::ptr::null_mut();
    let mut found = 0;
    if (egl.choose_config)(display, CONFIG_ATTRS.as_ptr(), &mut config, 1, &mut found) == 0 {
        return Err(egl.fail("eglChooseConfig"));
    }
    if found == 0 {
        return Err(GfxError::Context(
            "eglChooseConfig: no es2 window config with 8/8/8 colour".into(),
        ));
    }
    Ok((display, config))
}

pub(crate) unsafe fn egl_context(egl: &Egl, display: Ptr, config: Ptr) -> Result<Ptr, GfxError> {
    let context_attrs = [EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE];
    let context = (egl.create_context)(
        display,
        config,
        std::ptr::null_mut(),
        context_attrs.as_ptr(),
    );
    if context.is_null() {
        return Err(egl.fail("eglCreateContext"));
    }
    Ok(context)
}

pub(crate) fn query_size(egl: &Egl, display: Ptr, surface: Ptr) -> Option<(u32, u32)> {
    let (mut w, mut h) = (0, 0);
    unsafe {
        if (egl.query_surface)(display, surface, EGL_WIDTH, &mut w) == 0
            || (egl.query_surface)(display, surface, EGL_HEIGHT, &mut h) == 0
        {
            return None;
        }
    }
    (w > 0 && h > 0).then_some((w as u32, h as u32))
}

impl Surface for FbdevSurface {
    fn make_current(&mut self) -> Result<(), GfxError> {
        let ok = unsafe {
            (self.egl.make_current)(self.display, self.surface, self.surface, self.context)
        };
        match ok {
            0 => Err(self.egl.fail("eglMakeCurrent")),
            _ => Ok(()),
        }
    }

    fn window_size(&self) -> (u32, u32) {
        self.size
    }

    fn swap(&mut self) -> Result<(), GfxError> {
        match unsafe { (self.egl.swap_buffers)(self.display, self.surface) } {
            0 => Err(self.egl.fail("eglSwapBuffers")),
            _ => Ok(()),
        }
    }

    fn proc_address(&self, name: &str) -> *const c_void {
        gl_proc(&self.egl, &self.gles, name)
    }
}

pub(crate) fn gl_proc(egl: &Egl, gles: &Library, name: &str) -> *const c_void {
    let Ok(c) = CString::new(name) else {
        return std::ptr::null();
    };
    let exported = unsafe { gles.get::<unsafe extern "C" fn()>(name.as_bytes()) };
    match exported {
        Ok(f) => *f as *const c_void,
        Err(_) => unsafe { (egl.get_proc_address)(c.as_ptr()) },
    }
}

impl Drop for FbdevSurface {
    fn drop(&mut self) {
        unsafe {
            (self.egl.make_current)(
                self.display,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            (self.egl.terminate)(self.display);
        }
    }
}
