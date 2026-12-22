use std::cell::RefCell;
use std::rc::{Rc, Weak};

use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::search::SearchGroup;
use libadwaita as adw;

use crate::cards::CardRow;
use crate::shell::Shell;
use crate::{item_menu, runtime, widgets};

pub struct SearchPage {
    pub root: adw::ToolbarView,
    shell: Weak<Shell>,
    results: gtk::Box,
    rows: RefCell<Vec<Rc<CardRow>>>,
    shown: RefCell<Vec<String>>,
}

impl SearchPage {
    pub fn new(shell: &Rc<Shell>) -> Rc<Self> {
        let model = shell.app().search().clone();
        let entry = gtk::SearchEntry::new();
        entry.set_placeholder_text(Some("Films, shows, episodes, people"));
        entry.set_text(&model.snapshot().query);
        entry.set_size_request(420, -1);
        entry.set_search_delay(150);
        let searching = model.clone();
        entry.connect_search_changed(move |entry| searching.set_query(&entry.text()));
        let remembering = model.clone();
        entry.connect_activate(move |entry| {
            remembering.set_query(&entry.text());
            remembering.remember(None);
        });

        let empty = widgets::status_page(
            "system-search-symbolic",
            "Search your library",
            Some("Type at least two letters."),
        );
        let recent_list = gtk::ListBox::new();
        recent_list.add_css_class("boxed-list");
        let clear = widgets::button(Some("Clear"), None, &["flat"]);
        let clearing = model.clone();
        clear.connect_clicked(move |_| clearing.clear_recent());
        let recent_header = widgets::hbox(
            8,
            &[
                widgets::label("Recent Searches", &["heading"]).upcast_ref(),
                widgets::spacer().upcast_ref(),
                clear.upcast_ref(),
            ],
        );
        let recent = widgets::clamp(
            &widgets::margins(
                widgets::vbox(10, &[recent_header.upcast_ref(), recent_list.upcast_ref()]),
                24,
                24,
                0,
                0,
            ),
            560,
            600,
        );
        let results = gtk::Box::new(gtk::Orientation::Vertical, 28);
        let stack = widgets::stack();
        stack.add_named(
            &widgets::vertical_scroller(&widgets::margins(results.clone(), 20, 30, 0, 0)),
            Some("results"),
        );
        stack.add_named(&empty, Some("empty"));
        stack.add_named(&widgets::vertical_scroller(&recent), Some("recent"));
        let root = widgets::toolbar(&stack, &widgets::header(Some(&entry)));
        let page = Rc::new(Self {
            root,
            shell: Rc::downgrade(shell),
            results,
            rows: RefCell::default(),
            shown: RefCell::default(),
        });
        let (recent_entry, recent_model) = (entry.clone(), model.clone());
        recent_list.connect_row_activated(move |_, row| {
            let term = recent_model.snapshot().recent.get(row.index() as usize).cloned();
            if let Some(term) = term {
                recent_entry.set_text(&term);
                recent_model.set_query(&term);
            }
        });
        let (weak, watched) = (Rc::downgrade(&page), model.clone());
        runtime::watch(&stack, &[model.observers()], move |stack| {
            let Some(page) = weak.upgrade() else {
                return;
            };
            let snapshot = watched.snapshot();
            let groups = snapshot.groups();
            if snapshot.query.trim().is_empty() && !snapshot.recent.is_empty() {
                recent_list.remove_all();
                for term in &snapshot.recent {
                    let row = widgets::margin(
                        widgets::hbox(
                            12,
                            &[
                                gtk::Image::from_icon_name("document-open-recent-symbolic").upcast_ref(),
                                widgets::ellipsized(widgets::label(term, &[])).upcast_ref(),
                            ],
                        ),
                        12,
                    );
                    recent_list.append(&row);
                }
                stack.set_visible_child_name("recent");
            } else if groups.is_empty() {
                stack.set_visible_child_name("empty");
                if snapshot.query.chars().count() >= 2 && !snapshot.is_searching {
                    empty.set_title("No results");
                    empty.set_description(Some(&format!("Nothing matches \u{201c}{}\u{201d}.", snapshot.query)));
                } else {
                    empty.set_title("Search your library");
                    empty.set_description(Some("Type at least two letters."));
                }
            } else {
                stack.set_visible_child_name("results");
                page.show(&groups);
            }
        });
        let focus = entry.clone();
        glib::idle_add_local_once(move || {
            focus.grab_focus();
        });
        page
    }

    fn show(&self, groups: &[SearchGroup]) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let Some(client) = shell.app().client() else {
            return;
        };
        let key: Vec<String> = groups
            .iter()
            .map(|group| {
                format!(
                    "{}{}",
                    group.title,
                    group.items.iter().map(|item| item.id.as_str()).collect::<String>()
                )
            })
            .collect();
        if *self.shown.borrow() == key {
            return;
        }
        *self.shown.borrow_mut() = key;
        widgets::clear(&self.results);
        let mut rows = self.rows.borrow_mut();
        rows.clear();
        for group in groups {
            let (weak, search) = (Rc::downgrade(&shell), shell.app().search().clone());
            let row = CardRow::new(
                &group.title,
                group.style,
                false,
                None,
                Rc::new(move |item| {
                    search.remember(None);
                    if let Some(shell) = weak.upgrade() {
                        shell.open(item);
                    }
                }),
                Some(item_menu::menu_for(&shell)),
            );
            row.show(&group.items, &client);
            self.results.append(&row.root);
            rows.push(row);
        }
    }
}
