//! 1494 ClipCreator: making a clip from the stream: the picture, the stretch of the last two minutes to keep, a title, and a key to make it. (compose dd463052)

use ely_nsh_base::{ButtonVariant, NumberRange, Size, SliderVariant, StackVariant, VideoFrameVariant, button, slider, stack, text_field, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClipCreator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClipCreatorProps {
    /// The stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Monitor or bare picture.
    #[prop(default)]
    pub variant: Prop<ClipCreatorVariant>,
}

/// The looks of [`ClipCreator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClipCreatorVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// A bare picture.
    Bare,
}

/// What a [`ClipCreator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipCreatorEvent {
    /// Make clip was pressed: seconds before now.
    #[args(title, start, end)]
    Create(String, f64, f64),
}

/// making a clip from the stream: the picture, the stretch of the last two minutes to keep, a title, and a key to make it.
#[component]
pub fn ClipCreator(props: ClipCreatorProps, cx: Scope<ClipCreatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal((90.0_f64, 120.0_f64));
            let title = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(copy::CC_SOURCE()).timecode(copy::CC_TIMECODE()).live(copy::CC_LIVE()).paused(copy::CC_PAUSED()).play(copy::CC_PLAY()).pause(copy::CC_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { ClipCreatorVariant::Monitor => VideoFrameVariant::Monitor, ClipCreatorVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    slider().label(copy::CC_RANGE()).format(copy::CC_SECONDS()).thumbs(split(copy::CC_THUMBS())).value(Prop::bind(move || { let (a, b) = span.get(); vec![a, b] })).range(NumberRange::new(0.0, 120.0, 1.0)).variant(SliderVariant::Range).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| span.set((v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(120.0))))
                )
                .child(
                    text_field().label(copy::CC_TITLE()).placeholder(copy::CC_PLACEHOLDER()).size(Size::Small).on_change(move |t: &String| title.set(t.clone()))
                )
                .child(
                    button().label(copy::CC_CREATE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || { let (a, b) = span.get(); cx.emit(ClipCreatorEvent::Create(title.get(), 120.0 - a, 120.0 - b)) })
                )
        })
    })
}
