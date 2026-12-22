use std::collections::HashMap;
use std::sync::OnceLock;

use chrono::{DateTime, Local, TimeDelta, Utc};
use regex::Regex;

use crate::json;
use crate::library::{CardStyle, is_kind, is_video};
use crate::models::{BaseItem, ItemKind, MediaSource, Person};

const FRESH_TOMATO: &str = "\u{1F345}";
const ROTTEN_TOMATO: &str = "\u{1F922}";

pub fn meta_line(item: &BaseItem, now: DateTime<Utc>, episode_label: bool) -> String {
    let mut parts = Vec::new();
    if episode_label && let Some(label) = item.episode_label() {
        parts.push(label);
    }
    let series = is_kind(item, ItemKind::SERIES);
    if let Some(year) = item.production_year {
        if series && item.status.as_deref() == Some("Continuing") {
            parts.push(format!("{year}\u{2013}"));
        } else {
            parts.push(year.to_string());
        }
    }
    if let Some(runtime) = item.runtime()
        && !series
    {
        parts.push(json::runtime(runtime));
    }
    if series && let Some(count) = item.child_count {
        parts.push(format!("{count} Season{}", if count == 1 { "" } else { "s" }));
    }
    if let Some(rating) = &item.official_rating {
        parts.push(rating.clone());
    }
    if let Some(runtime) = item.runtime()
        && is_video(item)
    {
        let left = runtime - item.resume_seconds();
        let ends = now + TimeDelta::milliseconds((left * 1000.0) as i64);
        parts.push(format!("Ends at {}", clock(ends)));
    }
    parts.join(" · ")
}

pub fn clock(date: DateTime<Utc>) -> String {
    date.with_timezone(&Local).format("%H:%M").to_string()
}

pub fn card_lines(item: &BaseItem, style: CardStyle, on_parent: bool) -> (String, String) {
    if is_kind(item, ItemKind::EPISODE) {
        let place = [
            item.parent_index_number.map(|season| format!("S{season}")),
            item.index_number.map(|episode| format!("E{episode}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        let show = item.series_name.clone().unwrap_or_else(|| item.title());
        if style == CardStyle::Poster {
            return (show, if place.is_empty() { item.title() } else { place });
        }
        let second = [(!place.is_empty()).then_some(place), item.name.clone()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
        return (show, second);
    }
    if is_kind(item, ItemKind::SEASON) {
        let count = item
            .child_count
            .or(item.recursive_item_count)
            .map(|count| format!("{count} episode{}", if count == 1 { "" } else { "s" }));
        if on_parent {
            return (item.title(), count.unwrap_or_default());
        }
        let second = [Some(item.title()), count]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
        return (item.series_name.clone().unwrap_or_else(|| item.title()), second);
    }
    (item.title(), item.subtitle().unwrap_or_default())
}

fn patterns() -> &'static [(Regex, &'static str); 5] {
    static PATTERNS: OnceLock<[(Regex, &'static str); 5]> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        [
            (Regex::new(r"(?i)<br\s*/?>").unwrap(), "\n"),
            (Regex::new(r"(?i)</p>\s*<p[^>]*>").unwrap(), "\n\n"),
            (Regex::new(r"<[^>]+>").unwrap(), ""),
            (Regex::new(r"[ \t]*\n[ \t]*").unwrap(), "\n"),
            (Regex::new(r"\n{3,}").unwrap(), "\n\n"),
        ]
    })
}

pub fn plain_text(html: &str) -> String {
    let patterns = patterns();
    let mut text = html.to_string();
    for (pattern, replacement) in &patterns[..3] {
        text = pattern.replace_all(&text, *replacement).into_owned();
    }
    for (entity, character) in [
        ("&nbsp;", " "),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&apos;", "'"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
    ] {
        text = text.replace(entity, character);
    }
    text = text.replace('\r', "");
    for (pattern, replacement) in &patterns[3..] {
        text = pattern.replace_all(&text, *replacement).into_owned();
    }
    text.trim().to_string()
}

pub fn ratings(item: &BaseItem) -> Vec<String> {
    let mut ratings = Vec::new();
    if let Some(score) = item.community_rating.filter(|score| *score > 0.0) {
        ratings.push(format!("\u{2605} {score:.1}"));
    }
    if let Some(critics) = item.critic_rating.filter(|critics| *critics > 0.0) {
        let tomato = if critics >= 60.0 { FRESH_TOMATO } else { ROTTEN_TOMATO };
        ratings.push(format!("{tomato} {}%", critics as i64));
    }
    ratings
}

pub fn credits(item: &BaseItem) -> Vec<(String, String)> {
    let people = item.people.as_deref().unwrap_or_default();
    let names = |kind: &str| {
        people
            .iter()
            .filter(|person| person.person_type.as_deref() == Some(kind))
            .filter_map(|person| person.name.clone())
            .take(4)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let studios = item
        .studios
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter_map(|studio| studio.name.clone())
        .take(3)
        .collect::<Vec<_>>()
        .join(", ");
    [
        ("Directed by", names("Director")),
        ("Written by", names("Writer")),
        ("Studio", studios),
    ]
    .into_iter()
    .filter(|(_, names)| !names.is_empty())
    .map(|(title, names)| (title.to_string(), names))
    .collect()
}

pub fn cast_and_crew(item: &BaseItem) -> Vec<Person> {
    let people = item.people.as_deref().unwrap_or_default();
    let acts = |person: &&Person| matches!(person.person_type.as_deref(), Some("Actor" | "GuestStar"));
    people
        .iter()
        .filter(acts)
        .chain(people.iter().filter(|person| !acts(person)))
        .take(40)
        .cloned()
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unwatched {
    None,
    Mark,
    Count(i64),
}

pub fn unwatched(item: &BaseItem) -> Unwatched {
    if item.is_played() {
        return Unwatched::None;
    }
    let data = item.user_data.as_ref();
    match item.item_type.as_ref().map(|kind| kind.0.as_str()) {
        Some(ItemKind::SERIES | ItemKind::SEASON | ItemKind::BOX_SET) => {
            match data
                .and_then(|data| data.unplayed_item_count)
                .filter(|count| *count > 0)
            {
                Some(count) => Unwatched::Count(count),
                None => Unwatched::None,
            }
        }
        Some(ItemKind::MOVIE | ItemKind::EPISODE | ItemKind::VIDEO) => {
            if data.and_then(|data| data.playback_position_ticks).unwrap_or(0) > 0 {
                Unwatched::None
            } else {
                Unwatched::Mark
            }
        }
        _ => Unwatched::None,
    }
}

pub fn play_label(playable: &BaseItem, page: &BaseItem) -> String {
    let resume = playable.resume_seconds();
    let verb = if resume > 0.0 { "Resume" } else { "Play" };
    if (is_kind(page, ItemKind::SERIES) || is_kind(page, ItemKind::SEASON))
        && let Some(episode) = playable.episode_label()
    {
        return format!("{verb} {episode}");
    }
    if is_kind(page, ItemKind::BOX_SET) {
        return format!("{verb} {}", playable.title());
    }
    if is_kind(page, ItemKind::PLAYLIST) {
        return "Play".into();
    }
    if resume > 0.0 {
        format!("Resume {}", json::clock(resume))
    } else {
        "Play".into()
    }
}

pub fn media_rows(source: &MediaSource) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    if let Some(video) = source.video_stream() {
        let mut parts = vec![video.codec.as_ref().map(|codec| codec.to_uppercase())];
        if let (Some(width), Some(height)) = (video.width, video.height) {
            parts.push(Some(format!("{width}\u{00D7}{height}")));
        }
        if let Some(range) = video
            .video_range_type
            .clone()
            .filter(|range| range != "SDR" && range != "Unknown")
        {
            parts.push(Some(range));
        }
        parts.push(video.bit_depth.map(|depth| format!("{depth}-bit")));
        rows.push((
            "Video".to_string(),
            parts.into_iter().flatten().collect::<Vec<_>>().join(" · "),
        ));
    }
    for audio in source.audio_streams() {
        rows.push(("Audio".to_string(), audio.label()));
    }
    for subtitle in source.subtitle_streams() {
        let external = if subtitle.is_external == Some(true) {
            " (external)"
        } else {
            ""
        };
        rows.push(("Subtitles".to_string(), format!("{}{external}", subtitle.label())));
    }
    let file = [
        source.container.as_ref().map(|container| container.to_uppercase()),
        source.size.map(json::byte_count),
        source
            .bitrate
            .map(|bitrate| format!("{:.1} Mbps", bitrate as f64 / 1_000_000.0)),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    rows.push(("File".to_string(), file));
    rows
}

pub fn person_card(person: &Person) -> BaseItem {
    BaseItem {
        id: person.id.clone(),
        name: person.name.clone(),
        item_type: Some(ItemKind::new(ItemKind::PERSON)),
        image_tags: person
            .primary_image_tag
            .clone()
            .map(|tag| HashMap::from([("Primary".to_string(), tag)])),
        role: person.role.clone().or_else(|| person.person_type.clone()),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests;
