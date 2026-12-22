use std::cell::RefCell;

use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

thread_local! {
    static WINDOW: RefCell<Option<gtk::glib::WeakRef<adw::ApplicationWindow>>> = RefCell::default();
}

pub fn set_window(window: &adw::ApplicationWindow) {
    WINDOW.with(|slot| *slot.borrow_mut() = Some(window.downgrade()));
}

pub fn window() -> Option<adw::ApplicationWindow> {
    WINDOW.with(|slot| slot.borrow().as_ref().and_then(|weak| weak.upgrade()))
}

pub struct Response<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub appearance: adw::ResponseAppearance,
}

pub fn response<'a>(id: &'a str, label: &'a str, appearance: adw::ResponseAppearance) -> Response<'a> {
    Response { id, label, appearance }
}

pub fn alert(
    heading: &str,
    body: Option<&str>,
    responses: &[Response<'_>],
    default_response: Option<&str>,
    extra: Option<&gtk::Widget>,
    chosen: impl Fn(&str) + 'static,
) {
    let dialog = adw::AlertDialog::new(Some(heading), body);
    for response in responses {
        dialog.add_response(response.id, response.label);
        dialog.set_response_appearance(response.id, response.appearance);
    }
    dialog.set_close_response("cancel");
    if default_response.is_some() {
        dialog.set_default_response(default_response);
    }
    if let Some(extra) = extra {
        dialog.set_extra_child(Some(extra));
    }
    dialog.connect_response(None, move |_, response| chosen(response));
    dialog.present(window().as_ref());
}

pub fn prompt(heading: &str, placeholder: &str, confirm: &str, entered: impl Fn(String) + 'static) {
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some(placeholder));
    entry.set_activates_default(true);
    let reading = entry.clone();
    alert(
        heading,
        None,
        &[
            response("cancel", "Cancel", adw::ResponseAppearance::Default),
            response("ok", confirm, adw::ResponseAppearance::Suggested),
        ],
        Some("ok"),
        Some(entry.upcast_ref()),
        move |response| {
            if response != "ok" {
                return;
            }
            let value = reading.text().trim().to_string();
            if !value.is_empty() {
                entered(value);
            }
        },
    );
    entry.grab_focus();
}

pub fn sheet(title: &str, content: &impl IsA<gtk::Widget>, width: i32, height: i32) -> adw::Dialog {
    let dialog = adw::Dialog::new();
    dialog.set_title(title);
    dialog.set_content_width(width);
    dialog.set_content_height(height);
    let toolbar = crate::widgets::toolbar(content, &adw::HeaderBar::new());
    dialog.set_child(Some(&toolbar));
    dialog.present(window().as_ref());
    dialog
}

pub fn toast(message: &str, timeout: u32) {
    let overlay = window()
        .and_then(|window| window.content())
        .and_then(|content| content.downcast::<adw::ToastOverlay>().ok());
    if let Some(overlay) = overlay {
        let toast = adw::Toast::new(message);
        toast.set_timeout(timeout);
        overlay.add_toast(toast);
    }
}
