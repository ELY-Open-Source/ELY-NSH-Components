//! PlaybackSpeed: the rates as one segmented row, each read as `{n}x`.

use nsh_core::prelude::*;

use super::{segmented_control::segmented_control, tokens::Size};
use crate::copy;

/// The props of [`PlaybackSpeed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PlaybackSpeedProps {
    /// What screen readers call the row, uppercased above it; Playback speed when empty.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The rates offered, in order; 0.5, 1, 1.25, 1.5 and 2 when empty.
    #[prop(default)]
    pub speeds: Prop<Vec<f32>>,
    /// The chosen rate; the app owns it and hears `onChange`.
    #[prop(default = 1.0)]
    pub value: Prop<f32>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`PlaybackSpeed`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaybackSpeedEvent {
    /// Another rate was chosen.
    Change(f32),
}

const SPEEDS: [f32; 5] = [0.5, 1.0, 1.25, 1.5, 2.0];

/// A rate as its segment reads: `1.25x`, `2x`.
pub fn spoken_speed(rate: f32) -> SharedString {
    let n = format!("{rate}");
    copy::SPEED_OPTION.replace("{n}", &n).into()
}

/// The app's rates, or the usual five.
fn rates(given: &[f32]) -> Vec<f32> {
    if given.is_empty() {
        SPEEDS.to_vec()
    } else {
        given.to_vec()
    }
}

/// One Tab stop over the rates; the arrows move and Space or Return chooses.
#[component]
pub fn PlaybackSpeed(props: PlaybackSpeedProps, cx: Scope<PlaybackSpeedEvent>) -> impl IntoElement {
    let name = move || {
        let given = props.label.get();
        if given.is_empty() {
            SharedString::from(copy::SPEED_LABEL)
        } else {
            given
        }
    };
    segmented_control()
        .label(name)
        .options(move || {
            props
                .speeds
                .with(|s| rates(s).into_iter().map(spoken_speed).collect::<Vec<_>>())
        })
        .value(move || spoken_speed(props.value.get()))
        .size(props.size)
        .disabled(props.disabled)
        .on_change(move |chosen: &SharedString| {
            let picked = props
                .speeds
                .with_untracked(|s| rates(s).into_iter().find(|r| spoken_speed(*r) == *chosen));
            match picked {
                Some(rate) => cx.emit(PlaybackSpeedEvent::Change(rate)),
                None => log::error!(target: "ely_nsh::playback_speed", "no rate reads {chosen:?}"),
            }
        })
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_read_without_trailing_zeros() {
        assert_eq!(spoken_speed(1.0).as_ref(), "1x");
        assert_eq!(spoken_speed(1.25).as_ref(), "1.25x");
        assert_eq!(rates(&[]).len(), 5);
    }
}
