use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::Duration;

use gtk4 as gtk;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::app::AppState;
use jellymc_core::lock::{Attempt, PIN_LENGTH};
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::{dialogs, runtime, widgets};

type Complete = Rc<dyn Fn(String)>;

pub struct PinPad {
    pub root: gtk::Box,
    title: gtk::Label,
    message: gtk::Label,
    dots: Vec<gtk::Box>,
    keypad: gtk::Grid,
    entered: RefCell<String>,
    disabled: Cell<bool>,
    on_complete: RefCell<Option<Complete>>,
    this: Weak<PinPad>,
}

impl PinPad {
    pub fn new(title: &str) -> Rc<Self> {
        let title = widgets::label(title, &["title-2"]);
        title.set_halign(gtk::Align::Center);
        let message = widgets::wrapping(widgets::label(" ", &["dim-label"]));
        message.set_justify(gtk::Justification::Center);
        message.set_max_width_chars(34);
        message.set_halign(gtk::Align::Center);
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 18);
        row.set_halign(gtk::Align::Center);
        let dots: Vec<gtk::Box> = (0..PIN_LENGTH)
            .map(|_| {
                let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                dot.add_css_class("pin-dot");
                dot.set_valign(gtk::Align::Center);
                row.append(&dot);
                dot
            })
            .collect();
        let keypad = gtk::Grid::new();
        keypad.set_row_spacing(12);
        keypad.set_column_spacing(18);
        keypad.set_halign(gtk::Align::Center);
        keypad.set_margin_top(6);
        let icon = gtk::Image::from_icon_name("system-lock-screen-symbolic");
        icon.set_pixel_size(32);
        icon.add_css_class("accent");
        let root = widgets::vbox(
            18,
            &[
                icon.upcast_ref(),
                title.upcast_ref(),
                row.upcast_ref(),
                message.upcast_ref(),
                keypad.upcast_ref(),
            ],
        );
        root.set_halign(gtk::Align::Center);
        root.set_valign(gtk::Align::Center);
        let pad = Rc::new_cyclic(|this| Self {
            root,
            title,
            message,
            dots,
            keypad,
            entered: RefCell::default(),
            disabled: Cell::new(false),
            on_complete: RefCell::default(),
            this: this.clone(),
        });
        for (index, key) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "", "0", "back"]
            .into_iter()
            .enumerate()
        {
            let (column, line) = ((index % 3) as i32, (index / 3) as i32);
            let weak = pad.this.clone();
            let button = match key {
                "" => continue,
                "back" => {
                    let button =
                        widgets::icon_button("edit-clear-symbolic", &["flat", "circular", "pin-key"], "Delete");
                    button.connect_clicked(move |_| {
                        if let Some(pad) = weak.upgrade() {
                            pad.backspace();
                        }
                    });
                    button
                }
                digit => {
                    let button = widgets::button(Some(digit), None, &["circular", "pin-key"]);
                    let digit = digit.to_string();
                    button.connect_clicked(move |_| {
                        if let Some(pad) = weak.upgrade() {
                            pad.type_digit(&digit);
                        }
                    });
                    button
                }
            };
            pad.keypad.attach(&button, column, line, 1, 1);
        }
        pad
    }

    pub fn on_complete(&self, complete: impl Fn(String) + 'static) {
        *self.on_complete.borrow_mut() = Some(Rc::new(complete));
    }

    pub fn set_title(&self, text: &str) {
        self.title.set_text(text);
    }

    pub fn set_message(&self, text: Option<&str>) {
        self.message.set_text(text.unwrap_or(" "));
    }

    pub fn set_disabled(&self, value: bool) {
        self.disabled.set(value);
        self.keypad.set_sensitive(!value);
    }

    pub fn key(&self, key: gdk::Key) -> bool {
        if let Some(digit) = key.to_unicode().filter(char::is_ascii_digit) {
            self.type_digit(&digit.to_string());
            return true;
        }
        if key == gdk::Key::BackSpace || key == gdk::Key::Delete {
            self.backspace();
            return true;
        }
        false
    }

    pub fn shake(&self) {
        self.root.remove_css_class("pin-shake");
        self.root.add_css_class("pin-shake");
        let root = self.root.downgrade();
        runtime::after(Duration::from_millis(450), move || {
            if let Some(root) = root.upgrade() {
                root.remove_css_class("pin-shake");
            }
        });
    }

    fn type_digit(&self, digit: &str) {
        if self.disabled.get() || self.entered.borrow().chars().count() >= PIN_LENGTH {
            return;
        }
        self.entered.borrow_mut().push_str(digit);
        self.redraw();
        if self.entered.borrow().chars().count() != PIN_LENGTH {
            return;
        }
        let pin = self.entered.borrow().clone();
        let weak = self.this.clone();
        runtime::after(Duration::from_millis(120), move || {
            let Some(pad) = weak.upgrade() else {
                return;
            };
            pad.entered.borrow_mut().clear();
            pad.redraw();
            let complete = pad.on_complete.borrow().clone();
            if let Some(complete) = complete {
                complete(pin);
            }
        });
    }

    fn backspace(&self) {
        if self.entered.borrow_mut().pop().is_some() {
            self.redraw();
        }
    }

    fn redraw(&self) {
        let count = self.entered.borrow().chars().count();
        for (index, dot) in self.dots.iter().enumerate() {
            widgets::set_class(dot, "filled", index < count);
        }
    }
}

pub struct LockPage {
    pub root: gtk::Box,
    pad: Rc<PinPad>,
    app: Arc<AppState>,
    ticking: Cell<bool>,
    this: Weak<LockPage>,
}

impl LockPage {
    pub fn new(app: Arc<AppState>) -> Rc<Self> {
        let pad = PinPad::new("Enter PIN");
        let forgot = widgets::button(Some("Forgot PIN?"), None, &["flat"]);
        forgot.set_halign(gtk::Align::Center);
        let root = widgets::vbox(18, &[pad.root.upcast_ref(), forgot.upcast_ref()]);
        root.set_halign(gtk::Align::Center);
        root.set_valign(gtk::Align::Center);
        root.set_vexpand(true);
        root.set_hexpand(true);
        let page = Rc::new_cyclic(|this| Self {
            root,
            pad,
            app,
            ticking: Cell::new(false),
            this: this.clone(),
        });
        let weak = page.this.clone();
        forgot.connect_clicked(move |_| {
            if let Some(page) = weak.upgrade() {
                page.ask_for_password();
            }
        });
        let weak = page.this.clone();
        page.pad.on_complete(move |pin| {
            if let Some(page) = weak.upgrade() {
                page.entered(&pin);
            }
        });
        page.show_wait();
        page
    }

    pub fn key(&self, key: gdk::Key) -> bool {
        self.pad.key(key)
    }

    fn entered(&self, pin: &str) {
        match self.app.lock().attempt(pin) {
            Attempt::Unlocked => self.pad.set_message(None),
            Attempt::Wrong { tries_left } => {
                let message = if tries_left == 1 {
                    "Wrong PIN. One more try before a wait."
                } else {
                    "Wrong PIN"
                };
                self.pad.set_message(Some(message));
                self.pad.shake();
            }
            Attempt::Wait { .. } => {
                self.pad.shake();
                self.show_wait();
            }
        }
    }

    fn show_wait(&self) {
        let Some(until) = self.app.lock().wait_until() else {
            self.pad.set_disabled(false);
            return;
        };
        self.pad.set_disabled(true);
        let left = (until - chrono::Utc::now()).num_milliseconds() as f64 / 1000.0;
        let seconds = (left.ceil() as i64).max(1);
        let wait = if seconds < 60 {
            format!("{seconds} s")
        } else {
            format!("{} min", (seconds as f64 / 60.0).ceil() as i64)
        };
        self.pad
            .set_message(Some(&format!("Too many tries. Try again in {wait}.")));
        if self.ticking.replace(true) {
            return;
        }
        let weak = self.this.clone();
        runtime::after(Duration::from_secs(1), move || {
            let Some(page) = weak.upgrade() else {
                return;
            };
            page.ticking.set(false);
            if page.app.lock().wait_until().is_none() {
                page.pad.set_message(None);
            }
            page.show_wait();
        });
    }

    fn ask_for_password(&self) {
        let entry = gtk::PasswordEntry::new();
        entry.set_placeholder_text(Some("Password"));
        entry.set_activates_default(true);
        let user = self
            .app
            .snapshot()
            .session
            .and_then(|session| session.user_name)
            .unwrap_or_else(|| "this account".into());
        let (app, reading) = (self.app.clone(), entry.clone());
        dialogs::alert(
            "Forgot PIN",
            Some(&format!(
                "Your Jellyfin password for {user} turns the PIN off. You stay signed in."
            )),
            &[
                dialogs::response("cancel", "Cancel", adw::ResponseAppearance::Default),
                dialogs::response("off", "Turn Off PIN", adw::ResponseAppearance::Suggested),
            ],
            Some("off"),
            Some(entry.upcast_ref()),
            move |response| {
                if response != "off" {
                    return;
                }
                let (app, password) = (app.clone(), reading.text().to_string());
                runtime::run(async move { app.unlock_with_password(&password).await }, |result| {
                    let message = match result {
                        Ok(()) => "PIN turned off. Choose a new one in Settings.".to_string(),
                        Err(error) => error.message,
                    };
                    dialogs::toast(&message, 3);
                });
            },
        );
        entry.grab_focus();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PinMode {
    New,
    Change,
    TurnOff,
}

#[derive(Clone, PartialEq)]
enum Step {
    Current,
    New,
    Confirm(String),
}

pub fn present_setup(mode: PinMode, app: Arc<AppState>, done: impl Fn(bool) + 'static) {
    let pad = PinPad::new("");
    let step = Rc::new(RefCell::new(if mode == PinMode::New {
        Step::New
    } else {
        Step::Current
    }));
    let finished = Rc::new(Cell::new(false));
    let title = match mode {
        PinMode::TurnOff => "Turn Off PIN",
        PinMode::Change => "Change PIN",
        PinMode::New => "Set a PIN",
    };
    let dialog = dialogs::sheet(title, &widgets::margin(pad.root.clone(), 24), 380, 560);
    let done = Rc::new(done);
    let show = {
        let (pad, step) = (pad.clone(), step.clone());
        move || match &*step.borrow() {
            Step::Current => pad.set_title("Enter Your PIN"),
            Step::New => pad.set_title(if mode == PinMode::Change {
                "Choose a New PIN"
            } else {
                "Choose a PIN"
            }),
            Step::Confirm(_) => pad.set_title("Enter It Again"),
        }
    };
    show();
    let finish = {
        let (finished, done, dialog) = (finished.clone(), done.clone(), dialog.downgrade());
        move |succeeded: bool| {
            finished.set(true);
            done(succeeded);
            if let Some(dialog) = dialog.upgrade() {
                dialog.close();
            }
        }
    };
    let (typing, lock) = (pad.clone(), app.lock().clone());
    pad.on_complete(move |pin| {
        let current = step.borrow().clone();
        match current {
            Step::Current => match lock.check(&pin) {
                Attempt::Unlocked => {
                    typing.set_message(None);
                    if mode == PinMode::TurnOff {
                        lock.turn_off();
                        finish(true);
                        return;
                    }
                    *step.borrow_mut() = Step::New;
                }
                Attempt::Wrong { .. } => {
                    typing.set_message(Some("Wrong PIN"));
                    typing.shake();
                }
                Attempt::Wait { .. } => {
                    typing.set_message(Some("Too many tries. Try again in a little while."));
                    typing.shake();
                }
            },
            Step::New => {
                typing.set_message(None);
                *step.borrow_mut() = Step::Confirm(pin);
            }
            Step::Confirm(first) => {
                if pin == first {
                    lock.set_pin(&pin);
                    finish(true);
                    return;
                }
                typing.set_message(Some("Those didn\u{2019}t match. Choose one again."));
                typing.shake();
                *step.borrow_mut() = Step::New;
            }
        }
        show();
    });
    let keys = gtk::EventControllerKey::new();
    let typed = pad.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if typed.key(key) {
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    dialog.add_controller(keys);
    dialog.connect_closed(move |_| {
        if !finished.get() {
            done(false);
        }
    });
}
