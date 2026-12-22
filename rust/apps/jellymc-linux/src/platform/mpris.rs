use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::glib::prelude::*;
use gtk4::prelude::*;

use crate::runtime;

const OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";
const BUS_NAME: &str = "org.mpris.MediaPlayer2.jellymc";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration: f64,
}

#[derive(Clone)]
struct State {
    track: Option<Track>,
    elapsed: f64,
    stamp: Instant,
    is_playing: bool,
    rate: f64,
    can_go_next: bool,
    art_url: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            track: None,
            elapsed: 0.0,
            stamp: Instant::now(),
            is_playing: false,
            rate: 1.0,
            can_go_next: false,
            art_url: None,
        }
    }
}

type Handler = Option<Rc<dyn Fn()>>;

#[derive(Default)]
pub struct Handlers {
    pub play: Handler,
    pub pause: Handler,
    pub toggle: Handler,
    pub next: Handler,
    pub previous: Handler,
    pub seek: Option<Rc<dyn Fn(f64)>>,
}

pub struct MediaControls {
    state: RefCell<State>,
    handlers: RefCell<Handlers>,
    connection: RefCell<Option<gio::DBusConnection>>,
    cache: PathBuf,
    raise: Rc<dyn Fn()>,
    quit: Rc<dyn Fn()>,
}

thread_local! {
    static SHARED: RefCell<Option<Rc<MediaControls>>> = const { RefCell::new(None) };
}

pub fn shared() -> Option<Rc<MediaControls>> {
    SHARED.with(|shared| shared.borrow().clone())
}

pub fn install(cache: PathBuf, raise: Rc<dyn Fn()>, quit: Rc<dyn Fn()>) {
    let controls = Rc::new(MediaControls {
        state: RefCell::default(),
        handlers: RefCell::default(),
        connection: RefCell::default(),
        cache,
        raise,
        quit,
    });
    let acquired = Rc::downgrade(&controls);
    gio::bus_own_name(
        gio::BusType::Session,
        BUS_NAME,
        gio::BusNameOwnerFlags::NONE,
        move |connection, _| {
            if let Some(controls) = acquired.upgrade() {
                controls.register(&connection);
            }
        },
        |_, _| {},
        |_, _| {},
    );
    SHARED.with(|shared| *shared.borrow_mut() = Some(controls));
}

fn position(state: &State, at: Instant) -> f64 {
    if !state.is_playing {
        return state.elapsed;
    }
    let moved = state.elapsed + at.duration_since(state.stamp).as_secs_f64() * state.rate;
    match state
        .track
        .as_ref()
        .map(|track| track.duration)
        .filter(|duration| *duration > 0.0)
    {
        Some(duration) => moved.min(duration),
        None => moved,
    }
}

fn track_path(id: Option<&str>) -> String {
    let Some(id) = id else {
        return "/org/mpris/MediaPlayer2/TrackList/NoTrack".into();
    };
    let safe: String = id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect();
    format!("/com/milescoviello/jellymc/item/i{safe}")
}

fn object_path(path: &str) -> glib::Variant {
    glib::variant::ObjectPath::try_from(path.to_string())
        .map(|path| path.to_variant())
        .unwrap_or_else(|_| "/".to_variant())
}

impl MediaControls {
    pub fn set_handlers(&self, handlers: Handlers) {
        *self.handlers.borrow_mut() = handlers;
    }

    pub fn update(&self, track: Track, elapsed: f64, is_playing: bool, can_go_next: bool) {
        let previous = self.state.borrow().clone();
        let same_track = previous.track.as_ref().map(|track| &track.id) == Some(&track.id);
        {
            let mut state = self.state.borrow_mut();
            state.track = Some(track.clone());
            state.elapsed = elapsed;
            state.stamp = Instant::now();
            state.is_playing = is_playing;
            state.rate = 1.0;
            state.can_go_next = can_go_next;
            if !same_track {
                state.art_url = None;
            }
        }
        let mut changed = Vec::new();
        if previous.track.as_ref() != Some(&track) {
            changed.push(("Metadata", self.metadata()));
        }
        if previous.is_playing != is_playing || previous.track.is_none() {
            changed.push(("PlaybackStatus", self.playback_status()));
        }
        if previous.can_go_next != can_go_next || previous.track.is_none() {
            changed.push(("CanGoNext", can_go_next.to_variant()));
        }
        self.emit_changed(changed);
        if same_track {
            let expected = position(&previous, self.state.borrow().stamp);
            if (expected - elapsed).abs() > 1.5 {
                self.emit_seeked(elapsed);
            }
        }
    }

    pub fn set_artwork(self: &Rc<Self>, texture: &gdk::Texture, id: &str) {
        let directory = self.cache.join("now-playing");
        let file = directory.join(format!("{}.png", id.replace('/', "_")));
        let data = texture.save_to_png_bytes().to_vec();
        let (weak, id, target) = (Rc::downgrade(self), id.to_string(), file.clone());
        runtime::run(
            async move {
                let _ = tokio::fs::remove_dir_all(&directory).await;
                tokio::fs::create_dir_all(&directory).await.is_ok() && tokio::fs::write(&target, data).await.is_ok()
            },
            move |written| {
                let Some(controls) = weak.upgrade() else {
                    return;
                };
                let current = controls.state.borrow().track.as_ref().map(|track| track.id.clone());
                if !written || current.as_deref() != Some(id.as_str()) {
                    return;
                }
                let url = url::Url::from_file_path(&file).map(|url| url.to_string()).ok();
                controls.state.borrow_mut().art_url = url;
                controls.emit_changed(vec![("Metadata", controls.metadata())]);
            },
        );
    }

    pub fn clear(&self) {
        *self.state.borrow_mut() = State::default();
        self.emit_changed(vec![
            ("Metadata", self.metadata()),
            ("PlaybackStatus", self.playback_status()),
        ]);
        *self.handlers.borrow_mut() = Handlers::default();
    }

    fn playback_status(&self) -> glib::Variant {
        let state = self.state.borrow();
        let status = match (&state.track, state.is_playing) {
            (None, _) => "Stopped",
            (Some(_), true) => "Playing",
            (Some(_), false) => "Paused",
        };
        status.to_variant()
    }

    fn metadata(&self) -> glib::Variant {
        let state = self.state.borrow();
        let dict = glib::VariantDict::new(None);
        dict.insert_value(
            "mpris:trackid",
            &object_path(&track_path(state.track.as_ref().map(|track| track.id.as_str()))),
        );
        if let Some(track) = &state.track {
            dict.insert_value("xesam:title", &track.title.to_variant());
            if let Some(artist) = &track.artist {
                dict.insert_value("xesam:artist", &vec![artist.clone()].to_variant());
            }
            if let Some(album) = &track.album {
                dict.insert_value("xesam:album", &album.to_variant());
            }
            dict.insert_value("mpris:length", &((track.duration * 1_000_000.0) as i64).to_variant());
            if let Some(art) = &state.art_url {
                dict.insert_value("mpris:artUrl", &art.to_variant());
            }
        }
        dict.end()
    }

    fn property(&self, name: &str) -> Option<glib::Variant> {
        let state = self.state.borrow().clone();
        let controllable = state.track.is_some();
        Some(match name {
            "CanQuit" | "CanRaise" | "CanControl" => true.to_variant(),
            "HasTrackList" => false.to_variant(),
            "Identity" => "jellymc".to_variant(),
            "DesktopEntry" => crate::APPLICATION_ID.to_variant(),
            "SupportedUriSchemes" | "SupportedMimeTypes" => Vec::<String>::new().to_variant(),
            "PlaybackStatus" => self.playback_status(),
            "Rate" => state.rate.to_variant(),
            "MinimumRate" => 0.5f64.to_variant(),
            "MaximumRate" => 2.0f64.to_variant(),
            "Metadata" => self.metadata(),
            "Volume" => 1.0f64.to_variant(),
            "Position" => ((position(&state, Instant::now()) * 1_000_000.0) as i64).to_variant(),
            "CanGoNext" => state.can_go_next.to_variant(),
            "CanGoPrevious" | "CanPlay" | "CanPause" | "CanSeek" => controllable.to_variant(),
            _ => return None,
        })
    }

    fn call(&self, method: &str, parameters: &glib::Variant) {
        let handler = |pick: fn(&Handlers) -> Handler| {
            let handler = pick(&self.handlers.borrow());
            if let Some(handler) = handler {
                handler();
            }
        };
        match method {
            "Raise" => (self.raise)(),
            "Quit" => (self.quit)(),
            "Play" => handler(|handlers| handlers.play.clone()),
            "Pause" | "Stop" => handler(|handlers| handlers.pause.clone()),
            "PlayPause" => handler(|handlers| handlers.toggle.clone()),
            "Next" => handler(|handlers| handlers.next.clone()),
            "Previous" => handler(|handlers| handlers.previous.clone()),
            "Seek" => {
                let Some(offset) = parameters.child_value(0).get::<i64>() else {
                    return;
                };
                let target = (position(&self.state.borrow(), Instant::now()) + offset as f64 / 1_000_000.0).max(0.0);
                let seek = self.handlers.borrow().seek.clone();
                if let Some(seek) = seek {
                    seek(target);
                }
            }
            "SetPosition" => {
                let path = parameters.child_value(0).str().map(str::to_string).unwrap_or_default();
                let Some(at) = parameters.child_value(1).get::<i64>() else {
                    return;
                };
                let current = track_path(self.state.borrow().track.as_ref().map(|track| track.id.as_str()));
                if path != current || at < 0 {
                    return;
                }
                let seek = self.handlers.borrow().seek.clone();
                if let Some(seek) = seek {
                    seek(at as f64 / 1_000_000.0);
                }
            }
            _ => {}
        }
    }

    fn register(self: &Rc<Self>, connection: &gio::DBusConnection) {
        *self.connection.borrow_mut() = Some(connection.clone());
        let Ok(node) = gio::DBusNodeInfo::for_xml(INTROSPECTION) else {
            return;
        };
        for name in ["org.mpris.MediaPlayer2", PLAYER] {
            let Some(interface) = node.lookup_interface(name) else {
                continue;
            };
            let (calls, properties) = (Rc::downgrade(self), Rc::downgrade(self));
            let _ = connection
                .register_object(OBJECT_PATH, &interface)
                .method_call(move |_, _, _, _, method, parameters, invocation| {
                    if let Some(controls) = calls.upgrade() {
                        controls.call(method, &parameters);
                    }
                    invocation.return_value(None);
                })
                .property(move |_, _, _, _, property| {
                    properties
                        .upgrade()
                        .and_then(|controls| controls.property(property))
                        .unwrap_or_else(|| false.to_variant())
                })
                .set_property(|_, _, _, _, _, _| true)
                .build();
        }
    }

    fn emit_changed(&self, properties: Vec<(&str, glib::Variant)>) {
        let Some(connection) = self.connection.borrow().clone() else {
            return;
        };
        if properties.is_empty() {
            return;
        }
        let dict = glib::VariantDict::new(None);
        for (name, value) in properties {
            dict.insert_value(name, &value);
        }
        let parameters = (PLAYER, dict.end(), Vec::<String>::new()).to_variant();
        let _ = connection.emit_signal(
            None,
            OBJECT_PATH,
            "org.freedesktop.DBus.Properties",
            "PropertiesChanged",
            Some(&parameters),
        );
    }

    fn emit_seeked(&self, seconds: f64) {
        let Some(connection) = self.connection.borrow().clone() else {
            return;
        };
        let parameters = ((seconds * 1_000_000.0) as i64,).to_variant();
        let _ = connection.emit_signal(None, OBJECT_PATH, PLAYER, "Seeked", Some(&parameters));
    }
}

const INTROSPECTION: &str = r#"<node>
  <interface name="org.mpris.MediaPlayer2">
    <method name="Raise"/>
    <method name="Quit"/>
    <property name="CanQuit" type="b" access="read"/>
    <property name="CanRaise" type="b" access="read"/>
    <property name="HasTrackList" type="b" access="read"/>
    <property name="Identity" type="s" access="read"/>
    <property name="DesktopEntry" type="s" access="read"/>
    <property name="SupportedUriSchemes" type="as" access="read"/>
    <property name="SupportedMimeTypes" type="as" access="read"/>
  </interface>
  <interface name="org.mpris.MediaPlayer2.Player">
    <method name="Next"/>
    <method name="Previous"/>
    <method name="Pause"/>
    <method name="PlayPause"/>
    <method name="Stop"/>
    <method name="Play"/>
    <method name="Seek"><arg direction="in" name="Offset" type="x"/></method>
    <method name="SetPosition">
      <arg direction="in" name="TrackId" type="o"/>
      <arg direction="in" name="Position" type="x"/>
    </method>
    <method name="OpenUri"><arg direction="in" name="Uri" type="s"/></method>
    <signal name="Seeked"><arg name="Position" type="x"/></signal>
    <property name="PlaybackStatus" type="s" access="read"/>
    <property name="Rate" type="d" access="readwrite"/>
    <property name="Metadata" type="a{sv}" access="read"/>
    <property name="Volume" type="d" access="readwrite"/>
    <property name="Position" type="x" access="read"/>
    <property name="MinimumRate" type="d" access="read"/>
    <property name="MaximumRate" type="d" access="read"/>
    <property name="CanGoNext" type="b" access="read"/>
    <property name="CanGoPrevious" type="b" access="read"/>
    <property name="CanPlay" type="b" access="read"/>
    <property name="CanPause" type="b" access="read"/>
    <property name="CanSeek" type="b" access="read"/>
    <property name="CanControl" type="b" access="read"/>
  </interface>
</node>"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_ids_are_valid_object_paths() {
        assert_eq!(track_path(Some("a1-b2")), "/com/milescoviello/jellymc/item/ia1_b2");
        assert_eq!(track_path(None), "/org/mpris/MediaPlayer2/TrackList/NoTrack");
        assert!(glib::variant::ObjectPath::try_from(track_path(Some("x/y z"))).is_ok());
    }
}
