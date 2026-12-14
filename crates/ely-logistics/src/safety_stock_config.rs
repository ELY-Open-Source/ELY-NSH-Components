//! 0752 SafetyStockConfig: setting safety stock: the service level on a slider, lead time and demand spread in fields, the safety stock and reorder point worked out as they move, saved with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, PanelVariant, SliderVariant, StackVariant, button, number_display, number_field, panel, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafetyStockConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafetyStockConfigProps {
    /// The service level to start with, 50 to 99.9.
    #[prop(default)]
    pub level: Prop<f64>,
    /// Lead time in days.
    #[prop(default)]
    pub lead: Prop<f64>,
    /// Average daily demand.
    #[prop(default)]
    pub daily: Prop<f64>,
    /// Daily demand's standard deviation.
    #[prop(default)]
    pub spread: Prop<f64>,
    /// A bar or stepped slider.
    #[prop(default)]
    pub variant: Prop<SafetyStockConfigVariant>,
}

/// The looks of [`SafetyStockConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafetyStockConfigVariant {
    /// A bar slider.
    #[default]
    Bar,
    /// A stepped slider.
    Steps,
}

/// What a [`SafetyStockConfig`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SafetyStockConfigEvent {
    /// The settings were saved.
    #[args(level, safety)]
    Save(f64, f64),
}

/// setting safety stock: the service level on a slider, lead time and demand spread in fields, the safety stock and reorder point worked out as they move, saved with a key.
#[component]
pub fn SafetyStockConfig(props: SafetyStockConfigProps, cx: Scope<SafetyStockConfigEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let level = signal(95.0f64);
            let lead = signal(7.0f64);
            let spread = signal(4.0f64);
            effect(move || { level.set(props.level.get()); lead.set(props.lead.get()); spread.set(props.spread.get()); });
            let z = move || { let p = (level.get() / 100.0).clamp(0.5, 0.999); let t = (-2.0 * (1.0 - p).ln()).sqrt(); t - (2.515517 + 0.802853 * t + 0.010328 * t * t) / (1.0 + 1.432788 * t + 0.189269 * t * t + 0.001308 * t * t * t) };
            let safety = move || (z() * spread.get() * lead.get().sqrt()).max(0.0);
            panel().title(copy::SS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    slider().label(copy::SS_LEVEL()).value(Prop::bind(move || vec![level.get()])).range(NumberRange::new(50.0, 99.9, 0.1)).format(copy::SS_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { SafetyStockConfigVariant::Bar => SliderVariant::Bar, SafetyStockConfigVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| if let Some(x) = v.first() { level.set(*x) })
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            number_field().label(copy::SS_LEAD()).value(Prop::bind(move || lead.get())).range(NumberRange::new(1.0, 180.0, 1.0)).variant(NumberFieldVariant::Stepper).on_change(move |x: &f64| lead.set(*x))
                        )
                        .child(
                            number_field().label(copy::SS_SPREAD()).value(Prop::bind(move || spread.get())).range(NumberRange::new(0.0, 9999.0, 0.5)).variant(NumberFieldVariant::Spin).on_change(move |x: &f64| spread.set(*x))
                        )
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            number_display().label(copy::SS_SAFETY()).value(Prop::bind(safety)).decimals(0).unit(copy::SS_UNIT())
                        )
                        .child(
                            number_display().label(copy::SS_POINT()).value(Prop::bind(move || props.daily.get() * lead.get() + safety())).decimals(0).unit(copy::SS_UNIT())
                        )
                )
                .child(
                    button().label(copy::SS_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SafetyStockConfigEvent::Save(level.get(), safety().round())))
                )
        })
    })
}
