use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;

pub fn label(text: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    for class in classes {
        label.add_css_class(class);
    }
    label
}

pub fn ellipsized(label: gtk::Label) -> gtk::Label {
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label
}

pub fn card_text(label: gtk::Label) -> gtk::Label {
    let label = ellipsized(label);
    label.set_max_width_chars(1);
    label
}

pub fn wrapping(label: gtk::Label) -> gtk::Label {
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label
}

pub fn button(text: Option<&str>, icon: Option<&str>, classes: &[&str]) -> gtk::Button {
    let button = gtk::Button::new();
    match (text, icon) {
        (Some(text), Some(icon)) => {
            let content = adw::ButtonContent::new();
            content.set_label(text);
            content.set_icon_name(icon);
            button.set_child(Some(&content));
        }
        (Some(text), None) => button.set_label(text),
        (None, Some(icon)) => button.set_icon_name(icon),
        (None, None) => {}
    }
    for class in classes {
        button.add_css_class(class);
    }
    button
}

pub fn icon_button(icon: &str, classes: &[&str], tooltip: &str) -> gtk::Button {
    let button = button(None, Some(icon), classes);
    button.set_tooltip_text(Some(tooltip));
    button
}

pub fn picture() -> gtk::Picture {
    let picture = gtk::Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk::ContentFit::Cover);
    picture
}

#[derive(Clone)]
pub struct FixedPicture {
    pub root: gtk::Overlay,
    pub picture: gtk::Picture,
    sizer: adw::Bin,
}

impl FixedPicture {
    pub fn new(width: i32, height: i32) -> Self {
        let root = gtk::Overlay::new();
        let sizer = adw::Bin::new();
        let picture = picture();
        root.set_child(Some(&sizer));
        root.add_overlay(&picture);
        root.set_clip_overlay(&picture, true);
        root.set_overflow(gtk::Overflow::Hidden);
        sizer.set_size_request(width, height);
        Self { root, picture, sizer }
    }

    pub fn resize(&self, width: i32, height: i32) {
        self.sizer.set_size_request(width, height);
    }
}

pub fn spinner(size: i32) -> adw::Spinner {
    let spinner = adw::Spinner::new();
    spinner.set_size_request(size, size);
    spinner
}

pub fn centered<W: IsA<gtk::Widget>>(widget: W) -> W {
    widget.set_halign(gtk::Align::Center);
    widget.set_valign(gtk::Align::Center);
    widget
}

pub fn spacer() -> gtk::Box {
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    spacer
}

pub fn vbox(spacing: i32, children: &[&gtk::Widget]) -> gtk::Box {
    let column = gtk::Box::new(gtk::Orientation::Vertical, spacing);
    for child in children {
        column.append(*child);
    }
    column
}

pub fn hbox(spacing: i32, children: &[&gtk::Widget]) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, spacing);
    for child in children {
        row.append(*child);
    }
    row
}

pub fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

pub fn margins<W: IsA<gtk::Widget>>(widget: W, top: i32, bottom: i32, start: i32, end: i32) -> W {
    widget.set_margin_top(top);
    widget.set_margin_bottom(bottom);
    widget.set_margin_start(start);
    widget.set_margin_end(end);
    widget
}

pub fn margin<W: IsA<gtk::Widget>>(widget: W, all: i32) -> W {
    margins(widget, all, all, all, all)
}

pub fn scrolled(
    child: &impl IsA<gtk::Widget>,
    horizontal: gtk::PolicyType,
    vertical: gtk::PolicyType,
) -> gtk::ScrolledWindow {
    let scroller = gtk::ScrolledWindow::new();
    scroller.set_policy(horizontal, vertical);
    scroller.set_child(Some(child));
    scroller
}

pub fn vertical_scroller(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let scroller = scrolled(child, gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroller.set_vexpand(true);
    scroller
}

pub fn on_near_end(scroller: &gtk::ScrolledWindow, margin: f64, action: impl Fn() + 'static) {
    scroller.vadjustment().connect_value_changed(move |adjustment| {
        let (value, upper, page) = (adjustment.value(), adjustment.upper(), adjustment.page_size());
        if upper > page && value + page >= upper - margin {
            action();
        }
    });
}

pub fn status_page(icon: &str, title: &str, description: Option<&str>) -> adw::StatusPage {
    let page = adw::StatusPage::new();
    page.set_icon_name(Some(icon));
    page.set_title(title);
    page.set_description(description);
    page
}

pub fn clamp(child: &impl IsA<gtk::Widget>, maximum: i32, threshold: i32) -> adw::Clamp {
    let clamp = adw::Clamp::new();
    clamp.set_child(Some(child));
    clamp.set_maximum_size(maximum);
    clamp.set_tightening_threshold(threshold);
    clamp
}

pub fn toolbar(content: &impl IsA<gtk::Widget>, header: &adw::HeaderBar) -> adw::ToolbarView {
    let toolbar = adw::ToolbarView::new();
    toolbar.set_content(Some(content));
    toolbar.add_top_bar(header);
    toolbar
}

pub fn header(title: Option<&impl IsA<gtk::Widget>>) -> adw::HeaderBar {
    let header = adw::HeaderBar::new();
    if let Some(title) = title {
        header.set_title_widget(Some(title));
    }
    header
}

pub fn window_title(title: &str) -> adw::WindowTitle {
    adw::WindowTitle::new(title, "")
}

pub fn stack() -> gtk::Stack {
    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(150);
    stack
}

pub fn unwatched_corner(size: i32) -> gtk::DrawingArea {
    let corner = gtk::DrawingArea::new();
    corner.set_content_width(size);
    corner.set_content_height(size);
    corner.set_draw_func(|_, cairo, width, height| {
        cairo.set_source_rgb(0.898, 0.627, 0.051);
        cairo.move_to(0.0, 0.0);
        cairo.line_to(f64::from(width), 0.0);
        cairo.line_to(f64::from(width), f64::from(height));
        cairo.close_path();
        let _ = cairo.fill();
    });
    corner.set_halign(gtk::Align::End);
    corner.set_valign(gtk::Align::Start);
    corner.set_can_target(false);
    corner
}

pub fn progress() -> gtk::ProgressBar {
    let bar = gtk::ProgressBar::new();
    bar.add_css_class("card-progress");
    bar
}

pub fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_cross_fade_in_150_ms() {
        gtk::init().unwrap();
        let stack = stack();
        assert_eq!(stack.transition_type(), gtk::StackTransitionType::Crossfade);
        assert_eq!(stack.transition_duration(), 150);
    }
}
