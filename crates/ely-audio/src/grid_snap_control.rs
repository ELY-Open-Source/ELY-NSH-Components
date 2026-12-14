//! 1283 GridSnapControl: how edits snap to the grid: a stepped knob for the grid size, straight or triplet feel, and a switch to snap at all. (compose 39f40aa2)

use ely_nsh_base::{Size, StackVariant, SteppedKnobVariant, segmented_control, stack, stepped_knob, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GridSnapControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GridSnapControlProps {
    /// The grid sizes, coarse to fine.
    #[prop(default)]
    pub grids: Prop<Vec<SharedString>>,
    /// The grid in use.
    #[prop(default)]
    pub grid: Prop<u32>,
    /// Snapping is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<GridSnapControlVariant>,
}

/// The looks of [`GridSnapControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GridSnapControlVariant {
    /// An outlined knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`GridSnapControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GridSnapControlEvent {
    /// Another grid was chosen.
    #[args(index)]
    Grid(u32),
    /// The feel changed: 0 straight, 1 triplet, 2 dotted.
    #[args(feel)]
    Feel(u32),
    /// Snapping was switched.
    #[args(on)]
    Snap(bool),
}

/// how edits snap to the grid: a stepped knob for the grid size, straight or triplet feel, and a switch to snap at all.
#[component]
pub fn GridSnapControl(props: GridSnapControlProps, cx: Scope<GridSnapControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    stepped_knob().label(copy::GS_GRID()).positions(props.grids).value(props.grid).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { GridSnapControlVariant::Outline => SteppedKnobVariant::Outline, GridSnapControlVariant::Inverse => SteppedKnobVariant::Inverse }))
                        .on_change(move |i: &u32| cx.emit(GridSnapControlEvent::Grid(*i)))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segmented_control().label(copy::GS_FEEL()).items(split(copy::GS_FEELS())).size(Size::Small).on_change(move |i: &u32| cx.emit(GridSnapControlEvent::Feel(*i)))
                        )
                        .child(
                            switch().label(copy::GS_SNAP()).on(copy::GS_ON()).off(copy::GS_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(GridSnapControlEvent::Snap(*v)))
                        )
                )
        })
    })
}
