//! 1120 SeatAdjust: changing how many seats are paid for: the count stepped up or down above those in use, the price per seat, the new monthly total, and what is charged or credited now. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, NumberFieldVariant, NumberRange, StackVariant, button, description_list, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeatAdjust`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeatAdjustProps {
    /// Seats paid for now.
    #[prop(default)]
    pub seats: Prop<u32>,
    /// Seats in use, the lowest allowed.
    #[prop(default)]
    pub used: Prop<u32>,
    /// The price per seat per month.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A stepper or spin box.
    #[prop(default)]
    pub variant: Prop<SeatAdjustVariant>,
}

/// The looks of [`SeatAdjust`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeatAdjustVariant {
    /// A stepper.
    #[default]
    Stepper,
    /// A spin box.
    Spin,
}

/// What a [`SeatAdjust`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeatAdjustEvent {
    /// The new count was confirmed.
    #[args(seats)]
    Change(u32),
}

/// changing how many seats are paid for: the count stepped up or down above those in use, the price per seat, the new monthly total, and what is charged or credited now.
#[component]
pub fn SeatAdjust(props: SeatAdjustProps, cx: Scope<SeatAdjustEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let count = signal(None::<u32>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let now = move || count.get().unwrap_or_else(|| props.seats.get());
            let money = move |v: f64| SharedString::from(format!("{v:.2} {}", props.currency.get()));
            stack().variant(StackVariant::Column)
                .child(
                    number_field().label(copy::SA_SEATS()).hint(Prop::bind(move || SharedString::from(copy::SA_MIN().replace("{n}", &props.used.get().to_string()))))
                        .value(Prop::bind(move || now() as f64)).range(Prop::bind(move || NumberRange::new(props.used.get() as f64, 10000.0, 1.0)))
                        .variant(Prop::bind(move || match props.variant.get() { SeatAdjustVariant::Stepper => NumberFieldVariant::Stepper, SeatAdjustVariant::Spin => NumberFieldVariant::Spin }))
                        .on_change(move |v: &f64| count.set(Some(*v as u32)))
                )
                .child(
                    description_list().title(copy::SA_COST()).terms(split(copy::SA_TERMS())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![money(props.price.get()), money(now() as f64 * props.price.get()), money((now() as f64 - props.seats.get() as f64) * props.price.get() / 2.0)]))
                )
                .child(
                    button().label(copy::SA_CONFIRM()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || now() == props.seats.get())).on_press(move || cx.emit(SeatAdjustEvent::Change(now())))
                )
        })
    })
}
