//! 0674 PriceDropAlert: watching a price: its history as a trace, the price now, a target price typed in, and a switch to be told when it drops to it. (compose bb3b4726)

use ely_nsh_base::{NumberFieldVariant, NumberRange, PanelVariant, SparklineVariant, number_display, number_field, panel, sparkline, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PriceDropAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PriceDropAlertProps {
    /// The price now.
    #[prop(default)]
    pub price: Prop<f64>,
    /// Recent prices, oldest first.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A line or bar trace.
    #[prop(default)]
    pub variant: Prop<PriceDropAlertVariant>,
}

/// The looks of [`PriceDropAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PriceDropAlertVariant {
    /// A line trace.
    #[default]
    Line,
    /// A bar trace.
    Bars,
}

/// What a [`PriceDropAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PriceDropAlertEvent {
    /// The alert was set or cleared.
    #[args(on, target)]
    Change(bool, f64),
}

/// watching a price: its history as a trace, the price now, a target price typed in, and a switch to be told when it drops to it.
#[component]
pub fn PriceDropAlert(props: PriceDropAlertProps, cx: Scope<PriceDropAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let target = signal(0.0f64);
            let seed = signal(0.0f64);
            let on = signal(false);
            effect(move || { let next = (props.price.get() * 0.9).floor(); if !on.get_untracked() && target.get_untracked() == seed.get_untracked() { target.set(next) } seed.set(next); });
            panel().title(copy::PA_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    sparkline().label(copy::PA_HISTORY()).values(props.history).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { PriceDropAlertVariant::Line => SparklineVariant::Line, PriceDropAlertVariant::Bars => SparklineVariant::Bars }))
                )
                .child(
                    number_display().label(copy::PA_NOW()).value(props.price).decimals(2).unit(props.currency)
                )
                .child(
                    number_field().label(copy::PA_TARGET()).value(Prop::bind(move || target.get())).units(Prop::bind(move || vec![props.currency.get()])).variant(NumberFieldVariant::Currency)
                        .range(Prop::bind(move || NumberRange::new(0.0, props.price.get(), 1.0))).on_change(move |x: &f64| { target.set(*x); if on.get() { cx.emit(PriceDropAlertEvent::Change(true, *x)) } })
                )
                .child(
                    switch().label(copy::PA_WATCH()).hint(copy::PA_WATCH_HINT()).on(copy::PA_ON()).off(copy::PA_OFF()).checked(Prop::bind(move || on.get()))
                        .on_change(move |v: &bool| { on.set(*v); cx.emit(PriceDropAlertEvent::Change(*v, target.get())) })
                )
        })
    })
}
