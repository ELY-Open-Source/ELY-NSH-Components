//! 2625 RateLimitConfig: rate limits for a key: requests a minute, tokens a minute and requests at once, and a key to save them. (compose 56501100)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, SliderVariant, StackVariant, button, number_field, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RateLimitConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RateLimitConfigProps {
    /// Requests a minute.
    #[prop(default)]
    pub requests: Prop<f64>,
    /// Tokens a minute.
    #[prop(default)]
    pub tokens: Prop<f64>,
    /// Requests at once.
    #[prop(default)]
    pub concurrent: Prop<f64>,
    /// A stepper or a spin box.
    #[prop(default)]
    pub variant: Prop<RateLimitConfigVariant>,
}

/// The looks of [`RateLimitConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RateLimitConfigVariant {
    /// A stepper.
    #[default]
    Stepper,
    /// A spin box.
    Spin,
}

/// What a [`RateLimitConfig`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RateLimitConfigEvent {
    /// The limits were saved.
    #[args(requests, tokens, concurrent)]
    Save(f64, f64, f64),
}

/// rate limits for a key: requests a minute, tokens a minute and requests at once, and a key to save them.
#[component]
pub fn RateLimitConfig(props: RateLimitConfigProps, cx: Scope<RateLimitConfigEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rpm = signal(props.requests.get_untracked());
            effect(move || rpm.set(props.requests.get()));
            let tpm = signal(props.tokens.get_untracked());
            effect(move || tpm.set(props.tokens.get()));
            let par = signal(props.concurrent.get_untracked());
            effect(move || par.set(props.concurrent.get()));
            let look = move || match props.variant.get() { RateLimitConfigVariant::Stepper => NumberFieldVariant::Stepper, RateLimitConfigVariant::Spin => NumberFieldVariant::Spin };
            stack().variant(StackVariant::Column)
                .child(
                    number_field().label(copy::RL_REQUESTS()).hint(copy::RL_REQUESTS_HINT()).value(Prop::bind(move || rpm.get())).range(NumberRange::new(1.0, 10000.0, 10.0)).variant(Prop::bind(look)).on_change(move |v: &f64| rpm.set(*v))
                )
                .child(
                    number_field().label(copy::RL_TOKENS()).hint(copy::RL_TOKENS_HINT()).value(Prop::bind(move || tpm.get())).range(NumberRange::new(1000.0, 10000000.0, 1000.0)).variant(Prop::bind(look)).on_change(move |v: &f64| tpm.set(*v))
                )
                .child(
                    slider().label(copy::RL_CONCURRENT()).value(Prop::bind(move || vec![par.get()])).range(NumberRange::new(1.0, 64.0, 1.0)).format(copy::RL_FORMAT()).variant(SliderVariant::Steps)
                        .on_change(move |v: &Vec<f64>| if let Some(&x) = v.first() { par.set(x) })
                )
                .child(
                    button().label(copy::RL_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(RateLimitConfigEvent::Save(rpm.get_untracked(), tpm.get_untracked(), par.get_untracked())))
                )
        })
    })
}
