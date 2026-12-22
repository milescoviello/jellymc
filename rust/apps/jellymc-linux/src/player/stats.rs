use jellymc_core::json;
use jellymc_core::session::SessionSnapshot;

pub fn text(snapshot: &SessionSnapshot) -> String {
    let Some(plan) = &snapshot.plan else {
        return "Starting\u{2026}".into();
    };
    let mut lines = vec![
        format!("Method     {}", plan.method_title()),
        format!("Container  {}", plan.source.container.as_deref().unwrap_or("?")),
    ];
    if let Some(video) = plan.source.video_stream() {
        let size = match (video.width, video.height) {
            (Some(width), Some(height)) => format!("{width}\u{00D7}{height}"),
            _ => String::new(),
        };
        lines.push(format!(
            "Video      {} {size} {} {}",
            video.codec.as_deref().unwrap_or("?"),
            video.video_range_type.as_deref().unwrap_or(""),
            video.bit_depth.map(|depth| format!("{depth}-bit")).unwrap_or_default()
        ));
    }
    if let Some(audio) = plan
        .audio_streams()
        .iter()
        .find(|stream| Some(stream.index) == plan.audio_index)
    {
        lines.push(format!("Audio      {}", audio.label()));
    }
    if let Some(subtitle) = plan
        .subtitle_index
        .and_then(|index| plan.subtitle_streams().into_iter().find(|stream| stream.index == index))
    {
        lines.push(format!("Subtitles  {}", subtitle.label()));
    }
    if let Some(bitrate) = plan.source.bitrate {
        lines.push(format!("Bitrate    {:.1} Mbps", bitrate as f64 / 1_000_000.0));
    }
    if !plan.transcode_reasons.is_empty() {
        lines.push(format!("Because    {}", plan.reason_summary()));
    }
    lines.push(format!(
        "Position   {} / {}",
        json::clock(snapshot.position),
        json::clock(snapshot.duration)
    ));
    lines.join("\n")
}
