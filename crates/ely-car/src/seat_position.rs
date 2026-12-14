//! 1674 SeatPosition: the driver's seat: a pad for forward and back, up and down, the backrest angle, and memory keys. (compose eaaaed5c)

use ely_nsh_base::{Size, StackVariant, XYPadEvent, XYPadVariant, button_group, knob, stack, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeatPosition`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeatPositionProps {
    /// Forward and back, then up and down, each 0 to 1.
    #[prop(default)]
    pub position: Prop<Vec<f32>>,
    /// The backrest angle in degrees.
    #[prop(default)]
    pub recline: Prop<f32>,
    /// A grid or scope pad.
    #[prop(default)]
    pub variant: Prop<SeatPositionVariant>,
}

/// The looks of [`SeatPosition`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeatPositionVariant {
    /// A grid pad.
    #[default]
    Grid,
    /// A scope pad.
    Scope,
}

/// What a [`SeatPosition`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeatPositionEvent {
    /// The seat moved.
    #[args(x, y)]
    Move(f32, f32),
    /// The backrest moved.
    #[args(degrees)]
    Recline(f32),
    /// A memory key was pressed.
    #[args(slot)]
    Memory(u32),
}

/// the driver's seat: a pad for forward and back, up and down, the backrest angle, and memory keys.
#[component]
pub fn SeatPosition(props: SeatPositionProps, cx: Scope<SeatPositionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    xy_pad().label(copy::SE_LABEL()).labels(split(copy::SE_AXES())).value(props.position)
                        .variant(Prop::bind(move || match props.variant.get() { SeatPositionVariant::Grid => XYPadVariant::Grid, SeatPositionVariant::Scope => XYPadVariant::Scope }))
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; cx.emit(SeatPositionEvent::Move(*x, *y)) })
                )
                .child(
                    knob().label(copy::SE_RECLINE()).value(props.recline).min(90.0).max(130.0).step(1.0).size(Size::Small).on_change(move |v: &f32| cx.emit(SeatPositionEvent::Recline(*v)))
                )
                .child(
                    button_group().label(copy::SE_MEMORY()).items(split(copy::SE_SLOTS())).size(Size::Small).on_press(move |i: &u32| cx.emit(SeatPositionEvent::Memory(*i)))
                )
        })
    })
}
