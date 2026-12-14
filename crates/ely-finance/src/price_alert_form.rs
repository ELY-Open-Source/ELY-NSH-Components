//! 0460 PriceAlertForm: an alert on a price: the level, crossing above or below, where to be told and whether it repeats. (compose b5d59089)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, Size, chip_select, form, number_field, segmented_control, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PriceAlertForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PriceAlertFormProps {
    /// The instrument.
    #[prop(default)]
    pub symbol: Prop<SharedString>,
    /// The last price the level starts at.
    #[prop(default)]
    pub price: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<PriceAlertFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PriceAlertForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PriceAlertFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`PriceAlertForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PriceAlertFormEvent {
    /// The alert was set.
    #[args(level, direction, channels, repeat)]
    Submit(f64, u32, Vec<String>, bool),
}

/// an alert on a price: the level, crossing above or below, where to be told and whether it repeats.
#[component]
pub fn PriceAlertForm(props: PriceAlertFormProps, cx: Scope<PriceAlertFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let level = signal(0.0f64);
            effect(move || level.set(props.price.get()));
            let direction = signal(0u32);
            let channels = signal(vec![copy::PA2_PUSH().to_string()]);
            let repeat = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(Prop::bind(move || SharedString::from(copy::PA2_TITLE().replace("{symbol}", &props.symbol.get())))).submit(copy::PA2_SET())
                .invalid(Prop::bind(move || channels.with(Vec::is_empty))).message(Prop::bind(move || SharedString::from(if channels.with(Vec::is_empty) { copy::PA2_NO_CHANNEL() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { PriceAlertFormVariant::Sheet => FormVariant::Sheet, PriceAlertFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(PriceAlertFormEvent::Submit(level.get(), direction.get(), channels.get(), repeat.get())))
                .child(
                    number_field().label(copy::PA2_LEVEL()).value(Prop::bind(move || level.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| level.set(*v))
                )
                .child(
                    segmented_control().label(copy::PA2_DIRECTION()).items(split(copy::PA2_DIRECTIONS())).value(Prop::bind(move || direction.get())).size(props.size)
                        .on_change(move |i: &u32| direction.set(*i))
                )
                .child(
                    chip_select().label(copy::PA2_CHANNELS()).items(split(copy::PA2_CHANNEL_NAMES())).value(Prop::bind(move || channels.with(|c| c.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>()))).size(props.size)
                        .on_change(move |c: &Vec<String>| channels.set(c.clone()))
                )
                .child(
                    switch().label(copy::PA2_REPEAT()).on(copy::PA2_ON()).off(copy::PA2_OFF()).checked(Prop::bind(move || repeat.get())).size(props.size).on_change(move |on: &bool| repeat.set(*on))
                )
        })
    })
}
