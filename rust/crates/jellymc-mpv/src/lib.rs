use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::playback::{PlayMethod, PlaybackPlan};
use jellymc_core::profiles::PlayerKind;
use jellymc_core::session::{PlayerEngine, PlayerEvent};
use libmpv2_sys as sys;

mod gl;
mod tracks;

pub use tracks::{audio_id, embedded_subtitle_id, subtitle_id};

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub log_level: String,
    pub user_agent: String,
    pub config_dir: String,
    pub screenshot_dir: String,
    pub ipc_socket: Option<String>,
}

#[derive(Default)]
struct State {
    plan: Option<PlaybackPlan>,
    duration: Option<f64>,
    ended: bool,
    pending_subtitle: Option<i64>,
    pending_load: Option<Vec<String>>,
    has_render: bool,
    last_reported: Option<Instant>,
    volume: f64,
    rate: f64,
    audio_delay: f64,
    subtitle_delay: f64,
    muted: bool,
    subtitles_raised: bool,
}

struct Handle(*mut sys::mpv_handle);

unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}

pub struct Mpv {
    handle: Mutex<Option<Handle>>,
    state: Mutex<State>,
}

impl Mpv {
    pub fn new(options: &Options) -> Result<Arc<Self>, String> {
        set_numeric_locale();
        let handle = unsafe { sys::mpv_create() };
        if handle.is_null() {
            return Err("mpv could not start".into());
        }
        let mut settings = vec![
            ("vo", "libmpv".to_string()),
            ("hwdec", "auto-safe".into()),
            ("keep-open", "yes".into()),
            ("idle", "yes".into()),
            ("input-default-bindings", "no".into()),
            ("input-vo-keyboard", "no".into()),
            ("osc", "no".into()),
            ("terminal", "no".into()),
            ("msg-level", format!("all={}", options.log_level)),
            ("cache", "yes".into()),
            ("demuxer-max-bytes", "150MiB".into()),
            ("demuxer-readahead-secs", "30".into()),
            ("sub-auto", "no".into()),
            ("ytdl", "no".into()),
            ("hr-seek", "yes".into()),
            ("user-agent", options.user_agent.clone()),
            ("audio-client-name", "jellymc".into()),
            ("screenshot-directory", options.screenshot_dir.clone()),
            ("config-dir", options.config_dir.clone()),
            ("config", "yes".into()),
        ];
        if let Some(socket) = &options.ipc_socket {
            settings.push(("input-ipc-server", socket.clone()));
        }
        for (name, value) in settings {
            let (name, value) = (cstring(name), cstring(&value));
            unsafe { sys::mpv_set_option_string(handle, name.as_ptr(), value.as_ptr()) };
        }
        if unsafe { sys::mpv_initialize(handle) } < 0 {
            unsafe { sys::mpv_terminate_destroy(handle) };
            return Err("mpv could not start".into());
        }
        let level = cstring(&options.log_level);
        unsafe { sys::mpv_request_log_messages(handle, level.as_ptr()) };
        for (name, format) in [
            ("time-pos", sys::mpv_format_MPV_FORMAT_DOUBLE),
            ("duration", sys::mpv_format_MPV_FORMAT_DOUBLE),
            ("pause", sys::mpv_format_MPV_FORMAT_FLAG),
            ("paused-for-cache", sys::mpv_format_MPV_FORMAT_FLAG),
            ("eof-reached", sys::mpv_format_MPV_FORMAT_FLAG),
            ("seeking", sys::mpv_format_MPV_FORMAT_FLAG),
        ] {
            let name = cstring(name);
            unsafe { sys::mpv_observe_property(handle, 0, name.as_ptr(), format) };
        }
        Ok(Arc::new(Self {
            handle: Mutex::new(Some(Handle(handle))),
            state: Mutex::new(State {
                volume: 100.0,
                rate: 1.0,
                ..Default::default()
            }),
        }))
    }

    fn raw(&self) -> Option<*mut sys::mpv_handle> {
        self.handle.lock().unwrap().as_ref().map(|handle| handle.0)
    }

    fn set_property(&self, name: &str, value: &str) {
        let Some(handle) = self.raw() else {
            return;
        };
        let (name, value) = (cstring(name), cstring(value));
        let mut pointer = value.as_ptr();
        unsafe {
            sys::mpv_set_property_async(
                handle,
                0,
                name.as_ptr(),
                sys::mpv_format_MPV_FORMAT_STRING,
                (&mut pointer as *mut *const c_char).cast(),
            )
        };
    }

    fn command(&self, arguments: &[String]) {
        let Some(handle) = self.raw() else {
            return;
        };
        let strings: Vec<CString> = arguments.iter().map(|argument| cstring(argument)).collect();
        let mut pointers: Vec<*const c_char> = strings.iter().map(|string| string.as_ptr()).collect();
        pointers.push(std::ptr::null());
        unsafe { sys::mpv_command_async(handle, 0, pointers.as_mut_ptr()) };
    }

    pub fn volume(&self) -> f64 {
        self.state.lock().unwrap().volume
    }

    pub fn rate(&self) -> f64 {
        self.state.lock().unwrap().rate
    }

    pub fn audio_delay(&self) -> f64 {
        self.state.lock().unwrap().audio_delay
    }

    pub fn subtitle_delay(&self) -> f64 {
        self.state.lock().unwrap().subtitle_delay
    }

    pub fn is_muted(&self) -> bool {
        self.state.lock().unwrap().muted
    }

    pub fn set_volume(&self, volume: f64) {
        let volume = volume.clamp(0.0, 130.0);
        self.state.lock().unwrap().volume = volume;
        self.set_property("volume", &volume.to_string());
    }

    pub fn toggle_mute(&self) {
        let muted = {
            let mut state = self.state.lock().unwrap();
            state.muted = !state.muted;
            state.muted
        };
        self.set_property("mute", if muted { "yes" } else { "no" });
    }

    pub fn set_audio_delay(&self, seconds: f64) {
        self.state.lock().unwrap().audio_delay = seconds;
        self.set_property("audio-delay", &seconds.to_string());
    }

    pub fn set_subtitle_delay(&self, seconds: f64) {
        self.state.lock().unwrap().subtitle_delay = seconds;
        self.set_property("sub-delay", &seconds.to_string());
    }

    pub fn set_subtitle_scale(&self, scale: f64) {
        self.set_property("sub-scale", &scale.to_string());
    }

    pub fn raise_subtitles(&self, raised: bool) {
        {
            let mut state = self.state.lock().unwrap();
            if state.subtitles_raised == raised {
                return;
            }
            state.subtitles_raised = raised;
        }
        self.set_property("sub-pos", if raised { "80" } else { "100" });
    }

    pub fn cycle_subtitles(&self) {
        self.command(&["cycle".into(), "sub".into()]);
    }

    pub fn screenshot(&self) {
        self.command(&["screenshot".into(), "subtitles".into()]);
    }

    pub fn shutdown(&self) {
        let Some(handle) = self.handle.lock().unwrap().take() else {
            return;
        };
        unsafe {
            sys::mpv_set_wakeup_callback(handle.0, None, std::ptr::null_mut());
            sys::mpv_terminate_destroy(handle.0);
        }
    }

    fn begin_render(&self) -> Option<Vec<String>> {
        let mut state = self.state.lock().unwrap();
        state.has_render = true;
        state.pending_load.take()
    }

    fn end_render(&self) {
        self.state.lock().unwrap().has_render = false;
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl PlayerEngine for Mpv {
    fn kind(&self) -> PlayerKind {
        PlayerKind::Mpv
    }

    fn load(&self, plan: &PlaybackPlan) {
        let start = if plan.start_seconds > 1.0 {
            format!("{:.3}", plan.start_seconds)
        } else {
            "none".into()
        };
        self.set_property("start", &start);
        self.set_property("pause", "no");
        let audio = plan
            .audio_index
            .filter(|_| plan.method == PlayMethod::DirectPlay)
            .and_then(|index| audio_id(index, plan));
        self.set_property("aid", &audio.map_or_else(|| "auto".into(), |id| id.to_string()));
        let mut pending_subtitle = plan.subtitle_index;
        let embedded = plan.subtitle_index.filter(|index| {
            !plan
                .external_subtitles
                .iter()
                .any(|external| external.stream_index == *index)
        });
        match embedded.and_then(|index| embedded_subtitle_id(index, plan)) {
            Some(id) => {
                self.set_property("sid", &id.to_string());
                pending_subtitle = None;
            }
            None => self.set_property("sid", "no"),
        }
        let headers = plan
            .http_headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect::<Vec<_>>()
            .join(",");
        self.set_property("http-header-fields", &headers);
        let loadfile = vec!["loadfile".to_string(), plan.url.to_string(), "replace".into()];
        let send_now = {
            let mut state = self.state.lock().unwrap();
            state.plan = Some(plan.clone());
            state.ended = false;
            state.duration = None;
            state.pending_subtitle = pending_subtitle;
            if !state.has_render {
                state.pending_load = Some(loadfile.clone());
            }
            state.has_render
        };
        if send_now {
            self.command(&loadfile);
        }
    }

    fn play(&self) {
        self.set_property("pause", "no");
    }

    fn pause(&self) {
        self.set_property("pause", "yes");
    }

    fn seek(&self, seconds: f64) {
        self.state.lock().unwrap().ended = false;
        self.command(&["seek".into(), format!("{seconds:.3}"), "absolute".into()]);
    }

    fn set_rate(&self, rate: f64) {
        self.state.lock().unwrap().rate = rate;
        self.set_property("speed", &rate.to_string());
    }

    fn select_audio(&self, stream_index: i64, plan: &PlaybackPlan) -> bool {
        if plan.method != PlayMethod::DirectPlay {
            return false;
        }
        let Some(id) = audio_id(stream_index, plan) else {
            return false;
        };
        self.set_property("aid", &id.to_string());
        true
    }

    fn select_subtitle(&self, stream_index: Option<i64>, plan: &PlaybackPlan) -> bool {
        let Some(stream_index) = stream_index else {
            self.set_property("sid", "no");
            return true;
        };
        let Some(id) = subtitle_id(stream_index, plan) else {
            return false;
        };
        self.set_property("sid", &id.to_string());
        true
    }

    fn stop(&self) {
        {
            let mut state = self.state.lock().unwrap();
            state.pending_load = None;
            state.plan = None;
        }
        self.command(&["stop".into()]);
    }
}

type EventSink = Box<dyn Fn(PlayerEvent)>;
type LogSink = Box<dyn Fn(String)>;
type DiagnosticSink = Box<dyn Fn(String)>;

struct Signals {
    wakeup: *mut async_channel::Sender<()>,
    update: *mut async_channel::Sender<()>,
}

pub struct MpvView {
    pub area: gtk::GLArea,
    pub mpv: Arc<Mpv>,
    render: Cell<*mut sys::mpv_render_context>,
    signals: Cell<Option<Signals>>,
    draws: Cell<u64>,
    verbose: bool,
    on_event: RefCell<Option<EventSink>>,
    on_log: RefCell<Option<LogSink>>,
    on_diagnostic: RefCell<Option<DiagnosticSink>>,
}

extern "C" fn wake(data: *mut c_void) {
    let sender = unsafe { &*(data as *const async_channel::Sender<()>) };
    let _ = sender.try_send(());
}

impl MpvView {
    pub fn new(mpv: Arc<Mpv>, verbose: bool) -> Rc<Self> {
        let area = gtk::GLArea::new();
        area.set_hexpand(true);
        area.set_vexpand(true);
        area.set_auto_render(false);
        let view = Rc::new(Self {
            area,
            mpv,
            render: Cell::new(std::ptr::null_mut()),
            signals: Cell::new(None),
            draws: Cell::new(0),
            verbose,
            on_event: RefCell::default(),
            on_log: RefCell::default(),
            on_diagnostic: RefCell::default(),
        });
        view.connect();
        view
    }

    pub fn on_event(&self, sink: impl Fn(PlayerEvent) + 'static) {
        *self.on_event.borrow_mut() = Some(Box::new(sink));
    }

    pub fn on_log(&self, sink: impl Fn(String) + 'static) {
        *self.on_log.borrow_mut() = Some(Box::new(sink));
    }

    pub fn on_diagnostic(&self, sink: impl Fn(String) + 'static) {
        *self.on_diagnostic.borrow_mut() = Some(Box::new(sink));
    }

    fn emit(&self, event: PlayerEvent) {
        if let Some(sink) = self.on_event.borrow().as_ref() {
            sink(event);
        }
    }

    fn diagnostic(&self, message: String) {
        if let Some(sink) = self.on_diagnostic.borrow().as_ref() {
            sink(message);
        }
    }

    fn connect(self: &Rc<Self>) {
        let (wakeup_sender, wakeup) = async_channel::bounded::<()>(1);
        let (update_sender, update) = async_channel::bounded::<()>(1);
        let signals = Signals {
            wakeup: Box::into_raw(Box::new(wakeup_sender)),
            update: Box::into_raw(Box::new(update_sender)),
        };
        if let Some(handle) = self.mpv.raw() {
            unsafe { sys::mpv_set_wakeup_callback(handle, Some(wake), signals.wakeup.cast()) };
        }
        self.signals.set(Some(signals));
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            while wakeup.recv().await.is_ok() {
                let Some(view) = weak.upgrade() else {
                    return;
                };
                view.drain_events();
            }
        });
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            while update.recv().await.is_ok() {
                let Some(view) = weak.upgrade() else {
                    return;
                };
                view.area.queue_render();
            }
        });
        let weak = Rc::downgrade(self);
        self.area.connect_realize(move |_| {
            if let Some(view) = weak.upgrade() {
                view.realize();
            }
        });
        let weak = Rc::downgrade(self);
        self.area.connect_unrealize(move |_| {
            if let Some(view) = weak.upgrade() {
                view.unrealize();
            }
        });
        let weak = Rc::downgrade(self);
        self.area.connect_render(move |_, _| match weak.upgrade() {
            Some(view) if view.draw() => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
    }

    fn realize(&self) {
        self.area.make_current();
        if let Some(error) = self.area.error() {
            self.emit(PlayerEvent::Failed(format!("OpenGL: {}", error.message())));
            return;
        }
        let Some(handle) = self.mpv.raw() else {
            return;
        };
        if !self.render.get().is_null() {
            return;
        }
        let renderer = gl::renderer().unwrap_or_default();
        if ["llvmpipe", "softpipe", "swrast", "SVGA3D"]
            .iter()
            .any(|name| renderer.contains(name))
        {
            self.mpv.set_property("fbo-format", "rgba8");
            self.mpv.command(&["apply-profile".into(), "fast".into()]);
            self.diagnostic(format!(
                "software renderer ({renderer}): 8-bit framebuffers, fast profile"
            ));
        }
        let render = gl::create_render_context(handle, gl::wayland_display(&self.area));
        let api = if self.area.api() == gtk::gdk::GLAPI::GLES {
            "GLES"
        } else {
            "GL"
        };
        self.diagnostic(format!(
            "render context {} on {api}",
            if render.is_null() { "failed" } else { "created" }
        ));
        if render.is_null() {
            self.emit(PlayerEvent::Failed("mpv could not draw into this window".into()));
            return;
        }
        self.render.set(render);
        if let Some(signals) = self.signals_ref() {
            unsafe { sys::mpv_render_context_set_update_callback(render, Some(wake), signals.update.cast()) };
        }
        if let Some(pending) = self.mpv.begin_render() {
            self.mpv.command(&pending);
        }
    }

    fn signals_ref(&self) -> Option<Signals> {
        let signals = self.signals.take();
        let copy = signals.as_ref().map(|signals| Signals {
            wakeup: signals.wakeup,
            update: signals.update,
        });
        self.signals.set(signals);
        copy
    }

    fn unrealize(&self) {
        let render = self.render.replace(std::ptr::null_mut());
        if render.is_null() {
            return;
        }
        self.area.make_current();
        unsafe {
            sys::mpv_render_context_set_update_callback(render, None, std::ptr::null_mut());
            sys::mpv_render_context_free(render);
        }
        self.mpv.end_render();
    }

    fn draw(&self) -> bool {
        let render = self.render.get();
        if render.is_null() {
            return false;
        }
        let scale = self.area.scale_factor();
        let (width, height) = (self.area.width() * scale, self.area.height() * scale);
        let result = gl::render(render, width, height);
        let draws = self.draws.get() + 1;
        self.draws.set(draws);
        if draws == 1 || result < 0 || (self.verbose && draws.is_multiple_of(120)) {
            let outcome = if result < 0 { error_string(result) } else { "ok".into() };
            self.diagnostic(format!("frame {draws} at {width}x{height}: {outcome}"));
        }
        true
    }

    fn drain_events(&self) {
        while let Some(handle) = self.mpv.raw() {
            let event = unsafe { &*sys::mpv_wait_event(handle, 0.0) };
            match event.event_id {
                sys::mpv_event_id_MPV_EVENT_NONE | sys::mpv_event_id_MPV_EVENT_SHUTDOWN => return,
                sys::mpv_event_id_MPV_EVENT_PROPERTY_CHANGE => {
                    let property = unsafe { &*(event.data as *const sys::mpv_event_property) };
                    self.property_changed(property);
                }
                sys::mpv_event_id_MPV_EVENT_FILE_LOADED => self.file_loaded(),
                sys::mpv_event_id_MPV_EVENT_END_FILE => {
                    let end = unsafe { &*(event.data as *const sys::mpv_event_end_file) };
                    if end.reason == sys::mpv_end_file_reason_MPV_END_FILE_REASON_ERROR {
                        self.emit(PlayerEvent::Failed(format!("mpv: {}", error_string(end.error))));
                    }
                }
                sys::mpv_event_id_MPV_EVENT_LOG_MESSAGE => {
                    let log = unsafe { &*(event.data as *const sys::mpv_event_log_message) };
                    let line = format!("{}: {}", text(log.prefix), text(log.text));
                    if let Some(sink) = self.on_log.borrow().as_ref() {
                        sink(line.trim().to_string());
                    }
                }
                _ => {}
            }
        }
    }

    fn file_loaded(&self) {
        self.mpv.set_property("start", "none");
        let (plan, pending) = {
            let mut state = self.mpv.state.lock().unwrap();
            (state.plan.clone(), state.pending_subtitle.take())
        };
        let Some(plan) = plan else {
            return;
        };
        for subtitle in &plan.external_subtitles {
            let flag = if Some(subtitle.stream_index) == pending {
                "select"
            } else {
                "auto"
            };
            self.mpv.command(&[
                "sub-add".into(),
                subtitle.url.to_string(),
                flag.into(),
                subtitle.title.clone(),
                subtitle.language.clone().unwrap_or_default(),
            ]);
        }
    }

    fn property_changed(&self, property: &sys::mpv_event_property) {
        let name = text(property.name);
        if property.data.is_null() {
            return;
        }
        let double = || unsafe { *(property.data as *const f64) };
        let flag = || unsafe { *(property.data as *const c_int) } != 0;
        match (name.as_str(), property.format) {
            ("time-pos", sys::mpv_format_MPV_FORMAT_DOUBLE) => {
                let duration = {
                    let mut state = self.mpv.state.lock().unwrap();
                    let now = Instant::now();
                    if state
                        .last_reported
                        .is_some_and(|last| now.duration_since(last) < Duration::from_millis(250))
                    {
                        return;
                    }
                    state.last_reported = Some(now);
                    state.duration
                };
                self.emit(PlayerEvent::Position {
                    seconds: double(),
                    duration,
                });
            }
            ("duration", sys::mpv_format_MPV_FORMAT_DOUBLE) => {
                self.mpv.state.lock().unwrap().duration = Some(double());
            }
            ("pause", sys::mpv_format_MPV_FORMAT_FLAG) => self.emit(PlayerEvent::Paused(flag())),
            ("paused-for-cache" | "seeking", sys::mpv_format_MPV_FORMAT_FLAG) => {
                self.emit(PlayerEvent::Buffering(flag()));
            }
            ("eof-reached", sys::mpv_format_MPV_FORMAT_FLAG) => {
                let ended = {
                    let mut state = self.mpv.state.lock().unwrap();
                    if !flag() || state.ended || state.plan.is_none() {
                        false
                    } else {
                        state.ended = true;
                        true
                    }
                };
                if ended {
                    self.emit(PlayerEvent::Ended);
                }
            }
            _ => {}
        }
    }

    pub fn shutdown(&self) {
        self.unrealize();
        self.mpv.shutdown();
        if let Some(signals) = self.signals.take() {
            unsafe {
                drop(Box::from_raw(signals.wakeup));
                drop(Box::from_raw(signals.update));
            }
        }
    }
}

pub fn release_free_memory() {
    unsafe { libc_malloc_trim(0) };
}

unsafe extern "C" {
    #[link_name = "malloc_trim"]
    fn libc_malloc_trim(pad: usize) -> c_int;
}

fn set_numeric_locale() {
    unsafe extern "C" {
        fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
    }
    const LC_NUMERIC: c_int = 1;
    static C: OnceLock<CString> = OnceLock::new();
    let locale = C.get_or_init(|| cstring("C"));
    unsafe { setlocale(LC_NUMERIC, locale.as_ptr()) };
}

fn cstring(text: &str) -> CString {
    CString::new(text.replace('\0', "")).unwrap_or_default()
}

fn text(pointer: *const c_char) -> String {
    if pointer.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned()
}

fn error_string(code: c_int) -> String {
    text(unsafe { sys::mpv_error_string(code) })
}
