//! 1406 ColorWheels: the lift, gamma and gain wheels: a pad to push each one's color and a knob under it for its level. (compose dd463052)

use ely_nsh_base::{Size, StackVariant, XYPadEvent, XYPadVariant, knob, stack, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ColorWheels`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ColorWheelsProps {
    /// Each wheel's push as x, y pairs, 0.5 neutral.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Each wheel's level, -1 to 1.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Grid or scope pads.
    #[prop(default)]
    pub variant: Prop<ColorWheelsVariant>,
}

/// The looks of [`ColorWheels`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ColorWheelsVariant {
    /// Grid pads.
    #[default]
    Grid,
    /// Scope pads.
    Scope,
}

/// What a [`ColorWheels`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorWheelsEvent {
    /// A wheel's color moved.
    #[args(wheel, x, y)]
    Wheel(u32, f32, f32),
    /// A wheel's level moved.
    #[args(wheel, level)]
    Level(u32, f32),
}

/// the lift, gamma and gain wheels: a pad to push each one's color and a knob under it for its level.
#[component]
pub fn ColorWheels(props: ColorWheelsProps, cx: Scope<ColorWheelsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pad = move || match props.variant.get() { ColorWheelsVariant::Grid => XYPadVariant::Grid, ColorWheelsVariant::Scope => XYPadVariant::Scope };
            let wheels = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::CW_WHEELS()).into_iter().enumerate().map(move |(i, n)| { let at = i as u32;
              stack().variant(StackVariant::Column)
                .child(xy_pad().label(n.clone()).labels(split(copy::CW_WORDS())).value(props.values.with(|v| vec![v.get(i * 2).copied().unwrap_or(0.5), v.get(i * 2 + 1).copied().unwrap_or(0.5)])).variant(Prop::bind(pad)).size(Size::Small)
                  .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; cx.emit(ColorWheelsEvent::Wheel(at, *x, *y)) }))
                .child(knob().label(SharedString::from(copy::CW_LEVEL().replace("{wheel}", &n))).value(props.levels.with(|l| l.get(i).copied().unwrap_or(0.0))).min(-1.0).max(1.0).step(0.01).size(Size::Small)
                  .on_change(move |v: &f32| cx.emit(ColorWheelsEvent::Level(at, *v))))
                .into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    wheels
                )
        })
    })
}
