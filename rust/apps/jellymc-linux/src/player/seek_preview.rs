use std::cell::RefCell;

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::json;
use jellymc_core::playback::TrickplayPreview;
use libadwaita as adw;

use crate::{images, widgets};

pub struct SeekPreview {
    pub root: gtk::Box,
    window: gtk::Overlay,
    sizer: adw::Bin,
    fixed: gtk::Fixed,
    picture: gtk::Picture,
    time: gtk::Label,
    tile: RefCell<Option<String>>,
}

impl SeekPreview {
    pub fn new() -> Self {
        let fixed = gtk::Fixed::new();
        fixed.set_overflow(gtk::Overflow::Hidden);
        let picture = widgets::picture();
        picture.set_can_shrink(false);
        picture.set_content_fit(gtk::ContentFit::Fill);
        fixed.put(&picture, 0.0, 0.0);
        let sizer = adw::Bin::new();
        let window = gtk::Overlay::new();
        window.set_child(Some(&sizer));
        window.add_overlay(&fixed);
        window.set_clip_overlay(&fixed, true);
        window.set_overflow(gtk::Overflow::Hidden);
        let time = widgets::label("", &["seek-preview-time", "numeric"]);
        time.set_halign(gtk::Align::Center);
        let root = widgets::vbox(4, &[window.upcast_ref(), time.upcast_ref()]);
        root.add_css_class("seek-preview");
        root.set_halign(gtk::Align::Start);
        root.set_valign(gtk::Align::End);
        root.set_can_target(false);
        root.set_visible(false);
        Self {
            root,
            window,
            sizer,
            fixed,
            picture,
            time,
            tile: RefCell::default(),
        }
    }

    pub fn show(&self, seconds: f64, preview: Option<TrickplayPreview>, x: f64, bottom: f64, width: f64) {
        self.time.set_text(&json::clock(seconds));
        let frame_width = preview.as_ref().map_or(56.0, |preview| preview.frame.width as f64);
        match preview {
            Some(preview) => {
                self.window.set_visible(true);
                self.sizer
                    .set_size_request(preview.frame.width as i32, preview.frame.height as i32);
                self.fixed
                    .move_(&self.picture, -(preview.frame.x as f64), -(preview.frame.y as f64));
                let tile = preview.tile.to_string();
                if self.tile.borrow().as_deref() != Some(tile.as_str()) {
                    images::show(&self.picture, Some(&preview.tile));
                    *self.tile.borrow_mut() = Some(tile);
                }
            }
            None => self.window.set_visible(false),
        }
        let box_width = frame_width + 12.0;
        let start = (x - box_width / 2.0).max(8.0).min((width - box_width - 8.0).max(8.0));
        self.root.set_margin_bottom(bottom as i32);
        self.root.set_margin_start(start as i32);
        self.root.set_visible(true);
    }

    pub fn hide(&self) {
        self.root.set_visible(false);
    }
}
