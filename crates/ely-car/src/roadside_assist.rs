//! 1724 RoadsideAssist: help at the roadside: what went wrong, where the car is, and a key held to call for help. (compose eaaaed5c)

use ely_nsh_base::{HoldButtonVariant, RadioGroupVariant, StackVariant, TextVariant, hold_button, radio_group, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoadsideAssist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoadsideAssistProps {
    /// Where the car is.
    #[prop(default)]
    pub location: Prop<SharedString>,
    /// The problem chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<RoadsideAssistVariant>,
}

/// The looks of [`RoadsideAssist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoadsideAssistVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`RoadsideAssist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoadsideAssistEvent {
    /// Call was held.
    #[args(problem)]
    Call(u32),
}

/// help at the roadside: what went wrong, where the car is, and a key held to call for help.
#[component]
pub fn RoadsideAssist(props: RoadsideAssistProps, cx: Scope<RoadsideAssistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let problem = signal(props.value.get_untracked());
            effect(move || problem.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::RA_PROBLEM()).items(split(copy::RA_PROBLEMS())).value(Prop::bind(move || problem.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RoadsideAssistVariant::List => RadioGroupVariant::List, RoadsideAssistVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| problem.set(*i))
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::RA_WHERE().replace("{place}", &props.location.get())))).variant(TextVariant::Muted)
                )
                .child(
                    hold_button().label(copy::RA_CALL()).variant(HoldButtonVariant::Emergency).on_confirm(move || cx.emit(RoadsideAssistEvent::Call(problem.get())))
                )
        })
    })
}
