//! 0552 LoanOfferCard: a loan offer: the rate in a segment window, a pre-approved stamp, amount, term and monthly payment listed, taken with the card's key. (compose e926d1c2)

use ely_nsh_base::{BadgeVariant, CardVariant, DescriptionListVariant, LinkVariant, SegmentDisplayVariant, StackVariant, badge, card, description_list, link, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoanOfferCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoanOfferCardProps {
    /// The yearly rate, as the caller writes it.
    #[prop(default)]
    pub apr: Prop<SharedString>,
    /// Amount, term, monthly payment and fees, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Who offers it.
    #[prop(default)]
    pub lender: Prop<SharedString>,
    /// Outlined or ink card.
    #[prop(default)]
    pub variant: Prop<LoanOfferCardVariant>,
}

/// The looks of [`LoanOfferCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoanOfferCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An inverted card.
    Ink,
}

/// What a [`LoanOfferCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoanOfferCardEvent {
    /// The offer was taken.
    Accept,
    /// The full terms were asked for.
    Details,
}

/// a loan offer: the rate in a segment window, a pre-approved stamp, amount, term and monthly payment listed, taken with the card's key.
#[component]
pub fn LoanOfferCard(props: LoanOfferCardProps, cx: Scope<LoanOfferCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.lender).meta(copy::LO_OFFER()).action(copy::LO_ACCEPT())
                .variant(Prop::bind(move || match props.variant.get() { LoanOfferCardVariant::Outline => CardVariant::Outline, LoanOfferCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(LoanOfferCardEvent::Accept))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::LO_APR()).value(props.apr).unit(copy::LO_APR_UNIT()).places(5).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            badge().label(copy::LO_STAMP()).variant(BadgeVariant::Accent)
                        )
                )
                .child(
                    description_list().title(copy::LO_TERMS()).terms(split(copy::LO_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Cells)
                )
                .child(
                    link().text(copy::LO_DETAILS()).variant(LinkVariant::Inline).on_press(move || cx.emit(LoanOfferCardEvent::Details))
                )
        })
    })
}
