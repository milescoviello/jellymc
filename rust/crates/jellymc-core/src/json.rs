use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serializer};

pub const TICKS_PER_SECOND: f64 = 10_000_000.0;

pub fn seconds(ticks: i64) -> f64 {
    ticks as f64 / TICKS_PER_SECOND
}

pub fn from_seconds(seconds: f64) -> i64 {
    (seconds * TICKS_PER_SECOND).round() as i64
}

pub fn clock(seconds: f64) -> String {
    let total = (seconds.floor() as i64).max(0);
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}

pub fn runtime(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round() as i64;
    if minutes < 60 {
        return format!("{} min", minutes.max(1));
    }
    if minutes % 60 == 0 {
        format!("{} hr", minutes / 60)
    } else {
        format!("{} hr {} min", minutes / 60, minutes % 60)
    }
}

pub fn remaining(seconds: f64) -> String {
    format!("{} left", runtime(seconds))
}

pub fn byte_count(bytes: i64) -> String {
    if bytes == 0 {
        return "Zero KB".into();
    }
    let size = bytes.unsigned_abs() as f64;
    let sign = if bytes < 0 { "-" } else { "" };
    let trimmed = |value: f64, places: usize| {
        let text = format!("{value:.places$}");
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        }
    };
    match size {
        size if size < 1_000.0 => format!("{bytes} byte{}", if size == 1.0 { "" } else { "s" }),
        size if size < 1e6 => format!("{sign}{} KB", trimmed(size / 1e3, 0)),
        size if size < 1e9 => format!("{sign}{} MB", trimmed(size / 1e6, 1)),
        size if size < 1e12 => format!("{sign}{} GB", trimmed(size / 1e9, 2)),
        size => format!("{sign}{} TB", trimmed(size / 1e12, 2)),
    }
}

pub fn parse_date(value: &str) -> Option<DateTime<Utc>> {
    let mut text = value.to_string();
    if !text.ends_with('Z')
        && !text.contains('+')
        && text.len() > 10
        && !text.get(10..).is_some_and(|rest| rest.contains('-'))
    {
        text.push('Z');
    }
    if let Some(dot) = text.find('.') {
        let start = dot + 1;
        let digits = text[start..].bytes().take_while(|byte| byte.is_ascii_digit()).count();
        let mut millis: String = text[start..start + digits].chars().take(3).collect();
        while millis.len() < 3 {
            millis.push('0');
        }
        text = format!("{}.{}{}", &text[..dot], millis, &text[start + digits..]);
    }
    DateTime::parse_from_rfc3339(&text)
        .ok()
        .map(|date| date.with_timezone(&Utc))
}

pub fn format_date(date: &DateTime<Utc>) -> String {
    date.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

pub mod date_option {
    use super::*;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Option::<String>::deserialize(deserializer)?;
        value
            .map(|text| {
                parse_date(&text)
                    .map(Some)
                    .ok_or_else(|| serde::de::Error::custom(format!("not a date: {text}")))
            })
            .unwrap_or(Ok(None))
    }

    pub fn serialize<S>(value: &Option<DateTime<Utc>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Some(date) => serializer.serialize_some(&format_date(date)),
            None => serializer.serialize_none(),
        }
    }
}

pub mod date {
    use super::*;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        parse_date(&text).ok_or_else(|| serde::de::Error::custom(format!("not a date: {text}")))
    }

    pub fn serialize<S>(value: &DateTime<Utc>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format_date(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_server_fractions_and_missing_zones() {
        let date = parse_date("2026-10-18T19:12:34.1234567Z").unwrap();
        assert_eq!(date.timestamp_subsec_millis(), 123);
        assert!(parse_date("0001-01-01T00:00:00.0000000Z").is_some());
        assert!(parse_date("2026-10-18T19:12:34Z").is_some());
        assert!(parse_date("2026-10-18T19:12:34.5").is_some());
        assert!(parse_date("not a date").is_none());
    }

    #[test]
    fn formats_dotnet_dates() {
        let date = parse_date("2026-10-18T19:12:34.1234567Z").unwrap();
        assert_eq!(format_date(&date), "2026-10-18T19:12:34.123Z");
        let early = parse_date("0001-01-01T00:00:00.0000000Z").unwrap();
        assert_eq!(format_date(&early), "0001-01-01T00:00:00.000Z");
    }

    #[test]
    fn sizes_read_like_the_files_app() {
        assert_eq!(byte_count(0), "Zero KB");
        assert_eq!(byte_count(1), "1 byte");
        assert_eq!(byte_count(512), "512 bytes");
        assert_eq!(byte_count(1_500), "2 KB");
        assert_eq!(byte_count(1_500_000), "1.5 MB");
        assert_eq!(byte_count(42_000_000), "42 MB");
        assert_eq!(byte_count(1_234_567_890), "1.23 GB");
        assert_eq!(byte_count(3_600_000_000), "3.6 GB");
    }

    #[test]
    fn formats_ticks_and_durations() {
        assert_eq!(seconds(10_000_000), 1.0);
        assert_eq!(from_seconds(1.5), 15_000_000);
        assert_eq!(clock(3725.0), "1:02:05");
        assert_eq!(clock(65.0), "1:05");
        assert_eq!(runtime(6300.0), "1 hr 45 min");
        assert_eq!(runtime(7200.0), "2 hr");
        assert_eq!(runtime(2520.0), "42 min");
        assert_eq!(remaining(180.0), "3 min left");
    }
}
