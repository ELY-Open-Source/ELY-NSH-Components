//! 1493 ReplayBuffer: the replay buffer: a switch to keep the last moments, a lamp while it records, how many seconds it keeps, and a key to save a replay. (compose dd463052)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, NumberRange, Size, SliderVariant, StackVariant, button, led_indicator, slider, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReplayBuffer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReplayBufferProps {
    /// The buffer runs.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The seconds it keeps.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// Steps or bar rail.
    #[prop(default)]
    pub variant: Prop<ReplayBufferVariant>,
}

/// The looks of [`ReplayBuffer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReplayBufferVariant {
    /// A stepped rail.
    #[default]
    Steps,
    /// A bar rail.
    Bar,
}

/// What a [`ReplayBuffer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReplayBufferEvent {
    /// The buffer was switched.
    #[args(on)]
    Enable(bool),
    /// The length changed.
    #[args(seconds)]
    Seconds(f64),
    /// Save replay was pressed.
    Save,
}

/// the replay buffer: a switch to keep the last moments, a lamp while it records, how many seconds it keeps, and a key to save a replay.
#[component]
pub fn ReplayBuffer(props: ReplayBufferProps, cx: Scope<ReplayBufferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            switch().label(copy::RB_ENABLE()).on(copy::RB_ON()).off(copy::RB_OFF()).checked(Prop::bind(move || on.get())).size(Size::Small).on_change(move |v: &bool| { on.set(*v); cx.emit(ReplayBufferEvent::Enable(*v)) })
                        )
                        .child(
                            led_indicator().label(copy::RB_LAMP()).lit(Prop::bind(move || on.get())).on(copy::RB_RECORDING()).off(copy::RB_IDLE()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                        )
                )
                .child(
                    slider().label(copy::RB_LENGTH()).format(copy::RB_SECONDS()).value(Prop::bind(move || vec![props.seconds.get()])).range(NumberRange::new(10.0, 300.0, 10.0)).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ReplayBufferVariant::Steps => SliderVariant::Steps, ReplayBufferVariant::Bar => SliderVariant::Bar }))
                        .on_change(move |v: &Vec<f64>| cx.emit(ReplayBufferEvent::Seconds(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    button().label(copy::RB_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || !on.get())).on_press(move || cx.emit(ReplayBufferEvent::Save))
                )
        })
    })
}
