//! 1927 GroupCallGrid: a group call: the people as tiles with the speaker framed in vermilion, a count of those in the call, and the call keys under them. (compose 514165b9)

use ely_nsh_base::{CallControlsVariant, CaptionVariant, StackVariant, VideoGridEvent, VideoGridVariant, call_controls, caption, stack, video_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupCallGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupCallGridProps {
    /// The people in the call.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each person's video; empty shows their avatar.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The indexes of the muted people.
    #[prop(default)]
    pub muted: Prop<Vec<u32>>,
    /// The index of the person speaking.
    #[prop(default)]
    pub speaker: Prop<u32>,
    /// A grid or a spotlight.
    #[prop(default)]
    pub variant: Prop<GroupCallGridVariant>,
}

/// The looks of [`GroupCallGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupCallGridVariant {
    /// A grid.
    #[default]
    Grid,
    /// A spotlight.
    Spotlight,
}

/// What a [`GroupCallGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupCallGridEvent {
    /// A tile was pinned or unpinned.
    #[args(person)]
    Pin(u32),
    /// The call was ended.
    End,
}

/// a group call: the people as tiles with the speaker framed in vermilion, a count of those in the call, and the call keys under them.
#[component]
pub fn GroupCallGrid(props: GroupCallGridProps, cx: Scope<GroupCallGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    caption().variant(CaptionVariant::Figure).text(Prop::bind(move || SharedString::from(copy::GC_COUNT().replace("{n}", &props.names.with(|n| n.len()).to_string()))))
                )
                .child(
                    video_grid().label(copy::GC_LABEL()).names(props.names).sources(props.sources).muted(props.muted).speaker(props.speaker).labels(split(copy::GC_WORDS())).max(9u32)
                        .variant(Prop::bind(move || match props.variant.get() { GroupCallGridVariant::Grid => VideoGridVariant::Grid, GroupCallGridVariant::Spotlight => VideoGridVariant::Spotlight }))
                        .on_pin(move |e: &VideoGridEvent| { let VideoGridEvent::Pin(i, _) = e; cx.emit(GroupCallGridEvent::Pin(*i)) })
                )
                .child(
                    call_controls().label(copy::GC_KEYS_LABEL()).labels(split(copy::GC_KEYS())).variant(CallControlsVariant::Dock)
                        .on_end(move || cx.emit(GroupCallGridEvent::End))
                )
        })
    })
}
