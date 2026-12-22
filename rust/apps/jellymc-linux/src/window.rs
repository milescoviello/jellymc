use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::app::{AppServices, AppState, Phase};
use jellymc_core::client::DeviceIdentity;
use jellymc_core::device_info::DeviceInfo;
use jellymc_core::diagnostics::Diagnostics;
use jellymc_core::downloads::http::HttpDownloader;
use jellymc_core::models::BaseItem;
use jellymc_core::paths::Paths;
use jellymc_core::preferences::PlaybackPreferences;
use jellymc_core::realtime::{RemoteCommand, RemotePlay};
use jellymc_core::secrets::FileSecrets;
use jellymc_core::session::Continuation;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::lock_page::LockPage;
use crate::platform::reachability::Reachability;
use crate::player::PlayerPage;
use crate::shell::Shell;
use crate::signin_page::SignInPage;
use crate::{dialogs, icons, images, runtime, style, widgets};

#[derive(Debug, Clone, Default)]
pub struct PlayRequest {
    pub from: Option<f64>,
    pub audio_index: Option<i64>,
    pub subtitle_index: Option<i64>,
    pub media_source_id: Option<String>,
    pub queue: Vec<BaseItem>,
}

enum Remote {
    Play(Box<BaseItem>, RemotePlay),
    Message(String, String),
    Command(RemoteCommand),
}

pub struct MainWindow {
    pub app: Arc<AppState>,
    pub window: adw::ApplicationWindow,
    pub application: adw::Application,
    pub reachability: Reachability,
    stack: gtk::Stack,
    top: gtk::Stack,
    toasts: adw::ToastOverlay,
    lock_page: RefCell<Option<Rc<LockPage>>>,
    lock_keys: RefCell<Option<gtk::EventControllerKey>>,
    shell: RefCell<Option<Rc<Shell>>>,
    player: RefCell<Option<Rc<PlayerPage>>>,
    this: Weak<MainWindow>,
}

fn services() -> Result<AppServices, String> {
    let paths = Paths::from_env().map_err(|error| error.to_string())?;
    let info = DeviceInfo::load(&paths).map_err(|error| error.to_string())?;
    let downloader = Arc::new(HttpDownloader::new(paths.root.join("downloads"), runtime::handle()));
    Ok(AppServices {
        device: DeviceIdentity::new(info.name, info.id, info.app_version),
        secrets: Arc::new(FileSecrets::new(paths.root.clone())),
        diagnostics: Arc::new(Diagnostics::new()),
        downloader,
        paths,
    })
}

impl MainWindow {
    pub fn new(application: &adw::Application) -> Result<Rc<Self>, String> {
        let services = services()?;
        let cache = services.paths.cache.clone();
        let app = AppState::new(services, runtime::handle());
        let window = adw::ApplicationWindow::new(application);
        window.set_title(Some("jellymc"));
        window.set_default_size(1360, 860);
        style::install();
        icons::install(&cache);
        images::set_directory(&cache);
        dialogs::set_window(&window);

        let stack = widgets::stack();
        let top = widgets::stack();
        top.add_named(&stack, Some("app"));
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&top));
        window.set_content(Some(&toasts));

        let starting = widgets::vbox(0, &[]);
        let spinner = widgets::centered(widgets::spinner(48));
        spinner.set_vexpand(true);
        starting.append(&spinner);
        stack.add_named(&starting, Some("starting"));
        stack.add_named(&SignInPage::new(app.clone()).root, Some("signin"));

        let main = Rc::new_cyclic(|this| Self {
            reachability: Reachability::new(),
            app,
            window,
            application: application.clone(),
            stack,
            top,
            toasts,
            lock_page: RefCell::default(),
            lock_keys: RefCell::default(),
            shell: RefCell::default(),
            player: RefCell::default(),
            this: this.clone(),
        });
        let (raise, quit) = (main.window.downgrade(), main.application.downgrade());
        crate::platform::mpris::install(
            cache,
            Rc::new(move || {
                if let Some(window) = raise.upgrade() {
                    window.present();
                }
            }),
            Rc::new(move || {
                if let Some(application) = quit.upgrade() {
                    application.quit();
                }
            }),
        );
        main.watch_phase();
        main.install_lock();
        main.install_reconnect();
        main.install_remote_control();
        main.window.present();
        let app = main.app.clone();
        runtime::fire(async move { app.restore().await });
        Ok(main)
    }

    fn watch_phase(&self) {
        let weak = self.this.clone();
        runtime::watch(&self.stack, &[self.app.observers()], move |stack| {
            let Some(main) = weak.upgrade() else {
                return;
            };
            match main.app.snapshot().phase {
                Phase::Starting => stack.set_visible_child_name("starting"),
                Phase::SignedOut => {
                    main.drop_shell();
                    stack.set_visible_child_name("signin");
                }
                Phase::SignedIn => main.show_shell(),
            }
        });
    }

    fn install_lock(&self) {
        let weak = self.this.clone();
        runtime::watch(
            &self.top,
            &[self.app.lock().observers(), self.app.observers()],
            move |_| {
                if let Some(main) = weak.upgrade() {
                    let locked = main.app.lock().snapshot().is_locked && main.app.snapshot().phase != Phase::SignedOut;
                    main.set_locked(locked);
                }
            },
        );
        let weak = self.this.clone();
        self.window.connect_is_active_notify(move |window| {
            let Some(main) = weak.upgrade() else {
                return;
            };
            let playing = main.app.now_playing().current().is_some();
            if window.is_active() {
                main.app.lock().became_active(playing);
            } else {
                main.app.lock().went_away();
            }
        });
    }

    fn set_locked(&self, locked: bool) {
        let showing = self.lock_page.borrow().is_some();
        if locked && !showing {
            let page = LockPage::new(self.app.clone());
            self.top.add_named(&page.root, Some("lock"));
            self.top.set_visible_child_name("lock");
            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            let weak = self.this.clone();
            keys.connect_key_pressed(move |_, key, _, modifiers| {
                let Some(main) = weak.upgrade() else {
                    return glib::Propagation::Proceed;
                };
                let Some(page) = main.lock_page.borrow().clone() else {
                    return glib::Propagation::Proceed;
                };
                if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK) && key == gtk::gdk::Key::q {
                    return glib::Propagation::Proceed;
                }
                if main.window.visible_dialog().is_some() {
                    return glib::Propagation::Proceed;
                }
                page.key(key);
                glib::Propagation::Stop
            });
            self.window.add_controller(keys.clone());
            *self.lock_keys.borrow_mut() = Some(keys);
            *self.lock_page.borrow_mut() = Some(page);
        } else if !locked && showing {
            if let Some(page) = self.lock_page.borrow_mut().take() {
                self.top.set_visible_child_name("app");
                self.top.remove(&page.root);
            }
            if let Some(keys) = self.lock_keys.borrow_mut().take() {
                self.window.remove_controller(&keys);
            }
        }
    }

    fn install_reconnect(&self) {
        let app = self.app.clone();
        self.reachability.on_network_change(move || {
            let app = app.clone();
            runtime::fire(async move { app.reconnect().await });
        });
    }

    fn install_remote_control(&self) {
        let (sender, receiver) = async_channel::unbounded::<Remote>();
        let play = sender.clone();
        self.app.on_remote_play(move |item, request| {
            let _ = play.try_send(Remote::Play(Box::new(item), request));
        });
        let message = sender.clone();
        self.app.on_remote_message(move |header, text| {
            let _ = message.try_send(Remote::Message(header, text));
        });
        self.app.on_remote_command(move |command| {
            let _ = sender.try_send(Remote::Command(command));
        });
        let weak = self.this.clone();
        glib::spawn_future_local(async move {
            while let Ok(remote) = receiver.recv().await {
                let Some(main) = weak.upgrade() else {
                    return;
                };
                main.remote(remote);
            }
        });
    }

    fn remote(&self, remote: Remote) {
        match remote {
            Remote::Play(item, request) => {
                if self.app.snapshot().phase != Phase::SignedIn {
                    return;
                }
                self.play(
                    &item,
                    PlayRequest {
                        from: request.start(),
                        audio_index: request.audio_stream_index,
                        subtitle_index: request.subtitle_stream_index,
                        media_source_id: request.media_source_id.clone(),
                        queue: Vec::new(),
                    },
                );
                self.window.present();
            }
            Remote::Message(header, text) => {
                let shown: Vec<String> = [header, text].into_iter().filter(|part| !part.is_empty()).collect();
                self.toast_for(&shown.join(": "), 6);
            }
            Remote::Command(command) => {
                if command.name == "ToggleFullscreen" {
                    self.toggle_fullscreen();
                } else if let Some(player) = self.player.borrow().clone() {
                    player.remote(&command);
                }
            }
        }
    }

    pub fn toast(&self, message: &str) {
        self.toast_for(message, 3);
    }

    fn toast_for(&self, message: &str, timeout: u32) {
        let toast = adw::Toast::new(message);
        toast.set_timeout(timeout);
        self.toasts.add_toast(toast);
    }

    fn show_shell(&self) {
        if self.shell.borrow().is_none() {
            let shell = Shell::new(self.this.upgrade().expect("the window is alive"));
            self.stack.add_named(&shell.root, Some("shell"));
            *self.shell.borrow_mut() = Some(shell);
        }
        if self.player.borrow().is_none() {
            self.stack.set_visible_child_name("shell");
        }
    }

    fn drop_shell(&self) {
        self.close_player();
        if let Some(shell) = self.shell.borrow_mut().take() {
            shell.detach();
            self.stack.remove(&shell.root);
        }
    }

    pub fn play(&self, item: &BaseItem, request: PlayRequest) {
        if self.app.client().is_none() {
            return;
        }
        let continuing = Continuation {
            queue: request.queue.clone(),
        };
        if let Some(player) = self.player.borrow().clone() {
            player.start(item, &request, continuing);
            return;
        }
        let Some(main) = self.this.upgrade() else {
            return;
        };
        let page = match PlayerPage::new(main) {
            Ok(page) => page,
            Err(message) => {
                self.toast(&message);
                return;
            }
        };
        self.stack.add_named(&page.root, Some("player"));
        self.stack.set_visible_child_name("player");
        *self.player.borrow_mut() = Some(page.clone());
        page.start(item, &request, continuing);
    }

    pub fn close_player(&self) {
        let Some(player) = self.player.borrow_mut().take() else {
            return;
        };
        player.close();
        if self.window.is_fullscreen() {
            self.window.unfullscreen();
        }
        let next = if self.shell.borrow().is_some() {
            "shell"
        } else {
            "signin"
        };
        self.stack.set_visible_child_name(next);
        self.stack.remove(&player.root);
        let app = self.app.clone();
        let weak = self.this.clone();
        runtime::run(async move { app.playback_ended().await }, move |()| {
            if let Some(shell) = weak.upgrade().and_then(|main| main.shell.borrow().clone()) {
                shell.refresh_visible();
            }
            jellymc_mpv::release_free_memory();
        });
    }

    pub fn toggle_fullscreen(&self) {
        if self.window.is_fullscreen() {
            self.window.unfullscreen();
        } else {
            self.window.fullscreen();
        }
    }

    pub fn is_fullscreen(&self) -> bool {
        self.window.is_fullscreen()
    }

    pub fn playback_preferences(&self) -> PlaybackPreferences {
        self.app.playback_preferences(self.reachability.network())
    }
}
