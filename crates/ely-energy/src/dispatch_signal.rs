//! 2349 DispatchSignal: the regulation signal: its shape on a scope, the power asked for now, and a lamp while the battery follows it. (compose df1b3680)

use ely_nsh_base::{LedIndicatorVariant, OscilloscopeVariant, SegmentDisplayVariant, StackVariant, led_indicator, oscilloscope, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DispatchSignal`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DispatchSignalProps {
    /// The signal over the last period, -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f32>>,
    /// The power asked for now.
    #[prop(default)]
    pub setpoint: Prop<SharedString>,
    /// Following within tolerance.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// Inverse or outline.
    #[prop(default)]
    pub variant: Prop<DispatchSignalVariant>,
}

/// The looks of [`DispatchSignal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DispatchSignalVariant {
    /// Inverse.
    #[default]
    Inverse,
    /// Outline.
    Outline,
}

/// the regulation signal: its shape on a scope, the power asked for now, and a lamp while the battery follows it.
#[component]
pub fn DispatchSignal(props: DispatchSignalProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    oscilloscope().samples(props.samples).rate(0.5).label(copy::DS_TITLE())
                        .variant(Prop::bind(move || match props.variant.get() { DispatchSignalVariant::Inverse => OscilloscopeVariant::Inverse, DispatchSignalVariant::Outline => OscilloscopeVariant::Outline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::DS_SETPOINT()).value(props.setpoint).unit(copy::DS_KW()).places(6).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            led_indicator().label(copy::DS_FOLLOW()).lit(props.lit).on(copy::DS_YES()).off(copy::DS_NO()).variant(LedIndicatorVariant::Signal)
                        )
                )
        })
    })
}
