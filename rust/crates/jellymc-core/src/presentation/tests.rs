use super::*;
use crate::models::{MediaStream, MediaStreamKind, NameIdPair, Recommendation, UserItemData};

fn kind(id: &str, kind: &str) -> BaseItem {
    BaseItem {
        id: id.into(),
        item_type: Some(ItemKind::new(kind)),
        ..Default::default()
    }
}

fn person(id: &str, name: &str, role: Option<&str>, kind: &str) -> Person {
    Person {
        id: id.into(),
        name: Some(name.into()),
        role: role.map(str::to_string),
        person_type: Some(kind.into()),
        primary_image_tag: None,
    }
}

#[test]
fn corners_say_what_is_left() {
    let mut film = kind("f", ItemKind::MOVIE);
    assert_eq!(unwatched(&film), Unwatched::Mark);
    film.user_data = Some(UserItemData {
        playback_position_ticks: Some(100),
        ..Default::default()
    });
    assert_eq!(unwatched(&film), Unwatched::None);
    film.user_data = Some(UserItemData {
        played: Some(true),
        ..Default::default()
    });
    assert_eq!(unwatched(&film), Unwatched::None);
    let mut show = kind("s", ItemKind::SERIES);
    show.user_data = Some(UserItemData {
        unplayed_item_count: Some(4),
        ..Default::default()
    });
    assert_eq!(unwatched(&show), Unwatched::Count(4));
}

#[test]
fn details_read_like_plex() {
    let film = BaseItem {
        production_year: Some(2010),
        official_rating: Some("PG-13".into()),
        run_time_ticks: Some(json::from_seconds(6300.0)),
        community_rating: Some(7.4),
        critic_rating: Some(85.0),
        people: Some(vec![
            person("1", "Actor One", Some("Hero"), "Actor"),
            person("2", "Dee Rector", None, "Director"),
            person("3", "Rita Writer", None, "Writer"),
        ]),
        studios: Some(vec![NameIdPair {
            name: Some("Blender".into()),
            id: Some("b".into()),
        }]),
        ..kind("f", ItemKind::MOVIE)
    };
    let meta = meta_line(&film, DateTime::from_timestamp(0, 0).unwrap(), true);
    assert!(meta.starts_with("2010 · 1 hr 45 min · PG-13 · Ends at "), "{meta}");
    assert_eq!(ratings(&film), ["\u{2605} 7.4", "\u{1F345} 85%"]);
    let credits = credits(&film);
    let titles: Vec<&str> = credits.iter().map(|(title, _)| title.as_str()).collect();
    assert_eq!(titles, ["Directed by", "Written by", "Studio"]);
    assert_eq!(credits[0].1, "Dee Rector");
    let ids: Vec<String> = cast_and_crew(&film).into_iter().map(|person| person.id).collect();
    assert_eq!(ids, ["1", "2", "3"]);
}

#[test]
fn a_running_show_reads_open_ended_with_its_seasons() {
    let show = BaseItem {
        production_year: Some(2019),
        status: Some("Continuing".into()),
        child_count: Some(3),
        run_time_ticks: Some(json::from_seconds(2700.0)),
        critic_rating: Some(40.0),
        ..kind("s", ItemKind::SERIES)
    };
    assert_eq!(meta_line(&show, Utc::now(), true), "2019\u{2013} · 3 Seasons");
    assert_eq!(ratings(&show), ["\u{1F922} 40%"]);
}

#[test]
fn recommendations_get_plex_titles() {
    let title = |kind: &str| {
        Recommendation {
            items: Some(Vec::new()),
            recommendation_type: Some(kind.into()),
            baseline_item_name: Some("Sintel".into()),
            category_id: None,
        }
        .title()
    };
    assert_eq!(
        title("SimilarToRecentlyPlayed").as_deref(),
        Some("Because You Watched Sintel")
    );
    assert_eq!(
        title("HasDirectorFromRecentlyPlayed").as_deref(),
        Some("Top Movies by Sintel")
    );
    assert_eq!(title("HasLikedActor").as_deref(), Some("Top Movies Starring Sintel"));
    assert_eq!(title("Unknown"), None);
}

#[test]
fn episodes_and_seasons_read_like_plex() {
    let episode = BaseItem {
        name: Some("The Lighthouse".into()),
        series_name: Some("Harbour Lights".into()),
        parent_index_number: Some(2),
        index_number: Some(3),
        ..kind("e", ItemKind::EPISODE)
    };
    let lines = |item: &BaseItem, style, on_parent| {
        let (title, subtitle) = card_lines(item, style, on_parent);
        (title, subtitle)
    };
    assert_eq!(
        lines(&episode, CardStyle::Poster, false),
        ("Harbour Lights".into(), "S2 · E3".into())
    );
    assert_eq!(
        lines(&episode, CardStyle::Landscape, false),
        ("Harbour Lights".into(), "S2 · E3 · The Lighthouse".into())
    );
    let season = BaseItem {
        name: Some("Season 1".into()),
        series_name: Some("Harbour Lights".into()),
        child_count: Some(5),
        ..kind("s", ItemKind::SEASON)
    };
    assert_eq!(
        lines(&season, CardStyle::Poster, false),
        ("Harbour Lights".into(), "Season 1 · 5 episodes".into())
    );
    assert_eq!(
        lines(&season, CardStyle::Poster, true),
        ("Season 1".into(), "5 episodes".into())
    );
    let film = BaseItem {
        name: Some("Sintel".into()),
        production_year: Some(2010),
        ..kind("f", ItemKind::MOVIE)
    };
    assert_eq!(lines(&film, CardStyle::Poster, false), ("Sintel".into(), "2010".into()));
}

#[test]
fn summaries_lose_their_html() {
    let html = "A keeper tends the light.<br><br>\nStorms &amp; ships <i>come</i>.<br/><br><br>(Source: example)";
    assert_eq!(
        plain_text(html),
        "A keeper tends the light.\n\nStorms & ships come.\n\n(Source: example)"
    );
    assert_eq!(plain_text("Plain."), "Plain.");
    assert_eq!(plain_text("One.<br><br>\r\n \r\nTwo."), "One.\n\nTwo.");
}

#[test]
fn says_what_it_plays() {
    let film = BaseItem {
        name: Some("Sintel".into()),
        ..kind("f", ItemKind::MOVIE)
    };
    let collection = kind("c", ItemKind::BOX_SET);
    assert_eq!(play_label(&film, &collection), "Play Sintel");
    assert_eq!(play_label(&film, &film), "Play");
    let started = BaseItem {
        user_data: Some(UserItemData {
            playback_position_ticks: Some(json::from_seconds(90.0)),
            ..Default::default()
        }),
        ..film.clone()
    };
    assert_eq!(play_label(&started, &started), "Resume 1:30");
    let episode = BaseItem {
        parent_index_number: Some(1),
        index_number: Some(3),
        ..kind("e", ItemKind::EPISODE)
    };
    assert_eq!(play_label(&episode, &kind("s", ItemKind::SERIES)), "Play S1:E3");
    assert_eq!(play_label(&kind("f", ""), &kind("pl", ItemKind::PLAYLIST)), "Play");
}

#[test]
fn the_media_panel_says_what_is_in_the_file() {
    let source = MediaSource {
        id: "ms".into(),
        container: Some("mkv".into()),
        size: Some(1_234_567_890),
        bitrate: Some(8_250_000),
        media_streams: Some(vec![
            MediaStream {
                kind: MediaStreamKind::Video,
                codec: Some("hevc".into()),
                width: Some(3840),
                height: Some(2160),
                video_range_type: Some("HDR10".into()),
                bit_depth: Some(10),
                ..Default::default()
            },
            MediaStream {
                kind: MediaStreamKind::Subtitle,
                index: 2,
                display_title: Some("English".into()),
                is_external: Some(true),
                ..Default::default()
            },
        ]),
        ..Default::default()
    };
    let rows = media_rows(&source);
    assert_eq!(
        rows[0],
        ("Video".into(), "HEVC · 3840\u{00D7}2160 · HDR10 · 10-bit".into())
    );
    assert_eq!(rows[1], ("Subtitles".into(), "English (external)".into()));
    assert_eq!(rows[2], ("File".into(), "MKV · 1.23 GB · 8.2 Mbps".into()));
}

#[test]
fn a_person_becomes_a_card_with_their_role() {
    let card = person_card(&person("p", "Actor One", None, "Director"));
    assert!(is_kind(&card, ItemKind::PERSON));
    assert_eq!(card.role.as_deref(), Some("Director"));
}
