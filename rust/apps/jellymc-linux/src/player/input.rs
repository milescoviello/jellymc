use std::sync::Arc;

use gtk4 as gtk;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use jellymc_core::session::PlaybackSession;

use super::PlayerPage;

impl PlayerPage {
    pub(super) fn install_pointer(&self) {
        let motion = gtk::EventControllerMotion::new();
        let weak = self.this.clone();
        motion.connect_motion(move |_, x, y| {
            let Some(page) = weak.upgrade() else {
                return;
            };
            let (last_x, last_y) = page.last_pointer.get();
            if (x - last_x).abs() < 1.0 && (y - last_y).abs() < 1.0 {
                return;
            }
            page.last_pointer.set((x, y));
            page.reveal(true);
        });
        self.root.add_controller(motion);
        let click = gtk::GestureClick::new();
        let weak = self.this.clone();
        click.connect_pressed(move |_, count, _, _| {
            if count == 2
                && let Some(window) = weak.upgrade().and_then(|page| page.window())
            {
                window.toggle_fullscreen();
            }
        });
        self.view.area.add_controller(click);
        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        let weak = self.this.clone();
        scroll.connect_scroll(move |_, _, dy| {
            let Some(page) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            page.mpv.set_volume(page.mpv.volume() - dy * 5.0);
            page.reveal(true);
            glib::Propagation::Stop
        });
        self.view.area.add_controller(scroll);
    }

    pub(super) fn install_seek_preview(&self) {
        let motion = gtk::EventControllerMotion::new();
        let weak = self.this.clone();
        motion.connect_motion(move |_, x, _| {
            if let Some(page) = weak.upgrade() {
                page.preview_seek(x);
            }
        });
        let weak = self.this.clone();
        motion.connect_leave(move |_| {
            if let Some(page) = weak.upgrade() {
                page.seek_preview.hide();
            }
        });
        self.seek.add_controller(motion);
    }

    fn preview_seek(&self, x: f64) {
        let Some(session) = self.current() else {
            return;
        };
        let duration = session.snapshot().duration;
        if duration <= 0.0 {
            return;
        }
        let trough = self.seek.range_rect();
        let fraction = ((x - f64::from(trough.x())) / f64::from(trough.width().max(1))).clamp(0.0, 1.0);
        let seconds = fraction * duration;
        let Some(point) = self
            .seek
            .compute_point(&self.root, &gtk::graphene::Point::new(x as f32, 0.0))
        else {
            return;
        };
        self.seek_preview.show(
            seconds,
            session.preview(seconds),
            f64::from(point.x()),
            f64::from(self.root.height()) - f64::from(point.y()) + 6.0,
            f64::from(self.root.width()),
        );
    }

    pub(super) fn install_keys(&self) {
        let Some(window) = self.window() else {
            return;
        };
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = self.this.clone();
        keys.connect_key_pressed(move |_, key, _, modifiers| match weak.upgrade() {
            Some(page) if page.key(key, modifiers) => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
        window.window.add_controller(keys.clone());
        *self.key_controller.borrow_mut() = Some(keys);
    }

    fn key(&self, key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
        let Some(session) = self.current() else {
            return false;
        };
        let Some(window) = self.window() else {
            return false;
        };
        let shift = modifiers.contains(gdk::ModifierType::SHIFT_MASK);
        use gdk::Key;
        match key {
            Key::space | Key::k | Key::p => session.toggle_pause(),
            Key::Left | Key::j => session.skip(if shift { -60.0 } else { -10.0 }),
            Key::Right | Key::l => session.skip(if shift { 60.0 } else { 30.0 }),
            Key::Up => self.mpv.set_volume(self.mpv.volume() + 5.0),
            Key::Down => self.mpv.set_volume(self.mpv.volume() - 5.0),
            Key::m => self.mpv.toggle_mute(),
            Key::f | Key::F11 => window.toggle_fullscreen(),
            Key::s => {
                self.mpv.screenshot();
                window.toast("Screenshot saved to Pictures");
            }
            Key::v => cycle_subtitles(&session),
            Key::i => self.toggle_stats(),
            Key::Return | Key::KP_Enter => {
                if session.snapshot().skippable.is_some() {
                    session.skip_segment();
                } else {
                    return false;
                }
            }
            Key::n => {
                if let Some(next) = session.snapshot().next {
                    session.play_next(next);
                }
            }
            Key::period => session.skip_chapter(true),
            Key::comma => session.skip_chapter(false),
            Key::Escape => {
                if window.is_fullscreen() {
                    window.toggle_fullscreen();
                } else {
                    window.close_player();
                }
            }
            Key::q => window.close_player(),
            _ => return false,
        }
        self.reveal(true);
        true
    }
}

fn cycle_subtitles(session: &Arc<PlaybackSession>) {
    let Some(plan) = session.snapshot().plan else {
        return;
    };
    let mut indices: Vec<Option<i64>> = vec![None];
    indices.extend(plan.subtitle_streams().iter().map(|stream| Some(stream.index)));
    let position = indices
        .iter()
        .position(|index| *index == plan.subtitle_index)
        .unwrap_or(0);
    session.select_subtitle(indices[(position + 1) % indices.len()]);
}
