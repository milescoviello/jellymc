use jellymc_core::models::MediaStream;
use jellymc_core::playback::{PlayMethod, PlaybackPlan};

fn embedded(streams: Vec<MediaStream>, external_delivery_counts: bool) -> Vec<MediaStream> {
    let mut kept: Vec<MediaStream> = streams
        .into_iter()
        .filter(|stream| {
            stream.is_external != Some(true)
                && !(external_delivery_counts && stream.delivery_method.as_deref() == Some("External"))
        })
        .collect();
    kept.sort_by_key(|stream| stream.index);
    kept
}

fn position(streams: &[MediaStream], stream_index: i64) -> Option<i64> {
    streams
        .iter()
        .position(|stream| stream.index == stream_index)
        .map(|position| position as i64 + 1)
}

pub fn audio_id(stream_index: i64, plan: &PlaybackPlan) -> Option<i64> {
    position(&embedded(plan.audio_streams(), false), stream_index)
}

pub fn embedded_subtitle_id(stream_index: i64, plan: &PlaybackPlan) -> Option<i64> {
    if plan.method != PlayMethod::DirectPlay {
        return None;
    }
    position(&embedded(plan.subtitle_streams(), true), stream_index)
}

pub fn subtitle_id(stream_index: i64, plan: &PlaybackPlan) -> Option<i64> {
    if let Some(id) = embedded_subtitle_id(stream_index, plan) {
        return Some(id);
    }
    let position = plan
        .external_subtitles
        .iter()
        .position(|subtitle| subtitle.stream_index == stream_index)?;
    let embedded_count = if plan.method == PlayMethod::DirectPlay {
        embedded(plan.subtitle_streams(), true).len() as i64
    } else {
        0
    };
    Some(embedded_count + position as i64 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jellymc_core::models::{MediaSource, MediaStreamKind};
    use jellymc_core::playback::ExternalSubtitle;
    use url::Url;

    fn stream(kind: MediaStreamKind, index: i64, external: bool) -> MediaStream {
        MediaStream {
            kind,
            index,
            is_external: Some(external),
            delivery_method: external.then(|| "External".to_string()),
            ..Default::default()
        }
    }

    fn plan(method: PlayMethod) -> PlaybackPlan {
        PlaybackPlan {
            item_id: "i".into(),
            source: MediaSource {
                id: "m".into(),
                media_streams: Some(vec![
                    stream(MediaStreamKind::Subtitle, 0, true),
                    stream(MediaStreamKind::Video, 1, false),
                    stream(MediaStreamKind::Audio, 3, false),
                    stream(MediaStreamKind::Audio, 2, false),
                    stream(MediaStreamKind::Subtitle, 5, false),
                    stream(MediaStreamKind::Subtitle, 4, false),
                ]),
                ..Default::default()
            },
            play_session_id: None,
            method,
            url: Url::parse("http://example.com/v").unwrap(),
            start_seconds: 0.0,
            audio_index: Some(2),
            subtitle_index: None,
            external_subtitles: vec![ExternalSubtitle {
                stream_index: 0,
                url: Url::parse("http://example.com/s.vtt").unwrap(),
                title: "English".into(),
                language: Some("eng".into()),
                codec: Some("subrip".into()),
            }],
            transcode_reasons: Vec::new(),
            http_headers: Default::default(),
        }
    }

    #[test]
    fn tracks_are_numbered_the_way_mpv_counts_them() {
        let direct = plan(PlayMethod::DirectPlay);
        assert_eq!(audio_id(2, &direct), Some(1));
        assert_eq!(audio_id(3, &direct), Some(2));
        assert_eq!(audio_id(9, &direct), None);
        assert_eq!(subtitle_id(4, &direct), Some(1));
        assert_eq!(subtitle_id(5, &direct), Some(2));
        assert_eq!(subtitle_id(0, &direct), Some(3));
        let stream = plan(PlayMethod::Transcode);
        assert_eq!(embedded_subtitle_id(4, &stream), None);
        assert_eq!(subtitle_id(0, &stream), Some(1));
    }
}
