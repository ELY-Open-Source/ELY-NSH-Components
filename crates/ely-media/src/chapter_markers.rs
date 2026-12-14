//! 1981 ChapterMarkers: a video's chapters: gaps cut in the seek rail at each chapter, and the chapters listed with their start times to jump to. (compose 91068e5b)

use ely_nsh_base::{ListVariant, ScrubberVariant, StackVariant, list, scrubber, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChapterMarkers`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChapterMarkersProps {
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The video's length, in seconds.
    #[prop(default)]
    pub length: Prop<f64>,
    /// Each chapter's start, in seconds.
    #[prop(default)]
    pub starts: Prop<Vec<f64>>,
    /// Each chapter's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// A list or an index.
    #[prop(default)]
    pub variant: Prop<ChapterMarkersVariant>,
}

/// The looks of [`ChapterMarkers`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChapterMarkersVariant {
    /// An index.
    #[default]
    Index,
    /// Rows.
    Rows,
}

/// What a [`ChapterMarkers`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChapterMarkersEvent {
    /// The playhead was moved.
    #[args(seconds)]
    Seek(f64),
}

/// a video's chapters: gaps cut in the seek rail at each chapter, and the chapters listed with their start times to jump to.
#[component]
pub fn ChapterMarkers(props: ChapterMarkersProps, cx: Scope<ChapterMarkersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            let stamp = |s: f64| SharedString::from(format!("{}:{:02}", s as u32 / 60, s as u32 % 60));
            stack().variant(StackVariant::Column)
                .child(
                    scrubber().label(copy::CM_RAIL()).value(Prop::bind(move || head.get())).duration(props.length).buffered(props.length).marks(props.starts).chapters(props.names).buffer_label(copy::CM_LOADED()).variant(ScrubberVariant::Chapters)
                        .on_seek(move |s: &f64| { head.set(*s); cx.emit(ChapterMarkersEvent::Seek(*s)) })
                )
                .child(
                    list().label(copy::CM_LIST()).items(props.names).empty(copy::CM_EMPTY())
                        .descriptions(Prop::bind(move || props.starts.with(|s| s.iter().map(|v| stamp(*v)).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ChapterMarkersVariant::Index => ListVariant::Index, ChapterMarkersVariant::Rows => ListVariant::Rows }))
                        .on_select(move |i: &u32| { let s = props.starts.with(|v| v.get(*i as usize).copied().unwrap_or(0.0)); head.set(s); cx.emit(ChapterMarkersEvent::Seek(s)) })
                )
        })
    })
}
