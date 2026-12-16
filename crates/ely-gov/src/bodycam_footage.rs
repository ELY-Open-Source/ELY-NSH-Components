//! 2502 BodycamFootage: body camera footage: the clips with officer and time, the chosen clip in a player, and a key to mark it as evidence. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, VideoPlayerVariant, button, list, stack, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BodycamFootage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BodycamFootageProps {
    /// The clips.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// Each clip's officer and time.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each clip's file.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Inline or theatre.
    #[prop(default)]
    pub variant: Prop<BodycamFootageVariant>,
}

/// The looks of [`BodycamFootage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BodycamFootageVariant {
    /// Inline.
    #[default]
    Inline,
    /// Theatre.
    Theater,
}

/// What a [`BodycamFootage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BodycamFootageEvent {
    /// A clip was marked as evidence.
    #[args(clip)]
    Mark(u32),
}

/// body camera footage: the clips with officer and time, the chosen clip in a player, and a key to mark it as evidence.
#[component]
pub fn BodycamFootage(props: BodycamFootageProps, cx: Scope<BodycamFootageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0usize);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    video_player().src(Prop::bind(move || props.sources.with(|s| cell(s, at.get())))).title(Prop::bind(move || props.clips.with(|c| cell(c, at.get())))).labels(split(copy::BF_PLAYER()))
                        .variant(Prop::bind(move || match props.variant.get() { BodycamFootageVariant::Inline => VideoPlayerVariant::Inline, BodycamFootageVariant::Theater => VideoPlayerVariant::Theater }))
                )
                .child(
                    list().label(copy::BF_CLIPS()).items(props.clips).descriptions(props.lines).empty(copy::BF_NONE()).size(Size::Small).on_select(move |i: &u32| at.set(*i as usize))
                )
                .child(
                    button().label(copy::BF_MARK()).variant(ButtonVariant::Outline).on_press(move || cx.emit(BodycamFootageEvent::Mark(at.get() as u32)))
                )
        })
    })
}
