use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::OnceLock;

use gtk4 as gtk;
use gtk4::glib::object::{Cast, ObjectExt, ObjectType};
use gtk4::prelude::WidgetExt;
use libmpv2_sys as sys;

type GetProcAddress = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type GetIntegerv = unsafe extern "C" fn(u32, *mut c_int);
type GetString = unsafe extern "C" fn(u32) -> *const u8;

const GL_FRAMEBUFFER_BINDING: u32 = 0x8CA6;
const GL_RENDERER: u32 = 0x1F01;

fn egl() -> Option<&'static (libloading::Library, GetProcAddress)> {
    static EGL: OnceLock<Option<(libloading::Library, GetProcAddress)>> = OnceLock::new();
    EGL.get_or_init(|| {
        let library = unsafe { libloading::Library::new("libEGL.so.1") }.ok()?;
        let lookup: GetProcAddress = unsafe { *library.get::<GetProcAddress>(b"eglGetProcAddress\0").ok()? };
        Some((library, lookup))
    })
    .as_ref()
}

fn lookup(name: &CStr) -> *mut c_void {
    egl().map_or(std::ptr::null_mut(), |(_, lookup)| unsafe { lookup(name.as_ptr()) })
}

unsafe extern "C" fn get_proc_address(_context: *mut c_void, name: *const c_char) -> *mut c_void {
    lookup(unsafe { CStr::from_ptr(name) })
}

pub fn renderer() -> Option<String> {
    let function = lookup(c"glGetString");
    if function.is_null() {
        return None;
    }
    let get: GetString = unsafe { std::mem::transmute(function) };
    let value = unsafe { get(GL_RENDERER) };
    (!value.is_null()).then(|| unsafe { CStr::from_ptr(value.cast()) }.to_string_lossy().into_owned())
}

fn current_framebuffer() -> c_int {
    let function = lookup(c"glGetIntegerv");
    if function.is_null() {
        return 0;
    }
    let get: GetIntegerv = unsafe { std::mem::transmute(function) };
    let mut framebuffer = 0;
    unsafe { get(GL_FRAMEBUFFER_BINDING, &mut framebuffer) };
    framebuffer
}

unsafe extern "C" {
    fn gdk_wayland_display_get_wl_display(display: *mut c_void) -> *mut c_void;
}

pub fn wayland_display(area: &gtk::GLArea) -> *mut c_void {
    let display = area.display();
    if display.type_().name() != "GdkWaylandDisplay" {
        return std::ptr::null_mut();
    }
    let display: gtk::gdk::Display = display.upcast();
    unsafe { gdk_wayland_display_get_wl_display(display.as_ptr().cast()) }
}

pub fn create_render_context(handle: *mut sys::mpv_handle, wayland: *mut c_void) -> *mut sys::mpv_render_context {
    let mut init = sys::mpv_opengl_init_params {
        get_proc_address: Some(get_proc_address),
        get_proc_address_ctx: std::ptr::null_mut(),
    };
    let api = sys::MPV_RENDER_API_TYPE_OPENGL.as_ptr();
    let mut params = vec![
        sys::mpv_render_param {
            type_: sys::mpv_render_param_type_MPV_RENDER_PARAM_API_TYPE,
            data: api as *mut c_void,
        },
        sys::mpv_render_param {
            type_: sys::mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,
            data: (&mut init as *mut sys::mpv_opengl_init_params).cast(),
        },
    ];
    if !wayland.is_null() {
        params.push(sys::mpv_render_param {
            type_: sys::mpv_render_param_type_MPV_RENDER_PARAM_WL_DISPLAY,
            data: wayland,
        });
    }
    params.push(sys::mpv_render_param {
        type_: sys::mpv_render_param_type_MPV_RENDER_PARAM_INVALID,
        data: std::ptr::null_mut(),
    });
    let mut context = std::ptr::null_mut();
    if unsafe { sys::mpv_render_context_create(&mut context, handle, params.as_mut_ptr()) } < 0 {
        return std::ptr::null_mut();
    }
    context
}

pub fn render(context: *mut sys::mpv_render_context, width: i32, height: i32) -> c_int {
    let mut target = sys::mpv_opengl_fbo {
        fbo: current_framebuffer(),
        w: width,
        h: height,
        internal_format: 0,
    };
    let mut flip: c_int = 1;
    let mut params = [
        sys::mpv_render_param {
            type_: sys::mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_FBO,
            data: (&mut target as *mut sys::mpv_opengl_fbo).cast(),
        },
        sys::mpv_render_param {
            type_: sys::mpv_render_param_type_MPV_RENDER_PARAM_FLIP_Y,
            data: (&mut flip as *mut c_int).cast(),
        },
        sys::mpv_render_param {
            type_: sys::mpv_render_param_type_MPV_RENDER_PARAM_INVALID,
            data: std::ptr::null_mut(),
        },
    ];
    unsafe { sys::mpv_render_context_render(context, params.as_mut_ptr()) }
}
