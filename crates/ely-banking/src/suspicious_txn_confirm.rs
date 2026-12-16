//! 0582 SuspiciousTxnConfirm: a held payment to approve: the question large, its details listed, a countdown before it is blocked, a held yes and a plain no. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, CountdownVariant, DescriptionListVariant, HeadingVariant, HoldButtonVariant, StackVariant, button, countdown, description_list, heading, hold_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SuspiciousTxnConfirm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SuspiciousTxnConfirmProps {
    /// Merchant, amount, card and place, as the caller writes them.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// When it is blocked unanswered, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub deadline: Prop<f64>,
    /// Segmented or inline countdown.
    #[prop(default)]
    pub variant: Prop<SuspiciousTxnConfirmVariant>,
}

/// The looks of [`SuspiciousTxnConfirm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SuspiciousTxnConfirmVariant {
    /// A segmented countdown.
    #[default]
    Segments,
    /// An inline countdown.
    Inline,
}

/// What a [`SuspiciousTxnConfirm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SuspiciousTxnConfirmEvent {
    /// The payment was approved.
    Approve,
    /// The payment was blocked.
    Block,
}

/// a held payment to approve: the question large, its details listed, a countdown before it is blocked, a held yes and a plain no.
#[component]
pub fn SuspiciousTxnConfirm(props: SuspiciousTxnConfirmProps, cx: Scope<SuspiciousTxnConfirmEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SX_ASK()).index(copy::SX_HELD()).variant(HeadingVariant::Title)
                )
                .child(
                    description_list().title(copy::SX_DETAILS()).terms(split(copy::SX_DETAIL_NAMES())).details(props.details).variant(DescriptionListVariant::Rows)
                )
                .child(
                    countdown().label(copy::SX_DEADLINE()).target(props.deadline).units(split(copy::SX_UNITS())).done(copy::SX_BLOCKED())
                        .variant(Prop::bind(move || match props.variant.get() { SuspiciousTxnConfirmVariant::Segments => CountdownVariant::Segments, SuspiciousTxnConfirmVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            hold_button().label(copy::SX_YES()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(SuspiciousTxnConfirmEvent::Approve))
                        )
                        .child(
                            button().label(copy::SX_NO()).variant(ButtonVariant::Outline).on_press(move || cx.emit(SuspiciousTxnConfirmEvent::Block))
                        )
                )
        })
    })
}
