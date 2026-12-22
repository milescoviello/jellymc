use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::app::AppState;
use jellymc_core::library::{Browse, is_video};
use jellymc_core::models::{BaseItem, ItemKind};
use libadwaita as adw;

use crate::downloads_page::DownloadsPage;
use crate::home_page::HomePage;
use crate::item_page::ItemPage;
use crate::library_page::{BrowsePage, LibraryPage};
use crate::search_page::SearchPage;
use crate::settings_page::SettingsPage;
use crate::window::MainWindow;
use crate::{runtime, widgets};

pub struct Shell {
    pub root: adw::NavigationSplitView,
    pub window: Rc<MainWindow>,
    content: adw::NavigationView,
    places: gtk::ListBox,
    place_ids: RefCell<Vec<String>>,
    current: RefCell<Option<String>>,
    home: RefCell<Option<Rc<HomePage>>>,
    pages: RefCell<Vec<(Option<adw::NavigationPage>, Rc<dyn std::any::Any>)>>,
    shortcuts: RefCell<Option<gtk::EventControllerKey>>,
    this: Weak<Shell>,
}

impl Shell {
    pub fn new(window: Rc<MainWindow>) -> Rc<Self> {
        let places = gtk::ListBox::new();
        places.add_css_class("navigation-sidebar");
        let app = window.app.clone();
        let title = adw::WindowTitle::new("jellymc", &app.snapshot().server_name());
        let lock = widgets::icon_button("system-lock-screen-symbolic", &["flat"], "Lock (Ctrl+L)");
        let sidebar_header = adw::HeaderBar::new();
        sidebar_header.set_title_widget(Some(&title));
        sidebar_header.pack_end(&lock);
        let sidebar = widgets::toolbar(&widgets::vertical_scroller(&places), &sidebar_header);
        let banner = adw::Banner::new("Server unreachable \u{2014} showing what was saved");
        banner.set_button_label(Some("Retry"));
        let content = adw::NavigationView::new();
        let content_toolbar = adw::ToolbarView::new();
        content_toolbar.set_content(Some(&content));
        content_toolbar.add_top_bar(&banner);
        let split = adw::NavigationSplitView::new();
        split.set_sidebar(Some(&adw::NavigationPage::new(&sidebar, "jellymc")));
        split.set_content(Some(&adw::NavigationPage::new(&content_toolbar, "Home")));
        split.set_min_sidebar_width(200.0);
        split.set_max_sidebar_width(260.0);
        split.set_sidebar_width_fraction(0.2);

        let shell = Rc::new_cyclic(|this| Self {
            root: split,
            window,
            content,
            places,
            place_ids: RefCell::default(),
            current: RefCell::default(),
            home: RefCell::default(),
            pages: RefCell::default(),
            shortcuts: RefCell::default(),
            this: this.clone(),
        });

        let lock_app = app.clone();
        lock.connect_clicked(move |_| lock_app.lock().lock_now());
        let watched = app.clone();
        runtime::watch(&lock, &[app.lock().observers()], move |lock| {
            lock.set_visible(watched.lock().snapshot().is_enabled);
        });
        let retry = app.clone();
        banner.connect_button_clicked(move |_| {
            let app = retry.clone();
            runtime::fire(async move { app.reconnect().await });
        });
        let weak = shell.this.clone();
        runtime::watch(&shell.root, &[app.observers(), app.home().observers()], move |_| {
            let Some(shell) = weak.upgrade() else {
                return;
            };
            let snapshot = shell.window.app.snapshot();
            title.set_subtitle(&snapshot.server_name());
            banner.set_revealed(snapshot.is_offline);
            shell.build_places(&shell.window.app.home().snapshot().libraries);
        });
        let weak = shell.this.clone();
        shell.content.connect_popped(move |_, popped| {
            if let Some(shell) = weak.upgrade() {
                shell
                    .pages
                    .borrow_mut()
                    .retain(|(page, _)| page.as_ref() != Some(popped));
            }
        });
        let weak = shell.this.clone();
        shell.places.connect_row_activated(move |_, row| {
            let Some(shell) = weak.upgrade() else {
                return;
            };
            let id = shell.place_ids.borrow().get(row.index() as usize).cloned();
            if let Some(id) = id {
                shell.select(&id);
            }
        });
        shell.select("home");
        if let Some(client) = app.client() {
            let home = app.home().clone();
            runtime::fire(async move { home.load(&client, false).await });
        }
        shell.install_shortcuts();
        shell
    }

    pub fn app(&self) -> &Arc<AppState> {
        &self.window.app
    }

    fn install_shortcuts(&self) {
        let keys = gtk::EventControllerKey::new();
        let weak = self.this.clone();
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            let Some(shell) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let control = modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK);
            use gtk::gdk::Key;
            match (key, control) {
                (Key::f, true) | (Key::slash, false) | (Key::KP_Divide, false) => shell.select("search"),
                (Key::r, true) | (Key::F5, false) => {
                    if let Some(client) = shell.app().client() {
                        let home = shell.app().home().clone();
                        runtime::fire(async move { home.load(&client, true).await });
                    }
                    shell.refresh_visible();
                }
                (Key::comma, true) => shell.select("settings"),
                (Key::l, true) if shell.app().lock().snapshot().is_enabled => shell.app().lock().lock_now(),
                (Key::q, true) => shell.window.application.quit(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.window.window.add_controller(keys.clone());
        *self.shortcuts.borrow_mut() = Some(keys);
    }

    pub fn detach(&self) {
        if let Some(keys) = self.shortcuts.borrow_mut().take() {
            self.window.window.remove_controller(&keys);
        }
    }

    fn build_places(&self, libraries: &[BaseItem]) {
        let mut ids = vec!["home".to_string(), "search".to_string()];
        ids.extend(libraries.iter().map(|library| library.id.clone()));
        ids.extend(["downloads".to_string(), "settings".to_string()]);
        if *self.place_ids.borrow() == ids {
            return;
        }
        *self.place_ids.borrow_mut() = ids.clone();
        self.places.remove_all();
        let row = |title: &str, icon: &str| {
            let content = widgets::hbox(
                12,
                &[
                    gtk::Image::from_icon_name(icon).upcast_ref(),
                    widgets::label(title, &[]).upcast_ref(),
                ],
            );
            widgets::margins(content.clone(), 8, 8, 6, 6);
            self.places.append(&content);
        };
        row("Home", "go-home-symbolic");
        row("Search", "system-search-symbolic");
        for library in libraries {
            row(&library.title(), icon_for(library.collection_type.as_deref()));
        }
        row("Downloads", "folder-download-symbolic");
        row("Settings", "emblem-system-symbolic");
        self.mark_selected();
    }

    fn mark_selected(&self) {
        let current = self.current.borrow().clone();
        let index = current.and_then(|current| self.place_ids.borrow().iter().position(|id| *id == current));
        match index.and_then(|index| self.places.row_at_index(index as i32)) {
            Some(row) => self.places.select_row(Some(&row)),
            None => self.places.select_row(None::<&gtk::ListBoxRow>),
        }
    }

    pub fn select(&self, id: &str) {
        *self.current.borrow_mut() = Some(id.to_string());
        self.mark_selected();
        let Some(shell) = self.this.upgrade() else {
            return;
        };
        self.pages.borrow_mut().clear();
        let page = match id {
            "home" => {
                let home = HomePage::new(&shell);
                let page = adw::NavigationPage::with_tag(&home.root, "Home", "home");
                *self.home.borrow_mut() = Some(home);
                page
            }
            "search" => {
                let search = SearchPage::new(&shell);
                let page = adw::NavigationPage::with_tag(&search.root, "Search", "search");
                self.keep(search);
                page
            }
            "downloads" => {
                let downloads = DownloadsPage::new(&shell);
                let page = adw::NavigationPage::with_tag(&downloads.root, "Downloads", "downloads");
                self.keep(downloads);
                page
            }
            "settings" => {
                let settings = SettingsPage::new(&shell);
                let page = adw::NavigationPage::with_tag(&settings.root, "Settings", "settings");
                self.keep(settings);
                let generation = self.app().snapshot().settings_generation;
                let weak = self.this.clone();
                runtime::watch(&page, &[self.app().observers()], move |_| {
                    let Some(shell) = weak.upgrade() else {
                        return;
                    };
                    let changed = shell.app().snapshot().settings_generation != generation;
                    if changed && shell.current.borrow().as_deref() == Some("settings") {
                        let weak = shell.this.clone();
                        glib::idle_add_local_once(move || {
                            if let Some(shell) = weak.upgrade() {
                                shell.select("settings");
                            }
                        });
                    }
                });
                page
            }
            _ => {
                let libraries = self.app().home().snapshot().libraries;
                let Some(library) = libraries.into_iter().find(|library| library.id == id) else {
                    return;
                };
                let view = LibraryPage::new(&shell, &library);
                let page = adw::NavigationPage::new(&view.root, &library.title());
                self.keep(view);
                page
            }
        };
        self.content.replace(&[page]);
        self.root.set_show_content(true);
    }

    fn keep<T: 'static>(&self, page: Rc<T>) {
        self.pages.borrow_mut().push((None, page));
    }

    pub fn open(&self, item: &BaseItem) {
        let Some(shell) = self.this.upgrade() else {
            return;
        };
        let kind = item.item_type.as_ref().map(|kind| kind.0.as_str()).unwrap_or_default();
        let detail = [
            ItemKind::EPISODE,
            ItemKind::MOVIE,
            ItemKind::VIDEO,
            ItemKind::TRAILER,
            ItemKind::SERIES,
            ItemKind::SEASON,
            ItemKind::BOX_SET,
            ItemKind::PLAYLIST,
            ItemKind::FOLDER,
            ItemKind::PERSON,
        ];
        if detail.contains(&kind) {
            let page = ItemPage::new(&shell, item);
            self.push(&page.root, &item.title(), page.clone());
        } else if kind == ItemKind::COLLECTION_FOLDER || kind == ItemKind::USER_VIEW {
            let page = LibraryPage::new(&shell, item);
            self.push(&page.root, &item.title(), page.clone());
        } else if is_video(item) {
            self.window.play(item, Default::default());
        } else {
            let page = ItemPage::new(&shell, item);
            self.push(&page.root, &item.title(), page.clone());
        }
    }

    pub fn open_browse(&self, browse: &Browse) {
        let Some(shell) = self.this.upgrade() else {
            return;
        };
        let page = BrowsePage::new(&shell, browse);
        self.push(&page.root, &browse.title, page.clone());
    }

    fn push<T: 'static>(&self, child: &impl IsA<gtk::Widget>, title: &str, owner: Rc<T>) {
        let page = adw::NavigationPage::new(child, title);
        self.pages.borrow_mut().push((Some(page.clone()), owner));
        self.content.push(&page);
    }

    pub fn refresh_visible(&self) {
        if self.current.borrow().as_deref() == Some("home")
            && let Some(home) = self.home.borrow().clone()
        {
            home.refresh();
        }
    }
}

pub fn icon_for(collection_type: Option<&str>) -> &'static str {
    match collection_type {
        Some("movies") => "camera-video-symbolic",
        Some("tvshows") => "video-display-symbolic",
        Some("boxsets") => "view-grid-symbolic",
        Some("playlists") => "view-list-symbolic",
        Some("homevideos" | "photos") => "image-x-generic-symbolic",
        Some("livetv") => "network-wireless-symbolic",
        _ => "folder-symbolic",
    }
}
