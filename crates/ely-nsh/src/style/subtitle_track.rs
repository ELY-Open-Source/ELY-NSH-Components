//! SubtitleTrack: Off and each track as one radio set.

use nsh_core::prelude::*;

use super::{radio_group::radio_group, tokens::Size};
use crate::copy;

/// The props of [`SubtitleTrack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SubtitleTrackProps {
    /// What screen readers call the set, uppercased above it; Subtitles when empty.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The tracks, by name, after Off.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The track shown; empty for Off. The app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`SubtitleTrack`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubtitleTrackEvent {
    /// Another track was chosen; empty for Off.
    Change(SharedString),
}

/// One Tab stop; the arrows move and choose. A track named like Off is an error, logged and left out.
#[component]
pub fn SubtitleTrack(props: SubtitleTrackProps, cx: Scope<SubtitleTrackEvent>) -> impl IntoElement {
    let name = move || {
        let given = props.label.get();
        if given.is_empty() {
            SharedString::from(copy::SUBTITLE_LABEL)
        } else {
            given
        }
    };
    let options = move || {
        props.tracks.with(|tracks| {
            let mut all = vec![SharedString::from(copy::SUBTITLE_OFF)];
            for track in tracks {
                if track.as_ref() == copy::SUBTITLE_OFF || track.trim().is_empty() {
                    log::error!(target: "ely_nsh::subtitle_track", "a track named {track:?} reads as Off; it is left out");
                } else {
                    all.push(track.clone());
                }
            }
            all
        })
    };
    radio_group()
        .label(name)
        .options(options)
        .value(move || {
            let v = props.value.get();
            if v.is_empty() {
                SharedString::from(copy::SUBTITLE_OFF)
            } else {
                v
            }
        })
        .size(props.size)
        .disabled(props.disabled)
        .on_change(move |chosen: &SharedString| {
            cx.emit(SubtitleTrackEvent::Change(
                if chosen.as_ref() == copy::SUBTITLE_OFF {
                    SharedString::default()
                } else {
                    chosen.clone()
                },
            ))
        })
        .into_element()
}
