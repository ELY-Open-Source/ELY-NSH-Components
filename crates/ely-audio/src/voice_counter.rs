//! 1329 VoiceCounter: how many voices are sounding: the count as a big figure, the share of the limit as LEDs, a warning lamp when notes are stolen, and the voice limit. (compose 39f40aa2)

use ely_nsh_base::{LedBarVariant, LedIndicatorVariant, SegmentDisplayVariant, Size, StackVariant, led_bar, led_indicator, segment_display, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceCounter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceCounterProps {
    /// The voices sounding.
    #[prop(default)]
    pub used: Prop<u32>,
    /// The voice limits to choose from.
    #[prop(default)]
    pub limits: Prop<Vec<SharedString>>,
    /// The limit in use.
    #[prop(default)]
    pub limit: Prop<u32>,
    /// LED or LCD figure.
    #[prop(default)]
    pub variant: Prop<VoiceCounterVariant>,
}

/// The looks of [`VoiceCounter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceCounterVariant {
    /// An LED figure.
    #[default]
    Led,
    /// An LCD figure.
    Lcd,
}

/// What a [`VoiceCounter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceCounterEvent {
    /// Another voice limit was chosen.
    #[args(limit)]
    Limit(u32),
}

/// how many voices are sounding: the count as a big figure, the share of the limit as LEDs, a warning lamp when notes are stolen, and the voice limit.
#[component]
pub fn VoiceCounter(props: VoiceCounterProps, cx: Scope<VoiceCounterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cap = signal(props.limit.get_untracked());
            effect(move || cap.set(props.limit.get()));
            let max = move || props.limits.with(|l| l.get(cap.get() as usize).and_then(|x| x.parse::<u32>().ok()).unwrap_or(1).max(1));
            stack().variant(StackVariant::Row)
                .child(
                    segment_display().label(copy::VN_USED()).value(Prop::bind(move || SharedString::from(props.used.get().to_string()))).unit(copy::VN_UNIT()).places(3).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { VoiceCounterVariant::Led => SegmentDisplayVariant::Led, VoiceCounterVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            led_bar().label(copy::VN_SHARE()).value(Prop::bind(move || (props.used.get() as f32 / max() as f32).min(1.0))).readout(copy::VN_SHARE_READOUT()).segments(16).variant(LedBarVariant::Block).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::VN_STEAL()).lit(Prop::bind(move || props.used.get() >= max())).on(copy::VN_STEAL_ON()).off(copy::VN_STEAL_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    stepped_knob().label(copy::VN_LIMIT()).positions(props.limits).value(Prop::bind(move || cap.get())).size(Size::Small).on_change(move |i: &u32| { cap.set(*i); cx.emit(VoiceCounterEvent::Limit(*i)) })
                )
        })
    })
}
