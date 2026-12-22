use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::browse::{GenresModel, LibraryModel, Narrowing, Resolution};
use jellymc_core::library::{Browse, HomeRow, kinds};
use jellymc_core::models::{BaseItem, ItemKind};
use jellymc_core::query::{Filter, Sort};
use libadwaita as adw;

use crate::cards::{CardGrid, CardRow};
use crate::menu::{self, Menu};
use crate::shell::{Shell, icon_for};
use crate::window::PlayRequest;
use crate::{item_menu, runtime, style, widgets};

pub struct LibraryPage {
    pub root: adw::ToolbarView,
    _views: Vec<Rc<dyn std::any::Any>>,
}

impl LibraryPage {
    pub fn new(shell: &Rc<Shell>, library: &BaseItem) -> Rc<Self> {
        let header = adw::HeaderBar::new();
        let collection = library.collection_type.as_deref();
        if collection != Some("movies") && collection != Some("tvshows") {
            let model = LibraryModel::for_library(library, &shell.app().paths().cache, runtime::handle());
            let grid = BrowseView::new(shell, model);
            header.set_title_widget(Some(&widgets::window_title(&library.title())));
            header.pack_end(&grid.count);
            header.pack_end(&grid.options);
            let root = widgets::toolbar(&grid.root, &header);
            return Rc::new(Self {
                root,
                _views: vec![grid],
            });
        }
        let stack = adw::ViewStack::new();
        let recommended = RecommendedView::new(shell, library);
        let model = LibraryModel::for_library(library, &shell.app().paths().cache, runtime::handle());
        let all = BrowseView::new(shell, model);
        stack.add_titled(&recommended.root, Some("recommended"), "Recommended");
        stack.add_titled(&all.root, Some("library"), "Library");
        let mut views: Vec<Rc<dyn std::any::Any>> = vec![recommended, all.clone()];
        if collection == Some("movies") {
            let collections = BrowseView::new(
                shell,
                LibraryModel::collections(&shell.app().paths().cache, runtime::handle()),
            );
            stack.add_titled(&collections.root, Some("collections"), "Collections");
            views.push(collections);
        }
        let categories = categories_view(shell, library);
        stack.add_titled(&categories, Some("categories"), "Categories");
        let switcher = adw::InlineViewSwitcher::new();
        switcher.set_stack(Some(&stack));
        switcher.set_display_mode(adw::InlineViewSwitcherDisplayMode::Labels);
        switcher.add_css_class("flat");
        header.set_title_widget(Some(&switcher));
        header.pack_end(&all.count);
        header.pack_end(&all.options);
        all.options.set_visible(false);
        all.count.set_visible(false);
        let (options, count) = (all.options.clone(), all.count.clone());
        stack.connect_visible_child_name_notify(move |stack| {
            let on = stack.visible_child_name().as_deref() == Some("library");
            options.set_visible(on);
            count.set_visible(on);
        });
        let root = widgets::toolbar(&stack, &header);
        Rc::new(Self { root, _views: views })
    }
}

pub struct BrowsePage {
    pub root: adw::ToolbarView,
    _view: Rc<BrowseView>,
}

impl BrowsePage {
    pub fn new(shell: &Rc<Shell>, browse: &Browse) -> Rc<Self> {
        let model = LibraryModel::new(browse.clone(), &shell.app().paths().cache, runtime::handle());
        let view = BrowseView::new(shell, model);
        let header = widgets::header(Some(&widgets::window_title(&browse.title)));
        header.pack_end(&view.count);
        header.pack_end(&view.options);
        let root = widgets::toolbar(&view.root, &header);
        Rc::new(Self { root, _view: view })
    }
}

pub struct BrowseView {
    pub root: gtk::Stack,
    pub options: gtk::Box,
    pub count: gtk::Label,
    _grid: Rc<CardGrid>,
}

fn options(pairs: impl IntoIterator<Item = (String, String)>) -> Vec<(String, String)> {
    let mut all = vec![("all".to_string(), "All".to_string())];
    all.extend(pairs);
    all
}

fn sort_menu(model: &Arc<LibraryModel>) -> Menu {
    let snapshot = model.snapshot();
    let (sorting, ordering) = (model.clone(), model.clone());
    Menu::new(vec![
        vec![menu::choice(
            "Sort By",
            Sort::ALL
                .iter()
                .map(|sort| (sort.raw().to_string(), sort.title().to_string()))
                .collect(),
            Some(snapshot.sort.raw().to_string()),
            move |id| {
                if let Some(sort) = Sort::ALL.into_iter().find(|sort| sort.raw() == id) {
                    sorting.set_sort(sort);
                }
            },
        )],
        vec![menu::toggle("Descending", snapshot.descending, move |on| {
            ordering.set_descending(on)
        })],
    ])
}

fn filter_menu(model: &Arc<LibraryModel>) -> Menu {
    let snapshot = model.snapshot();
    let narrowing = snapshot.narrowing.clone();
    let choices = snapshot.choices.clone();
    let change = |apply: Box<dyn Fn(&mut Narrowing, String)>| {
        let model = model.clone();
        move |id: String| {
            let mut narrowing = model.snapshot().narrowing;
            apply(&mut narrowing, id);
            model.set_narrowing(narrowing);
        }
    };
    let mut sections = vec![vec![menu::choice(
        "Show",
        options(
            Filter::ALL
                .iter()
                .map(|filter| (filter.raw().to_string(), filter.title().to_string())),
        ),
        Some(narrowing.filter.map_or("all", Filter::raw).to_string()),
        change(Box::new(|narrowing, id| {
            narrowing.filter = Filter::ALL.into_iter().find(|filter| filter.raw() == id);
        })),
    )]];
    let mut narrow = Vec::new();
    if let Some(genres) = choices.genres.clone().filter(|genres| !genres.is_empty()) {
        narrow.push(menu::choice(
            "Genre",
            options(genres.into_iter().map(|genre| (genre.clone(), genre))),
            Some(narrowing.genre.clone().unwrap_or_else(|| "all".into())),
            change(Box::new(|narrowing, id| narrowing.genre = (id != "all").then_some(id))),
        ));
    }
    let decades = choices.decades();
    if !decades.is_empty() {
        narrow.push(menu::choice(
            "Decade",
            options(decades.iter().map(|decade| (decade.to_string(), format!("{decade}s")))),
            Some(
                narrowing
                    .decade
                    .map_or_else(|| "all".into(), |decade| decade.to_string()),
            ),
            change(Box::new(|narrowing, id| narrowing.decade = id.parse().ok())),
        ));
    }
    if let Some(ratings) = choices.official_ratings.clone().filter(|ratings| !ratings.is_empty()) {
        narrow.push(menu::choice(
            "Content Rating",
            options(ratings.into_iter().map(|rating| (rating.clone(), rating))),
            Some(narrowing.content_rating.clone().unwrap_or_else(|| "all".into())),
            change(Box::new(|narrowing, id| {
                narrowing.content_rating = (id != "all").then_some(id)
            })),
        ));
    }
    narrow.push(menu::choice(
        "Resolution",
        options(
            Resolution::ALL
                .iter()
                .map(|resolution| (resolution.raw().to_string(), resolution.raw().to_string())),
        ),
        Some(narrowing.resolution.map_or("all", Resolution::raw).to_string()),
        change(Box::new(|narrowing, id| {
            narrowing.resolution = Resolution::ALL.into_iter().find(|resolution| resolution.raw() == id);
        })),
    ));
    sections.push(narrow);
    if model.active_filters() > 0 {
        let model = model.clone();
        sections.push(vec![menu::action("Clear Filters", move || model.clear_filters())]);
    }
    Menu::new(sections)
}

impl BrowseView {
    pub fn new(shell: &Rc<Shell>, model: Arc<LibraryModel>) -> Rc<Self> {
        let app = shell.app().clone();
        let client_app = app.clone();
        let grid = CardGrid::new(
            model.style(),
            Rc::new(move || client_app.client()),
            item_menu::opener(shell),
            Some(item_menu::menu_for(shell)),
        );
        let sort_model = model.clone();
        let sorting = menu::menu_button("view-sort-descending-symbolic", None, &["flat"], move || {
            sort_menu(&sort_model)
        });
        sorting.set_tooltip_text(Some("Sort"));
        let filter_model = model.clone();
        let filtering = menu::menu_button("jellymc-filter-symbolic", None, &["flat"], move || {
            filter_menu(&filter_model)
        });
        filtering.set_tooltip_text(Some("Filter"));
        let shuffle = widgets::icon_button("media-playlist-shuffle-symbolic", &["flat"], "Shuffle");
        let types = &model.browse.item_types;
        shuffle.set_visible(*types != kinds(&[ItemKind::BOX_SET]) && *types != kinds(&[ItemKind::PLAYLIST]));
        let (shuffle_model, window) = (model.clone(), shell.window.clone());
        shuffle.connect_clicked(move |_| {
            let (model, window) = (shuffle_model.clone(), window.clone());
            runtime::run(async move { model.shuffled(100).await }, move |order| {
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
        let options = widgets::hbox(0, &[shuffle.upcast_ref(), filtering.upcast_ref(), sorting.upcast_ref()]);

        let alphabet = gtk::Box::new(gtk::Orientation::Vertical, 0);
        alphabet.add_css_class("alphabet");
        alphabet.set_valign(gtk::Align::Center);
        alphabet.set_margin_end(6);
        let letters = std::iter::once("#".to_string()).chain((b'A'..=b'Z').map(|letter| (letter as char).to_string()));
        for letter in letters {
            let button = widgets::button(Some(&letter), None, &["flat", "alphabet-letter"]);
            let (model, grid) = (model.clone(), Rc::downgrade(&grid));
            button.connect_clicked(move |_| {
                let (model, letter, grid) = (model.clone(), letter.clone(), grid.clone());
                let reading = model.clone();
                runtime::run(
                    async move {
                        let index = model.index_of(&letter).await?;
                        model.load_through(index as usize).await;
                        Some(index)
                    },
                    move |index| {
                        let (Some(index), Some(grid)) = (index, grid.upgrade()) else {
                            return;
                        };
                        let last = reading.snapshot().items.len().saturating_sub(1);
                        grid.scroll_to((index as usize).min(last));
                    },
                );
            });
            alphabet.append(&button);
        }

        let empty = widgets::status_page("folder-symbolic", "Nothing Here", None);
        let root = widgets::stack();
        grid.scroller.set_hexpand(true);
        root.add_named(
            &widgets::hbox(0, &[grid.scroller.upcast_ref(), alphabet.upcast_ref()]),
            Some("grid"),
        );
        root.add_named(&empty, Some("empty"));
        root.add_named(&widgets::centered(widgets::spinner(40)), Some("loading"));

        let more = model.clone();
        widgets::on_near_end(&grid.scroller, 600.0, move || {
            let model = more.clone();
            runtime::fire(async move { model.load_more().await });
        });
        let count = widgets::label("", &["dim-label"]);
        let view = Rc::new(Self {
            root,
            options,
            count: count.clone(),
            _grid: grid.clone(),
        });
        let watched = model.clone();
        runtime::watch(&view.root, &[model.observers()], move |stack| {
            let snapshot = watched.snapshot();
            grid.set(&snapshot.items);
            alphabet.set_visible(snapshot.is_alphabetical() && snapshot.total.unwrap_or(0) > 40);
            widgets::set_class(&filtering, "played-on", watched.active_filters() > 0);
            count.set_text(&snapshot.total.map_or(String::new(), |total| {
                format!("{total} item{}", if total == 1 { "" } else { "s" })
            }));
            if snapshot.items.is_empty() {
                let loading = snapshot.is_loading || snapshot.total.is_none();
                stack.set_visible_child_name(if loading { "loading" } else { "empty" });
                if let Some(error) = &snapshot.error {
                    empty.set_title("Couldn\u{2019}t Load");
                    empty.set_description(Some(error));
                }
            } else {
                stack.set_visible_child_name("grid");
            }
        });
        if let Some(client) = app.client() {
            runtime::fire(async move { model.load(&client).await });
        }
        view
    }
}

pub struct RecommendedView {
    pub root: gtk::Stack,
    shell: Weak<Shell>,
    rows: gtk::Box,
    built: RefCell<HashMap<String, Rc<CardRow>>>,
    order: RefCell<Vec<String>>,
}

impl RecommendedView {
    pub fn new(shell: &Rc<Shell>, library: &BaseItem) -> Rc<Self> {
        let app = shell.app().clone();
        let model = Arc::new(jellymc_core::browse::RecommendedModel::new(
            library.clone(),
            &app.paths().cache,
            app.diagnostics().clone(),
        ));
        let rows = gtk::Box::new(gtk::Orientation::Vertical, 30);
        let root = widgets::stack();
        root.add_named(&widgets::centered(widgets::spinner(40)), Some("loading"));
        root.add_named(
            &widgets::vertical_scroller(&widgets::margins(rows.clone(), 20, 30, 0, 0)),
            Some("rows"),
        );
        root.add_named(
            &widgets::status_page(icon_for(library.collection_type.as_deref()), "Nothing Here Yet", None),
            Some("empty"),
        );
        let view = Rc::new(Self {
            root,
            shell: Rc::downgrade(shell),
            rows,
            built: RefCell::default(),
            order: RefCell::default(),
        });
        let (weak, watched) = (Rc::downgrade(&view), model.clone());
        runtime::watch(&view.root, &[model.observers()], move |stack| {
            let Some(view) = weak.upgrade() else {
                return;
            };
            let snapshot = watched.snapshot();
            if snapshot.rows.is_empty() {
                stack.set_visible_child_name(if snapshot.is_loading { "loading" } else { "empty" });
            } else {
                stack.set_visible_child_name("rows");
                view.show(&snapshot.rows);
            }
        });
        let generation = Cell::new(app.snapshot().data_generation);
        let (reloading, reload_app) = (model.clone(), app.clone());
        runtime::watch(&view.root, &[app.observers()], move |_| {
            let current = reload_app.snapshot().data_generation;
            if current == generation.replace(current) {
                return;
            }
            if let Some(client) = reload_app.client() {
                let model = reloading.clone();
                runtime::fire(async move { model.load(&client, true).await });
            }
        });
        if let Some(client) = app.client() {
            runtime::fire(async move { model.load(&client, false).await });
        }
        view
    }

    fn show(&self, hubs: &[HomeRow]) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let Some(client) = shell.app().client() else {
            return;
        };
        let ids: Vec<String> = hubs.iter().map(|hub| hub.id.clone()).collect();
        if *self.order.borrow() != ids {
            widgets::clear(&self.rows);
            let mut built = self.built.borrow_mut();
            built.clear();
            for hub in hubs {
                let more = hub.see_all.clone().map(|browse| {
                    let weak = Rc::downgrade(&shell);
                    Rc::new(move || {
                        if let Some(shell) = weak.upgrade() {
                            shell.open_browse(&browse);
                        }
                    }) as Rc<dyn Fn()>
                });
                let row = CardRow::new(
                    &hub.title,
                    hub.style,
                    false,
                    more,
                    item_menu::opener(&shell),
                    Some(item_menu::menu_for(&shell)),
                );
                self.rows.append(&row.root);
                built.insert(hub.id.clone(), row);
            }
            *self.order.borrow_mut() = ids;
        }
        let built = self.built.borrow();
        for hub in hubs {
            if let Some(row) = built.get(&hub.id) {
                row.show(&hub.items, &client);
            }
        }
    }
}

fn categories_view(shell: &Rc<Shell>, library: &BaseItem) -> gtk::ScrolledWindow {
    let model = Arc::new(GenresModel::new(library.clone()));
    let tiles = gtk::FlowBox::new();
    tiles.set_row_spacing(12);
    tiles.set_column_spacing(12);
    tiles.set_min_children_per_line(2);
    tiles.set_max_children_per_line(8);
    tiles.set_selection_mode(gtk::SelectionMode::None);
    tiles.set_valign(gtk::Align::Start);
    let root = widgets::vertical_scroller(&widgets::margin(tiles.clone(), 24));
    let shown = Cell::new(false);
    let (weak, watched) = (Rc::downgrade(shell), model.clone());
    runtime::watch(&root, &[model.observers()], move |_| {
        let genres = watched.genres();
        let Some(shell) = weak.upgrade() else {
            return;
        };
        if genres.is_empty() || shown.replace(true) {
            return;
        }
        for genre in genres {
            let tile = widgets::button(Some(&genre.title()), None, &["flat", "genre-tile"]);
            tile.set_size_request(220, 110);
            tile.set_valign(gtk::Align::Start);
            tile.add_css_class(&style::tint(&genre.title()));
            let (weak, browse) = (Rc::downgrade(&shell), watched.browse(&genre));
            tile.connect_clicked(move |_| {
                if let Some(shell) = weak.upgrade() {
                    shell.open_browse(&browse);
                }
            });
            tiles.append(&tile);
        }
    });
    if let Some(client) = shell.app().client() {
        runtime::fire(async move { model.load(&client).await });
    }
    root
}
