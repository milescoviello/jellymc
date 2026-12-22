use std::rc::Rc;

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::json;
use jellymc_core::preferences::PlaybackPreferences;
use jellymc_core::session::PlayerEngine;
use jellymc_core::sleep_timer::SleepChoice;

use super::PlayerPage;
use crate::menu::{self, Menu};

impl PlayerPage {
    pub(super) fn connect_menus(&self, audio: &gtk::Button, subtitles: &gtk::Button, speed: &gtk::Button) {
        let popup = |button: &gtk::Button, icon: &str, tooltip: &str, build: fn(&PlayerPage) -> Menu| {
            button.set_icon_name(icon);
            button.add_css_class("flat");
            button.add_css_class("circular");
            button.set_tooltip_text(Some(tooltip));
            let weak = self.this.clone();
            button.connect_clicked(move |button| {
                if let Some(page) = weak.upgrade() {
                    build(&page).popup(button, None);
                }
            });
        };
        popup(audio, "audio-headphones-symbolic", "Audio", |page| page.audio_menu());
        popup(subtitles, "media-view-subtitles-symbolic", "Subtitles", |page| {
            page.subtitle_menu()
        });
        popup(
            &self.chapters_button,
            "jellymc-chapters-symbolic",
            "Chapters (, and .)",
            |page| page.chapter_menu(),
        );
        popup(speed, "speedometer-symbolic", "Speed", |page| page.speed_menu());
    }

    fn audio_menu(&self) -> Menu {
        let plan = self.current().and_then(|session| session.snapshot().plan);
        let Some((session, plan)) = self
            .current()
            .zip(plan)
            .filter(|(_, plan)| !plan.audio_streams().is_empty())
        else {
            return Menu::new(vec![vec![menu::disabled("No audio tracks")]]);
        };
        Menu::new(vec![
            plan.audio_streams()
                .into_iter()
                .map(|stream| {
                    let session = session.clone();
                    menu::toggle(&stream.label(), Some(stream.index) == plan.audio_index, move |_| {
                        session.select_audio(stream.index);
                    })
                })
                .collect(),
        ])
    }

    fn subtitle_menu(&self) -> Menu {
        let Some(session) = self.current() else {
            return Menu::new(Vec::new());
        };
        let Some(plan) = session.snapshot().plan else {
            return Menu::new(Vec::new());
        };
        let off = session.clone();
        let mut items = vec![menu::toggle("Off", plan.subtitle_index.is_none(), move |_| {
            off.select_subtitle(None)
        })];
        for stream in plan.subtitle_streams() {
            let session = session.clone();
            items.push(menu::toggle(
                &stream.label(),
                Some(stream.index) == plan.subtitle_index,
                move |_| {
                    session.select_subtitle(Some(stream.index));
                },
            ));
        }
        Menu::new(vec![items])
    }

    fn chapter_menu(&self) -> Menu {
        let Some(session) = self.current() else {
            return Menu::new(Vec::new());
        };
        let chapters = session.chapters();
        let options = chapters
            .iter()
            .enumerate()
            .map(|(index, chapter)| {
                let name = if chapter.name.is_empty() {
                    format!("Chapter {}", index + 1)
                } else {
                    chapter.name.clone()
                };
                (index.to_string(), format!("{}  {name}", json::clock(chapter.start)))
            })
            .collect();
        let current = session.current_chapter().map(|index| index.to_string());
        Menu::new(vec![vec![menu::radio(options, current, move |id| {
            if let Some(chapter) = id.parse::<usize>().ok().and_then(|index| chapters.get(index)) {
                session.seek(chapter.start);
            }
        })]])
    }

    fn speed_menu(&self) -> Menu {
        let Some(session) = self.current() else {
            return Menu::new(Vec::new());
        };
        let quality_session = session.clone();
        let quality = menu::choice(
            "Quality",
            PlaybackPreferences::BITRATE_CHOICES
                .iter()
                .map(|(title, bits)| (bits.to_string(), title.to_string()))
                .collect(),
            Some(session.snapshot().max_bitrate.to_string()),
            move |id| {
                if let Ok(bits) = id.parse() {
                    quality_session.set_max_bitrate(bits);
                }
            },
        );
        let speeds = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
        let rate_engine = self.mpv.clone();
        let speed = menu::choice(
            "Speed",
            speeds
                .iter()
                .map(|speed| {
                    let label = if *speed == 1.0 {
                        "Normal".to_string()
                    } else {
                        format!("{speed}\u{00D7}")
                    };
                    (speed.to_string(), label)
                })
                .collect(),
            Some(self.mpv.rate().to_string()),
            move |id| {
                if let Ok(rate) = id.parse() {
                    rate_engine.set_rate(rate);
                }
            },
        );
        let delays = |title: &str, current: f64, set: Rc<dyn Fn(f64)>| {
            let steps = [-2.0, -1.0, -0.5, -0.25, -0.1, 0.0, 0.1, 0.25, 0.5, 1.0, 2.0];
            let nearest = steps
                .iter()
                .copied()
                .min_by(|a: &f64, b: &f64| (a - current).abs().total_cmp(&(b - current).abs()))
                .unwrap_or(0.0);
            menu::choice(
                title,
                steps
                    .iter()
                    .map(|step| {
                        let label = if *step == 0.0 {
                            "None".to_string()
                        } else {
                            format!("{step:+} s")
                        };
                        (step.to_string(), label)
                    })
                    .collect(),
                Some(nearest.to_string()),
                move |id| {
                    if let Ok(seconds) = id.parse() {
                        set(seconds);
                    }
                },
            )
        };
        let (audio_engine, subtitle_engine) = (self.mpv.clone(), self.mpv.clone());
        let audio_delay = delays(
            "Audio Delay",
            self.mpv.audio_delay(),
            Rc::new(move |seconds| audio_engine.set_audio_delay(seconds)),
        );
        let subtitle_delay = delays(
            "Subtitle Delay",
            self.mpv.subtitle_delay(),
            Rc::new(move |seconds| subtitle_engine.set_subtitle_delay(seconds)),
        );
        let (timer, window) = (self.sleep_timer.clone(), self.window.clone());
        let sleep = menu::choice(
            "Sleep Timer",
            SleepChoice::ALL
                .iter()
                .enumerate()
                .map(|(index, choice)| (index.to_string(), choice.title().to_string()))
                .collect(),
            SleepChoice::ALL
                .iter()
                .position(|choice| *choice == self.sleep_timer.choice())
                .map(|index| index.to_string()),
            move |id| {
                let Some(choice) = id
                    .parse::<usize>()
                    .ok()
                    .and_then(|index| SleepChoice::ALL.get(index).copied())
                else {
                    return;
                };
                timer.set(choice, chrono::Utc::now());
                if choice != SleepChoice::Off
                    && let Some(window) = window.upgrade()
                {
                    window.toast(&format!("Sleep timer: {}", choice.title()));
                }
            },
        );
        Menu::new(vec![
            vec![quality, speed],
            vec![audio_delay, subtitle_delay],
            vec![sleep],
        ])
    }
}
