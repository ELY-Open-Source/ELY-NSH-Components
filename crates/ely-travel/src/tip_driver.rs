//! 1742 TipDriver: a tip for the driver: set shares of the fare, a custom amount in the currency, and a key to add it. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, SegmentedControlVariant, StackVariant, button, number_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

const SHARES: [f64; 3] = [0.10, 0.15, 0.20];

/// The props of [`TipDriver`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TipDriverProps {
    /// The fare the shares come from.
    #[prop(default)]
    pub fare: Prop<f64>,
    /// The share chosen; the last is custom.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The custom tip.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// Outline or solid segments.
    #[prop(default)]
    pub variant: Prop<TipDriverVariant>,
}

/// The looks of [`TipDriver`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TipDriverVariant {
    /// Outline segments.
    #[default]
    Outline,
    /// Solid segments.
    Solid,
}

/// What a [`TipDriver`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TipDriverEvent {
    /// Add tip was pressed with the tip.
    #[args(amount)]
    Tip(f64),
}

/// a tip for the driver: set shares of the fare, a custom amount in the currency, and a key to add it.
#[component]
pub fn TipDriver(props: TipDriverProps, cx: Scope<TipDriverEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = signal(props.value.get_untracked());
            effect(move || pick.set(props.value.get()));
            let custom = signal(props.amount.get_untracked());
            effect(move || custom.set(props.amount.get()));
            let tip = move || { let i = pick.get() as usize; if i < SHARES.len() { (props.fare.get() * SHARES[i] * 100.0).round() / 100.0 } else { custom.get() } };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TD_LABEL()).items(split(copy::TD_SHARES())).value(Prop::bind(move || pick.get()))
                        .variant(Prop::bind(move || match props.variant.get() { TipDriverVariant::Outline => SegmentedControlVariant::Outline, TipDriverVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| pick.set(*i))
                )
                .child(
                    number_field().label(copy::TD_CUSTOM()).value(props.amount).range(NumberRange::new(0.0, 100.0, 0.5)).units(split(copy::TD_CURRENCY())).variant(NumberFieldVariant::Currency)
                        .on_change(move |v: &f64| { custom.set(*v); pick.set(SHARES.len() as u32) })
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(copy::TD_ADD().replace("{amount}", &format!("{:.2}", tip()))))).variant(ButtonVariant::Primary)
                        .on_press(move || cx.emit(TipDriverEvent::Tip(tip())))
                )
        })
    })
}
