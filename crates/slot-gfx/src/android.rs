use std::ffi::c_void;
use std::ptr::NonNull;

use libloading::Library;

use crate::fbdev::{egl_config, egl_context, gl_proc, open, query_size, Egl, Ptr};
use crate::surface::{GfxError, Surface};

pub struct AndroidSurface {
    egl: Egl,
    gles: Library,
    display: Ptr,
    config: Ptr,
    context: Ptr,
    surface: Ptr,
    size: (u32, u32),
}

impl AndroidSurface {
    pub fn new(window: NonNull<c_void>) -> Result<Self, GfxError> {
        let egl = Egl::load()?;
        let gles = open("libGLESv2.so")?;
        let (display, config, context) = unsafe {
            let (display, config) = egl_config(&egl)?;
            let context = egl_context(&egl, display, config)?;
            (display, config, context)
        };
        let mut surface = AndroidSurface {
            egl,
            gles,
            display,
            config,
            context,
            surface: std::ptr::null_mut(),
            size: (0, 0),
        };
        surface.attach(window)?;
        Ok(surface)
    }

    pub fn attach(&mut self, window: NonNull<c_void>) -> Result<(), GfxError> {
        self.detach();
        unsafe {
            let surface = (self.egl.create_window_surface)(
                self.display,
                self.config,
                window.as_ptr(),
                std::ptr::null(),
            );
            if surface.is_null() {
                return Err(self.egl.fail("eglCreateWindowSurface"));
            }
            self.surface = surface;
            self.make_current()?;
            (self.egl.swap_interval)(self.display, 1);
            self.size = query_size(&self.egl, self.display, surface).unwrap_or(self.size);
        }
        Ok(())
    }

    pub fn detach(&mut self) {
        if self.surface.is_null() {
            return;
        }
        unsafe {
            (self.egl.make_current)(
                self.display,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                self.context,
            );
            (self.egl.destroy_surface)(self.display, self.surface);
        }
        self.surface = std::ptr::null_mut();
    }

    pub fn attached(&self) -> bool {
        !self.surface.is_null()
    }
}

impl Surface for AndroidSurface {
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

impl Drop for AndroidSurface {
    fn drop(&mut self) {
        self.detach();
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
