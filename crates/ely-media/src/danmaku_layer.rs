//! 1984 DanmakuLayer: comments that run over a video: the frame with the latest comments laid in lanes over it, a switch to hide them, their density, and a line to send one. (compose 91068e5b)

use ely_nsh_base::{ComposerVariant, NumberRange, Size, SliderVariant, StackVariant, SwitchVariant, TagVariant, VideoFrameVariant, composer, slider, stack, switch, tag, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DanmakuLayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DanmakuLayerProps {
    /// The video.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Its title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The latest comments, newest last.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// Outline or ink comments.
    #[prop(default)]
    pub variant: Prop<DanmakuLayerVariant>,
}

/// The looks of [`DanmakuLayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DanmakuLayerVariant {
    /// Outline comments.
    #[default]
    Outline,
    /// Ink comments.
    Ink,
}

/// What a [`DanmakuLayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DanmakuLayerEvent {
    /// A comment was sent.
    #[args(comment)]
    Send(String),
    /// The comments were shown or hidden.
    #[args(shown)]
    Show(bool),
}

/// comments that run over a video: the frame with the latest comments laid in lanes over it, a switch to hide them, their density, and a line to send one.
#[component]
pub fn DanmakuLayer(props: DanmakuLayerProps, cx: Scope<DanmakuLayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(true);
            let lanes = signal(vec![3.0f64]);
            let laid = dynamic(move || { let n = lanes.get().first().copied().unwrap_or(3.0) as usize; let look = match props.variant.get() { DanmakuLayerVariant::Outline => TagVariant::Outline, DanmakuLayerVariant::Ink => TagVariant::Ink };
              stack().variant(StackVariant::Column).children(if shown.get() { props.comments.with(|c| c.iter().rev().take(n).cloned().collect::<Vec<_>>()) } else { Vec::new() }.into_iter().map(move |c| tag().label(c).variant(look).size(Size::Small))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(props.title).timecode("").live("").paused(copy::DK_PAUSED()).play(copy::DK_PLAY()).pause(copy::DK_PAUSE()).variant(VideoFrameVariant::Bare)
                )
                .child(
                    laid
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            switch().label(copy::DK_SHOW()).on(copy::DK_ON()).off(copy::DK_OFF()).checked(Prop::bind(move || shown.get())).variant(SwitchVariant::Dot).size(Size::Small)
                                .on_change(move |v: &bool| { shown.set(*v); cx.emit(DanmakuLayerEvent::Show(*v)) })
                        )
                        .child(
                            slider().label(copy::DK_LANES()).format(copy::DK_LANES_FORMAT()).range(NumberRange::new(1.0, 5.0, 1.0)).value(Prop::bind(move || lanes.get())).variant(SliderVariant::Steps).size(Size::Small)
                                .on_change(move |v: &Vec<f64>| lanes.set(v.clone()))
                        )
                )
                .child(
                    composer().label(copy::DK_SEND_LABEL()).placeholder(copy::DK_HINT()).labels(split(copy::DK_WORDS())).variant(ComposerVariant::Bar)
                        .on_send(move |v: &String| cx.emit(DanmakuLayerEvent::Send(v.clone())))
                )
        })
    })
}
