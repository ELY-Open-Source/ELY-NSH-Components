//! 0459 WithdrawalStatus: a withdrawal along its stops from requested to arrived, its terms listed; it can be cancelled until approved. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, InlineConfirmVariant, PanelVariant, StepIndicatorVariant, description_list, inline_confirm, panel, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WithdrawalStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WithdrawalStatusProps {
    /// The stop reached.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Amount, destination, requested and expected, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Stops or numbered.
    #[prop(default)]
    pub variant: Prop<WithdrawalStatusVariant>,
}

/// The looks of [`WithdrawalStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WithdrawalStatusVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`WithdrawalStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WithdrawalStatusEvent {
    /// Cancelling was asked for.
    Cancel,
}

/// a withdrawal along its stops from requested to arrived, its terms listed; it can be cancelled until approved.
#[component]
pub fn WithdrawalStatus(props: WithdrawalStatusProps, cx: Scope<WithdrawalStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::WS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    step_indicator().items(split(copy::WS_STOPS())).value(props.value).step_label(copy::WS_STEP()).complete(copy::WS_DONE()).current(copy::WS_NOW()).upcoming(copy::WS_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { WithdrawalStatusVariant::Stops => StepIndicatorVariant::Stops, WithdrawalStatusVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    description_list().title(copy::WS_TERMS()).terms(split(copy::WS_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Rows)
                )
                .child(
                    inline_confirm().action(copy::WS_CANCEL()).prompt(copy::WS_PROMPT()).confirm(copy::WS_YES()).cancel(copy::WS_NO()).done(copy::WS_CANCELLED()).variant(InlineConfirmVariant::Danger)
                        .on_confirm(move || cx.emit(WithdrawalStatusEvent::Cancel))
                )
        })
    })
}
