use std::cell::RefCell;
use std::rc::Rc;

use gtk4 as gtk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::artwork;
use jellymc_core::client::JellyfinClient;
use jellymc_core::library::CardStyle;
use jellymc_core::models::{BaseItem, Person};
use jellymc_core::presentation::{self, Unwatched};

use crate::menu::{self, Menu};
use crate::{images, widgets};

pub type Activate = Rc<dyn Fn(&BaseItem)>;
pub type MenuFor = Rc<dyn Fn(&BaseItem) -> Option<Menu>>;

pub fn size(style: CardStyle) -> (i32, i32) {
    match style {
        CardStyle::Poster => (156, 234),
        CardStyle::Landscape => (272, 153),
    }
}

pub struct Card {
    pub root: gtk::Button,
    picture: widgets::FixedPicture,
    title: gtk::Label,
    subtitle: gtk::Label,
    progress: gtk::ProgressBar,
    corner: gtk::DrawingArea,
    count: gtk::Label,
    placeholder: gtk::Label,
    style: CardStyle,
    on_parent: bool,
    item: RefCell<Option<BaseItem>>,
}

impl Card {
    pub fn new(style: CardStyle, on_parent: bool, activate: Activate, menu_for: Option<MenuFor>) -> Rc<Self> {
        let (width, height) = size(style);
        let picture = widgets::FixedPicture::new(width, height);
        picture.root.add_css_class("card-art");
        let placeholder = widgets::label("", &["title-4", "dim-label"]);
        placeholder.set_wrap(true);
        placeholder.set_lines(4);
        placeholder.set_ellipsize(gtk::pango::EllipsizeMode::End);
        placeholder.set_justify(gtk::Justification::Center);
        let placeholder = widgets::margin(widgets::centered(placeholder), 12);
        placeholder.set_can_target(false);
        picture.root.add_overlay(&placeholder);
        let progress = widgets::margins(widgets::progress(), 0, 6, 8, 8);
        let filler = widgets::spacer();
        filler.set_vexpand(true);
        let foot = widgets::vbox(0, &[filler.upcast_ref(), progress.upcast_ref()]);
        foot.set_can_target(false);
        picture.root.add_overlay(&foot);
        let corner = widgets::unwatched_corner(26);
        picture.root.add_overlay(&corner);
        let count = widgets::margin(widgets::label("", &["count-badge"]), 6);
        count.set_halign(gtk::Align::End);
        count.set_valign(gtk::Align::Start);
        count.set_can_target(false);
        picture.root.add_overlay(&count);

        let title = widgets::ellipsized(widgets::label("", &["card-title"]));
        let subtitle = widgets::ellipsized(widgets::label("", &["dim-label", "caption"]));
        let content = widgets::vbox(
            4,
            &[
                picture.root.upcast_ref(),
                widgets::margins(title.clone(), 4, 0, 0, 0).upcast_ref(),
                subtitle.upcast_ref(),
            ],
        );
        content.set_size_request(width, -1);
        let root = gtk::Button::new();
        root.set_child(Some(&content));
        root.add_css_class("flat");
        root.add_css_class("card");
        let card = Rc::new(Self {
            root,
            picture,
            title,
            subtitle,
            progress,
            corner,
            count,
            placeholder,
            style,
            on_parent,
            item: RefCell::default(),
        });
        let weak = Rc::downgrade(&card);
        card.root.connect_clicked(move |_| {
            let item = weak.upgrade().and_then(|card| card.item.borrow().clone());
            if let Some(item) = item {
                activate(&item);
            }
        });
        if let Some(menu_for) = menu_for {
            let weak = Rc::downgrade(&card);
            menu::context_menu(&card.root, move || {
                let item = weak.upgrade()?.item.borrow().clone()?;
                menu_for(&item)
            });
        }
        card
    }

    pub fn show(&self, item: &BaseItem, client: &JellyfinClient) {
        *self.item.borrow_mut() = Some(item.clone());
        let (width, _) = size(self.style);
        let pixels = i64::from(width) * 2;
        let art = match self.style {
            CardStyle::Landscape => artwork::landscape(item, client, pixels),
            CardStyle::Poster => artwork::poster(item, client, pixels),
        };
        images::show(&self.picture.picture, art.as_ref());
        self.placeholder.set_text(&item.title());
        self.placeholder.set_visible(art.is_none());
        let (title, subtitle) = presentation::card_lines(item, self.style, self.on_parent);
        self.title.set_text(&title);
        self.subtitle.set_text(&subtitle);
        self.root.set_tooltip_text(Some(&item.title()));
        match item.progress() {
            Some(value) => {
                self.progress.set_fraction(value);
                self.progress.set_visible(true);
            }
            None => self.progress.set_visible(false),
        }
        match presentation::unwatched(item) {
            Unwatched::None => {
                self.corner.set_visible(false);
                self.count.set_visible(false);
            }
            Unwatched::Mark => {
                self.corner.set_visible(true);
                self.count.set_visible(false);
            }
            Unwatched::Count(number) => {
                self.corner.set_visible(false);
                self.count.set_text(&if number > 99 {
                    "99+".to_string()
                } else {
                    number.to_string()
                });
                self.count.set_visible(true);
            }
        }
    }
}

pub struct CardRow {
    pub root: gtk::Box,
    strip: gtk::Box,
    cards: RefCell<Vec<Rc<Card>>>,
    style: CardStyle,
    on_parent: bool,
    activate: Activate,
    menu_for: Option<MenuFor>,
}

impl CardRow {
    pub fn new(
        title: &str,
        style: CardStyle,
        on_parent: bool,
        more: Option<Rc<dyn Fn()>>,
        activate: Activate,
        menu_for: Option<MenuFor>,
    ) -> Rc<Self> {
        let header = widgets::hbox(
            8,
            &[
                widgets::label(title, &["title-4"]).upcast_ref(),
                widgets::spacer().upcast_ref(),
            ],
        );
        if let Some(more) = more {
            let see_all = widgets::button(Some("See All"), Some("go-next-symbolic"), &["flat"]);
            see_all.connect_clicked(move |_| more());
            header.append(&see_all);
        }
        let strip = gtk::Box::new(gtk::Orientation::Horizontal, 14);
        let scroller = widgets::scrolled(
            &widgets::margins(strip.clone(), 0, 10, 24, 24),
            gtk::PolicyType::Automatic,
            gtk::PolicyType::Never,
        );
        scroller.set_propagate_natural_height(true);
        let root = widgets::vbox(
            8,
            &[
                widgets::margins(header, 0, 0, 24, 18).upcast_ref(),
                scroller.upcast_ref(),
            ],
        );
        Rc::new(Self {
            root,
            strip,
            cards: RefCell::default(),
            style,
            on_parent,
            activate,
            menu_for,
        })
    }

    pub fn show(&self, items: &[BaseItem], client: &JellyfinClient) {
        let mut cards = self.cards.borrow_mut();
        while cards.len() < items.len() {
            let card = Card::new(self.style, self.on_parent, self.activate.clone(), self.menu_for.clone());
            self.strip.append(&card.root);
            cards.push(card);
        }
        for (index, card) in cards.iter().enumerate() {
            match items.get(index) {
                Some(item) => {
                    card.show(item, client);
                    card.root.set_visible(true);
                }
                None => card.root.set_visible(false),
            }
        }
    }
}

pub struct CardGrid {
    pub scroller: gtk::ScrolledWindow,
    view: gtk::GridView,
    store: gio::ListStore,
    shown: RefCell<Vec<String>>,
}

impl CardGrid {
    pub fn new(
        style: CardStyle,
        client: Rc<dyn Fn() -> Option<JellyfinClient>>,
        activate: Activate,
        menu_for: Option<MenuFor>,
    ) -> Rc<Self> {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(move |_, object| {
            let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let card = Card::new(style, false, activate.clone(), menu_for.clone());
            item.set_child(Some(&card.root));
            unsafe { item.set_data("card", card) };
        });
        factory.connect_bind(move |_, object| {
            let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let Some(boxed) = item.item().and_downcast::<glib::BoxedAnyObject>() else {
                return;
            };
            let Some(client) = client() else {
                return;
            };
            let card = unsafe { item.data::<Rc<Card>>("card").map(|card| card.as_ref().clone()) };
            if let Some(card) = card {
                card.show(&boxed.borrow::<BaseItem>(), &client);
            }
        });
        let selection = gtk::NoSelection::new(Some(store.clone()));
        let view = gtk::GridView::new(Some(selection), Some(factory));
        view.set_min_columns(2);
        view.set_max_columns(14);
        view.add_css_class("card-grid");
        let scroller = widgets::vertical_scroller(&view);
        Rc::new(Self {
            scroller,
            view,
            store,
            shown: RefCell::default(),
        })
    }

    pub fn set(&self, items: &[BaseItem]) {
        let ids: Vec<String> = items.iter().map(|item| item.id.clone()).collect();
        let mut shown = self.shown.borrow_mut();
        if *shown == ids {
            return;
        }
        let extends = ids.len() >= shown.len() && ids[..shown.len()] == shown[..];
        let start = if extends { shown.len() } else { 0 };
        let fresh: Vec<glib::BoxedAnyObject> = items[start..]
            .iter()
            .map(|item| glib::BoxedAnyObject::new(item.clone()))
            .collect();
        let removed = if extends { 0 } else { self.store.n_items() };
        self.store.splice(start as u32, removed, &fresh);
        *shown = ids;
    }

    pub fn scroll_to(&self, index: usize) {
        self.view.scroll_to(index as u32, gtk::ListScrollFlags::NONE, None);
    }
}

pub fn cast_row(people: &[Person], client: &JellyfinClient, open: Activate) -> gtk::Box {
    let strip = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    for person in people {
        let item = presentation::person_card(person);
        let photo = widgets::picture();
        photo.set_size_request(112, 112);
        photo.add_css_class("cast-art");
        images::show(&photo, artwork::primary(&item, client, 224).as_ref());
        let avatar = gtk::Image::from_icon_name("avatar-default-symbolic");
        avatar.set_pixel_size(40);
        avatar.add_css_class("dim-label");
        avatar.set_can_target(false);
        avatar.set_visible(person.primary_image_tag.is_none());
        let face = gtk::Overlay::new();
        face.set_child(Some(&photo));
        face.add_overlay(&avatar);
        face.set_overflow(gtk::Overflow::Hidden);
        face.add_css_class("cast-art");
        let role = person
            .role
            .clone()
            .or_else(|| person.person_type.clone())
            .unwrap_or_default();
        let card = widgets::vbox(
            4,
            &[
                face.upcast_ref(),
                widgets::ellipsized(widgets::label(
                    person.name.as_deref().unwrap_or_default(),
                    &["card-title"],
                ))
                .upcast_ref(),
                widgets::ellipsized(widgets::label(&role, &["dim-label", "caption"])).upcast_ref(),
            ],
        );
        card.set_size_request(112, -1);
        let button = gtk::Button::new();
        button.set_child(Some(&card));
        button.add_css_class("flat");
        button.add_css_class("card");
        let open = open.clone();
        button.connect_clicked(move |_| open(&item));
        strip.append(&button);
    }
    let scroller = widgets::scrolled(
        &widgets::margins(strip, 0, 10, 24, 24),
        gtk::PolicyType::Automatic,
        gtk::PolicyType::Never,
    );
    scroller.set_propagate_natural_height(true);
    let title = widgets::margins(widgets::label("Cast & Crew", &["title-4"]), 0, 0, 24, 0);
    title.set_halign(gtk::Align::Start);
    widgets::vbox(8, &[title.upcast_ref(), scroller.upcast_ref()])
}
