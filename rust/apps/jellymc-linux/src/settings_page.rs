use std::rc::Rc;
use std::sync::Arc;

use gtk4 as gtk;
use gtk4::prelude::*;
use jellymc_core::app::AppState;
use jellymc_core::home;
use jellymc_core::lock::LockDelay;
use jellymc_core::models::MediaSegmentKind;
use jellymc_core::preferences::{PlaybackPreferences, Preferences, SegmentAction, SubtitleMode, SubtitleSize};
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::lock_page::{PinMode, present_setup};
use crate::shell::Shell;
use crate::{dialogs, runtime, widgets};

pub struct SettingsPage {
    pub root: adw::ToolbarView,
}

fn action_row(title: &str, subtitle: Option<&str>, icon: Option<&str>) -> adw::ActionRow {
    let row = adw::ActionRow::new();
    row.set_title(title);
    if let Some(subtitle) = subtitle {
        row.set_subtitle(subtitle);
    }
    if let Some(icon) = icon {
        row.add_prefix(&gtk::Image::from_icon_name(icon));
    }
    row
}

fn combo(
    title: &str,
    subtitle: Option<&str>,
    options: &[&str],
    selected: usize,
    changed: impl Fn(usize) + 'static,
) -> adw::ComboRow {
    let row = adw::ComboRow::new();
    row.set_title(title);
    if let Some(subtitle) = subtitle {
        row.set_subtitle(subtitle);
    }
    row.set_model(Some(&gtk::StringList::new(options)));
    row.set_selected(selected as u32);
    row.connect_selected_notify(move |row| changed(row.selected() as usize));
    row
}

fn switch(title: &str, on: bool, changed: impl Fn(bool) + 'static) -> adw::SwitchRow {
    let row = adw::SwitchRow::new();
    row.set_title(title);
    row.set_active(on);
    row.connect_active_notify(move |row| changed(row.is_active()));
    row
}

fn change(app: &Arc<AppState>, edit: impl Fn(&mut Preferences)) {
    let mut preferences = app.snapshot().preferences;
    edit(&mut preferences);
    app.set_preferences(preferences);
}

fn group(title: &str, description: Option<&str>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title(title);
    if let Some(description) = description {
        group.set_description(Some(description));
    }
    group
}

impl SettingsPage {
    pub fn new(shell: &Rc<Shell>) -> Rc<Self> {
        let app = shell.app().clone();
        let snapshot = app.snapshot();
        let page = adw::PreferencesPage::new();
        page.set_title("Settings");

        let session = snapshot.session.clone();
        let account = group("Account", None);
        let server_line: Vec<String> = [
            session
                .as_ref()
                .and_then(|session| session.server_version.clone())
                .map(|version| format!("Jellyfin {version}")),
            app.client().map(|client| client.base_url.clone()),
        ]
        .into_iter()
        .flatten()
        .collect();
        account.add(&action_row(
            &snapshot.server_name(),
            Some(&server_line.join(" · ")),
            Some("network-server-symbolic"),
        ));
        let role = if snapshot.is_administrator() {
            "Administrator"
        } else {
            "User"
        };
        let user = session
            .as_ref()
            .and_then(|session| session.user_name.clone())
            .unwrap_or_default();
        account.add(&action_row(&user, Some(role), Some("avatar-default-symbolic")));
        let sign_out = adw::ButtonRow::new();
        sign_out.set_title("Sign Out");
        sign_out.set_start_icon_name(Some("system-log-out-symbolic"));
        sign_out.add_css_class("destructive-action");
        let leaving = app.clone();
        sign_out.connect_activated(move |_| {
            let app = leaving.clone();
            dialogs::alert(
                "Sign out?",
                Some("Downloads and settings stay; the server forgets this device."),
                &[
                    dialogs::response("cancel", "Cancel", adw::ResponseAppearance::Default),
                    dialogs::response("out", "Sign Out", adw::ResponseAppearance::Destructive),
                ],
                None,
                None,
                move |response| {
                    if response == "out" {
                        let app = app.clone();
                        runtime::fire(async move { app.sign_out(true).await });
                    }
                },
            );
        });
        account.add(&sign_out);
        page.add(&account);

        let addresses = group(
            "Addresses",
            Some("Tried in order whenever the network changes: home first, then away."),
        );
        let known = session
            .as_ref()
            .map(|session| session.addresses.clone())
            .unwrap_or_default();
        for address in &known {
            let row = action_row(address, None, Some("network-wired-symbolic"));
            if known.len() > 1 {
                let remove = widgets::icon_button("list-remove-symbolic", &["flat", "circular"], "Remove");
                remove.set_valign(gtk::Align::Center);
                let (app, shell, address) = (app.clone(), Rc::downgrade(shell), address.clone());
                remove.connect_clicked(move |_| {
                    app.remove_address(&address);
                    if let Some(shell) = shell.upgrade() {
                        shell.select("settings");
                    }
                });
                row.add_suffix(&remove);
            }
            addresses.add(&row);
        }
        let add = adw::EntryRow::new();
        add.set_title("Add another address");
        add.set_show_apply_button(true);
        let (adding, weak) = (app.clone(), Rc::downgrade(shell));
        add.connect_apply(move |row| {
            let text = row.text().to_string();
            let (app, weak) = (adding.clone(), weak.clone());
            runtime::run(async move { app.add_address(&text).await }, move |result| {
                let Some(shell) = weak.upgrade() else {
                    return;
                };
                match result {
                    Ok(()) => shell.select("settings"),
                    Err(error) => shell.window.toast(&error.message),
                }
            });
        });
        addresses.add(&add);
        page.add(&addresses);

        let home_group = group(
            "Home",
            Some("Libraries with a Recently Added row on Home. Kept on the server, so every app shows the same."),
        );
        let libraries: Vec<_> = app
            .home()
            .snapshot()
            .libraries
            .into_iter()
            .filter(home::shows_latest)
            .collect();
        if !libraries.is_empty() {
            page.add(&home_group);
        }
        if let Some(client) = app.client() {
            let model = app.home().clone();
            let reading = client.clone();
            runtime::run(
                async move {
                    model.load_home_settings(&reading).await;
                    model
                },
                move |model| {
                    let hidden = model.snapshot().hidden_from_home;
                    for library in libraries {
                        let (model, client, target) = (model.clone(), client.clone(), library.clone());
                        home_group.add(&switch(&library.title(), !hidden.contains(&library.id), move |shown| {
                            let (model, client, target) = (model.clone(), client.clone(), target.clone());
                            runtime::fire(async move { model.set_on_home(&target, shown, &client).await });
                        }));
                    }
                },
            );
        }

        let lock = app.lock().clone();
        let lock_state = lock.snapshot();
        let pin = group(
            "PIN",
            Some(
                "Asked for when jellymc opens, and when you come back to it after a while away. Forgot it? The lock screen takes your Jellyfin password instead.",
            ),
        );
        let (setup_app, weak) = (app.clone(), Rc::downgrade(shell));
        pin.add(&switch("Require PIN", lock_state.is_enabled, move |on| {
            let weak = weak.clone();
            let mode = if on { PinMode::New } else { PinMode::TurnOff };
            present_setup(mode, setup_app.clone(), move |_| {
                if let Some(shell) = weak.upgrade() {
                    shell.select("settings");
                }
            });
        }));
        if lock_state.is_enabled {
            let change_row = action_row("Change PIN", None, Some("dialog-password-symbolic"));
            change_row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
            change_row.set_activatable(true);
            let (setup_app, weak) = (app.clone(), Rc::downgrade(shell));
            change_row.connect_activated(move |_| {
                let weak = weak.clone();
                present_setup(PinMode::Change, setup_app.clone(), move |_| {
                    if let Some(shell) = weak.upgrade() {
                        shell.select("settings");
                    }
                });
            });
            pin.add(&change_row);
            let delays = LockDelay::ALL;
            let titles: Vec<&str> = delays.iter().map(|delay| delay.title()).collect();
            let selected = delays
                .iter()
                .position(|delay| *delay == lock_state.settings.delay)
                .unwrap_or(0);
            let setting = lock.clone();
            pin.add(&combo("Ask Again", None, &titles, selected, move |index| {
                setting.set_delay(delays[index])
            }));
        }
        page.add(&pin);

        page.add(&playback_group(&app));
        page.add(&skipping_group(&app));
        page.add(&diagnostics_group(&app, shell));

        let root = widgets::toolbar(&page, &adw::HeaderBar::new());
        Rc::new(Self { root })
    }
}

fn playback_group(app: &Arc<AppState>) -> adw::PreferencesGroup {
    let preferences = app.snapshot().preferences;
    let playback = group("Playback", None);
    let bitrates = PlaybackPreferences::BITRATE_CHOICES;
    let titles: Vec<&str> = bitrates.iter().map(|(title, _)| *title).collect();
    let bitrate_row = |title: &str, subtitle: &str, current: i64, local: bool| {
        let selected = bitrates.iter().position(|(_, bits)| *bits == current).unwrap_or(0);
        let app = app.clone();
        combo(title, Some(subtitle), &titles, selected, move |index| {
            change(&app, |preferences| {
                let target = if local {
                    &mut preferences.local_playback
                } else {
                    &mut preferences.remote_playback
                };
                target.max_bitrate = bitrates[index].1;
            });
        })
    };
    playback.add(&bitrate_row(
        "Quality at Home",
        "On the home network",
        preferences.local_playback.max_bitrate,
        true,
    ));
    playback.add(&bitrate_row(
        "Quality Away",
        "Remote or metered connections",
        preferences.remote_playback.max_bitrate,
        false,
    ));
    let autoplay = app.clone();
    playback.add(&switch(
        "Play Next Episode Automatically",
        preferences.autoplay_next,
        move |on| {
            change(&autoplay, |preferences| preferences.autoplay_next = on);
        },
    ));
    let modes = [
        SubtitleMode::Smart,
        SubtitleMode::Always,
        SubtitleMode::ForcedOnly,
        SubtitleMode::Never,
    ];
    let titles: Vec<&str> = modes.iter().map(|mode| mode.title()).collect();
    let selected = modes
        .iter()
        .position(|mode| *mode == preferences.subtitle_mode)
        .unwrap_or(0);
    let setting = app.clone();
    playback.add(&combo("Subtitles", None, &titles, selected, move |index| {
        change(&setting, |preferences| preferences.subtitle_mode = modes[index]);
    }));
    let sizes = [
        SubtitleSize::Small,
        SubtitleSize::Normal,
        SubtitleSize::Large,
        SubtitleSize::Huge,
    ];
    let titles: Vec<&str> = sizes.iter().map(|size| size.title()).collect();
    let selected = sizes
        .iter()
        .position(|size| *size == preferences.subtitle_size)
        .unwrap_or(1);
    let setting = app.clone();
    playback.add(&combo("Subtitle Size", None, &titles, selected, move |index| {
        change(&setting, |preferences| preferences.subtitle_size = sizes[index]);
    }));
    let languages: [(Option<&str>, &str); 9] = [
        (None, "Automatic"),
        (Some("eng"), "English"),
        (Some("jpn"), "Japanese"),
        (Some("spa"), "Spanish"),
        (Some("fre"), "French"),
        (Some("ger"), "German"),
        (Some("ita"), "Italian"),
        (Some("kor"), "Korean"),
        (Some("chi"), "Chinese"),
    ];
    let titles: Vec<&str> = languages.iter().map(|(_, title)| *title).collect();
    let position = |current: &Option<String>| {
        languages
            .iter()
            .position(|(code, _)| code.map(str::to_string) == *current)
            .unwrap_or(0)
    };
    let setting = app.clone();
    playback.add(&combo(
        "Subtitle Language",
        None,
        &titles,
        position(&preferences.preferred_subtitle_language),
        move |index| {
            change(&setting, |preferences| {
                preferences.preferred_subtitle_language = languages[index].0.map(str::to_string);
            });
        },
    ));
    let setting = app.clone();
    playback.add(&combo(
        "Audio Language",
        None,
        &titles,
        position(&preferences.preferred_audio_language),
        move |index| {
            change(&setting, |preferences| {
                preferences.preferred_audio_language = languages[index].0.map(str::to_string);
            });
        },
    ));
    playback
}

fn skipping_group(app: &Arc<AppState>) -> adw::PreferencesGroup {
    let preferences = app.snapshot().preferences;
    let skipping = group(
        "Skipping",
        Some("For intros, recaps and credits the server has marked, with a plugin such as Intro Skipper."),
    );
    let actions = [SegmentAction::Ask, SegmentAction::Skip, SegmentAction::Ignore];
    let titles: Vec<&str> = actions.iter().map(|action| action.title()).collect();
    for kind in [
        MediaSegmentKind::Intro,
        MediaSegmentKind::Recap,
        MediaSegmentKind::Preview,
        MediaSegmentKind::Outro,
        MediaSegmentKind::Commercial,
    ] {
        let title = if kind == MediaSegmentKind::Outro {
            "Credits"
        } else {
            kind.as_str()
        };
        let selected = actions
            .iter()
            .position(|action| *action == preferences.action_for(kind))
            .unwrap_or(0);
        let setting = app.clone();
        skipping.add(&combo(title, None, &titles, selected, move |index| {
            change(&setting, |preferences| {
                preferences.segment_actions.insert(kind, actions[index]);
            });
        }));
    }
    skipping
}

fn diagnostics_group(app: &Arc<AppState>, shell: &Rc<Shell>) -> adw::PreferencesGroup {
    let diagnostics = group("Diagnostics", None);
    let events = action_row(
        "Recent Events",
        Some("What played how, and what went wrong"),
        Some("utilities-terminal-symbolic"),
    );
    events.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    events.set_activatable(true);
    let log = app.diagnostics().clone();
    events.connect_activated(move |_| {
        let text = log.text();
        let label = widgets::wrapping(widgets::label(
            if text.is_empty() { "Nothing yet." } else { &text },
            &["monospace"],
        ));
        label.set_selectable(true);
        dialogs::sheet(
            "Recent Events",
            &widgets::vertical_scroller(&widgets::margin(label, 16)),
            760,
            560,
        );
    });
    diagnostics.add(&events);
    let send = adw::ButtonRow::new();
    send.set_title("Send Log to Server");
    send.set_start_icon_name(Some("mail-send-symbolic"));
    let (sending, window) = (app.clone(), shell.window.clone());
    send.connect_activated(move |_| {
        let Some(client) = sending.client() else {
            return;
        };
        let text = sending.diagnostics().text();
        let window = window.clone();
        runtime::run(
            async move { client.send_log(&text).await },
            move |result| match result {
                Ok(()) => window.toast("Sent to the server\u{2019}s log"),
                Err(error) => window.toast(&error.message),
            },
        );
    });
    diagnostics.add(&send);
    let device = &app.device().device_id;
    let short: String = device.chars().take(8).collect();
    diagnostics.add(&action_row(
        "Version",
        Some(&format!("{} · device {short}", app.device().version)),
        None,
    ));
    diagnostics
}
