//! 1072 GettingStartedCard: a card of first steps on a dashboard: the steps with what each does, the finished ones checked, and a key to put the card away. (compose 3f0af7ff)

use ely_nsh_base::{CardVariant, StepsNavVariant, card, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GettingStartedCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GettingStartedCardProps {
    /// The steps.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// What each step does.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// The step the account is on.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Steps down or across.
    #[prop(default)]
    pub variant: Prop<GettingStartedCardVariant>,
}

/// The looks of [`GettingStartedCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GettingStartedCardVariant {
    /// Steps down.
    #[default]
    Column,
    /// Steps across.
    Row,
}

/// What a [`GettingStartedCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GettingStartedCardEvent {
    /// A finished step was opened again.
    #[args(step)]
    Go(u32),
    /// The card was put away.
    Dismiss,
}

/// a card of first steps on a dashboard: the steps with what each does, the finished ones checked, and a key to put the card away.
#[component]
pub fn GettingStartedCard(props: GettingStartedCardProps, cx: Scope<GettingStartedCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(copy::GS_TITLE()).body(copy::GS_BODY()).action(copy::GS_DISMISS()).variant(CardVariant::Rail).on_action(move || cx.emit(GettingStartedCardEvent::Dismiss))
                .child(
                    steps_nav().label(copy::GS_LABEL()).steps(props.steps).descriptions(props.descriptions).current(props.current).step(copy::GS_STEP()).done(copy::GS_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { GettingStartedCardVariant::Column => StepsNavVariant::Column, GettingStartedCardVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| cx.emit(GettingStartedCardEvent::Go(*i)))
                )
        })
    })
}
