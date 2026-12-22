use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::Arc;

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::artwork;
use jellymc_core::client::RemoteTracks;
use jellymc_core::item::ItemModel;
use jellymc_core::library::{is_kind, is_video};
use jellymc_core::models::{BaseItem, ItemKind, RemoteSession};
use jellymc_core::presentation;
use jellymc_core::profiles::PlayerKind;
use libadwaita as adw;

use crate::menu::{self, Menu};
use crate::shell::Shell;
use crate::window::PlayRequest;
use crate::{dialogs, images, runtime, widgets};

mod sections;
use sections::download_button;

#[derive(Default, Clone)]
struct Choices {
    audio: Option<i64>,
    subtitle: Option<Option<i64>>,
    version: Option<String>,
}

pub struct ItemPage {
    pub root: adw::ToolbarView,
    shell: Weak<Shell>,
    model: Arc<ItemModel>,
    backdrop: gtk::Picture,
    poster: widgets::FixedPicture,
    logo: gtk::Picture,
    parent: gtk::Button,
    title: gtk::Label,
    episode_line: gtk::Label,
    meta: gtk::Label,
    ratings: gtk::Box,
    genres: gtk::Label,
    actions: gtk::Box,
    tracks: gtk::Box,
    tagline: gtk::Label,
    overview: gtk::Label,
    credits: gtk::Grid,
    seasons: gtk::Box,
    episodes: gtk::ListBox,
    children: gtk::Box,
    extra: gtk::Box,
    info: gtk::Box,
    choices: RefCell<Choices>,
    shown_seasons: RefCell<Vec<String>>,
    shown_episodes: RefCell<Vec<String>>,
    shown_children: RefCell<Vec<String>>,
    shown_extras: RefCell<String>,
    remote_sessions: RefCell<Vec<RemoteSession>>,
    episode_items: RefCell<Vec<BaseItem>>,
    this: Weak<ItemPage>,
}

impl ItemPage {
    pub fn new(shell: &Rc<Shell>, item: &BaseItem) -> Rc<Self> {
        let app = shell.app().clone();
        let model = Arc::new(ItemModel::new(
            item.id.clone(),
            Some(item.clone()),
            &app.paths().cache,
            app.outbox().clone(),
        ));
        let backdrop = widgets::picture();
        backdrop.set_size_request(-1, 520);
        backdrop.set_hexpand(true);
        let poster = widgets::FixedPicture::new(220, 330);
        poster.root.add_css_class("detail-poster");
        poster.root.set_valign(gtk::Align::End);
        let logo = widgets::picture();
        logo.set_content_fit(gtk::ContentFit::Contain);
        logo.set_size_request(380, 110);
        logo.set_halign(gtk::Align::Start);
        let parent = widgets::button(Some(""), None, &["flat", "heading"]);
        parent.set_halign(gtk::Align::Start);
        let title = widgets::wrapping(widgets::label("", &["title-1"]));
        title.set_max_width_chars(34);
        let episode_line = widgets::wrapping(widgets::label("", &["title-4"]));
        let meta = widgets::wrapping(widgets::label("", &["dim-label"]));
        let ratings = gtk::Box::new(gtk::Orientation::Horizontal, 14);
        let genres = widgets::wrapping(widgets::label("", &["dim-label"]));
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let tracks = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let tagline = widgets::wrapping(widgets::label("", &["heading"]));
        let overview = widgets::wrapping(widgets::label("", &[]));
        overview.set_selectable(true);
        overview.set_max_width_chars(110);
        let credits = gtk::Grid::new();
        credits.set_row_spacing(4);
        credits.set_column_spacing(18);
        let seasons = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let episodes = gtk::ListBox::new();
        episodes.add_css_class("boxed-list");
        let children = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let extra = gtk::Box::new(gtk::Orientation::Vertical, 30);
        let info = gtk::Box::new(gtk::Orientation::Vertical, 12);

        let shade = gtk::Box::new(gtk::Orientation::Vertical, 0);
        shade.add_css_class("hero-shade");
        shade.set_hexpand(true);
        shade.set_vexpand(true);
        shade.set_can_target(false);
        let heading = widgets::vbox(
            8,
            &[
                parent.upcast_ref(),
                logo.upcast_ref(),
                title.upcast_ref(),
                episode_line.upcast_ref(),
                meta.upcast_ref(),
                ratings.upcast_ref(),
                genres.upcast_ref(),
                widgets::margins(actions.clone(), 10, 0, 0, 0).upcast_ref(),
                tracks.upcast_ref(),
            ],
        );
        heading.set_valign(gtk::Align::End);
        heading.set_hexpand(true);
        let lead = widgets::hbox(32, &[poster.root.upcast_ref(), heading.upcast_ref()]);
        lead.set_valign(gtk::Align::End);
        let hero = gtk::Overlay::new();
        hero.set_child(Some(&backdrop));
        hero.add_overlay(&shade);
        hero.add_overlay(&widgets::margins(lead, 0, 24, 36, 36));
        hero.set_size_request(-1, 520);

        let text = widgets::vbox(
            10,
            &[
                tagline.upcast_ref(),
                overview.upcast_ref(),
                widgets::margins(credits.clone(), 6, 0, 0, 0).upcast_ref(),
            ],
        );
        let body = widgets::vbox(
            26,
            &[
                hero.upcast_ref(),
                widgets::margins(text, 0, 0, 36, 36).upcast_ref(),
                seasons.upcast_ref(),
                widgets::margins(episodes.clone(), 0, 0, 36, 36).upcast_ref(),
                children.upcast_ref(),
                extra.upcast_ref(),
                widgets::margins(info.clone(), 0, 36, 36, 36).upcast_ref(),
            ],
        );
        let header = adw::HeaderBar::new();
        header.set_show_title(false);
        let root = widgets::toolbar(&widgets::vertical_scroller(&body), &header);
        root.set_extend_content_to_top_edge(true);
        root.set_top_bar_style(adw::ToolbarStyle::Flat);

        let page = Rc::new_cyclic(|this| Self {
            root,
            shell: Rc::downgrade(shell),
            model: model.clone(),
            backdrop,
            poster,
            logo,
            parent,
            title,
            episode_line,
            meta,
            ratings,
            genres,
            actions,
            tracks,
            tagline,
            overview,
            credits,
            seasons,
            episodes,
            children,
            extra,
            info,
            choices: RefCell::default(),
            shown_seasons: RefCell::default(),
            shown_episodes: RefCell::default(),
            shown_children: RefCell::default(),
            shown_extras: RefCell::default(),
            remote_sessions: RefCell::default(),
            episode_items: RefCell::default(),
            this: this.clone(),
        });
        let weak = page.this.clone();
        page.parent.connect_clicked(move |_| {
            if let Some(page) = weak.upgrade() {
                page.open_parent();
            }
        });
        let weak = page.this.clone();
        page.episodes.connect_row_activated(move |_, row| {
            let Some(page) = weak.upgrade() else {
                return;
            };
            let episode = page.episode_items.borrow().get(row.index() as usize).cloned();
            if let (Some(episode), Some(shell)) = (episode, page.shell.upgrade()) {
                shell.open(&episode);
            }
        });
        page.refresh_remote_sessions();
        let weak = page.this.clone();
        runtime::watch(
            &page.root,
            &[model.observers(), app.downloads().observers(), app.observers()],
            move |_| {
                if let Some(page) = weak.upgrade() {
                    page.render();
                }
            },
        );
        page.load();
        let generation = Cell::new(app.snapshot().data_generation);
        let weak = page.this.clone();
        runtime::watch(&page.root, &[app.observers()], move |_| {
            let Some(page) = weak.upgrade() else {
                return;
            };
            let Some(shell) = page.shell.upgrade() else {
                return;
            };
            let current = shell.app().snapshot().data_generation;
            if current != generation.replace(current) {
                page.load();
            }
        });
        page
    }

    fn load(&self) {
        let Some(client) = self.shell.upgrade().and_then(|shell| shell.app().client()) else {
            return;
        };
        let model = self.model.clone();
        runtime::fire(async move { model.load(&client).await });
    }

    fn render(&self) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let Some(client) = shell.app().client() else {
            return;
        };
        let snapshot = self.model.snapshot();
        let Some(item) = snapshot.item.clone() else {
            return;
        };
        let lead = snapshot.children.first();
        let backdrop = artwork::backdrop(&item, &client, 1920)
            .or_else(|| lead.and_then(|lead| artwork::backdrop(lead, &client, 1920)))
            .or_else(|| artwork::primary(&item, &client, 1280));
        images::show(&self.backdrop, backdrop.as_ref());
        let is_episode = is_kind(&item, ItemKind::EPISODE);
        let is_season = is_kind(&item, ItemKind::SEASON);
        let poster = if is_episode {
            self.poster.resize(300, 169);
            artwork::primary(&item, &client, 600)
        } else {
            self.poster.resize(220, 330);
            artwork::poster(&item, &client, 440)
        };
        images::show(&self.poster.picture, poster.as_ref());
        self.poster.root.set_visible(poster.is_some());
        match item.series_name.clone().filter(|_| is_episode || is_season) {
            Some(show) => {
                self.parent.set_label(&show);
                self.parent.set_visible(true);
            }
            None => self.parent.set_visible(false),
        }
        let logo = if is_episode || is_season {
            None
        } else {
            artwork::readable_logo(&item, &client, 420)
        };
        match &logo {
            Some(url) => {
                images::show(&self.logo, Some(url));
                self.logo.set_visible(true);
                self.title.set_visible(false);
                let (logo, title) = (self.logo.downgrade(), self.title.downgrade());
                images::load(url, move |texture| {
                    let dark = texture
                        .as_ref()
                        .and_then(images::lightness)
                        .is_some_and(|lightness| lightness < 0.25);
                    if let (true, Some(logo), Some(title)) = (dark, logo.upgrade(), title.upgrade()) {
                        logo.set_visible(false);
                        title.set_visible(true);
                    }
                });
            }
            None => {
                self.logo.set_visible(false);
                self.title.set_visible(true);
            }
        }
        self.title.set_text(&item.title());
        let episode_line: Vec<String> = [
            item.season_name.clone(),
            item.index_number.map(|number| format!("Episode {number}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        self.episode_line.set_text(&if is_episode {
            episode_line.join(" · ")
        } else {
            String::new()
        });
        self.episode_line.set_visible(is_episode);
        self.meta
            .set_text(&presentation::meta_line(&item, chrono::Utc::now(), !is_episode));
        widgets::clear(&self.ratings);
        let ratings = presentation::ratings(&item);
        for rating in &ratings {
            self.ratings.append(&widgets::label(rating, &["rating"]));
        }
        self.ratings.set_visible(!ratings.is_empty());
        let genres = item.genres.clone().unwrap_or_default();
        self.genres
            .set_text(&genres.iter().take(5).cloned().collect::<Vec<_>>().join(", "));
        self.genres.set_visible(!genres.is_empty());
        let tagline = item.taglines.as_ref().and_then(|taglines| taglines.first()).cloned();
        self.tagline.set_text(tagline.as_deref().unwrap_or_default());
        self.tagline.set_visible(tagline.is_some());
        self.overview.set_text(
            &item
                .overview
                .as_deref()
                .map(presentation::plain_text)
                .unwrap_or_default(),
        );
        self.overview.set_visible(item.overview.is_some());
        while let Some(child) = self.credits.first_child() {
            self.credits.remove(&child);
        }
        for (row, (title, names)) in presentation::credits(&item).into_iter().enumerate() {
            let heading = widgets::label(&title, &["credit-title"]);
            heading.set_halign(gtk::Align::Start);
            let names = widgets::wrapping(widgets::label(&names, &[]));
            names.set_halign(gtk::Align::Start);
            self.credits.attach(&heading, 0, row as i32, 1, 1);
            self.credits.attach(&names, 1, row as i32, 1, 1);
        }
        self.render_actions(&shell, &item);
        self.render_tracks(&shell, &item);
        self.render_seasons(&shell, &client);
        self.render_episodes(&shell, &client);
        self.render_children(&shell, &item, &client);
        self.render_extras(&shell, &item, &client);
        self.render_info(&item);
    }

    fn render_actions(&self, shell: &Rc<Shell>, item: &BaseItem) {
        widgets::clear(&self.actions);
        let snapshot = self.model.snapshot();
        let playable = snapshot.playable();
        if let Some(playable) = &playable {
            let label = presentation::play_label(playable, item);
            let play = widgets::button(
                Some(&label),
                Some("media-playback-start-symbolic"),
                &["suggested-action", "pill"],
            );
            let (weak, target) = (self.this.clone(), playable.clone());
            play.connect_clicked(move |_| {
                if let Some(page) = weak.upgrade() {
                    let queue = page.model.snapshot().queue_after_playable();
                    page.play(&target, None, queue);
                }
            });
            self.actions.append(&play);
            if playable.resume_seconds() > 0.0 {
                let again = widgets::icon_button("media-skip-backward-symbolic", &["circular"], "Play from Beginning");
                let (weak, target) = (self.this.clone(), playable.clone());
                again.connect_clicked(move |_| {
                    if let Some(page) = weak.upgrade() {
                        page.play(&target, Some(0.0), Vec::new());
                    }
                });
                self.actions.append(&again);
            }
            let (weak, target) = (self.this.clone(), playable.clone());
            let play_on = menu::menu_button("video-display-symbolic", None, &["circular"], move || {
                let Some(page) = weak.upgrade() else {
                    return Menu::new(Vec::new());
                };
                page.refresh_remote_sessions();
                let sessions = page.remote_sessions.borrow().clone();
                let choices = if sessions.is_empty() {
                    vec![menu::disabled("No other device is open")]
                } else {
                    sessions
                        .into_iter()
                        .map(|session| {
                            let (weak, target) = (page.this.clone(), target.clone());
                            let title = session.title();
                            menu::action(&title, move || {
                                if let Some(page) = weak.upgrade() {
                                    page.play_on(&target, &session);
                                }
                            })
                        })
                        .collect()
                };
                Menu::new(vec![choices])
            });
            play_on.set_tooltip_text(Some("Play On\u{2026}"));
            self.actions.append(&play_on);
        }
        if snapshot.can_shuffle() {
            let shuffle = widgets::icon_button("media-playlist-shuffle-symbolic", &["circular"], "Shuffle");
            let (model, window) = (self.model.clone(), shell.window.clone());
            shuffle.connect_clicked(move |_| {
                let (model, window) = (model.clone(), window.clone());
                runtime::run(async move { model.shuffled().await }, move |order| {
                    let mut order = order.into_iter();
                    if let Some(first) = order.next() {
                        window.play(
                            &first,
                            PlayRequest {
                                from: Some(0.0),
                                queue: order.collect(),
                                ..Default::default()
                            },
                        );
                    }
                });
            });
            self.actions.append(&shuffle);
        }
        let remote_trailer = item
            .remote_trailers
            .as_ref()
            .and_then(|trailers| trailers.first())
            .and_then(|trailer| trailer.url.clone())
            .filter(|url| url::Url::parse(url).is_ok());
        if let Some(url) = remote_trailer {
            let trailer = widgets::icon_button("video-x-generic-symbolic", &["circular"], "Play Trailer");
            trailer.connect_clicked(move |_| {
                gtk::UriLauncher::new(&url).launch(dialogs::window().as_ref(), None::<&gtk::gio::Cancellable>, |_| {});
            });
            self.actions.append(&trailer);
        } else if let Some(local) = snapshot
            .extras
            .iter()
            .find(|extra| is_kind(extra, ItemKind::TRAILER))
            .cloned()
        {
            let trailer = widgets::icon_button("video-x-generic-symbolic", &["circular"], "Play Trailer");
            let window = shell.window.clone();
            trailer.connect_clicked(move |_| window.play(&local, PlayRequest::default()));
            self.actions.append(&trailer);
        }
        if !is_kind(item, ItemKind::PERSON) && !is_kind(item, ItemKind::BOX_SET) {
            let tooltip = if item.is_played() {
                "Mark as Unwatched"
            } else {
                "Mark as Watched"
            };
            let played = widgets::icon_button("object-select-symbolic", &["circular"], tooltip);
            if item.is_played() {
                played.add_css_class("played-on");
            }
            let model = self.model.clone();
            played.connect_clicked(move |_| {
                let model = model.clone();
                runtime::fire(async move { model.toggle_played().await });
            });
            self.actions.append(&played);
        }
        let favourite_icon = if item.is_favorite() {
            "starred-symbolic"
        } else {
            "non-starred-symbolic"
        };
        let tooltip = if item.is_favorite() {
            "Remove from Favourites"
        } else {
            "Add to Favourites"
        };
        let favourite = widgets::icon_button(favourite_icon, &["circular"], tooltip);
        if item.is_favorite() {
            favourite.add_css_class("played-on");
        }
        let model = self.model.clone();
        favourite.connect_clicked(move |_| {
            let model = model.clone();
            runtime::fire(async move { model.toggle_favorite().await });
        });
        self.actions.append(&favourite);
        if is_video(item) && item.media_sources.is_some() {
            self.actions.append(&download_button(shell, item));
        }
        if is_kind(item, ItemKind::SEASON) && !snapshot.episodes.is_empty() {
            let episodes = snapshot.episodes.clone();
            let download = widgets::icon_button("folder-download-symbolic", &["circular"], "Download Season");
            let (downloads, window) = (shell.app().downloads().clone(), shell.window.clone());
            download.connect_clicked(move |_| {
                let (downloads, episodes) = (downloads.clone(), episodes.clone());
                let count = episodes.len();
                runtime::fire(async move { downloads.download_all(episodes, PlayerKind::Mpv).await });
                window.toast(&format!(
                    "Downloading {count} episode{}",
                    if count == 1 { "" } else { "s" }
                ));
            });
            self.actions.append(&download);
        }
    }

    fn render_tracks(&self, shell: &Rc<Shell>, item: &BaseItem) {
        widgets::clear(&self.tracks);
        let snapshot = self.model.snapshot();
        let choices = self.choices.borrow().clone();
        let sources = item.media_sources.clone().unwrap_or_default();
        let source = sources
            .iter()
            .find(|source| Some(&source.id) == choices.version.as_ref())
            .or(sources.first())
            .cloned();
        let (Some(source), true) = (
            source,
            snapshot.playable().is_some_and(|playable| playable.id == item.id),
        ) else {
            self.tracks.set_visible(false);
            return;
        };
        self.tracks.set_visible(true);
        let preferences = shell.app().snapshot().preferences;
        let (initial_audio, initial_subtitle) = preferences.initial_tracks(&source, Some(item));
        let audio = choices.audio.or(initial_audio);
        let subtitle = choices.subtitle.unwrap_or(initial_subtitle);
        if let Some(video) = source.video_stream() {
            let label = if sources.len() > 1 {
                source.name.clone().unwrap_or_else(|| video.label())
            } else {
                video.label()
            };
            let options: Vec<(String, String)> = sources
                .iter()
                .map(|candidate| {
                    let name = candidate
                        .name
                        .clone()
                        .or_else(|| candidate.video_stream().map(|video| video.label()))
                        .unwrap_or_else(|| candidate.id.clone());
                    (candidate.id.clone(), name)
                })
                .collect();
            let (weak, selected) = (self.this.clone(), source.id.clone());
            let button = menu::menu_button("video-display-symbolic", Some(&label), &["flat"], move || {
                let weak = weak.clone();
                Menu::new(vec![vec![menu::choice(
                    "Version",
                    options.clone(),
                    Some(selected.clone()),
                    move |id| {
                        if let Some(page) = weak.upgrade() {
                            *page.choices.borrow_mut() = Choices {
                                version: Some(id),
                                ..Default::default()
                            };
                            page.render();
                        }
                    },
                )]])
            });
            button.set_tooltip_text(Some("Video"));
            self.tracks.append(&button);
        }
        let audio_streams = source.audio_streams();
        if !audio_streams.is_empty() {
            let current = audio_streams
                .iter()
                .find(|stream| Some(stream.index) == audio)
                .map(|stream| stream.label())
                .unwrap_or_else(|| "Audio".into());
            let options: Vec<(String, String)> = audio_streams
                .iter()
                .map(|stream| (stream.index.to_string(), stream.label()))
                .collect();
            let weak = self.this.clone();
            let button = menu::menu_button("audio-volume-high-symbolic", Some(&current), &["flat"], move || {
                let weak = weak.clone();
                Menu::new(vec![vec![menu::choice(
                    "Audio",
                    options.clone(),
                    audio.map(|index| index.to_string()),
                    move |id| {
                        if let Some(page) = weak.upgrade() {
                            page.choices.borrow_mut().audio = id.parse().ok();
                            page.render();
                        }
                    },
                )]])
            });
            button.set_tooltip_text(Some("Audio"));
            self.tracks.append(&button);
        }
        let subtitles = source.subtitle_streams();
        let current = subtitle
            .and_then(|index| subtitles.iter().find(|stream| stream.index == index))
            .map(|stream| stream.label())
            .unwrap_or_else(|| "None".into());
        let mut options = vec![("off".to_string(), "None".to_string())];
        options.extend(
            subtitles
                .iter()
                .map(|stream| (stream.index.to_string(), stream.label())),
        );
        let weak = self.this.clone();
        let button = menu::menu_button("media-view-subtitles-symbolic", Some(&current), &["flat"], move || {
            let weak = weak.clone();
            Menu::new(vec![vec![menu::choice(
                "Subtitles",
                options.clone(),
                Some(subtitle.map_or_else(|| "off".into(), |index| index.to_string())),
                move |id| {
                    if let Some(page) = weak.upgrade() {
                        page.choices.borrow_mut().subtitle = Some(id.parse().ok());
                        page.render();
                    }
                },
            )]])
        });
        button.set_tooltip_text(Some("Subtitles"));
        self.tracks.append(&button);
    }

    fn open_parent(&self) {
        let Some(item) = self.model.snapshot().item else {
            return;
        };
        let (Some(series_id), Some(shell)) = (item.series_id.clone(), self.shell.upgrade()) else {
            return;
        };
        shell.open(&BaseItem {
            id: series_id,
            item_type: Some(ItemKind::new(ItemKind::SERIES)),
            name: item.series_name.clone(),
            ..Default::default()
        });
    }

    fn refresh_remote_sessions(&self) {
        let Some(client) = self.shell.upgrade().and_then(|shell| shell.app().client()) else {
            return;
        };
        let weak = self.this.clone();
        runtime::run(
            async move { client.remote_sessions().await.unwrap_or_default() },
            move |sessions| {
                if let Some(page) = weak.upgrade() {
                    *page.remote_sessions.borrow_mut() = sessions;
                }
            },
        );
    }

    fn is_this(&self, playable: &BaseItem) -> bool {
        self.model.snapshot().item.is_some_and(|item| item.id == playable.id)
    }

    fn play_on(&self, playable: &BaseItem, session: &RemoteSession) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let Some(client) = shell.app().client() else {
            return;
        };
        let choices = if self.is_this(playable) {
            self.choices.borrow().clone()
        } else {
            Choices::default()
        };
        let tracks = RemoteTracks {
            media_source_id: choices.version,
            audio_index: choices.audio,
            subtitle_index: choices.subtitle.flatten(),
        };
        let (id, session_id, start) = (playable.id.clone(), session.id.clone(), playable.resume_seconds());
        let device = session.device_name.clone().unwrap_or_else(|| "the other device".into());
        let window = shell.window.clone();
        runtime::run(
            async move { client.play(&id, &session_id, Some(start), tracks).await },
            move |result| match result {
                Ok(()) => window.toast(&format!("Playing on {device}")),
                Err(error) => window.toast(&format!("Couldn\u{2019}t play there: {}", error.message)),
            },
        );
    }

    fn play(&self, playable: &BaseItem, from: Option<f64>, queue: Vec<BaseItem>) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let choices = if self.is_this(playable) {
            self.choices.borrow().clone()
        } else {
            Choices::default()
        };
        shell.window.play(
            playable,
            PlayRequest {
                from,
                audio_index: choices.audio,
                subtitle_index: choices.subtitle.flatten(),
                media_source_id: choices.version,
                queue,
            },
        );
    }
}
