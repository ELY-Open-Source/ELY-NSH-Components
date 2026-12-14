//! 2298 OperatingEnvelope: the safe operating envelope: the operating point on a pad of two variables, a lamp while inside the envelope, and the envelope's limits. (compose 0b56c0d9)

use ely_nsh_base::{DescriptionListVariant, LedIndicatorVariant, StackVariant, XYPadEvent, XYPadVariant, description_list, led_indicator, stack, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OperatingEnvelope`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OperatingEnvelopeProps {
    /// The operating point, both axes 0 to 1.
    #[prop(default)]
    pub point: Prop<Vec<f32>>,
    /// The envelope's limits.
    #[prop(default)]
    pub limits: Prop<Vec<SharedString>>,
    /// Grid or scope.
    #[prop(default)]
    pub variant: Prop<OperatingEnvelopeVariant>,
}

/// The looks of [`OperatingEnvelope`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OperatingEnvelopeVariant {
    /// A grid.
    #[default]
    Grid,
    /// A scope.
    Scope,
}

/// What a [`OperatingEnvelope`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OperatingEnvelopeEvent {
    /// The operating point was moved.
    #[args(x, y)]
    Move(f32, f32),
}

/// the safe operating envelope: the operating point on a pad of two variables, a lamp while inside the envelope, and the envelope's limits.
#[component]
pub fn OperatingEnvelope(props: OperatingEnvelopeProps, cx: Scope<OperatingEnvelopeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let inside = move || props.point.with(|p| p.iter().all(|v| (0.2..=0.8).contains(v)));
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::OV_STATE()).lit(Prop::bind(inside)).on(copy::OV_INSIDE()).off(copy::OV_OUTSIDE()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    xy_pad().label(copy::OV_PAD()).labels(split(copy::OV_AXES())).value(props.point)
                        .variant(Prop::bind(move || match props.variant.get() { OperatingEnvelopeVariant::Grid => XYPadVariant::Grid, OperatingEnvelopeVariant::Scope => XYPadVariant::Scope }))
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; cx.emit(OperatingEnvelopeEvent::Move(*x, *y)) })
                )
                .child(
                    description_list().title(copy::OV_LIMITS()).terms(split(copy::OV_TERMS())).details(props.limits).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
