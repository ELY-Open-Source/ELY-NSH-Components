//! 2003 TranscriptSync: an episode's words as it plays: a search over the transcript, the lines with the spoken one marked, and a press on a line to jump there. (compose 91068e5b)

use ely_nsh_base::{HighlightVariant, SearchFieldVariant, Size, StackVariant, SubtitleTrackVariant, highlight, search_field, stack, subtitle_track};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TranscriptSync`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TranscriptSyncProps {
    /// The transcript lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each line's start, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// An outline or quiet search.
    #[prop(default)]
    pub variant: Prop<TranscriptSyncVariant>,
}

/// The looks of [`TranscriptSync`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TranscriptSyncVariant {
    /// An outline search.
    #[default]
    Outline,
    /// A quiet search.
    Quiet,
}

/// What a [`TranscriptSync`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TranscriptSyncEvent {
    /// A line was pressed.
    #[args(seconds)]
    Seek(f64),
    /// The transcript was searched.
    #[args(query)]
    Search(String),
}

/// an episode's words as it plays: a search over the transcript, the lines with the spoken one marked, and a press on a line to jump there.
#[component]
pub fn TranscriptSync(props: TranscriptSyncProps, cx: Scope<TranscriptSyncEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let found = dynamic(move || { let q = query.get().to_lowercase(); if q.is_empty() { return stack().variant(StackVariant::Column).into_element() }
              stack().variant(StackVariant::Column).children(props.lines.get().into_iter().filter(move |l| l.to_lowercase().contains(&q)).take(3).map(move |l| highlight().text(l).query(query.get_untracked()).variant(HighlightVariant::Fill))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::TY_SEARCH()).placeholder(copy::TY_HINT()).clear(copy::TY_CLEAR()).value(Prop::bind(move || query.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TranscriptSyncVariant::Outline => SearchFieldVariant::Outline, TranscriptSyncVariant::Quiet => SearchFieldVariant::Quiet }))
                        .on_change(move |v: &String| query.set(v.clone().into()))
                        .on_submit(move |v: &String| cx.emit(TranscriptSyncEvent::Search(v.clone())))
                )
                .child(
                    found
                )
                .child(
                    subtitle_track().label(copy::TY_LABEL()).off(copy::TY_OFF()).tracks(vec![SharedString::from(copy::TY_TRACK())]).cues(props.lines).times(props.times).at(props.at).value(1u32).variant(SubtitleTrackVariant::Transcript)
                        .on_seek(move |s: &f64| cx.emit(TranscriptSyncEvent::Seek(*s)))
                )
        })
    })
}
