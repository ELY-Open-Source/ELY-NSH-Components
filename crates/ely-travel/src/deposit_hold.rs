//! 1781 DepositHold: the deposit held on the card: the amount and card on a stat plate, where the hold stands as stops, and why it is held. (compose cd2e5442)

use ely_nsh_base::{StackVariant, StatCardVariant, StepIndicatorVariant, TextVariant, stack, stat_card, step_indicator, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DepositHold`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DepositHoldProps {
    /// The amount held, as shown.
    #[prop(default)]
    pub amount: Prop<SharedString>,
    /// The card it is held on, as shown.
    #[prop(default)]
    pub card: Prop<SharedString>,
    /// Where it stands: 0 held, 1 ride ended, 2 released.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Stops or numbered stops.
    #[prop(default)]
    pub variant: Prop<DepositHoldVariant>,
}

/// The looks of [`DepositHold`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DepositHoldVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered stops.
    Numbered,
}

/// the deposit held on the card: the amount and card on a stat plate, where the hold stands as stops, and why it is held.
#[component]
pub fn DepositHold(props: DepositHoldProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::DH_HELD()).value(props.amount).period(props.card).variant(StatCardVariant::Plate)
                )
                .child(
                    step_indicator().items(split(copy::DH_STAGES())).value(props.stage).step_label(copy::DH_STEP()).complete(copy::DH_DONE()).current(copy::DH_NOW()).upcoming(copy::DH_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { DepositHoldVariant::Stops => StepIndicatorVariant::Stops, DepositHoldVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    text().text(copy::DH_WHY()).variant(TextVariant::Muted)
                )
        })
    })
}
