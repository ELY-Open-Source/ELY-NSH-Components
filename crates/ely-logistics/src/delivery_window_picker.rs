//! 0790 DeliveryWindowPicker: picking when to receive a parcel: day and time window on wheels, the fee for that window shown, chosen with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, PickerWheelEvent, PickerWheelVariant, StackVariant, button, number_display, picker_wheel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeliveryWindowPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeliveryWindowPickerProps {
    /// The days on offer.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// The windows each day.
    #[prop(default)]
    pub windows: Prop<Vec<SharedString>>,
    /// Each window's fee.
    #[prop(default)]
    pub fees: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Drum or flat wheels.
    #[prop(default)]
    pub variant: Prop<DeliveryWindowPickerVariant>,
}

/// The looks of [`DeliveryWindowPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeliveryWindowPickerVariant {
    /// Drum wheels.
    #[default]
    Drum,
    /// Flat wheels.
    Flat,
}

/// What a [`DeliveryWindowPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeliveryWindowPickerEvent {
    /// A window was chosen.
    #[args(day, window)]
    Choose(u32, u32),
}

/// picking when to receive a parcel: day and time window on wheels, the fee for that window shown, chosen with a key.
#[component]
pub fn DeliveryWindowPicker(props: DeliveryWindowPickerProps, cx: Scope<DeliveryWindowPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let day = signal(0u32);
            let slot = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    picker_wheel().label(copy::DW_LABEL()).names(split(copy::DW_NAMES())).columns(Prop::bind(move || vec![props.days.get(), props.windows.get()]))
                        .values(Prop::bind(move || vec![day.get(), slot.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { DeliveryWindowPickerVariant::Drum => PickerWheelVariant::Drum, DeliveryWindowPickerVariant::Flat => PickerWheelVariant::Flat }))
                        .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(c, v) = e; if *c == 0 { day.set(*v) } else { slot.set(*v) } })
                )
                .child(
                    number_display().label(copy::DW_FEE()).value(Prop::bind(move || props.fees.with(|f| f.get(slot.get() as usize).copied().unwrap_or_default()))).decimals(2).unit(props.currency)
                )
                .child(
                    button().label(copy::DW_CHOOSE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DeliveryWindowPickerEvent::Choose(day.get(), slot.get())))
                )
        })
    })
}
