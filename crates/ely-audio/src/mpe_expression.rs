//! 1328 MpeExpression: per-note expression for MPE: a pad for slide and pressure, a strip for pitch bend, the pressure as LEDs, and the bend range. (compose 39f40aa2)

use ely_nsh_base::{LedBarVariant, Size, StackVariant, XYPadEvent, XYPadVariant, led_bar, segmented_control, stack, touch_strip, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MpeExpression`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MpeExpressionProps {
    /// The slide and the pressure, each 0 to 1.
    #[prop(default)]
    pub position: Prop<Vec<f32>>,
    /// The bend, 0 to 1 with 0.5 at rest.
    #[prop(default)]
    pub bend: Prop<f32>,
    /// The bend ranges.
    #[prop(default)]
    pub ranges: Prop<Vec<SharedString>>,
    /// The bend range in use.
    #[prop(default)]
    pub range: Prop<u32>,
    /// Grid or scope pad.
    #[prop(default)]
    pub variant: Prop<MpeExpressionVariant>,
}

/// The looks of [`MpeExpression`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MpeExpressionVariant {
    /// A gridded pad.
    #[default]
    Grid,
    /// A scope pad.
    Scope,
}

/// What a [`MpeExpression`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MpeExpressionEvent {
    /// The pad settled.
    #[args(slide, pressure)]
    Press(f32, f32),
    /// The strip settled.
    #[args(bend)]
    Bend(f32),
    /// Another bend range was chosen.
    #[args(range)]
    Range(u32),
}

/// per-note expression for MPE: a pad for slide and pressure, a strip for pitch bend, the pressure as LEDs, and the bend range.
#[component]
pub fn MpeExpression(props: MpeExpressionProps, cx: Scope<MpeExpressionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let push = signal(props.position.with_untracked(|p| p.get(1).copied().unwrap_or(0.0)));
            stack().variant(StackVariant::Row)
                .child(
                    xy_pad().label(copy::MP_PAD()).labels(split(copy::MP_PAD_WORDS())).value(props.position).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MpeExpressionVariant::Grid => XYPadVariant::Grid, MpeExpressionVariant::Scope => XYPadVariant::Scope }))
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; push.set(*y); cx.emit(MpeExpressionEvent::Press(*x, *y)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            touch_strip().label(copy::MP_BEND()).modes(split(copy::MP_MODES())).labels(split(copy::MP_BEND_WORDS())).value(props.bend).on_change(move |v: &f32| cx.emit(MpeExpressionEvent::Bend(*v)))
                        )
                        .child(
                            led_bar().label(copy::MP_PRESSURE()).value(Prop::bind(move || push.get())).readout(copy::MP_PRESSURE_READOUT()).segments(12).variant(LedBarVariant::Dot).size(Size::Small)
                        )
                        .child(
                            segmented_control().label(copy::MP_RANGE()).items(props.ranges).value(props.range).size(Size::Small).on_change(move |i: &u32| cx.emit(MpeExpressionEvent::Range(*i)))
                        )
                )
        })
    })
}
