use super::*;

pub struct DownloadPlanner;

impl DownloadPlanner {
    pub fn quality(item: &BaseItem, player: PlayerKind, max_bitrate: i64) -> DownloadQuality {
        let source = item.media_sources.as_ref().and_then(|sources| sources.first());
        let (PlayerKind::AvPlayer, Some(source)) = (player, source) else {
            return DownloadQuality::Original;
        };
        let containers: Vec<String> = source
            .container
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::to_lowercase)
            .collect();
        let video = source
            .video_stream()
            .and_then(|stream| stream.codec)
            .unwrap_or_default();
        let video_ok = ["h264", "hevc"].contains(&video.as_str());
        let audio_ok = source.audio_streams().iter().all(|stream| {
            ["aac", "ac3", "eac3", "alac", "flac", "mp3"].contains(&stream.codec.as_deref().unwrap_or_default())
        });
        let playable = containers
            .iter()
            .any(|container| ["mp4", "m4v", "mov"].contains(&container.as_str()));
        if playable && video_ok && audio_ok {
            return DownloadQuality::Original;
        }
        let bitrate = max_bitrate.min(source.bitrate.unwrap_or(max_bitrate));
        DownloadQuality::Converted {
            bitrate: bitrate.max(2_000_000),
        }
    }

    pub fn url(record: &DownloadRecord, client: &JellyfinClient) -> Option<Url> {
        let id = &record.item.id;
        match record.quality {
            DownloadQuality::Original => client.authorized_url(&format!("Items/{id}/Download")),
            DownloadQuality::Converted { bitrate } => {
                let query = [
                    "static=false".to_string(),
                    format!("mediaSourceId={}", record.media_source_id),
                    format!("deviceId={}", client.device.device_id),
                    "videoCodec=hevc".into(),
                    "audioCodec=aac".into(),
                    "maxAudioChannels=6".into(),
                    format!("videoBitRate={bitrate}"),
                    "maxWidth=3840".into(),
                    "requireAvc=false".into(),
                    "allowVideoStreamCopy=true".into(),
                    "allowAudioStreamCopy=true".into(),
                ]
                .join("&");
                client.authorized_url(&format!("Videos/{id}/stream.mp4?{query}"))
            }
        }
    }

    pub fn expected_bytes(record: &DownloadRecord) -> Option<i64> {
        let DownloadQuality::Converted { bitrate } = record.quality else {
            return None;
        };
        let runtime = record.item.runtime().filter(|runtime| *runtime > 0.0)?;
        Some((bitrate as f64 / 8.0 * runtime) as i64)
    }

    pub fn subtitle_urls(record: &DownloadRecord, client: &JellyfinClient) -> Vec<(MediaStream, Url)> {
        let sources = record.item.media_sources.as_deref().unwrap_or_default();
        let source = sources
            .iter()
            .find(|source| source.id == record.media_source_id)
            .or(sources.first());
        source
            .map(MediaSource::subtitle_streams)
            .unwrap_or_default()
            .into_iter()
            .filter(|stream| stream.is_text_subtitle_stream == Some(true))
            .filter_map(|stream| {
                let path = format!(
                    "Videos/{}/{}/Subtitles/{}/0/Stream.vtt",
                    record.item.id, record.media_source_id, stream.index
                );
                let url = client.authorized_url(&path)?;
                Some((stream, url))
            })
            .collect()
    }
}
