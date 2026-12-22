use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::home::HomeModel;
use jellymc_core::library::HomeRow;
use libadwaita as adw;

use crate::cards::CardRow;
use crate::shell::Shell;
use crate::{item_menu, runtime, widgets};

pub struct HomePage {
    pub root: adw::ToolbarView,
    shell: Weak<Shell>,
    rows: gtk::Box,
    built: RefCell<HashMap<String, Rc<CardRow>>>,
    order: RefCell<Vec<String>>,
}

impl HomePage {
    pub fn new(shell: &Rc<Shell>) -> Rc<Self> {
        let empty = widgets::status_page(
            "video-display-symbolic",
            "Nothing here yet",
            Some("Libraries the server shares with you show up here."),
        );
        let rows = gtk::Box::new(gtk::Orientation::Vertical, 30);
        let stack = widgets::stack();
        stack.add_named(&widgets::centered(widgets::spinner(40)), Some("loading"));
        stack.add_named(
            &widgets::vertical_scroller(&widgets::margins(rows.clone(), 20, 30, 0, 0)),
            Some("rows"),
        );
        stack.add_named(&empty, Some("empty"));
        let reload = widgets::icon_button("view-refresh-symbolic", &["flat"], "Refresh");
        let header = widgets::header(Some(&widgets::window_title("Home")));
        header.pack_end(&reload);
        let root = widgets::toolbar(&stack, &header);
        let page = Rc::new(Self {
            root,
            shell: Rc::downgrade(shell),
            rows,
            built: RefCell::default(),
            order: RefCell::default(),
        });
        let weak = Rc::downgrade(&page);
        reload.connect_clicked(move |_| {
            if let Some(page) = weak.upgrade() {
                page.refresh();
            }
        });
        let app = shell.app().clone();
        let watched = app.clone();
        let weak = Rc::downgrade(&page);
        runtime::watch(
            &stack,
            &[app.home().observers(), app.observers(), app.downloads().observers()],
            move |stack| {
                let app = &watched;
                let Some(page) = weak.upgrade() else {
                    return;
                };
                let model = app.home().snapshot();
                let offline = app.snapshot().is_offline;
                let mut rows = model.rows.clone();
                if rows.is_empty() && offline {
                    rows = HomeModel::offline_rows(&app.downloads().all(), app.outbox());
                }
                if rows.is_empty() {
                    let name = if model.is_loading {
                        "loading"
                    } else if model.error.is_some() || !model.libraries.is_empty() {
                        "empty"
                    } else {
                        "loading"
                    };
                    stack.set_visible_child_name(name);
                    if offline {
                        empty.set_title("Can\u{2019}t Reach the Server");
                        empty.set_description(Some("Downloads play without it. It will be tried again on its own."));
                    } else if let Some(error) = &model.error {
                        empty.set_title("Couldn\u{2019}t Load");
                        empty.set_description(Some(error));
                    }
                } else {
                    stack.set_visible_child_name("rows");
                    page.show(&rows);
                }
            },
        );
        page
    }

    pub fn refresh(&self) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        if let Some(client) = shell.app().client() {
            let home = shell.app().home().clone();
            runtime::fire(async move { home.load(&client, true).await });
        }
    }

    fn show(&self, home_rows: &[HomeRow]) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let Some(client) = shell.app().client() else {
            return;
        };
        let ids: Vec<String> = home_rows.iter().map(|row| row.id.clone()).collect();
        if *self.order.borrow() != ids {
            widgets::clear(&self.rows);
            let mut built = self.built.borrow_mut();
            built.clear();
            for row in home_rows {
                let more = row.see_all.clone().map(|browse| {
                    let weak = Rc::downgrade(&shell);
                    Rc::new(move || {
                        if let Some(shell) = weak.upgrade() {
                            shell.open_browse(&browse);
                        }
                    }) as Rc<dyn Fn()>
                });
                let card = CardRow::new(
                    &row.title,
                    row.style,
                    false,
                    more,
                    item_menu::opener(&shell),
                    Some(item_menu::menu_for(&shell)),
                );
                self.rows.append(&card.root);
                built.insert(row.id.clone(), card);
            }
            *self.order.borrow_mut() = ids;
        }
        let built = self.built.borrow();
        for row in home_rows {
            if let Some(card) = built.get(&row.id) {
                card.show(&row.items, &client);
            }
        }
    }
}
