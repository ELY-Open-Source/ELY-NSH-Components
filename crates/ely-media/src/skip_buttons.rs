//! 1999 SkipButtons: jumping back or ahead: a back key and an ahead key, each naming its seconds, around the time in an LCD window. (compose 91068e5b)

use ely_nsh_base::{IconButtonVariant, IconGlyph, MonoReadoutVariant, Size, StackVariant, icon_button, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SkipButtons`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SkipButtonsProps {
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The episode's length, in seconds.
    #[prop(default)]
    pub length: Prop<f64>,
    /// Seconds a back press skips.
    #[prop(default)]
    pub back: Prop<u32>,
    /// Seconds an ahead press skips.
    #[prop(default)]
    pub ahead: Prop<u32>,
    /// An LCD or framed window.
    #[prop(default)]
    pub variant: Prop<SkipButtonsVariant>,
    /// The keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SkipButtons`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkipButtonsVariant {
    /// An LCD window.
    #[default]
    Lcd,
    /// A framed window.
    Frame,
}

/// What a [`SkipButtons`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SkipButtonsEvent {
    /// The playhead moved to here.
    #[args(seconds)]
    Skip(f64),
}

/// jumping back or ahead: a back key and an ahead key, each naming its seconds, around the time in an LCD window.
#[component]
pub fn SkipButtons(props: SkipButtonsProps, cx: Scope<SkipButtonsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            let jump = move |d: f64| { let v = (head.get_untracked() + d).clamp(0.0, props.length.get_untracked().max(0.0)); head.set(v); cx.emit(SkipButtonsEvent::Skip(v)) };
            stack().variant(StackVariant::Row)
                .child(
                    icon_button().glyph(IconGlyph::TurnBack).variant(IconButtonVariant::Outline).size(props.size)
                        .label(Prop::bind(move || SharedString::from(copy::SK_BACK().replace("{n}", &props.back.get().to_string()))))
                        .on_press(move || jump(-(props.back.get_untracked() as f64)))
                )
                .child(
                    mono_readout().label(copy::SK_TIME()).unit("").places(5u32).size(props.size)
                        .value(Prop::bind(move || { let s = head.get() as u32; SharedString::from(format!("{:02}:{:02}", s / 60, s % 60)) }))
                        .variant(Prop::bind(move || match props.variant.get() { SkipButtonsVariant::Lcd => MonoReadoutVariant::Lcd, SkipButtonsVariant::Frame => MonoReadoutVariant::Frame }))
                )
                .child(
                    icon_button().glyph(IconGlyph::Turn).variant(IconButtonVariant::Outline).size(props.size)
                        .label(Prop::bind(move || SharedString::from(copy::SK_AHEAD().replace("{n}", &props.ahead.get().to_string()))))
                        .on_press(move || jump(props.ahead.get_untracked() as f64))
                )
        })
    })
}
