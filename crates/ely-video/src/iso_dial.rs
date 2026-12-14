//! 1447 IsoDial: the ISO dial clicking through the sensitivities, with a chip for auto ISO. (compose dd463052)

use ely_nsh_base::{Size, StackVariant, SteppedKnobVariant, ToggleChipVariant, stack, stepped_knob, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IsoDial`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IsoDialProps {
    /// The ISO values, low to high.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The step chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Outline or inverse dial.
    #[prop(default)]
    pub variant: Prop<IsoDialVariant>,
}

/// The looks of [`IsoDial`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IsoDialVariant {
    /// An outline dial.
    #[default]
    Outline,
    /// An inverse dial.
    Inverse,
}

/// What a [`IsoDial`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IsoDialEvent {
    /// Another ISO was chosen.
    #[args(step)]
    Change(u32),
    /// Auto ISO was switched.
    #[args(on)]
    Auto(bool),
}

/// the ISO dial clicking through the sensitivities, with a chip for auto ISO.
#[component]
pub fn IsoDial(props: IsoDialProps, cx: Scope<IsoDialEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let auto = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    stepped_knob().label(copy::IS_LABEL()).positions(props.steps).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { IsoDialVariant::Outline => SteppedKnobVariant::Outline, IsoDialVariant::Inverse => SteppedKnobVariant::Inverse }))
                        .on_change(move |i: &u32| cx.emit(IsoDialEvent::Change(*i)))
                )
                .child(
                    toggle_chip().label(copy::IS_AUTO()).pressed(Prop::bind(move || auto.get())).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| { auto.set(*v); cx.emit(IsoDialEvent::Auto(*v)) })
                )
        })
    })
}
