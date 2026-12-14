//! 1654 RadioTuner: the FM tuner: the frequency in segments, a dial to tune, and keys to seek down or up to the next station. (compose eaaaed5c)

use ely_nsh_base::{SegmentDisplayVariant, Size, StackVariant, button_group, knob, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RadioTuner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RadioTunerProps {
    /// The frequency in MHz, 87.5 to 108.
    #[prop(default)]
    pub frequency: Prop<f32>,
    /// LED or LCD segments.
    #[prop(default)]
    pub variant: Prop<RadioTunerVariant>,
}

/// The looks of [`RadioTuner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RadioTunerVariant {
    /// LED segments.
    #[default]
    Led,
    /// LCD segments.
    Lcd,
}

/// What a [`RadioTuner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioTunerEvent {
    /// The dial was turned.
    #[args(mhz)]
    Tune(f32),
    /// 0 down, 1 up.
    #[args(way)]
    Seek(u32),
}

/// the FM tuner: the frequency in segments, a dial to tune, and keys to seek down or up to the next station.
#[component]
pub fn RadioTuner(props: RadioTunerProps, cx: Scope<RadioTunerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mhz = signal(props.frequency.get_untracked());
            effect(move || mhz.set(props.frequency.get()));
            stack().variant(StackVariant::Row)
                .child(
                    segment_display().label(copy::RT_LABEL()).value(Prop::bind(move || SharedString::from(format!("{:.1}", mhz.get())))).unit(copy::RT_UNIT()).places(5)
                        .variant(Prop::bind(move || match props.variant.get() { RadioTunerVariant::Led => SegmentDisplayVariant::Led, RadioTunerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    knob().label(copy::RT_TUNE()).value(Prop::bind(move || mhz.get())).min(87.5).max(108.0).step(0.1)
                        .on_change(move |v: &f32| { mhz.set(*v); cx.emit(RadioTunerEvent::Tune(*v)) })
                )
                .child(
                    button_group().label(copy::RT_SEEK()).items(split(copy::RT_WAYS())).size(Size::Small).on_press(move |i: &u32| cx.emit(RadioTunerEvent::Seek(*i)))
                )
        })
    })
}
