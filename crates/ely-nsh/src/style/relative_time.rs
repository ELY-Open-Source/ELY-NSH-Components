//! RelativeTime: how long ago or how soon a moment is, kept current while shown.

use std::time::Duration;

use nsh_base::theme;
use nsh_core::{prelude::*, time::unix_ms};

use super::tokens::{
    FONT_MONO, LEADING_BODY, LEADING_CAPTION, LEADING_TITLE, Size, TEXT_BODY, TEXT_CAPTION,
    TEXT_TITLE, WEIGHT_VALUE,
};
use crate::copy;

/// The props of [`RelativeTime`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RelativeTimeProps {
    /// The moment, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub time: Prop<f64>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;

/// Within this of now, a moment reads as now.
const NOW: f64 = 10.0 * SECOND;

/// The phrase for a moment `delta` milliseconds after now (negative: in the past), in whole units, rounded down; none for a delta that is no time.
fn phrase(delta: f64) -> Option<String> {
    let span = delta.abs();
    if !span.is_finite() {
        return None;
    }
    if span < NOW {
        return Some(copy::RELATIVE_NOW.to_owned());
    }
    let past = delta < 0.0;
    let (unit, template) = match span {
        s if s < MINUTE => (
            SECOND,
            if past {
                copy::RELATIVE_SECONDS_AGO
            } else {
                copy::RELATIVE_IN_SECONDS
            },
        ),
        s if s < HOUR => (
            MINUTE,
            if past {
                copy::RELATIVE_MINUTES_AGO
            } else {
                copy::RELATIVE_IN_MINUTES
            },
        ),
        s if s < DAY => (
            HOUR,
            if past {
                copy::RELATIVE_HOURS_AGO
            } else {
                copy::RELATIVE_IN_HOURS
            },
        ),
        _ => (
            DAY,
            if past {
                copy::RELATIVE_DAYS_AGO
            } else {
                copy::RELATIVE_IN_DAYS
            },
        ),
    };
    Some(template.replace("{n}", &((span / unit).floor() as u64).to_string()))
}

/// Type size and leading at a size.
fn metrics(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (TEXT_CAPTION, LEADING_CAPTION),
        Size::Default => (TEXT_BODY, LEADING_BODY),
        Size::Large => (TEXT_TITLE, LEADING_TITLE),
    }
}

/// Monospace text that rereads the clock every second; the text changes only when the phrase does; a time that is no moment shows nothing and logs an error.
#[component]
pub fn RelativeTime(props: RelativeTimeProps) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let now = signal(unix_ms());
    set_interval(Duration::from_secs(1), move || now.set(unix_ms()));
    effect(move || {
        let time = props.time.get();
        if !time.is_finite() {
            log::error!(target: "ely_nsh::relative_time", "time {time} is not a moment; nothing shows");
        }
    });
    let words = computed(move || {
        SharedString::from(phrase(props.time.get() - now.get()).unwrap_or_default())
    });
    text(move || words.get())
        .font_family(FONT_MONO.family)
        .font_weight(WEIGHT_VALUE)
        .tabular_nums()
        .text_size(move || metric().0)
        .line_height(move || metric().1)
        .text_color(move || theme().muted_foreground)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(template: &str, n: u64) -> String {
        template.replace("{n}", &n.to_string())
    }

    #[test]
    fn moments_near_now_read_as_now() {
        assert_eq!(phrase(0.0).as_deref(), Some(copy::RELATIVE_NOW));
        assert_eq!(phrase(-9_999.0).as_deref(), Some(copy::RELATIVE_NOW));
        assert_eq!(phrase(f64::NAN), None);
        assert_eq!(phrase(f64::INFINITY), None);
    }

    #[test]
    fn each_span_takes_its_largest_whole_unit() {
        assert_eq!(
            phrase(-45.0 * SECOND).as_deref(),
            Some(with(copy::RELATIVE_SECONDS_AGO, 45).as_str())
        );
        assert_eq!(
            phrase(-(2.0 * MINUTE + 59.0 * SECOND)).as_deref(),
            Some(with(copy::RELATIVE_MINUTES_AGO, 2).as_str())
        );
        assert_eq!(
            phrase(-3.0 * HOUR).as_deref(),
            Some(with(copy::RELATIVE_HOURS_AGO, 3).as_str())
        );
        assert_eq!(
            phrase(-400.0 * DAY).as_deref(),
            Some(with(copy::RELATIVE_DAYS_AGO, 400).as_str())
        );
    }

    #[test]
    fn future_moments_read_ahead() {
        assert_eq!(
            phrase(12.0 * SECOND).as_deref(),
            Some(with(copy::RELATIVE_IN_SECONDS, 12).as_str())
        );
        assert_eq!(
            phrase(MINUTE).as_deref(),
            Some(with(copy::RELATIVE_IN_MINUTES, 1).as_str())
        );
        assert_eq!(
            phrase(5.0 * HOUR).as_deref(),
            Some(with(copy::RELATIVE_IN_HOURS, 5).as_str())
        );
        assert_eq!(
            phrase(2.0 * DAY).as_deref(),
            Some(with(copy::RELATIVE_IN_DAYS, 2).as_str())
        );
    }
}
