use std::cell::RefCell;
use std::rc::Rc;

use gtk4 as gtk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;

type Action = Rc<dyn Fn()>;
type Toggle = Rc<dyn Fn(bool)>;
type Pick = Rc<dyn Fn(String)>;

pub enum Item {
    Action {
        title: String,
        enabled: bool,
        handler: Action,
    },
    Toggle {
        title: String,
        is_on: bool,
        handler: Toggle,
    },
    Choice {
        title: String,
        options: Vec<(String, String)>,
        selected: Option<String>,
        handler: Pick,
    },
    Submenu {
        title: String,
        sections: Vec<Vec<Item>>,
    },
    Radio {
        options: Vec<(String, String)>,
        selected: Option<String>,
        handler: Pick,
    },
}

pub fn action(title: &str, handler: impl Fn() + 'static) -> Item {
    Item::Action {
        title: title.into(),
        enabled: true,
        handler: Rc::new(handler),
    }
}

pub fn disabled(title: &str) -> Item {
    Item::Action {
        title: title.into(),
        enabled: false,
        handler: Rc::new(|| {}),
    }
}

pub fn toggle(title: &str, is_on: bool, handler: impl Fn(bool) + 'static) -> Item {
    Item::Toggle {
        title: title.into(),
        is_on,
        handler: Rc::new(handler),
    }
}

pub fn choice(
    title: &str,
    options: Vec<(String, String)>,
    selected: Option<String>,
    handler: impl Fn(String) + 'static,
) -> Item {
    Item::Choice {
        title: title.into(),
        options,
        selected,
        handler: Rc::new(handler),
    }
}

pub fn radio(options: Vec<(String, String)>, selected: Option<String>, handler: impl Fn(String) + 'static) -> Item {
    Item::Radio {
        options,
        selected,
        handler: Rc::new(handler),
    }
}

pub fn submenu(title: &str, sections: Vec<Vec<Item>>) -> Item {
    Item::Submenu {
        title: title.into(),
        sections,
    }
}

pub struct Menu {
    sections: Vec<Vec<Item>>,
}

thread_local! {
    static ON_OPEN: RefCell<Option<Rc<dyn Fn(bool)>>> = RefCell::default();
}

pub fn on_open(hook: Option<Rc<dyn Fn(bool)>>) {
    ON_OPEN.with(|slot| *slot.borrow_mut() = hook);
}

fn opened(open: bool) {
    let hook = ON_OPEN.with(|slot| slot.borrow().clone());
    if let Some(hook) = hook {
        hook(open);
    }
}

impl Menu {
    pub fn new(sections: Vec<Vec<Item>>) -> Self {
        Self {
            sections: sections.into_iter().filter(|section| !section.is_empty()).collect(),
        }
    }

    pub fn popup(self, widget: &impl IsA<gtk::Widget>, point: Option<(f64, f64)>) {
        if self.sections.is_empty() {
            return;
        }
        let group = gio::SimpleActionGroup::new();
        let mut counter = 0;
        let model = model(self.sections, &group, &mut counter);
        let popover = gtk::PopoverMenu::from_model(Some(&model));
        popover.insert_action_group("menu", Some(&group));
        popover.set_parent(widget);
        cap_height(&popover, widget.upcast_ref());
        if let Some((x, y)) = point {
            popover.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
            popover.set_has_arrow(false);
            popover.set_halign(gtk::Align::Start);
        }
        popover.connect_closed(|popover| {
            opened(false);
            let popover = popover.clone();
            glib::idle_add_local_once(move || popover.unparent());
        });
        opened(true);
        popover.popup();
    }
}

fn cap_height(popover: &gtk::PopoverMenu, widget: &gtk::Widget) {
    let Some(child) = popover.child() else {
        return;
    };
    let Ok(scroller) = child.downcast::<gtk::ScrolledWindow>() else {
        return;
    };
    let height = widget.root().map(|root| root.height()).unwrap_or(0);
    scroller.set_max_content_height((f64::from(height) * 0.62).max(260.0) as i32);
}

fn model(sections: Vec<Vec<Item>>, group: &gio::SimpleActionGroup, counter: &mut usize) -> gio::Menu {
    let menu = gio::Menu::new();
    for section in sections {
        let part = gio::Menu::new();
        for item in section {
            append(item, &part, group, counter);
        }
        menu.append_section(None, &part);
    }
    menu
}

fn append(item: Item, menu: &gio::Menu, group: &gio::SimpleActionGroup, counter: &mut usize) {
    *counter += 1;
    let name = format!("item{counter}");
    let detailed = format!("menu.{name}");
    match item {
        Item::Action {
            title,
            enabled,
            handler,
        } => {
            let action = gio::SimpleAction::new(&name, None);
            action.set_enabled(enabled);
            action.connect_activate(move |_, _| handler());
            group.add_action(&action);
            menu.append(Some(&title), Some(&detailed));
        }
        Item::Toggle { title, is_on, handler } => {
            let action = gio::SimpleAction::new_stateful(&name, None, &is_on.to_variant());
            action.connect_activate(move |action, _| {
                let current = action.state().and_then(|state| state.get::<bool>()).unwrap_or(is_on);
                action.set_state(&(!current).to_variant());
                handler(!current);
            });
            group.add_action(&action);
            menu.append(Some(&title), Some(&detailed));
        }
        Item::Choice {
            title,
            options,
            selected,
            handler,
        } => {
            let action = stateful_choice(&name, selected, handler);
            group.add_action(&action);
            let submenu = gio::Menu::new();
            for (id, label) in options {
                let entry = gio::MenuItem::new(Some(&label), None);
                entry.set_action_and_target_value(Some(&detailed), Some(&id.to_variant()));
                submenu.append_item(&entry);
            }
            menu.append_submenu(Some(&title), &submenu);
        }
        Item::Radio {
            options,
            selected,
            handler,
        } => {
            let action = stateful_choice(&name, selected, handler);
            group.add_action(&action);
            for (id, label) in options {
                let entry = gio::MenuItem::new(Some(&label), None);
                entry.set_action_and_target_value(Some(&detailed), Some(&id.to_variant()));
                menu.append_item(&entry);
            }
        }
        Item::Submenu { title, sections } => {
            let submenu = model(sections, group, counter);
            menu.append_submenu(Some(&title), &submenu);
        }
    }
}

fn stateful_choice(name: &str, selected: Option<String>, handler: Pick) -> gio::SimpleAction {
    let action = gio::SimpleAction::new_stateful(
        name,
        Some(glib::VariantTy::STRING),
        &selected.unwrap_or_default().to_variant(),
    );
    action.connect_activate(move |action, parameter| {
        let Some(id) = parameter.and_then(|parameter| parameter.get::<String>()) else {
            return;
        };
        action.set_state(&id.to_variant());
        handler(id);
    });
    action
}

pub fn menu_button(
    icon: &str,
    text: Option<&str>,
    classes: &[&str],
    build: impl Fn() -> Menu + 'static,
) -> gtk::Button {
    let button = gtk::Button::new();
    match text {
        Some(text) => {
            let content = adw::ButtonContent::new();
            content.set_label(text);
            content.set_icon_name(icon);
            content.set_can_shrink(true);
            button.set_child(Some(&content));
        }
        None => button.set_icon_name(icon),
    }
    for class in classes {
        button.add_css_class(class);
    }
    button.connect_clicked(move |button| build().popup(button, None));
    button
}

pub fn context_menu(widget: &impl IsA<gtk::Widget>, build: impl Fn() -> Option<Menu> + 'static) {
    let build = Rc::new(build);
    let click = gtk::GestureClick::new();
    click.set_button(3);
    let target = widget.upcast_ref::<gtk::Widget>().downgrade();
    let for_click = build.clone();
    click.connect_pressed(move |gesture, _, x, y| {
        let (Some(widget), Some(menu)) = (target.upgrade(), for_click()) else {
            return;
        };
        gesture.set_state(gtk::EventSequenceState::Claimed);
        menu.popup(&widget, Some((x, y)));
    });
    widget.add_controller(click);
    let press = gtk::GestureLongPress::new();
    let target = widget.upcast_ref::<gtk::Widget>().downgrade();
    press.connect_pressed(move |gesture, x, y| {
        let (Some(widget), Some(menu)) = (target.upgrade(), build()) else {
            return;
        };
        gesture.set_state(gtk::EventSequenceState::Claimed);
        menu.popup(&widget, Some((x, y)));
    });
    widget.add_controller(press);
}
