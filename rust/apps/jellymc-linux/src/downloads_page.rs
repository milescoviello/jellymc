use std::cell::RefCell;
use std::rc::{Rc, Weak};

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::artwork;
use jellymc_core::downloads::{DownloadRecord, DownloadState};
use jellymc_core::json;
use libadwaita as adw;
use url::Url;

use crate::shell::Shell;
use crate::window::PlayRequest;
use crate::{images, runtime, widgets};

pub struct DownloadsPage {
    pub root: adw::ToolbarView,
    shell: Weak<Shell>,
    list: gtk::ListBox,
    shown: RefCell<Vec<String>>,
}

impl DownloadsPage {
    pub fn new(shell: &Rc<Shell>) -> Rc<Self> {
        let downloads = shell.app().downloads().clone();
        let summary = widgets::label("", &["dim-label"]);
        let empty = widgets::status_page(
            "folder-download-symbolic",
            "No Downloads",
            Some("Download films and episodes from their pages to watch them without the server."),
        );
        let list = gtk::ListBox::new();
        list.add_css_class("boxed-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        let stack = widgets::stack();
        stack.add_named(
            &widgets::vertical_scroller(&widgets::clamp(&widgets::margin(list.clone(), 24), 1000, 600)),
            Some("list"),
        );
        stack.add_named(&empty, Some("empty"));
        let header = widgets::header(Some(&widgets::window_title("Downloads")));
        header.pack_end(&summary);
        let root = widgets::toolbar(&stack, &header);
        let page = Rc::new(Self {
            root,
            shell: Rc::downgrade(shell),
            list,
            shown: RefCell::default(),
        });
        let (weak, watched) = (Rc::downgrade(&page), downloads.clone());
        runtime::watch(&stack, &[downloads.observers()], move |stack| {
            let Some(page) = weak.upgrade() else {
                return;
            };
            let records = watched.all();
            stack.set_visible_child_name(if records.is_empty() { "empty" } else { "list" });
            summary.set_text(&json::byte_count(watched.total_bytes()));
            page.show(&records);
        });
        page
    }

    fn show(&self, records: &[DownloadRecord]) {
        let key: Vec<String> = records
            .iter()
            .map(|record| {
                format!(
                    "{}:{:?}:{}",
                    record.id(),
                    record.state,
                    (record.progress * 100.0) as i64
                )
            })
            .collect();
        if *self.shown.borrow() == key {
            return;
        }
        *self.shown.borrow_mut() = key;
        self.list.remove_all();
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let downloads = shell.app().downloads().clone();
        for record in records {
            let item = record.item.clone();
            let art = widgets::picture();
            art.set_size_request(160, 90);
            art.add_css_class("card-art");
            if let Some(saved) = downloads
                .art_path(record)
                .and_then(|path| Url::from_file_path(path).ok())
            {
                images::show(&art, Some(&saved));
            } else if let Some(client) = shell.app().client() {
                images::show(&art, artwork::landscape(&item, &client, 160).as_ref());
            }
            let progress = gtk::ProgressBar::new();
            progress.set_fraction(record.progress);
            progress.set_visible(record.state == DownloadState::Downloading);
            let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            if record.is_done() {
                let play = widgets::icon_button(
                    "media-playback-start-symbolic",
                    &["circular", "suggested-action"],
                    "Play",
                );
                play.set_valign(gtk::Align::Center);
                let (window, target) = (shell.window.clone(), item.clone());
                play.connect_clicked(move |_| window.play(&target, PlayRequest::default()));
                buttons.append(&play);
            }
            if matches!(record.state, DownloadState::Failed(_)) {
                let retry = widgets::icon_button("view-refresh-symbolic", &["circular", "flat"], "Retry");
                retry.set_valign(gtk::Align::Center);
                let (store, id) = (downloads.clone(), item.id.clone());
                retry.connect_clicked(move |_| store.retry(&id));
                buttons.append(&retry);
            }
            let tooltip = if record.is_done() { "Remove" } else { "Cancel" };
            let remove = widgets::icon_button("user-trash-symbolic", &["circular", "flat"], tooltip);
            remove.set_valign(gtk::Align::Center);
            let (store, id) = (downloads.clone(), item.id.clone());
            remove.connect_clicked(move |_| store.remove(&id));
            buttons.append(&remove);
            let art_clamp = widgets::clamp(&art, 160, 160);
            art_clamp.set_valign(gtk::Align::Center);
            let text = widgets::vbox(
                6,
                &[
                    widgets::ellipsized(widgets::label(&record.title(), &["heading"])).upcast_ref(),
                    widgets::ellipsized(widgets::label(&record.status(), &["dim-label", "caption"])).upcast_ref(),
                    progress.upcast_ref(),
                ],
            );
            text.set_valign(gtk::Align::Center);
            text.set_hexpand(true);
            let row = widgets::margin(
                widgets::hbox(16, &[art_clamp.upcast_ref(), text.upcast_ref(), buttons.upcast_ref()]),
                10,
            );
            self.list.append(&row);
        }
    }
}
