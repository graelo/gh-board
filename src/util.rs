use std::borrow::Cow;
use std::sync::LazyLock;

use jiff::Timestamp;

static EMOJI_REPLACER: LazyLock<gh_emoji::Replacer> = LazyLock::new(gh_emoji::Replacer::new);

/// Expand GitHub emoji shortcodes (e.g. `:tada:` → 🎉) in the given text.
///
/// Returns `Cow::Borrowed` when no shortcodes are found, avoiding allocation.
pub(crate) fn expand_emoji(text: &str) -> Cow<'_, str> {
    EMOJI_REPLACER.replace_all(text)
}

/// Format a datetime according to the configured date format.
///
/// If `date_format` is `"relative"` (or empty/default), displays relative
/// times like `"2h"`, `"3d"`, `"1w"`. Otherwise, uses `strftime`-style
/// formatting.
pub(crate) fn format_date(dt: &Timestamp, date_format: &str) -> String {
    if date_format.is_empty() || date_format == "relative" {
        format_relative_time(dt, Timestamp::now())
    } else {
        dt.strftime(date_format).to_string()
    }
}

/// Format a timestamp in the system time zone for sidebar metadata.
pub(crate) fn format_local_date(dt: Timestamp) -> String {
    format_in_timezone(dt, jiff::tz::TimeZone::system())
}

fn format_in_timezone(dt: Timestamp, timezone: jiff::tz::TimeZone) -> String {
    dt.to_zoned_datetime(timezone)
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string()
}

/// Format the elapsed duration between two optional timestamps.
///
/// Returns e.g. `"12s"`, `"2m 05s"`, or an empty string when either timestamp
/// is `None`.
pub(crate) fn format_duration(
    started_at: Option<Timestamp>,
    completed_at: Option<Timestamp>,
) -> String {
    let (Some(start), Some(end)) = (started_at, completed_at) else {
        return String::new();
    };
    let secs = (end - start).as_secs().max(0).cast_unsigned();
    if secs < 60 {
        format!("{secs}s")
    } else {
        let m = secs / 60;
        let s = secs % 60;
        format!("{m}m{s:02}s")
    }
}

/// Format a datetime as relative time (e.g., `"2h"`, `"3d"`, `"1w"`).
fn format_relative_time(dt: &Timestamp, now: Timestamp) -> String {
    let seconds = (now - *dt).as_secs();

    let minutes = seconds / 60;
    if minutes < 1 {
        return "now".to_owned();
    }
    if minutes < 60 {
        return format!("{minutes}m");
    }

    let hours = seconds / 3_600;
    if hours < 24 {
        return format!("{hours}h");
    }

    let days = seconds / 86_400;
    if days < 7 {
        return format!("{days}d");
    }
    if days < 30 {
        return format!("{}w", days / 7);
    }
    if days < 365 {
        return format!("{}mo", days / 30);
    }

    format!("{}y", days / 365)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::SignedDuration;

    #[test]
    fn relative_time_preserves_thresholds_and_future_dates() {
        let now: Timestamp = "2025-01-01T00:00:00Z".parse().unwrap();
        for (seconds, expected) in [
            (-60, "now"),
            (0, "now"),
            (59, "now"),
            (60, "1m"),
            (3_599, "59m"),
            (3_600, "1h"),
            (86_399, "23h"),
            (86_400, "1d"),
            (604_800, "1w"),
            (2_592_000, "1mo"),
            (31_536_000, "1y"),
        ] {
            let then = now - SignedDuration::from_secs(seconds);
            assert_eq!(format_relative_time(&then, now), expected, "{seconds}s");
        }
    }

    #[test]
    fn duration_handles_missing_reversed_and_fractional_timestamps() {
        let start: Timestamp = "2025-01-01T00:00:00.5Z".parse().unwrap();
        let end: Timestamp = "2025-01-01T00:01:05.7Z".parse().unwrap();
        assert_eq!(format_duration(None, Some(end)), "");
        assert_eq!(format_duration(Some(start), None), "");
        assert_eq!(format_duration(Some(end), Some(start)), "0s");
        assert_eq!(format_duration(Some(start), Some(end)), "1m05s");
    }

    #[test]
    fn configured_dates_are_formatted_in_utc() {
        let dt: Timestamp = "2025-01-15T12:34:56.123+02:30".parse().unwrap();
        assert_eq!(format_date(&dt, "%Y-%m-%d %H:%M"), "2025-01-15 10:04");
        assert_eq!(
            format_date(&dt, "%Y-%m-%d %H:%M:%S %z"),
            "2025-01-15 10:04:56 +0000"
        );
    }

    #[test]
    fn local_date_respects_daylight_saving_transitions() {
        let zone = jiff::tz::TimeZone::get("America/New_York").unwrap();
        let before: Timestamp = "2025-03-09T06:59:59Z".parse().unwrap();
        let after: Timestamp = "2025-03-09T07:00:00Z".parse().unwrap();
        assert_eq!(
            format_in_timezone(before, zone.clone()),
            "2025-03-09 01:59:59"
        );
        assert_eq!(format_in_timezone(after, zone), "2025-03-09 03:00:00");
    }

    #[test]
    fn known_shortcode_is_expanded() {
        assert_eq!(expand_emoji(":tada:").as_ref(), "🎉");
    }

    #[test]
    fn unknown_shortcode_is_left_as_is() {
        assert_eq!(
            expand_emoji(":not_a_real_emoji:").as_ref(),
            ":not_a_real_emoji:"
        );
    }

    #[test]
    fn text_without_shortcodes_is_unchanged() {
        let result = expand_emoji("Hello, world!");
        assert!(matches!(result, Cow::Borrowed(_)));
        assert_eq!(result.as_ref(), "Hello, world!");
    }

    #[test]
    fn mixed_text_expands_only_known() {
        assert_eq!(
            expand_emoji("Hello :tada: :unknown:").as_ref(),
            "Hello 🎉 :unknown:"
        );
    }
}
