use std::cell::Cell;
use std::rc::Rc;

use gtk4 as gtk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;

#[derive(Default)]
pub struct IdleInhibitor {
    gtk_cookie: Cell<u32>,
    screen_saver: Rc<Cell<Option<u32>>>,
    wanted: Rc<Cell<bool>>,
}

const SCREEN_SAVER: &str = "org.freedesktop.ScreenSaver";
const PATH: &str = "/org/freedesktop/ScreenSaver";

fn call(method: &'static str, parameters: glib::Variant, answered: impl FnOnce(Option<u32>) + 'static) {
    gio::bus_get(gio::BusType::Session, None::<&gio::Cancellable>, move |bus| {
        let Ok(bus) = bus else {
            answered(None);
            return;
        };
        bus.call(
            Some(SCREEN_SAVER),
            PATH,
            SCREEN_SAVER,
            method,
            Some(&parameters),
            None,
            gio::DBusCallFlags::NONE,
            3000,
            None::<&gio::Cancellable>,
            move |reply| {
                let cookie = reply.ok().and_then(|reply| reply.child_value(0).get::<u32>());
                answered(cookie);
            },
        );
    });
}

impl IdleInhibitor {
    pub fn hold(&self, application: &gtk::Application, window: Option<&gtk::Window>, reason: &str) {
        if self.wanted.replace(true) {
            return;
        }
        self.gtk_cookie
            .set(application.inhibit(window, gtk::ApplicationInhibitFlags::IDLE, Some(reason)));
        let (wanted, saved) = (self.wanted.clone(), self.screen_saver.clone());
        call("Inhibit", ("jellymc", reason).to_variant(), move |cookie| {
            let Some(cookie) = cookie else {
                return;
            };
            if wanted.get() {
                saved.set(Some(cookie));
            } else {
                call("UnInhibit", (cookie,).to_variant(), |_| {});
            }
        });
    }

    pub fn release(&self, application: &gtk::Application) {
        if !self.wanted.replace(false) {
            return;
        }
        let cookie = self.gtk_cookie.replace(0);
        if cookie != 0 {
            application.uninhibit(cookie);
        }
        if let Some(cookie) = self.screen_saver.take() {
            call("UnInhibit", (cookie,).to_variant(), |_| {});
        }
    }
}
