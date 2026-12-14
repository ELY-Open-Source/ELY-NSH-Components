//! 0444 KycStatusCard: identity verification as numbered stops, the state on a badge and the next step one press away. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CardVariant, StepIndicatorVariant, badge, button, card, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KycStatusCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KycStatusCardProps {
    /// The current step.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Pending, in review, verified or needs action.
    #[prop(default)]
    pub state: Prop<u32>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<KycStatusCardVariant>,
}

/// The looks of [`KycStatusCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KycStatusCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A card with a side rail.
    Rail,
}

/// What a [`KycStatusCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KycStatusCardEvent {
    /// The next step was asked for.
    Continue,
}

/// identity verification as numbered stops, the state on a badge and the next step one press away.
#[component]
pub fn KycStatusCard(props: KycStatusCardProps, cx: Scope<KycStatusCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let state = move || ely_nsh_base::copy::parts(copy::KY_STATES()).into_iter().nth(props.state.get() as usize).unwrap_or_default().to_owned();
            card().title(copy::KY_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { KycStatusCardVariant::Outline => CardVariant::Outline, KycStatusCardVariant::Rail => CardVariant::Rail }))
                .child(
                    badge().label(Prop::bind(move || SharedString::from(state()))).variant(Prop::bind(move || if props.state.get() == 3 { BadgeVariant::Live } else { BadgeVariant::Outline }))
                )
                .child(
                    step_indicator().items(split(copy::KY_STEPS())).value(props.value).step_label(copy::KY_STEP()).complete(copy::KY_DONE()).current(copy::KY_NOW()).upcoming(copy::KY_NEXT()).variant(StepIndicatorVariant::Numbered)
                )
                .child(
                    button().label(copy::KY_CONTINUE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.state.get() == 2)).on_press(move || cx.emit(KycStatusCardEvent::Continue))
                )
        })
    })
}
