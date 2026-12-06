//! Countdown: days, hours, minutes and seconds left to a moment, four Counters in segment digits that ease to each new value.

use std::time::Duration;

use nsh_core::{prelude::*, time::unix_ms};

use super::{
    counter::counter,
    tokens::{SPACE, SPACE_SMALL, Size},
    typography::label,
};
use crate::copy;

/// The props of [`Countdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CountdownProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The moment it counts to, in milliseconds since 1970 (`Date.now()`'s clock).
    #[prop(default)]
    pub until: Prop<f64>,
    /// Small, default or large digits.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Countdown`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CountdownEvent {
    /// The moment came, once per moment.
    End,
}

/// Days, hours, minutes and seconds in `ms`, rounded up to the second; none below zero.
pub(crate) fn parts(ms: f64) -> (u32, u32, u32, u32) {
    let s = if ms.is_finite() && ms > 0.0 {
        (ms / 1000.0).ceil() as u64
    } else {
        0
    };
    (
        (s / 86_400) as u32,
        (s / 3600 % 24) as u32,
        (s / 60 % 60) as u32,
        (s % 60) as u32,
    )
}

/// Ticks once a second; the counters ease to each value on the UI thread and screen readers hear the whole reading.
#[component]
pub fn Countdown(props: CountdownProps, cx: Scope<CountdownEvent>) -> impl IntoElement {
    let now = signal(unix_ms());
    set_interval(Duration::from_secs(1), move || now.set(unix_ms()));
    effect(move || {
        let until = props.until.get();
        if !until.is_finite() {
            log::error!(target: "ely_nsh::countdown", "until {until} is not a moment; it reads zero");
        }
    });
    let left = computed(move || parts(props.until.get() - now.get()));
    let ended = stored(std::collections::HashSet::<u64>::new());
    effect(move || {
        let until = props.until.get();
        let done = left.get() == (0, 0, 0, 0);
        if done && until.is_finite() && ended.with(|e| e.insert(until.to_bits())) {
            cx.emit(CountdownEvent::End);
        }
    });
    let reading = move || {
        let (d, h, m, s) = left.get();
        let words = if (d, h, m, s) == (0, 0, 0, 0) {
            copy::COUNTDOWN_DONE.to_string()
        } else {
            copy::COUNTDOWN_LEFT
                .replace("{d}", &d.to_string())
                .replace("{h}", &h.to_string())
                .replace("{m}", &m.to_string())
                .replace("{s}", &s.to_string())
        };
        let name = props.label.get();
        SharedString::from(if name.is_empty() {
            words
        } else {
            format!("{name}, {words}")
        })
    };
    let unit = move |name: &'static str, digits: u32, of: fn((u32, u32, u32, u32)) -> u32| {
        counter()
            .label(SharedString::from(name))
            .value(move || of(left.get()))
            .digits(move || {
                if digits == 0 {
                    (of(left.get()).max(1).ilog10() + 1).max(2)
                } else {
                    digits
                }
            })
            .size(props.size)
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(reading)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(
            view()
                .flex_row()
                .gap(SPACE)
                .child(unit(copy::COUNTDOWN_DAYS, 0, |p| p.0))
                .child(unit(copy::COUNTDOWN_HOURS, 2, |p| p.1))
                .child(unit(copy::COUNTDOWN_MINUTES, 2, |p| p.2))
                .child(unit(copy::COUNTDOWN_SECONDS, 2, |p| p.3)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_left_splits_into_units_and_rounds_up_to_the_second() {
        assert_eq!(
            parts(((2 * 86_400 + 3 * 3600 + 4 * 60 + 5) * 1000) as f64),
            (2, 3, 4, 5)
        );
        assert_eq!(parts(1.0), (0, 0, 0, 1));
        assert_eq!(parts(-5.0), (0, 0, 0, 0));
        assert_eq!(parts(f64::NAN), (0, 0, 0, 0));
    }
}
