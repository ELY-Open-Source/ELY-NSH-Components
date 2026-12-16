//! 1104 CurrentPlanCard: the plan an account is on: its name and price, when it renews, what of it is in use, and keys to change or cancel it. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, CardVariant, Size, button, card, kpi_strip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurrentPlanCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurrentPlanCardProps {
    /// The plan.
    #[prop(default)]
    pub plan: Prop<SharedString>,
    /// Its price per cycle.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// When it renews.
    #[prop(default)]
    pub renews: Prop<SharedString>,
    /// What is metered.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// How much of each is used against its limit.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Outlined, ink or railed card.
    #[prop(default)]
    pub variant: Prop<CurrentPlanCardVariant>,
}

/// The looks of [`CurrentPlanCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurrentPlanCardVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Ink.
    Ink,
    /// A rail.
    Rail,
}

/// What a [`CurrentPlanCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurrentPlanCardEvent {
    /// Changing plan was asked for.
    Change,
    /// Cancelling was asked for.
    Cancel,
}

/// the plan an account is on: its name and price, when it renews, what of it is in use, and keys to change or cancel it.
#[component]
pub fn CurrentPlanCard(props: CurrentPlanCardProps, cx: Scope<CurrentPlanCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.plan).meta(props.price).action(copy::CP_CHANGE())
                .body(Prop::bind(move || SharedString::from(copy::CP_RENEWS().replace("{date}", &props.renews.get()))))
                .variant(Prop::bind(move || match props.variant.get() { CurrentPlanCardVariant::Outline => CardVariant::Outline, CurrentPlanCardVariant::Ink => CardVariant::Ink, CurrentPlanCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(CurrentPlanCardEvent::Change))
                .child(
                    kpi_strip().label(copy::CP_USAGE()).items(props.items).values(props.values)
                )
                .child(
                    button().label(copy::CP_CANCEL()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(CurrentPlanCardEvent::Cancel))
                )
        })
    })
}
