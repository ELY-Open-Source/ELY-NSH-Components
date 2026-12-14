//! 2075 Crosshair: the aim mark as a scope field with crosshairs through the point aimed at, and how far shots spread around it. (compose d6285785)

use ely_nsh_base::{NumberRange, StackVariant, XYPadEvent, XYPadVariant, slider, stack, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Crosshair`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrosshairProps {
    /// How far shots spread, 0 to 100.
    #[prop(default)]
    pub spread: Prop<f64>,
    /// A scope or grid field.
    #[prop(default)]
    pub variant: Prop<CrosshairVariant>,
}

/// The looks of [`Crosshair`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrosshairVariant {
    /// A scope.
    #[default]
    Scope,
    /// A grid.
    Grid,
}

/// What a [`Crosshair`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrosshairEvent {
    /// The point aimed at moved.
    #[args(x, y)]
    Aim(f32, f32),
    /// The spread changed.
    #[args(spread)]
    Spread(f64),
}

/// the aim mark as a scope field with crosshairs through the point aimed at, and how far shots spread around it.
#[component]
pub fn Crosshair(props: CrosshairProps, cx: Scope<CrosshairEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    xy_pad().label(copy::CH_LABEL()).labels(split(copy::CH_AXES())).value(vec![0.5, 0.5])
                        .variant(Prop::bind(move || match props.variant.get() { CrosshairVariant::Scope => XYPadVariant::Scope, CrosshairVariant::Grid => XYPadVariant::Grid }))
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; cx.emit(CrosshairEvent::Aim(*x, *y)) })
                )
                .child(
                    slider().label(copy::CH_SPREAD()).range(NumberRange::new(0.0, 100.0, 1.0)).format(copy::CH_PERCENT()).value(Prop::bind(move || vec![props.spread.get()]))
                        .on_change(move |v: &Vec<f64>| cx.emit(CrosshairEvent::Spread(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
