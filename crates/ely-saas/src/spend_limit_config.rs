//! 1117 SpendLimitConfig: a cap on monthly spend: a switch to turn it on, the cap dragged on a slider, what happens on reaching it, and this month's spend on a lamp bar against the cap. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, LedBarVariant, NumberRange, Size, SliderVariant, StackVariant, button, led_bar, radio_group, slider, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpendLimitConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpendLimitConfigProps {
    /// Spent so far this month.
    #[prop(default)]
    pub spent: Prop<f64>,
    /// The highest cap allowed.
    #[prop(default)]
    pub max: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A bar or stepped slider.
    #[prop(default)]
    pub variant: Prop<SpendLimitConfigVariant>,
}

/// The looks of [`SpendLimitConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpendLimitConfigVariant {
    /// A bar.
    #[default]
    Bar,
    /// Steps.
    Steps,
}

/// What a [`SpendLimitConfig`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpendLimitConfigEvent {
    /// The limit was saved: notify only (0) or pause usage (1).
    #[args(on, cap, action)]
    Save(bool, f64, u32),
}

/// a cap on monthly spend: a switch to turn it on, the cap dragged on a slider, what happens on reaching it, and this month's spend on a lamp bar against the cap.
#[component]
pub fn SpendLimitConfig(props: SpendLimitConfigProps, cx: Scope<SpendLimitConfigEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(true);
            let cap = signal(1000.0f64);
            let action = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::SL_ON()).on(copy::SL_YES()).off(copy::SL_NO()).checked(Prop::bind(move || on.get())).on_change(move |v: &bool| on.set(*v))
                )
                .child(
                    slider().label(copy::SL_CAP()).value(Prop::bind(move || vec![cap.get()])).range(Prop::bind(move || NumberRange::new(0.0, props.max.get(), 50.0))).format(Prop::bind(move || SharedString::from(format!("{{value}} {}", props.currency.get()))))
                        .disabled(Prop::bind(move || !on.get()))
                        .variant(Prop::bind(move || match props.variant.get() { SpendLimitConfigVariant::Bar => SliderVariant::Bar, SpendLimitConfigVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| { if let Some(x) = v.first() { cap.set(*x) } })
                )
                .child(
                    radio_group().label(copy::SL_AT_CAP()).items(split(copy::SL_ACTIONS())).value(Prop::bind(move || action.get())).size(Size::Small).on_change(move |i: &u32| action.set(*i))
                )
                .child(
                    led_bar().label(copy::SL_SPENT()).readout(copy::SL_READOUT()).segments(16).variant(LedBarVariant::Dot)
                        .value(Prop::bind(move || if cap.get() > 0.0 { (props.spent.get() / cap.get()).min(1.0) as f32 } else { 1.0 }))
                )
                .child(
                    button().label(copy::SL_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SpendLimitConfigEvent::Save(on.get(), cap.get(), action.get())))
                )
        })
    })
}
