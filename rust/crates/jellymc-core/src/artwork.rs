use url::Url;

use crate::client::{ImageRequest, JellyfinClient};
use crate::models::{BaseItem, ItemKind};

fn tag<'a>(item: &'a BaseItem, kind: &str) -> Option<&'a str> {
    item.image_tags.as_ref()?.get(kind).map(String::as_str)
}

fn is_episode(item: &BaseItem) -> bool {
    item.item_type.as_ref().is_some_and(|kind| kind.0 == ItemKind::EPISODE)
}

pub fn primary(item: &BaseItem, client: &JellyfinClient, width: i64) -> Option<Url> {
    if let Some(tag) = tag(item, "Primary") {
        return client.image_url(ImageRequest::new(&item.id, "Primary", Some(tag), width));
    }
    match (&item.series_id, &item.series_primary_image_tag) {
        (Some(series), Some(tag)) => client.image_url(ImageRequest::new(series, "Primary", Some(tag), width)),
        _ => None,
    }
}

pub fn poster(item: &BaseItem, client: &JellyfinClient, width: i64) -> Option<Url> {
    if is_episode(item)
        && let (Some(series), Some(tag)) = (&item.series_id, &item.series_primary_image_tag)
    {
        return client.image_url(ImageRequest::new(series, "Primary", Some(tag), width));
    }
    primary(item, client, width)
}

pub fn landscape(item: &BaseItem, client: &JellyfinClient, width: i64) -> Option<Url> {
    if is_episode(item)
        && let Some(tag) = tag(item, "Primary")
    {
        return client.image_url(ImageRequest::new(&item.id, "Primary", Some(tag), width));
    }
    if let Some(tag) = tag(item, "Thumb") {
        return client.image_url(ImageRequest::new(&item.id, "Thumb", Some(tag), width));
    }
    if let (Some(id), Some(tag)) = (&item.parent_thumb_item_id, &item.parent_thumb_image_tag) {
        return client.image_url(ImageRequest::new(id, "Thumb", Some(tag), width));
    }
    backdrop(item, client, width).or_else(|| primary(item, client, width))
}

pub fn backdrop(item: &BaseItem, client: &JellyfinClient, width: i64) -> Option<Url> {
    if let Some(tag) = item.backdrop_image_tags.as_ref().and_then(|tags| tags.first()) {
        return client.image_url(ImageRequest::new(&item.id, "Backdrop", Some(tag), width).at(0));
    }
    let id = item.parent_backdrop_item_id.as_ref()?;
    let tag = item.parent_backdrop_image_tags.as_ref()?.first()?;
    client.image_url(ImageRequest::new(id, "Backdrop", Some(tag), width).at(0))
}

pub fn logo(item: &BaseItem, client: &JellyfinClient, width: i64) -> Option<Url> {
    if let Some(tag) = tag(item, "Logo") {
        return client.image_url(ImageRequest::new(&item.id, "Logo", Some(tag), width));
    }
    match (&item.parent_logo_item_id, &item.parent_logo_image_tag) {
        (Some(id), Some(tag)) => client.image_url(ImageRequest::new(id, "Logo", Some(tag), width)),
        _ => None,
    }
}

pub fn readable_logo(item: &BaseItem, client: &JellyfinClient, width: i64) -> Option<Url> {
    let url = logo(item, client, width)?;
    let tag = tag(item, "Logo").or(item.parent_logo_image_tag.as_deref());
    let hash = tag.and_then(|tag| item.image_blur_hashes.as_ref()?.get("Logo")?.get(tag));
    if hash
        .and_then(|hash| blur_hash_lightness(hash))
        .is_some_and(|lightness| lightness < 0.12)
    {
        return None;
    }
    Some(url)
}

const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz#$%*+,-.:;=?@[]^_{|}~";

pub fn blur_hash_lightness(hash: &str) -> Option<f64> {
    let characters: Vec<char> = hash.chars().collect();
    if characters.len() < 6 {
        return None;
    }
    let mut value: u32 = 0;
    for character in &characters[2..6] {
        let digit = ALPHABET.iter().position(|letter| *letter as char == *character)? as u32;
        value = value * 83 + digit;
    }
    let red = f64::from((value >> 16) & 255);
    let green = f64::from((value >> 8) & 255);
    let blue = f64::from(value & 255);
    Some((0.2126 * red + 0.7152 * green + 0.0722 * blue) / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::DeviceIdentity;
    use std::collections::HashMap;

    fn client() -> JellyfinClient {
        JellyfinClient::new(
            "http://jelly.lan:8096",
            DeviceIdentity::new("Test", "device-1", "0.1.0"),
        )
        .signed_in("secret-token", "user-1")
    }

    #[test]
    fn reads_the_average_colour() {
        let light = blur_hash_lightness("OJC=,ya|IsoKIrj@az0lfQ$}j@NJazWD9fj@WDaz$}oKNJ").unwrap();
        assert!(light > 0.2);
        let dark = blur_hash_lightness("L00000fQfQfQfQfQfQfQfQfQfQfQ").unwrap();
        assert!(dark < 0.05);
        assert!(blur_hash_lightness("bad").is_none());
    }

    #[test]
    fn episodes_use_their_series_poster_and_their_own_still() {
        let episode = BaseItem {
            id: "e".into(),
            item_type: Some(ItemKind::new(ItemKind::EPISODE)),
            series_id: Some("s".into()),
            series_primary_image_tag: Some("st".into()),
            image_tags: Some(HashMap::from([("Primary".into(), "et".into())])),
            ..Default::default()
        };
        let client = client();
        assert_eq!(
            poster(&episode, &client, 300).unwrap().as_str(),
            "http://jelly.lan:8096/Items/s/Images/Primary?maxWidth=300&quality=90&tag=st"
        );
        assert_eq!(
            landscape(&episode, &client, 500).unwrap().as_str(),
            "http://jelly.lan:8096/Items/e/Images/Primary?maxWidth=500&quality=90&tag=et"
        );
    }

    #[test]
    fn films_fall_back_from_thumb_to_backdrop_to_primary() {
        let client = client();
        let mut film = BaseItem {
            id: "f".into(),
            item_type: Some(ItemKind::new(ItemKind::MOVIE)),
            image_tags: Some(HashMap::from([("Primary".into(), "p".into())])),
            backdrop_image_tags: Some(vec!["b".into()]),
            ..Default::default()
        };
        assert_eq!(
            landscape(&film, &client, 500).unwrap().as_str(),
            "http://jelly.lan:8096/Items/f/Images/Backdrop/0?maxWidth=500&quality=90&tag=b"
        );
        film.backdrop_image_tags = None;
        assert!(
            landscape(&film, &client, 500)
                .unwrap()
                .as_str()
                .contains("/Images/Primary?")
        );
        film.image_tags = None;
        assert!(landscape(&film, &client, 500).is_none());
    }

    #[test]
    fn dark_logos_are_left_out() {
        let client = client();
        let mut item = BaseItem {
            id: "f".into(),
            image_tags: Some(HashMap::from([("Logo".into(), "l".into())])),
            image_blur_hashes: Some(HashMap::from([(
                "Logo".into(),
                HashMap::from([("l".into(), "L00000fQfQfQfQfQfQfQfQfQfQfQ".into())]),
            )])),
            ..Default::default()
        };
        assert!(logo(&item, &client, 400).is_some());
        assert!(readable_logo(&item, &client, 400).is_none());
        item.image_blur_hashes = None;
        assert!(readable_logo(&item, &client, 400).is_some());
    }
}
