//! 1500 PictureInPicture: a second picture over the first: the inset, the corner it sits in, its size, and a key to close it. (compose dd463052)

use ely_nsh_base::{IconButtonVariant, IconGlyph, NumberRange, Size, SliderVariant, StackVariant, VideoFrameVariant, icon_button, segmented_control, slider, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PictureInPicture`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PictureInPictureProps {
    /// The inset's video.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The inset's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The inset's width as a share of the screen, 10 to 50.
    #[prop(default)]
    pub share: Prop<f64>,
    /// Monitor or bare inset.
    #[prop(default)]
    pub variant: Prop<PictureInPictureVariant>,
}

/// The looks of [`PictureInPicture`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PictureInPictureVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// A bare inset.
    Bare,
}

/// What a [`PictureInPicture`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PictureInPictureEvent {
    /// The corner changed: 0 top left, 1 top right, 2 bottom left, 3 bottom right.
    #[args(corner)]
    Corner(u32),
    /// The width moved.
    #[args(share)]
    Share(f64),
    /// The inset was closed.
    Close,
}

/// a second picture over the first: the inset, the corner it sits in, its size, and a key to close it.
#[component]
pub fn PictureInPicture(props: PictureInPictureProps, cx: Scope<PictureInPictureEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            video_frame().src(props.src).title(props.name).timecode(copy::PP_TIMECODE()).live(copy::PP_LIVE()).paused(copy::PP_PAUSED()).play(copy::PP_PLAY()).pause(copy::PP_PAUSE())
                                .variant(Prop::bind(move || match props.variant.get() { PictureInPictureVariant::Monitor => VideoFrameVariant::Monitor, PictureInPictureVariant::Bare => VideoFrameVariant::Bare }))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Close).label(copy::PP_CLOSE()).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(PictureInPictureEvent::Close))
                        )
                )
                .child(
                    segmented_control().label(copy::PP_CORNER()).items(split(copy::PP_CORNERS())).value(3).size(Size::Small).on_change(move |i: &u32| cx.emit(PictureInPictureEvent::Corner(*i)))
                )
                .child(
                    slider().label(copy::PP_SIZE()).format(copy::PP_PERCENT()).value(Prop::bind(move || vec![props.share.get()])).range(NumberRange::new(10.0, 50.0, 5.0)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(PictureInPictureEvent::Share(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
