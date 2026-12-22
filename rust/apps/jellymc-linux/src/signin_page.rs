use std::rc::Rc;
use std::sync::Arc;

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::app::AppState;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::{runtime, widgets};

pub struct SignInPage {
    pub root: adw::ToolbarView,
}

struct Form {
    app: Arc<AppState>,
    address: adw::EntryRow,
    username: adw::EntryRow,
    password: adw::PasswordEntryRow,
    error: gtk::Label,
    button: gtk::Button,
    spinner: adw::Spinner,
}

impl SignInPage {
    pub fn new(app: Arc<AppState>) -> Self {
        let address = adw::EntryRow::new();
        address.set_title("Server");
        address.set_input_purpose(gtk::InputPurpose::Url);
        let username = adw::EntryRow::new();
        username.set_title("Username");
        let password = adw::PasswordEntryRow::new();
        password.set_title("Password");
        let error = widgets::wrapping(widgets::label("", &["error"]));
        error.set_visible(false);
        error.set_halign(gtk::Align::Center);
        let button = widgets::button(Some("Sign In"), None, &["suggested-action", "pill"]);
        let spinner = widgets::spinner(20);
        spinner.set_visible(false);

        let logo = gtk::Image::from_icon_name("video-display-symbolic");
        logo.set_pixel_size(64);
        logo.add_css_class("dim-label");
        logo.set_halign(gtk::Align::Center);
        let name = widgets::label("jellymc", &["title-1"]);
        name.set_halign(gtk::Align::Center);
        let lead = widgets::label("Sign in to your Jellyfin server", &["dim-label"]);
        lead.set_halign(gtk::Align::Center);
        let group = adw::PreferencesGroup::new();
        group.add(&address);
        group.add(&username);
        group.add(&password);
        let actions = widgets::hbox(12, &[spinner.upcast_ref(), button.upcast_ref()]);
        actions.set_halign(gtk::Align::Center);
        let hint = widgets::wrapping(widgets::label(
            "An address like 172.16.0.10, jellyfin.example.com or https://host/jellyfin",
            &["dim-label", "caption"],
        ));
        hint.set_halign(gtk::Align::Center);
        let form = widgets::vbox(
            24,
            &[
                widgets::vbox(6, &[logo.upcast_ref(), name.upcast_ref(), lead.upcast_ref()]).upcast_ref(),
                group.upcast_ref(),
                error.upcast_ref(),
                actions.upcast_ref(),
                hint.upcast_ref(),
            ],
        );
        let clamp = widgets::clamp(&form, 440, 600);
        clamp.set_valign(gtk::Align::Center);
        clamp.set_vexpand(true);
        let focus = address.clone();
        clamp.connect_map(move |_| {
            focus.grab_focus();
        });
        let header = adw::HeaderBar::new();
        header.set_show_title(false);
        let root = widgets::toolbar(&clamp, &header);

        let form = Rc::new(Form {
            app,
            address,
            username,
            password,
            error,
            button,
            spinner,
        });
        let submit = form.clone();
        form.button.connect_clicked(move |_| submit.submit());
        for row in [
            form.address.clone(),
            form.username.clone(),
            form.password.clone().upcast(),
        ] {
            let submit = form.clone();
            row.connect_entry_activated(move |_| submit.submit());
        }
        Self { root }
    }
}

impl Form {
    fn submit(self: &Rc<Self>) {
        let address = self.address.text().trim().to_string();
        let username = self.username.text().trim().to_string();
        let password = self.password.text().to_string();
        if address.is_empty() || username.is_empty() {
            self.show("Enter the server's address and your username.");
            return;
        }
        self.busy(true);
        let app = self.app.clone();
        let form = self.clone();
        runtime::run(
            async move { app.sign_in(&address, &username, &password).await },
            move |result| {
                form.busy(false);
                match result {
                    Ok(()) => form.error.set_visible(false),
                    Err(error) => form.show(&error.message),
                }
            },
        );
    }

    fn busy(&self, value: bool) {
        self.spinner.set_visible(value);
        self.button.set_sensitive(!value);
    }

    fn show(&self, message: &str) {
        self.error.set_text(message);
        self.error.set_visible(true);
    }
}
