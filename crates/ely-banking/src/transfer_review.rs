//! 0497 TransferReview: the last look before money leaves: the amount large, every term listed, a warning that it cannot be recalled, a held key to send. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DescriptionListVariant, HeadingVariant, HoldButtonVariant, PanelVariant, StackVariant, button, callout, description_list, heading, hold_button, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransferReview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransferReviewProps {
    /// The amount with its currency, as the caller writes it.
    #[prop(default)]
    pub amount: Prop<SharedString>,
    /// From, to, fee, exchange rate and arrival, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<TransferReviewVariant>,
}

/// The looks of [`TransferReview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferReviewVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// What a [`TransferReview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferReviewEvent {
    /// The transfer was confirmed.
    Confirm,
    /// Going back to the form was asked for.
    Edit,
}

/// the last look before money leaves: the amount large, every term listed, a warning that it cannot be recalled, a held key to send.
#[component]
pub fn TransferReview(props: TransferReviewProps, cx: Scope<TransferReviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::TR_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { TransferReviewVariant::Ruled => PanelVariant::Ruled, TransferReviewVariant::Ink => PanelVariant::Ink }))
                .child(
                    heading().text(props.amount).index(copy::TR_AMOUNT()).variant(HeadingVariant::Display)
                )
                .child(
                    description_list().title(copy::TR_TERMS()).terms(split(copy::TR_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Rows)
                )
                .child(
                    callout().title(copy::TR_WARN()).body(copy::TR_WARN_BODY()).variant(CalloutVariant::Warning)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::TR_EDIT()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(TransferReviewEvent::Edit))
                        )
                        .child(
                            hold_button().label(copy::TR_HOLD()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(TransferReviewEvent::Confirm))
                        )
                )
        })
    })
}
