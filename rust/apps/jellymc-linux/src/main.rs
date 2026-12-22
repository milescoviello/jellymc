mod cards;
mod dialogs;
mod downloads_page;
mod home_page;
mod icons;
mod images;
mod item_menu;
mod item_page;
mod library_page;
mod lock_page;
mod menu;
mod platform;
mod player;
mod runtime;
mod search_page;
mod settings_page;
mod shell;
mod signin_page;
mod style;
mod widgets;
mod window;

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;

pub const APPLICATION_ID: &str = "com.milescoviello.jellymc";

thread_local! {
    static MAIN: RefCell<Option<Rc<window::MainWindow>>> = const { RefCell::new(None) };
}

pub fn main_window() -> Option<Rc<window::MainWindow>> {
    MAIN.with(|main| main.borrow().clone())
}

fn main() -> glib::ExitCode {
    if std::env::var_os("GSK_RENDERER").is_none() {
        unsafe { std::env::set_var("GSK_RENDERER", "gl") };
    }
    runtime::runtime();
    let application = adw::Application::builder().application_id(APPLICATION_ID).build();
    application.connect_activate(|application| {
        if let Some(main) = main_window() {
            main.window.present();
            return;
        }
        match window::MainWindow::new(application) {
            Ok(main) => MAIN.with(|slot| *slot.borrow_mut() = Some(main)),
            Err(error) => {
                eprintln!("jellymc: {error}");
                application.quit();
            }
        }
    });
    application.run()
}
