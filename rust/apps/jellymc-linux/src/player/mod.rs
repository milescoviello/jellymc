mod input;
mod menus;
mod seek_preview;
mod stats;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::Duration;

use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::artwork;
use jellymc_core::client::JellyfinClient;
use jellymc_core::json;
use jellymc_core::library::is_kind;
use jellymc_core::models::{BaseItem, ItemKind, MediaSegmentKind};
use jellymc_core::realtime::RemoteCommand;
use jellymc_core::session::{Continuation, PlaybackSession, SessionOptions, SessionSnapshot, StartOptions};
use jellymc_core::sleep_timer::{SleepChoice, SleepTimer};
use jellymc_mpv::{Mpv, MpvView, Options};

use crate::menu;
use crate::platform::inhibit::IdleInhibitor;
use crate::platform::mpris::{self, Handlers, Track};
use crate::window::{MainWindow, PlayRequest};
use crate::{images, runtime, widgets};
use seek_preview::SeekPreview;

enum Message {
    PlayNext(Box<BaseItem>, Continuation),
    Finished,
    SleepFired,
}

pub struct PlayerPage {
    pub root: gtk::Overlay,
    window: Weak<MainWindow>,
    client: JellyfinClient,
    mpv: Arc<Mpv>,
    view: Rc<MpvView>,
    session: RefCell<Option<Arc<PlaybackSession>>>,
    generation: Cell<u64>,
    top: gtk::Revealer,
    bottom: gtk::Revealer,
    title: gtk::Label,
    subtitle: gtk::Label,
    seek: gtk::Scale,
    elapsed: gtk::Label,
    remaining: gtk::Label,
    play_button: gtk::Button,
    next_button: gtk::Button,
    volume: gtk::Scale,
    mute_button: gtk::Button,
    poster: widgets::FixedPicture,
    sleep_timer: Arc<SleepTimer>,
    chapters_button: gtk::Button,
    marked_chapters: RefCell<Vec<f64>>,
    skip_button: gtk::Button,
    up_next: gtk::Box,
    up_next_title: gtk::Label,
    up_next_count: gtk::Label,
    up_next_art: widgets::FixedPicture,
    up_next_progress: gtk::ProgressBar,
    spinner: libadwaita::Spinner,
    stats: gtk::Label,
    error_box: gtk::Box,
    error_label: gtk::Label,
    key_controller: RefCell<Option<gtk::EventControllerKey>>,
    hide_timer: RefCell<Option<glib::SourceId>>,
    seek_timer: RefCell<Option<glib::SourceId>>,
    seek_preview: SeekPreview,
    scrubbing: Cell<bool>,
    pointer_on_bars: Cell<bool>,
    menu_open: Cell<bool>,
    was_paused: Cell<bool>,
    shows_stats: Cell<bool>,
    last_pointer: Cell<(f64, f64)>,
    inhibitor: IdleInhibitor,
    messages: async_channel::Sender<Message>,
    this: Weak<PlayerPage>,
}

fn mpv_options() -> Options {
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| home.join(".config"))
        .join("jellymc");
    Options {
        log_level: std::env::var("JELLYMC_MPV_LOG").unwrap_or_else(|_| "warn".into()),
        user_agent: format!("jellymc/{}", env!("CARGO_PKG_VERSION")),
        config_dir: config.to_string_lossy().into_owned(),
        screenshot_dir: home.join("Pictures").to_string_lossy().into_owned(),
        ipc_socket: std::env::var("JELLYMC_MPV_IPC").ok(),
    }
}

fn circular(icon: &str, tooltip: &str) -> gtk::Button {
    widgets::icon_button(icon, &["flat", "circular"], tooltip)
}

impl PlayerPage {
    pub fn new(window: Rc<MainWindow>) -> Result<Rc<Self>, String> {
        let client = window.app.client().ok_or("Not signed in.")?;
        let options = mpv_options();
        let verbose = options.log_level != "warn";
        let mpv = Mpv::new(&options)?;
        let view = MpvView::new(mpv.clone(), verbose);

        let back = circular("go-previous-symbolic", "Back");
        let top_bar = widgets::hbox(12, &[back.upcast_ref(), widgets::spacer().upcast_ref()]);
        top_bar.add_css_class("player-top");
        let top = gtk::Revealer::new();
        top.set_child(Some(&top_bar));
        top.set_transition_type(gtk::RevealerTransitionType::Crossfade);
        top.set_valign(gtk::Align::Start);

        let audio = gtk::Button::new();
        let subtitles = gtk::Button::new();
        let chapters_button = gtk::Button::new();
        let speed = gtk::Button::new();
        let info = circular("dialog-information-symbolic", "Playback Info (i)");
        let fullscreen = circular("view-fullscreen-symbolic", "Fullscreen (f)");
        let back10 = circular("media-seek-backward-symbolic", "Back 10 s (\u{2190})");
        let forward30 = circular("media-seek-forward-symbolic", "Forward 30 s (\u{2192})");
        let restart = circular("media-skip-backward-symbolic", "Start Over");
        let play_button = widgets::button(
            None,
            Some("media-playback-pause-symbolic"),
            &["flat", "circular", "player-play"],
        );
        let next_button = circular("media-skip-forward-symbolic", "Next Episode (n)");
        let mute_button = circular("audio-volume-high-symbolic", "Mute (m)");
        let volume = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 130.0, 5.0);
        volume.set_draw_value(false);
        volume.set_value(100.0);
        volume.set_size_request(96, -1);
        volume.set_valign(gtk::Align::Center);
        volume.set_tooltip_text(Some("Volume (\u{2191} \u{2193})"));
        let poster = widgets::FixedPicture::new(40, 60);
        poster.root.add_css_class("card-art");
        let seek = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 1.0);
        seek.set_draw_value(false);
        seek.set_hexpand(true);
        let elapsed = widgets::label("0:00", &["player-time", "numeric"]);
        let remaining = widgets::label("0:00", &["player-time", "numeric"]);
        let title = widgets::ellipsized(widgets::label("", &["title-4"]));
        title.set_halign(gtk::Align::Start);
        let subtitle = widgets::ellipsized(widgets::label("", &["dim-label"]));
        subtitle.set_halign(gtk::Align::Start);
        let titles = widgets::vbox(2, &[title.upcast_ref(), subtitle.upcast_ref()]);
        titles.set_valign(gtk::Align::Center);
        let transport = widgets::hbox(
            10,
            &[
                restart.upcast_ref(),
                back10.upcast_ref(),
                play_button.upcast_ref(),
                forward30.upcast_ref(),
                next_button.upcast_ref(),
            ],
        );
        transport.set_valign(gtk::Align::Center);
        let end = widgets::hbox(
            4,
            &[
                mute_button.upcast_ref(),
                volume.upcast_ref(),
                chapters_button.upcast_ref(),
                audio.upcast_ref(),
                subtitles.upcast_ref(),
                speed.upcast_ref(),
                info.upcast_ref(),
                fullscreen.upcast_ref(),
            ],
        );
        end.set_valign(gtk::Align::Center);
        let controls = gtk::CenterBox::new();
        controls.set_start_widget(Some(&widgets::hbox(
            12,
            &[poster.root.upcast_ref(), titles.upcast_ref()],
        )));
        controls.set_center_widget(Some(&transport));
        controls.set_end_widget(Some(&end));
        let bottom_bar = widgets::vbox(
            6,
            &[
                widgets::hbox(12, &[elapsed.upcast_ref(), seek.upcast_ref(), remaining.upcast_ref()]).upcast_ref(),
                controls.upcast_ref(),
            ],
        );
        bottom_bar.add_css_class("player-bottom");
        let bottom = gtk::Revealer::new();
        bottom.set_child(Some(&bottom_bar));
        bottom.set_transition_type(gtk::RevealerTransitionType::Crossfade);
        bottom.set_valign(gtk::Align::End);

        let play_now = widgets::button(Some("Play Now"), None, &["suggested-action", "pill"]);
        let cancel = widgets::button(Some("Cancel"), None, &["pill"]);
        let up_next_title = widgets::wrapping(widgets::label("", &["heading"]));
        let up_next_count = widgets::label("", &["dim-label"]);
        let up_next_art = widgets::FixedPicture::new(292, 164);
        up_next_art.root.add_css_class("card-art");
        let up_next_progress = widgets::progress();
        up_next_progress.set_valign(gtk::Align::End);
        up_next_art
            .root
            .add_overlay(&widgets::margins(up_next_progress.clone(), 0, 6, 8, 8));
        let up_next = widgets::vbox(
            10,
            &[
                widgets::label("Up Next", &["caption-heading", "dim-label"]).upcast_ref(),
                up_next_art.root.upcast_ref(),
                up_next_title.upcast_ref(),
                up_next_count.upcast_ref(),
                widgets::hbox(8, &[play_now.upcast_ref(), cancel.upcast_ref()]).upcast_ref(),
            ],
        );
        up_next.add_css_class("up-next");
        up_next.set_size_request(320, -1);
        up_next.set_halign(gtk::Align::End);
        up_next.set_valign(gtk::Align::End);
        widgets::margins(up_next.clone(), 0, 120, 0, 32);
        up_next.set_visible(false);

        let skip_button = widgets::button(Some("Skip"), None, &["osd-pill"]);
        skip_button.set_halign(gtk::Align::End);
        skip_button.set_valign(gtk::Align::End);
        widgets::margins(skip_button.clone(), 0, 120, 0, 32);
        skip_button.set_visible(false);
        let spinner = widgets::centered(widgets::spinner(56));
        spinner.set_can_target(false);
        let stats = widgets::label("", &["stats"]);
        stats.set_selectable(true);
        stats.set_halign(gtk::Align::Start);
        stats.set_valign(gtk::Align::Start);
        widgets::margins(stats.clone(), 90, 0, 24, 0);
        stats.set_visible(false);

        let retry = widgets::button(Some("Try Transcoding"), None, &["suggested-action", "pill"]);
        let close = widgets::button(Some("Close"), None, &["pill"]);
        let error_label = widgets::wrapping(widgets::label("", &[]));
        error_label.set_max_width_chars(60);
        let actions = widgets::hbox(8, &[retry.upcast_ref(), close.upcast_ref()]);
        actions.set_halign(gtk::Align::Center);
        let error_box = widgets::vbox(
            12,
            &[
                widgets::label("Playback failed", &["title-3"]).upcast_ref(),
                error_label.upcast_ref(),
                actions.upcast_ref(),
            ],
        );
        error_box.add_css_class("error-box");
        let error_box = widgets::centered(error_box);
        error_box.set_visible(false);

        let seek_preview = SeekPreview::new();
        let root = gtk::Overlay::new();
        root.set_child(Some(&view.area));
        for overlay in [
            spinner.upcast_ref::<gtk::Widget>(),
            top.upcast_ref(),
            bottom.upcast_ref(),
            seek_preview.root.upcast_ref(),
            stats.upcast_ref(),
            skip_button.upcast_ref(),
            up_next.upcast_ref(),
            error_box.upcast_ref(),
        ] {
            root.add_overlay(overlay);
        }
        root.add_css_class("player");
        root.set_focusable(true);

        let (messages, inbox) = async_channel::unbounded();
        let page = Rc::new_cyclic(|this| Self {
            root,
            window: Rc::downgrade(&window),
            client,
            mpv,
            view,
            session: RefCell::default(),
            generation: Cell::new(0),
            top,
            bottom,
            title,
            subtitle,
            seek,
            elapsed,
            remaining,
            play_button,
            next_button,
            volume,
            mute_button,
            poster,
            sleep_timer: SleepTimer::new(runtime::handle()),
            chapters_button,
            marked_chapters: RefCell::default(),
            skip_button,
            up_next,
            up_next_title,
            up_next_count,
            up_next_art,
            up_next_progress,
            spinner,
            stats,
            error_box,
            error_label,
            key_controller: RefCell::default(),
            hide_timer: RefCell::default(),
            seek_timer: RefCell::default(),
            seek_preview,
            scrubbing: Cell::new(false),
            pointer_on_bars: Cell::new(false),
            menu_open: Cell::new(false),
            was_paused: Cell::new(false),
            shows_stats: Cell::new(false),
            last_pointer: Cell::new((0.0, 0.0)),
            inhibitor: IdleInhibitor::default(),
            messages,
            this: this.clone(),
        });
        page.connect_menus(&audio, &subtitles, &speed);
        page.connect_buttons(
            &back,
            &close,
            &retry,
            &restart,
            &back10,
            &forward30,
            &fullscreen,
            &info,
            &play_now,
            &cancel,
        );
        page.connect_bars(&top_bar, &bottom_bar);
        page.listen(inbox);
        let weak = page.this.clone();
        page.view.on_event(move |event| {
            let session = weak.upgrade().and_then(|page| page.session.borrow().clone());
            if let Some(session) = session {
                session.handle(event);
            }
        });
        let log = window.app.diagnostics().clone();
        page.view.on_log(move |line| log.record("mpv", &line));
        let log = window.app.diagnostics().clone();
        page.view.on_diagnostic(move |line| log.record("mpv", &line));
        let fired = page.messages.clone();
        page.sleep_timer.on_fire(move || {
            let _ = fired.try_send(Message::SleepFired);
        });
        let weak = page.this.clone();
        menu::on_open(Some(Rc::new(move |open| {
            if let Some(page) = weak.upgrade() {
                page.menu_open.set(open);
                if !open {
                    page.reveal(true);
                }
            }
        })));
        page.install_pointer();
        page.install_seek_preview();
        page.install_keys();
        page.inhibitor.hold(
            window.application.upcast_ref(),
            Some(window.window.upcast_ref()),
            "Playing video",
        );
        page.reveal(true);
        Ok(page)
    }

    fn window(&self) -> Option<Rc<MainWindow>> {
        self.window.upgrade()
    }

    fn current(&self) -> Option<Arc<PlaybackSession>> {
        self.session.borrow().clone()
    }

    fn listen(&self, inbox: async_channel::Receiver<Message>) {
        let weak = self.this.clone();
        glib::spawn_future_local(async move {
            while let Ok(message) = inbox.recv().await {
                let Some(page) = weak.upgrade() else {
                    return;
                };
                let Some(window) = page.window() else {
                    return;
                };
                match message {
                    Message::PlayNext(item, continuing) => page.start(
                        &item,
                        &PlayRequest {
                            from: Some(0.0),
                            ..Default::default()
                        },
                        continuing,
                    ),
                    Message::Finished => window.close_player(),
                    Message::SleepFired => {
                        if let Some(session) = page.current() {
                            session.set_paused(true);
                        }
                        window.toast("Paused by the sleep timer");
                    }
                }
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn connect_buttons(
        &self,
        back: &gtk::Button,
        close: &gtk::Button,
        retry: &gtk::Button,
        restart: &gtk::Button,
        back10: &gtk::Button,
        forward30: &gtk::Button,
        fullscreen: &gtk::Button,
        info: &gtk::Button,
        play_now: &gtk::Button,
        cancel: &gtk::Button,
    ) {
        let on = |button: &gtk::Button, action: fn(&PlayerPage)| {
            let weak = self.this.clone();
            button.connect_clicked(move |_| {
                if let Some(page) = weak.upgrade() {
                    action(&page);
                }
            });
        };
        on(back, |page| page.close_window_player());
        on(close, |page| page.close_window_player());
        on(retry, |page| {
            page.with_session(|session| session.retry_with_transcode())
        });
        on(&self.play_button, |page| {
            page.with_session(|session| session.toggle_pause())
        });
        on(back10, |page| page.with_session(|session| session.skip(-10.0)));
        on(restart, |page| page.with_session(|session| session.seek(0.0)));
        on(&self.next_button, |page| page.play_next());
        on(&self.mute_button, |page| {
            page.mpv.toggle_mute();
            page.update_volume();
        });
        on(forward30, |page| page.with_session(|session| session.skip(30.0)));
        on(fullscreen, |page| {
            if let Some(window) = page.window() {
                window.toggle_fullscreen();
            }
        });
        on(info, |page| page.toggle_stats());
        on(&self.skip_button, |page| {
            page.with_session(|session| session.skip_segment())
        });
        on(play_now, |page| page.play_next());
        on(cancel, |page| page.with_session(|session| session.cancel_countdown()));
        let weak = self.this.clone();
        self.volume.connect_change_value(move |_, _, value| {
            if let Some(page) = weak.upgrade() {
                page.mpv.set_volume(value);
                page.update_volume();
            }
            glib::Propagation::Proceed
        });
        let weak = self.this.clone();
        self.seek.connect_change_value(move |_, _, value| {
            if let Some(page) = weak.upgrade() {
                page.scrub(value);
            }
            glib::Propagation::Proceed
        });
    }

    fn connect_bars(&self, top_bar: &gtk::Box, bottom_bar: &gtk::Box) {
        for bar in [top_bar, bottom_bar] {
            let hover = gtk::EventControllerMotion::new();
            let weak = self.this.clone();
            hover.connect_enter(move |_, _, _| {
                if let Some(page) = weak.upgrade() {
                    page.pointer_on_bars.set(true);
                }
            });
            let weak = self.this.clone();
            hover.connect_leave(move |_| {
                if let Some(page) = weak.upgrade() {
                    page.pointer_on_bars.set(false);
                    page.reveal(true);
                }
            });
            bar.add_controller(hover);
        }
    }

    fn with_session(&self, action: impl FnOnce(&Arc<PlaybackSession>)) {
        if let Some(session) = self.current() {
            action(&session);
        }
    }

    fn close_window_player(&self) {
        if let Some(window) = self.window() {
            window.close_player();
        }
    }

    fn play_next(&self) {
        self.with_session(|session| {
            if let Some(next) = session.snapshot().next {
                session.play_next(next);
            }
        });
    }

    pub fn start(&self, item: &BaseItem, request: &PlayRequest, continuing: Continuation) {
        let Some(window) = self.window() else {
            return;
        };
        if let Some(previous) = self.session.borrow_mut().take() {
            previous.stop();
        }
        let app = window.app.clone();
        let Some(context) = app.playback_context() else {
            return;
        };
        let preferences = app.snapshot().preferences;
        let session = PlaybackSession::new(
            item.clone(),
            context,
            self.mpv.clone(),
            SessionOptions {
                preferences: window.playback_preferences(),
                segment_actions: preferences.segment_actions.clone(),
                autoplay_next: preferences.autoplay_next,
                continuing,
            },
        );
        self.mpv.set_subtitle_scale(preferences.subtitle_size.scale());
        let next = self.messages.clone();
        session.on_play_next(move |item, continuing| {
            let _ = next.try_send(Message::PlayNext(Box::new(item), continuing));
        });
        let finished = self.messages.clone();
        session.on_finished(move || {
            let _ = finished.try_send(Message::Finished);
        });
        let (stops, will_stop) = (self.sleep_timer.clone(), self.sleep_timer.clone());
        session.stops_at_end(move || stops.item_ended());
        session.will_stop_at_end(move || will_stop.choice() == SleepChoice::EndOfItem);
        *self.session.borrow_mut() = Some(session.clone());
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        self.connect_media_controls(&session);
        let weak = self.this.clone();
        runtime::watch(&self.root, &[session.observers()], move |_| {
            let Some(page) = weak.upgrade() else {
                return;
            };
            if page.generation.get() != generation {
                return;
            }
            if let Some(session) = page.current() {
                page.update(&session);
            }
        });
        let (audio, subtitle) = match (request.audio_index, request.subtitle_index) {
            (None, None) => item
                .media_sources
                .as_ref()
                .and_then(|sources| {
                    sources
                        .iter()
                        .find(|source| Some(&source.id) == request.media_source_id.as_ref())
                        .or(sources.first())
                })
                .map(|source| preferences.initial_tracks(source, Some(item)))
                .unwrap_or((None, None)),
            tracks => tracks,
        };
        let local = app
            .downloads()
            .local_plan(&item.id, request.from.unwrap_or_else(|| item.resume_seconds()));
        let options = StartOptions {
            at: request.from,
            audio_index: audio,
            subtitle_index: subtitle,
            media_source_id: request.media_source_id.clone(),
            local,
        };
        runtime::fire(async move { session.start(options).await });
        self.root.grab_focus();
        self.reveal(true);
    }

    pub fn close(&self) {
        if let Some(session) = self.session.borrow_mut().take() {
            session.stop();
        }
        self.generation.set(self.generation.get() + 1);
        for timer in [self.hide_timer.take(), self.seek_timer.take()].into_iter().flatten() {
            timer.remove();
        }
        if let (Some(keys), Some(window)) = (self.key_controller.take(), self.window()) {
            window.window.remove_controller(&keys);
        }
        self.set_cursor(true);
        if let Some(window) = self.window() {
            window.window.set_title(Some("jellymc"));
            self.inhibitor.release(window.application.upcast_ref());
        }
        menu::on_open(None);
        if let Some(controls) = mpris::shared() {
            controls.clear();
        }
        self.view.shutdown();
    }

    fn update(&self, session: &Arc<PlaybackSession>) {
        let snapshot = session.snapshot();
        self.title.set_text(&session.title());
        self.subtitle.set_text(&session.subtitle().unwrap_or_default());
        if let Some(window) = self.window() {
            window.window.set_title(Some(&session.title()));
        }
        images::show(
            &self.poster.picture,
            artwork::poster(session.item(), &self.client, 120).as_ref(),
        );
        self.next_button.set_visible(snapshot.next.is_some());
        let duration = snapshot.duration.max(1.0);
        self.seek.set_range(0.0, duration);
        let chapters = session.chapters();
        let starts: Vec<f64> = chapters
            .iter()
            .map(|chapter| chapter.start)
            .filter(|start| *start > 0.0)
            .collect();
        if *self.marked_chapters.borrow() != starts {
            self.seek.clear_marks();
            for start in &starts {
                self.seek.add_mark(*start, gtk::PositionType::Top, None);
            }
            *self.marked_chapters.borrow_mut() = starts;
        }
        self.chapters_button.set_visible(!chapters.is_empty());
        if !self.scrubbing.get() {
            self.seek.set_value(snapshot.position);
        }
        self.elapsed.set_text(&json::clock(snapshot.position));
        self.remaining.set_text(&format!(
            "-{}",
            json::clock((snapshot.duration - snapshot.position).max(0.0))
        ));
        self.play_button.set_icon_name(if snapshot.is_paused {
            "media-playback-start-symbolic"
        } else {
            "media-playback-pause-symbolic"
        });
        self.spinner
            .set_visible(snapshot.is_buffering && snapshot.error.is_none());
        match &snapshot.skippable {
            Some(segment) => {
                let label = if segment.kind == MediaSegmentKind::Outro && snapshot.next.is_some() {
                    "Next Episode"
                } else {
                    segment.kind.skip_label()
                };
                self.skip_button.set_label(label);
                self.skip_button.set_visible(true);
            }
            None => self.skip_button.set_visible(false),
        }
        self.update_up_next(&snapshot);
        match &snapshot.error {
            Some(error) => {
                self.error_label.set_text(error);
                self.error_box.set_visible(true);
                self.reveal(false);
            }
            None => self.error_box.set_visible(false),
        }
        if self.shows_stats.get() {
            self.stats.set_text(&stats::text(&snapshot));
        }
        if snapshot.is_paused {
            self.reveal(false);
        } else if self.was_paused.get() {
            self.reveal(true);
        }
        self.was_paused.set(snapshot.is_paused);
        if let Some(controls) = mpris::shared() {
            let item = session.item();
            let episode = is_kind(item, ItemKind::EPISODE);
            controls.update(
                Track {
                    id: item.id.clone(),
                    title: item.title(),
                    artist: if episode {
                        item.series_name.clone()
                    } else {
                        item.production_year.map(|year| year.to_string())
                    },
                    album: if episode { item.season_name.clone() } else { None },
                    duration: snapshot.duration,
                },
                snapshot.position,
                !snapshot.is_paused,
                snapshot.next.is_some(),
            );
        }
    }

    fn update_up_next(&self, snapshot: &SessionSnapshot) {
        let (Some(countdown), Some(next)) = (snapshot.countdown, &snapshot.next) else {
            self.up_next.set_visible(false);
            return;
        };
        let title = if is_kind(next, ItemKind::EPISODE) {
            [next.episode_label(), next.name.clone()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ")
        } else {
            next.title()
        };
        self.up_next_title.set_text(&title);
        self.up_next_count.set_text(&format!("Starting in {countdown} s"));
        images::show(
            &self.up_next_art.picture,
            artwork::landscape(next, &self.client, 584).as_ref(),
        );
        self.up_next_progress.set_fraction((10 - countdown) as f64 / 10.0);
        self.up_next.set_visible(true);
    }

    fn connect_media_controls(&self, session: &Arc<PlaybackSession>) {
        let Some(controls) = mpris::shared() else {
            return;
        };
        let weak = Arc::downgrade(session);
        let with = move |action: fn(&Arc<PlaybackSession>)| {
            let weak = weak.clone();
            Some(Rc::new(move || {
                if let Some(session) = weak.upgrade() {
                    action(&session);
                }
            }) as Rc<dyn Fn()>)
        };
        let seeking = Arc::downgrade(session);
        controls.set_handlers(Handlers {
            toggle: with(|session| session.toggle_pause()),
            play: with(|session| {
                if session.snapshot().is_paused {
                    session.toggle_pause();
                }
            }),
            pause: with(|session| {
                if !session.snapshot().is_paused {
                    session.toggle_pause();
                }
            }),
            next: with(|session| {
                if let Some(next) = session.snapshot().next {
                    session.play_next(next);
                }
            }),
            previous: with(|session| session.seek(0.0)),
            seek: Some(Rc::new(move |seconds| {
                if let Some(session) = seeking.upgrade() {
                    session.seek(seconds);
                }
            })),
        });
        if let Some(url) = artwork::primary(session.item(), &self.client, 600) {
            let id = session.item().id.clone();
            images::load(&url, move |texture| {
                if let (Some(texture), Some(controls)) = (texture, mpris::shared()) {
                    controls.set_artwork(&texture, &id);
                }
            });
        }
    }

    fn update_volume(&self) {
        self.volume.set_value(self.mpv.volume());
        let level = if self.mpv.is_muted() { 0.0 } else { self.mpv.volume() };
        let icon = match level {
            level if level <= 0.0 => "audio-volume-muted-symbolic",
            level if level < 40.0 => "audio-volume-low-symbolic",
            level if level < 80.0 => "audio-volume-medium-symbolic",
            _ => "audio-volume-high-symbolic",
        };
        self.mute_button.set_icon_name(icon);
    }

    pub fn remote(&self, command: &RemoteCommand) {
        match command.name.as_str() {
            "VolumeUp" => self.mpv.set_volume(self.mpv.volume() + 5.0),
            "VolumeDown" => self.mpv.set_volume(self.mpv.volume() - 5.0),
            "SetVolume" => {
                if let Some(volume) = command.argument("Volume").and_then(|volume| volume.parse().ok()) {
                    self.mpv.set_volume(volume);
                }
            }
            "Mute" if !self.mpv.is_muted() => self.mpv.toggle_mute(),
            "Unmute" if self.mpv.is_muted() => self.mpv.toggle_mute(),
            "ToggleMute" => self.mpv.toggle_mute(),
            "TakeScreenshot" => self.mpv.screenshot(),
            "Mute" | "Unmute" => {}
            _ => return,
        }
        self.reveal(true);
    }

    fn toggle_stats(&self) {
        let shows = !self.shows_stats.get();
        self.shows_stats.set(shows);
        self.stats.set_visible(shows);
        if shows && let Some(session) = self.current() {
            self.stats.set_text(&stats::text(&session.snapshot()));
        }
    }

    fn scrub(&self, value: f64) {
        self.scrubbing.set(true);
        self.elapsed.set_text(&json::clock(value));
        if let Some(timer) = self.seek_timer.take() {
            timer.remove();
        }
        let weak = self.this.clone();
        let timer = runtime::after(Duration::from_millis(250), move || {
            let Some(page) = weak.upgrade() else {
                return;
            };
            page.seek_timer.take();
            if let Some(session) = page.current() {
                session.seek(value);
            }
            page.scrubbing.set(false);
            page.reveal(true);
        });
        *self.seek_timer.borrow_mut() = Some(timer);
    }

    fn reveal(&self, autohide: bool) {
        self.update_volume();
        self.mpv.raise_subtitles(true);
        self.top.set_reveal_child(true);
        self.bottom.set_reveal_child(true);
        self.set_cursor(true);
        if let Some(timer) = self.hide_timer.take() {
            timer.remove();
        }
        if !autohide {
            return;
        }
        let weak = self.this.clone();
        let timer = runtime::after(Duration::from_secs(3), move || {
            let Some(page) = weak.upgrade() else {
                return;
            };
            page.hide_timer.take();
            let Some(session) = page.current() else {
                return;
            };
            let snapshot = session.snapshot();
            if snapshot.is_paused
                || snapshot.error.is_some()
                || page.scrubbing.get()
                || page.pointer_on_bars.get()
                || page.menu_open.get()
            {
                return;
            }
            page.top.set_reveal_child(false);
            page.bottom.set_reveal_child(false);
            page.mpv.raise_subtitles(false);
            page.seek_preview.hide();
            page.set_cursor(false);
        });
        *self.hide_timer.borrow_mut() = Some(timer);
    }

    fn set_cursor(&self, visible: bool) {
        self.root
            .set_cursor_from_name(if visible { None } else { Some("none") });
    }
}
