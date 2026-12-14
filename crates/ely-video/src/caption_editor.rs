//! 1478 CaptionEditor: captions to edit: the track and its cues by time, the cue under the playhead to rewrite, and keys to split or merge cues. (compose dd463052)

use ely_nsh_base::{Size, StackVariant, SubtitleTrackVariant, TextAreaVariant, button_group, stack, subtitle_track, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CaptionEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CaptionEditorProps {
    /// The caption tracks.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The chosen track's cues.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Each cue's start in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// Transcript or overlay.
    #[prop(default)]
    pub variant: Prop<CaptionEditorVariant>,
}

/// The looks of [`CaptionEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CaptionEditorVariant {
    /// A transcript.
    #[default]
    Transcript,
    /// An overlay.
    Overlay,
}

/// What a [`CaptionEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CaptionEditorEvent {
    /// Another track was chosen.
    #[args(track)]
    Track(u32),
    /// A cue was pressed.
    #[args(seconds)]
    Seek(f64),
    /// The cue under the playhead was rewritten.
    #[args(text)]
    Edit(String),
    /// A key was pressed: 0 split, 1 merge with the next.
    #[args(action)]
    Cue(u32),
}

/// captions to edit: the track and its cues by time, the cue under the playhead to rewrite, and keys to split or merge cues.
#[component]
pub fn CaptionEditor(props: CaptionEditorProps, cx: Scope<CaptionEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let current = move || props.times.with(|t| t.iter().rposition(|s| *s <= props.at.get()).unwrap_or(0));
            stack().variant(StackVariant::Column)
                .child(
                    subtitle_track().label(copy::CE_TRACKS()).off(copy::CE_OFF()).tracks(props.tracks).cues(props.cues).times(props.times).at(props.at).value(1)
                        .variant(Prop::bind(move || match props.variant.get() { CaptionEditorVariant::Transcript => SubtitleTrackVariant::Transcript, CaptionEditorVariant::Overlay => SubtitleTrackVariant::Overlay }))
                        .on_select(move |i: &u32| cx.emit(CaptionEditorEvent::Track(*i)))
                        .on_seek(move |s: &f64| cx.emit(CaptionEditorEvent::Seek(*s)))
                )
                .child(
                    text_area().label(copy::CE_CUE()).value(Prop::bind(move || props.cues.with(|c| c.get(current()).cloned().unwrap_or_default()))).max(84).variant(TextAreaVariant::Fixed).on_change(move |t: &String| cx.emit(CaptionEditorEvent::Edit(t.clone())))
                )
                .child(
                    button_group().label(copy::CE_ACTIONS()).items(split(copy::CE_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(CaptionEditorEvent::Cue(*k)))
                )
        })
    })
}
