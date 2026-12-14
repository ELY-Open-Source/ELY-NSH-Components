//! 0542 RefundStatusCard: a refund on its way back: the amount, its stop from asked to returned, and when it lands tagged on the card. (compose 4b766c6f)

use ely_nsh_base::{BadgeVariant, CardVariant, Size, StepIndicatorVariant, badge, card, number_display, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RefundStatusCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RefundStatusCardProps {
    /// The refund.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// The stop reached: asked, approved, sent, returned.
    #[prop(default)]
    pub value: Prop<u32>,
    /// When it lands, as the caller writes it.
    #[prop(default)]
    pub expected: Prop<SharedString>,
    /// Stops or numbered.
    #[prop(default)]
    pub variant: Prop<RefundStatusCardVariant>,
}

/// The looks of [`RefundStatusCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RefundStatusCardVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// a refund on its way back: the amount, its stop from asked to returned, and when it lands tagged on the card.
#[component]
pub fn RefundStatusCard(props: RefundStatusCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::RS_TITLE()).meta(props.expected).variant(CardVariant::Rail)
                .child(
                    number_display().value(props.amount).decimals(2).label(copy::RS_AMOUNT()).unit(props.currency).size(Size::Small)
                )
                .child(
                    step_indicator().items(split(copy::RS_STOPS())).value(props.value).step_label(copy::RS_STEP()).complete(copy::RS_DONE()).current(copy::RS_NOW()).upcoming(copy::RS_NEXT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RefundStatusCardVariant::Stops => StepIndicatorVariant::Stops, RefundStatusCardVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    badge().variant(BadgeVariant::Live).label(Prop::bind(move || ely_nsh_base::copy::parts(copy::RS_STOPS()).into_iter().nth(props.value.get() as usize).map(SharedString::from).unwrap_or_default()))
                )
        })
    })
}
