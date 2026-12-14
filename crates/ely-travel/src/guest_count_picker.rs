//! 1797 GuestCountPicker: who is staying: a key naming the adults, children and rooms that opens a card with a stepper for each. (compose f117ead0)

use ely_nsh_base::{NumberFieldVariant, NumberRange, PopoverVariant, number_field, popover};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GuestCountPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GuestCountPickerProps {
    /// Adults.
    #[prop(default)]
    pub adults: Prop<f64>,
    /// Children.
    #[prop(default)]
    pub children: Prop<f64>,
    /// Rooms.
    #[prop(default)]
    pub rooms: Prop<f64>,
    /// A card or ink popover.
    #[prop(default)]
    pub variant: Prop<GuestCountPickerVariant>,
}

/// The looks of [`GuestCountPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GuestCountPickerVariant {
    /// A card.
    #[default]
    Card,
    /// Ink.
    Ink,
}

/// What a [`GuestCountPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GuestCountPickerEvent {
    /// The counts changed: adults, children, rooms.
    #[args(counts)]
    Change(Vec<u32>),
}

/// who is staying: a key naming the adults, children and rooms that opens a card with a stepper for each.
#[component]
pub fn GuestCountPicker(props: GuestCountPickerProps, cx: Scope<GuestCountPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let counts = signal([props.adults.get_untracked(), props.children.get_untracked(), props.rooms.get_untracked()]);
            let set = move |k: usize, v: f64| { counts.update(|c| c[k] = v); cx.emit(GuestCountPickerEvent::Change(counts.get_untracked().iter().map(|n| *n as u32).collect())) };
            popover().trigger(Prop::bind(move || { let c = counts.get(); SharedString::from(copy::GC_SUMMARY().replace("{adults}", &c[0].to_string()).replace("{children}", &c[1].to_string()).replace("{rooms}", &c[2].to_string())) })).title(copy::GC_TITLE()).close(copy::GC_CLOSE())
                .variant(Prop::bind(move || match props.variant.get() { GuestCountPickerVariant::Card => PopoverVariant::Card, GuestCountPickerVariant::Ink => PopoverVariant::Ink }))
                .child(
                    number_field().label(copy::GC_ADULTS()).value(props.adults).range(NumberRange::new(1.0, 16.0, 1.0)).units(split(copy::GC_UNIT())).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| set(0, *v))
                )
                .child(
                    number_field().label(copy::GC_CHILDREN()).hint(copy::GC_CHILDREN_HINT()).value(props.children).range(NumberRange::new(0.0, 10.0, 1.0)).units(split(copy::GC_UNIT())).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| set(1, *v))
                )
                .child(
                    number_field().label(copy::GC_ROOMS()).value(props.rooms).range(NumberRange::new(1.0, 8.0, 1.0)).units(split(copy::GC_UNIT())).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| set(2, *v))
                )
        })
    })
}
