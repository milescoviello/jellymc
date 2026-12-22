use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::OnceLock;

use gtk4 as gtk;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use url::Url;

use crate::runtime;

const LIMIT: usize = 400;

type Waiting = Vec<Box<dyn FnOnce(Option<gdk::Texture>)>>;

#[derive(Default)]
struct Images {
    memory: HashMap<String, gdk::Texture>,
    order: VecDeque<String>,
    in_flight: HashMap<String, Waiting>,
}

thread_local! {
    static IMAGES: RefCell<Images> = RefCell::default();
}

static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();

pub fn set_directory(cache: &std::path::Path) {
    let directory = cache.join("images");
    let _ = std::fs::create_dir_all(&directory);
    let _ = DIRECTORY.set(directory);
}

fn http() -> &'static reqwest::Client {
    static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
    HTTP.get_or_init(reqwest::Client::new)
}

pub fn key(url: &Url) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in url.as_str().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    format!("{hash:x}")
}

pub fn cached(url: &Url) -> Option<gdk::Texture> {
    IMAGES.with(|images| images.borrow().memory.get(url.as_str()).cloned())
}

pub fn load(url: &Url, done: impl FnOnce(Option<gdk::Texture>) + 'static) {
    if let Some(texture) = cached(url) {
        done(Some(texture));
        return;
    }
    let first = IMAGES.with(|images| {
        let mut images = images.borrow_mut();
        let waiting = images.in_flight.entry(url.to_string()).or_default();
        waiting.push(Box::new(done));
        waiting.len() == 1
    });
    if !first {
        return;
    }
    let target = url.clone();
    let file = if url.scheme() == "file" {
        url.to_file_path().ok()
    } else {
        DIRECTORY.get().map(|directory| directory.join(key(url)))
    };
    runtime::run(fetch(target, file), {
        let url = url.to_string();
        move |texture| finish(&url, texture)
    });
}

async fn fetch(url: Url, file: Option<PathBuf>) -> Option<gdk::Texture> {
    if let Some(file) = &file
        && let Ok(data) = tokio::fs::read(file).await
        && let Some(texture) = decode(data)
    {
        return Some(texture);
    }
    if url.scheme() == "file" {
        return None;
    }
    let response = http().get(url).send().await.ok()?;
    if response.status().as_u16() != 200 {
        return None;
    }
    let data = response.bytes().await.ok()?.to_vec();
    let texture = decode(data.clone())?;
    if let Some(file) = file {
        let temporary = file.with_extension("partial");
        if tokio::fs::write(&temporary, &data).await.is_ok() {
            let _ = tokio::fs::rename(&temporary, &file).await;
        }
    }
    Some(texture)
}

fn decode(data: Vec<u8>) -> Option<gdk::Texture> {
    if data.is_empty() {
        return None;
    }
    gdk::Texture::from_bytes(&glib::Bytes::from_owned(data)).ok()
}

fn finish(url: &str, texture: Option<gdk::Texture>) {
    let waiting = IMAGES.with(|images| {
        let mut images = images.borrow_mut();
        if let Some(texture) = &texture {
            images.memory.insert(url.to_string(), texture.clone());
            images.order.push_back(url.to_string());
            if images.order.len() > LIMIT
                && let Some(oldest) = images.order.pop_front()
            {
                images.memory.remove(&oldest);
            }
        }
        images.in_flight.remove(url).unwrap_or_default()
    });
    for done in waiting {
        done(texture.clone());
    }
}

const TOKEN: &str = "jellymc-url";

pub fn show(picture: &gtk::Picture, url: Option<&Url>) {
    let Some(url) = url else {
        unsafe { picture.steal_data::<String>(TOKEN) };
        picture.set_paintable(None::<&gdk::Paintable>);
        return;
    };
    if let Some(texture) = cached(url) {
        unsafe { picture.set_data(TOKEN, url.to_string()) };
        picture.set_paintable(Some(&texture));
        return;
    }
    picture.set_paintable(None::<&gdk::Paintable>);
    unsafe { picture.set_data(TOKEN, url.to_string()) };
    let weak = picture.downgrade();
    let wanted = url.to_string();
    load(url, move |texture| {
        let Some(picture) = weak.upgrade() else {
            return;
        };
        let current = unsafe { picture.data::<String>(TOKEN).map(|token| token.as_ref().clone()) };
        if current.as_deref() == Some(wanted.as_str()) {
            picture.set_paintable(texture.as_ref());
        }
    });
}

pub fn lightness(texture: &gdk::Texture) -> Option<f64> {
    let (width, height) = (texture.width() as usize, texture.height() as usize);
    if width == 0 || height == 0 {
        return None;
    }
    let stride = width * 4;
    let mut bytes = vec![0u8; stride * height];
    texture.download(&mut bytes, stride);
    let step = (width.min(height) / 64).max(1);
    let (mut total, mut count) = (0.0, 0);
    for y in (0..height).step_by(step) {
        for x in (0..width).step_by(step) {
            let index = y * stride + x * 4;
            let alpha = f64::from(bytes[index + 3]);
            if alpha <= 160.0 {
                continue;
            }
            let blue = f64::from(bytes[index]) / alpha;
            let green = f64::from(bytes[index + 1]) / alpha;
            let red = f64::from(bytes[index + 2]) / alpha;
            total += 0.2126 * red + 0.7152 * green + 0.0722 * blue;
            count += 1;
        }
    }
    (count > 0).then(|| total / f64::from(count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_names_match_the_swift_apps() {
        let url = Url::parse("http://jelly.lan:8096/x").unwrap();
        assert_eq!(key(&url), "592bf5554a86028e");
    }
}
