//! 1295 SendKnobs: a channel's sends to the effect returns: a knob per send with its name, and whether each send taps before or after the fader. (compose 39f40aa2)

use ely_nsh_base::{HeadingVariant, KnobVariant, SilkscreenLabelVariant, Size, StackVariant, heading, knob, segmented_control, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SendKnobs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SendKnobsProps {
    /// The return each send feeds.
    #[prop(default)]
    pub sends: Prop<Vec<SharedString>>,
    /// Each send's level, 0 to 1.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Each send: 0 after the fader, 1 before.
    #[prop(default)]
    pub taps: Prop<Vec<u32>>,
    /// Outline or inverse knobs.
    #[prop(default)]
    pub variant: Prop<SendKnobsVariant>,
}

/// The looks of [`SendKnobs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SendKnobsVariant {
    /// Outlined knobs.
    #[default]
    Outline,
    /// Inverse knobs.
    Inverse,
}

/// What a [`SendKnobs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SendKnobsEvent {
    /// A send moved.
    #[args(send, level)]
    Change(u32, f32),
    /// A send's tap changed.
    #[args(send, tap)]
    Tap(u32, u32),
}

/// a channel's sends to the effect returns: a knob per send with its name, and whether each send taps before or after the fader.
#[component]
pub fn SendKnobs(props: SendKnobsProps, cx: Scope<SendKnobsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let knobs = dynamic(move || stack().variant(StackVariant::Row).children(props.sends.get().into_iter().enumerate().map(move |(i, s)| { let i = i as u32;
                stack().variant(StackVariant::Column)
                    .child(knob().label(s.clone()).value(props.levels.with(|l| l.get(i as usize).copied().unwrap_or(0.0))).min(0.0).max(1.0).step(0.01).size(Size::Small)
                        .variant(match props.variant.get() { SendKnobsVariant::Outline => KnobVariant::Outline, SendKnobsVariant::Inverse => KnobVariant::Inverse })
                        .on_change(move |v: &f32| cx.emit(SendKnobsEvent::Change(i, *v))))
                    .child(silkscreen_label().text(s).variant(SilkscreenLabelVariant::Rule).size(Size::Small))
                    .child(segmented_control().label(copy::SK_TAP()).items(split(copy::SK_TAPS())).value(props.taps.with(|t| t.get(i as usize).copied().unwrap_or(0))).size(Size::Small).on_change(move |k: &u32| cx.emit(SendKnobsEvent::Tap(i, *k)))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SK_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    knobs
                )
        })
    })
}
