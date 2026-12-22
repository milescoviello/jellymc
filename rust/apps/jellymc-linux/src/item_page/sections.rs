use std::rc::Rc;

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::artwork;
use jellymc_core::client::JellyfinClient;
use jellymc_core::downloads::DownloadState;
use jellymc_core::json;
use jellymc_core::library::{CardStyle, is_kind};
use jellymc_core::models::{BaseItem, ItemKind};
use jellymc_core::presentation::{self, Unwatched};
use jellymc_core::profiles::PlayerKind;
use libadwaita as adw;
use libadwaita::prelude::*;

use super::ItemPage;
use crate::cards::{self, CardRow};
use crate::menu::{self, Menu};
use crate::shell::Shell;
use crate::window::PlayRequest;
use crate::{dialogs, images, item_menu, runtime, widgets};

impl ItemPage {
    pub(super) fn render_seasons(&self, shell: &Rc<Shell>, client: &JellyfinClient) {
        let list = self.model.snapshot().seasons;
        let key: Vec<String> = list
            .iter()
            .map(|season| {
                let unplayed = season
                    .user_data
                    .as_ref()
                    .and_then(|data| data.unplayed_item_count)
                    .unwrap_or(-1);
                format!("{}:{unplayed}", season.id)
            })
            .collect();
        if *self.shown_seasons.borrow() == key {
            return;
        }
        *self.shown_seasons.borrow_mut() = key;
        widgets::clear(&self.seasons);
        if list.is_empty() {
            return;
        }
        let title = format!("{} Season{}", list.len(), if list.len() == 1 { "" } else { "s" });
        let row = CardRow::new(
            &title,
            CardStyle::Poster,
            true,
            None,
            item_menu::opener(shell),
            Some(item_menu::menu_for(shell)),
        );
        row.show(&list, client);
        self.seasons.append(&row.root);
    }

    pub(super) fn render_episodes(&self, shell: &Rc<Shell>, client: &JellyfinClient) {
        let list = self.model.snapshot().episodes;
        let key: Vec<String> = list
            .iter()
            .map(|episode| {
                let position = episode
                    .user_data
                    .as_ref()
                    .and_then(|data| data.playback_position_ticks)
                    .unwrap_or(0);
                format!("{}:{}:{position}", episode.id, episode.is_played())
            })
            .collect();
        if *self.shown_episodes.borrow() == key {
            return;
        }
        *self.shown_episodes.borrow_mut() = key;
        self.episodes.remove_all();
        self.episodes.set_visible(!list.is_empty());
        *self.episode_items.borrow_mut() = list.clone();
        for episode in &list {
            let still = widgets::picture();
            still.set_size_request(240, 135);
            still.add_css_class("card-art");
            images::show(&still, artwork::primary(episode, client, 480).as_ref());
            let progress = widgets::progress();
            progress.set_fraction(episode.progress().unwrap_or(0.0));
            progress.set_visible(episode.progress().is_some());
            progress.set_valign(gtk::Align::End);
            let corner = widgets::unwatched_corner(22);
            corner.set_visible(presentation::unwatched(episode) == Unwatched::Mark);
            let art = gtk::Overlay::new();
            art.set_child(Some(&still));
            art.add_overlay(&widgets::margins(progress, 0, 6, 8, 8));
            art.add_overlay(&corner);
            art.set_overflow(gtk::Overflow::Hidden);
            art.add_css_class("card-art");
            let number = episode
                .index_number
                .map(|number| format!("{number}. "))
                .unwrap_or_default();
            let runtime_label = episode.runtime().map(json::runtime).unwrap_or_default();
            let title_row = widgets::hbox(
                8,
                &[
                    widgets::ellipsized(widgets::label(&format!("{number}{}", episode.title()), &["heading"]))
                        .upcast_ref(),
                    widgets::spacer().upcast_ref(),
                    widgets::label(&runtime_label, &["dim-label", "caption"]).upcast_ref(),
                ],
            );
            let summary = widgets::label(
                &episode
                    .overview
                    .as_deref()
                    .map(presentation::plain_text)
                    .unwrap_or_default(),
                &["dim-label"],
            );
            summary.set_wrap(true);
            summary.set_lines(3);
            summary.set_ellipsize(gtk::pango::EllipsizeMode::End);
            let text = widgets::vbox(6, &[title_row.upcast_ref(), summary.upcast_ref()]);
            text.set_valign(gtk::Align::Center);
            text.set_hexpand(true);
            let row = widgets::margin(widgets::hbox(18, &[art.upcast_ref(), text.upcast_ref()]), 10);
            let (weak, target, shell_weak) = (self.this.clone(), episode.clone(), Rc::downgrade(shell));
            menu::context_menu(&row, move || {
                let page = weak.upgrade()?;
                let play_title = if target.resume_seconds() > 0.0 {
                    "Resume"
                } else {
                    "Play"
                };
                let watched_title = if target.is_played() {
                    "Mark as Unwatched"
                } else {
                    "Mark as Watched"
                };
                let (resume, again, info, mark) = (
                    page.this.clone(),
                    page.this.clone(),
                    shell_weak.clone(),
                    page.model.clone(),
                );
                let (first, second, third, fourth) = (target.clone(), target.clone(), target.clone(), target.clone());
                Some(Menu::new(vec![
                    vec![
                        menu::action(play_title, move || {
                            if let Some(page) = resume.upgrade() {
                                page.play(&first, None, Vec::new());
                            }
                        }),
                        menu::action("Play from Beginning", move || {
                            if let Some(page) = again.upgrade() {
                                page.play(&second, Some(0.0), Vec::new());
                            }
                        }),
                        menu::action("More Info", move || {
                            if let Some(shell) = info.upgrade() {
                                shell.open(&third);
                            }
                        }),
                    ],
                    vec![menu::action(watched_title, move || {
                        let (model, episode) = (mark.clone(), fourth.clone());
                        runtime::fire(async move { model.set_episode_played(&episode, !episode.is_played()).await });
                    })],
                ]))
            });
            self.episodes.append(&row);
        }
    }

    pub(super) fn render_children(&self, shell: &Rc<Shell>, item: &BaseItem, client: &JellyfinClient) {
        let list = self.model.snapshot().children;
        let key: Vec<String> = list.iter().map(|child| child.id.clone()).collect();
        if *self.shown_children.borrow() == key {
            return;
        }
        *self.shown_children.borrow_mut() = key;
        widgets::clear(&self.children);
        if list.is_empty() {
            return;
        }
        let title = if is_kind(item, ItemKind::PERSON) {
            "Filmography".to_string()
        } else {
            format!("{} Item{}", list.len(), if list.len() == 1 { "" } else { "s" })
        };
        let row = CardRow::new(
            &title,
            CardStyle::Poster,
            false,
            None,
            item_menu::opener(shell),
            Some(item_menu::menu_for(shell)),
        );
        row.show(&list, client);
        self.children.append(&row.root);
    }

    pub(super) fn render_extras(&self, shell: &Rc<Shell>, item: &BaseItem, client: &JellyfinClient) {
        let snapshot = self.model.snapshot();
        let people = presentation::cast_and_crew(item);
        let ids = |items: &[BaseItem]| items.iter().map(|item| item.id.clone()).collect::<String>();
        let key = format!(
            "{}|{}|{}",
            people.iter().map(|person| person.id.clone()).collect::<String>(),
            ids(&snapshot.extras),
            ids(&snapshot.similar)
        );
        if *self.shown_extras.borrow() == key {
            return;
        }
        *self.shown_extras.borrow_mut() = key;
        widgets::clear(&self.extra);
        if !people.is_empty() {
            self.extra
                .append(&cards::cast_row(&people, client, item_menu::opener(shell)));
        }
        if !snapshot.extras.is_empty() {
            let window = shell.window.clone();
            let row = CardRow::new(
                "Extras",
                CardStyle::Landscape,
                false,
                None,
                Rc::new(move |extra| window.play(extra, PlayRequest::default())),
                None,
            );
            row.show(&snapshot.extras, client);
            self.extra.append(&row.root);
        }
        if !snapshot.similar.is_empty() {
            let row = CardRow::new(
                "More Like This",
                CardStyle::Poster,
                false,
                None,
                item_menu::opener(shell),
                Some(item_menu::menu_for(shell)),
            );
            row.show(&snapshot.similar, client);
            self.extra.append(&row.root);
        }
    }

    pub(super) fn render_info(&self, item: &BaseItem) {
        widgets::clear(&self.info);
        let version = self.choices.borrow().version.clone();
        let sources = item.media_sources.clone().unwrap_or_default();
        let Some(source) = sources
            .iter()
            .find(|source| Some(&source.id) == version.as_ref())
            .or(sources.first())
        else {
            return;
        };
        let group = adw::PreferencesGroup::new();
        group.set_title("Media Info");
        for (title, value) in presentation::media_rows(source) {
            let row = adw::ActionRow::new();
            row.set_title(&title);
            row.set_subtitle(&value);
            group.add(&row);
        }
        self.info.append(&group);
    }
}

pub(super) fn download_button(shell: &Rc<Shell>, item: &BaseItem) -> gtk::Button {
    let downloads = shell.app().downloads().clone();
    let record = downloads.record(&item.id);
    let id = item.id.clone();
    match record.map(|record| (record.state.clone(), record.progress)) {
        Some((DownloadState::Done, _)) => {
            let button = widgets::icon_button(
                "emblem-ok-symbolic",
                &["circular", "played-on"],
                "Downloaded. Click to remove.",
            );
            let title = item.title();
            button.connect_clicked(move |_| {
                let (downloads, id) = (downloads.clone(), id.clone());
                dialogs::alert(
                    "Remove the download?",
                    Some(&title),
                    &[
                        dialogs::response("cancel", "Cancel", adw::ResponseAppearance::Default),
                        dialogs::response("remove", "Remove", adw::ResponseAppearance::Destructive),
                    ],
                    None,
                    None,
                    move |response| {
                        if response == "remove" {
                            downloads.remove(&id);
                        }
                    },
                );
            });
            button
        }
        Some((DownloadState::Queued | DownloadState::Downloading, progress)) => {
            let percent = (progress * 100.0) as i64;
            let button = widgets::button(Some(&format!("{percent}%")), Some("process-stop-symbolic"), &["pill"]);
            button.set_tooltip_text(Some("Downloading. Click to cancel."));
            button.connect_clicked(move |_| downloads.remove(&id));
            button
        }
        Some((DownloadState::Failed(_), _)) => {
            let button = widgets::icon_button("view-refresh-symbolic", &["circular"], "Retry Download");
            button.connect_clicked(move |_| downloads.retry(&id));
            button
        }
        None => {
            let button = widgets::icon_button("folder-download-symbolic", &["circular"], "Download");
            let target = item.clone();
            button.connect_clicked(move |_| {
                let (downloads, target) = (downloads.clone(), target.clone());
                runtime::fire(async move { downloads.download_for(target, PlayerKind::Mpv).await });
            });
            button
        }
    }
}
