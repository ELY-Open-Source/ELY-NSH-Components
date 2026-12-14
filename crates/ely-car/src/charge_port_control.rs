//! 1697 ChargePortControl: the charge port door: a rocker to open or close it, the port light, and what the port is doing. (compose eaaaed5c)

use ely_nsh_base::{LedIndicatorVariant, RockerSwitchVariant, StackVariant, TextVariant, led_indicator, rocker_switch, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargePortControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargePortControlProps {
    /// The door is open.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The port light is on.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// An accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<ChargePortControlVariant>,
}

/// The looks of [`ChargePortControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargePortControlVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`ChargePortControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargePortControlEvent {
    /// The door was opened or closed.
    #[args(open)]
    Change(bool),
}

/// the charge port door: a rocker to open or close it, the port light, and what the port is doing.
#[component]
pub fn ChargePortControl(props: ChargePortControlProps, cx: Scope<ChargePortControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    rocker_switch().label(copy::CQ_LABEL()).on(copy::CQ_OPEN()).off(copy::CQ_CLOSED()).checked(props.checked)
                        .variant(Prop::bind(move || match props.variant.get() { ChargePortControlVariant::Accent => RockerSwitchVariant::Accent, ChargePortControlVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |v: &bool| cx.emit(ChargePortControlEvent::Change(*v)))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            led_indicator().label(copy::CQ_LIGHT()).lit(props.lit).on(copy::CQ_LIT()).off(copy::CQ_DARK()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(if props.checked.get() { copy::CQ_READY() } else { copy::CQ_SHUT() }))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
