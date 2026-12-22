use url::Url;

use crate::playback::ExternalSubtitle;

#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Captions {
    pub cues: Vec<Cue>,
}

impl Captions {
    pub fn new(mut cues: Vec<Cue>) -> Self {
        cues.sort_by(|a, b| a.start.total_cmp(&b.start));
        Self { cues }
    }

    pub fn parse(source: &str) -> Self {
        let mut cues = Vec::new();
        let normalized = source.replace("\r\n", "\n");
        for block in normalized.split("\n\n") {
            let lines: Vec<&str> = block.split('\n').collect();
            let Some(timing) = lines.iter().position(|line| line.contains("-->")) else {
                continue;
            };
            let parts: Vec<&str> = lines[timing].split("-->").collect();
            if parts.len() != 2 {
                continue;
            }
            let end_text = parts[1].split(' ').find(|part| !part.is_empty()).unwrap_or_default();
            let (Some(start), Some(end)) = (seconds(parts[0]), seconds(end_text)) else {
                continue;
            };
            let text = lines[timing + 1..]
                .iter()
                .map(|line| strip_tags(line))
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            if !text.is_empty() {
                cues.push(Cue { start, end, text });
            }
        }
        Self::new(cues)
    }

    pub fn text_at(&self, time: f64) -> Option<String> {
        let showing: Vec<&str> = self
            .cues
            .iter()
            .filter(|cue| cue.start <= time && time < cue.end)
            .map(|cue| cue.text.as_str())
            .collect();
        (!showing.is_empty()).then(|| showing.join("\n"))
    }
}

pub fn seconds(text: &str) -> Option<f64> {
    let clean = text.trim_matches([' ', '\t']).replace(',', ".");
    let fields: Vec<&str> = clean.split(':').filter(|field| !field.is_empty()).collect();
    if !(2..=3).contains(&fields.len()) {
        return None;
    }
    let mut total: f64 = fields[fields.len() - 1].parse().ok()?;
    let mut multiplier = 60.0;
    for field in fields[..fields.len() - 1].iter().rev() {
        let value: f64 = field.parse().ok()?;
        total += value * multiplier;
        multiplier *= 60.0;
    }
    Some(total)
}

pub fn strip_tags(line: &str) -> String {
    let mut result = String::new();
    let mut depth = 0usize;
    let mut in_brace = false;
    for character in line.chars() {
        match character {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            '{' if !in_brace => in_brace = true,
            '}' if in_brace => in_brace = false,
            _ if depth == 0 && !in_brace => result.push(character),
            _ => {}
        }
    }
    result.trim_matches([' ', '\t']).to_string()
}

impl ExternalSubtitle {
    pub fn web_vtt_url(&self) -> Url {
        let mut url = self.url.clone();
        let path = url.path().to_string();
        if let Some(dot) = path.rfind('.')
            && !path[dot + 1..].contains('/')
        {
            url.set_path(&format!("{}.vtt", &path[..dot]));
        }
        url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_web_vtt_and_srt() {
        let vtt = "WEBVTT\n\n1\n00:00:02.000 --> 00:00:06.000 line:90%\n<i>This is</i> a plain subtitle.\n\n00:01:10.500 --> 00:01:12.000\n{\\an8}Two\nlines";
        let captions = Captions::parse(vtt);
        assert_eq!(captions.cues.len(), 2);
        assert_eq!(captions.text_at(1.0), None);
        assert_eq!(captions.text_at(3.0).as_deref(), Some("This is a plain subtitle."));
        assert_eq!(captions.text_at(71.0).as_deref(), Some("Two\nlines"));

        let srt = "1\r\n00:00:02,000 --> 00:00:06,000\r\nComma decimals\r\n\r\n";
        assert_eq!(Captions::parse(srt).text_at(2.5).as_deref(), Some("Comma decimals"));
    }

    #[test]
    fn timestamps() {
        assert_eq!(seconds("01:02:03.456"), Some(3723.456));
        assert_eq!(seconds("02:03.5"), Some(123.5));
        assert_eq!(seconds("nonsense"), None);
    }

    #[test]
    fn overlapping_cues_stack_earliest_first() {
        let captions = Captions::new(vec![
            Cue {
                start: 5.0,
                end: 9.0,
                text: "second".into(),
            },
            Cue {
                start: 1.0,
                end: 8.0,
                text: "first".into(),
            },
        ]);
        assert_eq!(captions.text_at(6.0).as_deref(), Some("first\nsecond"));
        assert_eq!(captions.text_at(8.5).as_deref(), Some("second"));
    }

    #[test]
    fn asks_the_server_for_web_vtt() {
        let subtitle = ExternalSubtitle {
            stream_index: 0,
            url: Url::parse("http://jelly.lan:8096/Videos/x/y/Subtitles/0/0/Stream.subrip?ApiKey=k").unwrap(),
            title: "English".into(),
            language: Some("eng".into()),
            codec: Some("subrip".into()),
        };
        assert_eq!(
            subtitle.web_vtt_url().as_str(),
            "http://jelly.lan:8096/Videos/x/y/Subtitles/0/0/Stream.vtt?ApiKey=k"
        );
    }
}
